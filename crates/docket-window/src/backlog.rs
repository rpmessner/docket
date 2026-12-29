//! One inline reason editor; each checkout keeps its own action receipts.
use crate::{Shell, editor::Editor, theme::Theme};
use docket_core::{
    Decision as ApprovalDecision, Repository, Role, Triage, TriageReceipt, WindowTriageUndo,
    question::delivery::Wake,
};
use gpui::{Div, Entity, KeyDownEvent, SharedString, div, prelude::*, px, rgb};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::Arc,
    time::Instant,
};

/// What a ticket row says about its decision.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    New,
    Kept,
    WithEpic,
}
mod groups;
mod notice;

docket_fsm::machine! {
    states { Idle, Reason, Confirming, Writing, Done, Failed, Locked, Asking, Asked, Unreachable, Uncertain }
    events { Ask, Close, Park, BringBack, MarkGo, Confirm, Cancel, Saved, Restored, Error, Undo, Delivered, Offline, Unknown }
    effects { Edit, Postpone, Reopen, Approve, Finish, Restore, Notify }
    refusals { Busy, NoWrite, NoReceipt }
    transitions {
        Idle | Done | Failed + Ask => Reason / [Edit];
        Idle | Done | Failed | Locked | Asking | Asked | Unreachable | Uncertain + Close => Confirming;
        Locked + BringBack => Asking / [Notify];
        Locked + MarkGo => Asking / [Notify];
        Asking | Unreachable + Delivered => Asked;
        Asking + Offline => Unreachable;
        Asking + Unknown => Uncertain;
        Reason + Park => Writing / [Postpone];
        Confirming + Confirm => Writing / [Finish];
        Idle | Done | Failed + BringBack => Writing / [Reopen];
        Idle | Done | Failed + MarkGo => Writing / [Approve];
        Reason | Confirming | Failed | Done + Cancel => Idle;
        Done | Failed + Undo => Writing / [Restore];
        Writing + Saved => Done;
        Writing + Restored => Idle;
        Writing + Error => Failed;
    }
    refuse {
        Reason | Confirming | Writing | Locked | Asking | Asked | Unreachable | Uncertain + Ask => Busy;
        Idle | Reason | Confirming | Writing | Done | Failed | Locked | Asked | Uncertain + Delivered => NoWrite;
        Idle | Reason | Confirming | Writing | Done | Failed | Locked | Asked | Unreachable | Uncertain + Offline => NoWrite;
        Idle | Reason | Confirming | Writing | Done | Failed | Locked | Asked | Unreachable | Uncertain + Unknown => NoWrite;
        Reason | Confirming | Writing + Close => Busy;
        Idle | Done | Failed | Confirming | Writing | Locked | Asking | Asked | Unreachable | Uncertain + Park => NoWrite;
        Idle | Done | Failed | Reason | Writing | Locked | Asking | Asked | Unreachable | Uncertain + Confirm => NoWrite;
        Reason | Confirming | Writing | Asking | Asked | Unreachable | Uncertain + BringBack => Busy;
        Reason | Confirming | Writing | Asking | Asked | Unreachable | Uncertain + MarkGo => Busy;
        Idle | Writing | Locked | Asking | Asked | Unreachable | Uncertain + Cancel => Busy;
        Idle | Reason | Confirming | Writing | Locked | Asking | Asked | Unreachable | Uncertain + Undo => NoReceipt;
        Idle | Reason | Confirming | Done | Failed | Locked | Asking | Asked | Unreachable | Uncertain + Saved => NoWrite;
        Idle | Reason | Confirming | Done | Failed | Locked | Asking | Asked | Unreachable | Uncertain + Restored => NoWrite;
        Idle | Reason | Confirming | Done | Failed | Locked | Asking | Asked | Unreachable | Uncertain + Error => NoWrite;
    }
}

#[derive(Clone)]
enum Receipt {
    Ordinary(Box<TriageReceipt>),
    Triage(Arc<WindowTriageUndo>),
}

impl Receipt {
    fn undo(&self, root: &std::path::Path) -> Result<(), docket_core::RepositoryError> {
        match self {
            Self::Ordinary(saved) => saved.undo(root, Role::Owner),
            Self::Triage(saved) => saved.undo(root, Role::Owner),
        }
    }
}

#[derive(Clone, Copy)]
enum ActionTier {
    Secondary,
    DestructiveSecondary,
}

const ACTION_COLUMN_WIDTH: f32 = 156.;

pub(crate) fn action_column() -> Div {
    div()
        .flex()
        .flex_col()
        .w(px(ACTION_COLUMN_WIDTH))
        .gap(px(6.))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Place {
    Epic,
    Go,
    Backlog,
    Triage,
}
use Place::Backlog;

#[derive(Clone)]
struct Decision {
    state: State,
    id: String,
    receipt: Option<Receipt>,
    approved_title: Option<String>,
    message: String,
    attempted: Option<Triage>,
}
#[derive(Default, Clone)]
pub(super) struct Panel {
    rows: BTreeMap<(PathBuf, Place), Decision>,
    requests: BTreeMap<(PathBuf, String), notice::Request>,
    focus: std::cell::OnceCell<gpui::FocusHandle>,
    pub(super) editor: Option<Entity<Editor>>,
    draft: String,
    /// Groups the owner folded: a checkout and its epic, `None` for No epic.
    folded: BTreeSet<(PathBuf, Option<String>)>,
}
impl Panel {
    pub(super) fn snapshot(&self) -> Self {
        Self {
            rows: self.rows.clone(),
            requests: self.requests.clone(),
            focus: std::cell::OnceCell::new(),
            editor: None,
            draft: self.draft.clone(),
            folded: self.folded.clone(),
        }
    }
}
impl Shell {
    pub(super) fn backlog_ids(&self) -> BTreeMap<PathBuf, Vec<String>> {
        self.model
            .iter()
            .flat_map(|m| &m.repos)
            .map(|r| {
                let ids = r
                    .readable()
                    .into_iter()
                    .flat_map(Repository::backlog)
                    .map(|row| row.ticket.id.clone())
                    .collect();
                (r.root.clone(), ids)
            })
            .collect()
    }
    fn parked_row(&self, place: (&std::path::Path, Place)) -> Option<&Decision> {
        self.backlog.rows.get(&(place.0.to_owned(), place.1))
    }
    fn park_event(
        &mut self,
        key: (PathBuf, Place),
        id: &str,
        event: Event,
        cx: &mut Context<Self>,
    ) {
        let repos = if key.1 == Place::Triage {
            self.triage_sources().collect()
        } else {
            self.ticket_repos()
        };
        let Some(repo) = repos.into_iter().find(|r| r.root == key.0) else {
            return;
        };
        // A build may start while the reader's optional reason is being typed.
        if event == Event::Park
            && key.1 == Place::Go
            && self.desk.layout.reading()
            && (self.ticket_id() != Some(id) || self.build_reading(id) != Some(false))
        {
            return;
        }
        let reviewed = repo.get(id).cloned();
        let row = self
            .backlog
            .rows
            .entry(key.clone())
            .or_insert_with(|| Decision {
                state: State::Idle,
                id: id.to_owned(),
                receipt: None,
                approved_title: None,
                message: String::new(),
                attempted: None,
            });
        if row.id != id && row.state == State::Writing {
            return;
        }
        let state = if row.id == id { row.state } else { State::Idle };
        let Ok(next) = step(state, event) else { return };
        row.state = next.to;
        id.clone_into(&mut row.id);
        cx.notify();
        if event == Event::Cancel {
            if state == State::Reason {
                self.backlog.editor = None;
            }
            self.backlog.rows.remove(&key);
            return;
        }
        if !next.effects.contains(&Effect::Restore) {
            row.receipt = None;
        }
        let edit = match next.effects.first() {
            Some(Effect::Postpone) => Some(Triage::Park),
            Some(Effect::Reopen) => Some(Triage::BringBack),
            Some(Effect::Approve) => Some(Triage::MarkGo),
            Some(Effect::Finish) if key.1 == Place::Epic => Some(Triage::CloseFinished),
            Some(Effect::Finish) => Some(Triage::CloseStale),
            Some(Effect::Restore) => None,
            Some(Effect::Edit | Effect::Notify) | None => return,
        };
        row.attempted = edit;
        let receipt = row.receipt.clone();
        let reason = if edit == Some(Triage::Park) {
            self.backlog
                .editor
                .take()
                .map_or_default(|e| e.read(cx).text.clone())
        } else {
            String::new()
        };
        Self::write_backlog(key, id.to_owned(), edit, receipt, reason, reviewed, cx);
    }
    fn write_backlog(
        key: (PathBuf, Place),
        id: String,
        edit: Option<Triage>,
        receipt: Option<Receipt>,
        reason: String,
        reviewed: Option<docket_core::Ticket>,
        cx: &Context<Self>,
    ) {
        let (root, place) = key.clone();
        let unapproved = place == Place::Triage
            && reviewed
                .as_ref()
                .is_some_and(|ticket| matches!(ticket.decision(), ApprovalDecision::Undecided));
        cx.spawn(async move |this, cx| {
            let target = root.clone();
            let ticket = id.clone();
            let approved_title = reviewed.as_ref().filter(|_| edit == Some(Triage::MarkGo)).map(|t| t.title.clone());
            let result = cx
                .background_spawn(async move {
                    match edit {
                        Some(a) => {
                            let seen = reviewed.as_ref().ok_or("Ticket no longer available.")?;
                            let written = if place == Place::Triage {
                                Repository::record_window_triage(&target, seen, a, &reason, Role::Owner)
                                    .map(|(ticket, saved)| (ticket, saved.map(|r| Receipt::Triage(Arc::new(r)))))
                            } else {
                                Repository::record_triage(&target, &ticket, a, &reason, Some(seen), Role::Owner)
                                    .map(|(ticket, saved)| (ticket, Some(Receipt::Ordinary(Box::new(saved)))))
                            };
                            written.map(|(ticket, saved)| {
                                if a == Triage::MarkGo {
                                    crate::jev::after_go(&target);
                                }
                                (saved, ticket.is_backlogged())
                            })
                            .map_err(|e| crate::go::approval_error(&e))
                        }
                        None => receipt
                            .ok_or("No saved edit.")?
                            .undo(&target)
                            .map(|()| (None, false))
                            .map_err(|e| crate::go::approval_error(&e)),
                    }
                })
                .await;
            drop(this.update(cx, |s, cx| {
                let Some(row) = s.backlog.rows.get_mut(&key) else {
                    return;
                };
                let outcome = match result {
                    Ok(_) if edit.is_some() => Event::Saved,
                    Ok(_) => Event::Restored,
                    Err(_) => Event::Error,
                };
                let Ok(end) = step(row.state, outcome) else {
                    return;
                };
                row.state = end.to;
                match result {
                    Ok((saved, parked)) => {
                        row.receipt = saved;
                        row.approved_title = approved_title;
                        row.message = match edit {
                            Some(Triage::Park) if unapproved => "Parked in Backlog. Approve it to bring it back.",
                            Some(Triage::Park) => "Parked in Backlog",
                            Some(Triage::BringBack) if parked => {
                                "Still in Backlog: no approved epic. Choose Approve to bring it back."
                            }
                            Some(Triage::BringBack) => "Using epic approval",
                            Some(Triage::MarkGo) => "Approved",
                            Some(Triage::CloseStale) if unapproved => "Closed as stale. Undo moves it to Backlog.",
                            Some(Triage::CloseStale) => "Closed as stale",
                            Some(Triage::CloseFinished) => "Epic closed",
                            Some(Triage::StillWanted) => "Note saved",
                            None => "",
                        }
                        .into();
                        s.backlog.rows.retain(|(path, source), other| {
                            *source == place
                                || *path != root
                                || other.id != id
                                || other.state == State::Writing
                        });
                        s.last_write = Some(Instant::now());
                        let address = s.model.as_ref().and_then(|m| m.coordinator(&root));
                        Self::wake(&root, address, Wake::Triage(id, edit), cx);
                    }
                    Err(reason) => row.message = reason,
                }
                cx.notify();
            }));
        })
        .detach();
    }

    pub(crate) fn park_button(
        id: &str,
        (root, place): (&std::path::Path, Place),
        t: Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let target = id.to_owned();
        let root = root.to_owned();
        let key = SharedString::from(format!("park-{id}"));
        crate::kit::secondary(t, key, "Move to Backlog".into(), crate::kit::State::Rest)
            .map(crate::hit!(format!("park go {id}")))
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                s.begin_park(&root, place, &target, t, w, cx);
            }))
    }
    pub(crate) fn begin_park(
        &mut self,
        root: &std::path::Path,
        place: Place,
        target: &str,
        t: Theme,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        self.backlog.rows.retain(|_, r| r.state != State::Reason);
        self.park_event((root.to_owned(), place), target, Event::Ask, cx);
        if self
            .parked_row((root, place))
            .is_some_and(|r| r.state == State::Reason)
        {
            let editor = cx.new(|cx| Editor::reason(t, cx));
            editor.read(cx).focus.clone().focus(w, cx);
            self.backlog.draft.clear();
            cx.observe(&editor, |s, editor, cx| {
                if s.backlog.editor.as_ref() == Some(&editor) {
                    s.backlog.draft.clone_from(&editor.read(cx).text);
                }
            })
            .detach();
            self.backlog.editor = Some(editor);
        }
    }
    pub(crate) fn approve_parked(&mut self, root: PathBuf, id: &str, cx: &mut Context<Self>) {
        self.park_event((root, Backlog), id, Event::MarkGo, cx);
    }
    pub(crate) fn reader_park(
        &self,
        repo: &Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        [Place::Go, Backlog].into_iter().find_map(|place| {
            let key = (repo.root.as_path(), place);
            self.parked_row(key).filter(|r| r.id == id)?;
            self.park_field(id, key, t, cx)
                .or_else(|| self.park_message(key, t, cx))
        })
    }
    pub(crate) fn park_field(
        &self,
        id: &str,
        place: (&std::path::Path, Place),
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let row = self.parked_row(place)?;
        if row.id != id || row.state != State::Reason {
            return None;
        }
        let target = id.to_owned();
        let key = (place.0.to_owned(), place.1);
        Some(
            div()
                .w_full()
                .flex()
                .gap_1()
                .items_center()
                .text_xs()
                .child("Reason (optional)")
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .when_some(self.backlog.editor.clone(), ParentElement::child)
                        .when(self.backlog.editor.is_none(), |d| {
                            d.child(
                                div()
                                    .rounded_md()
                                    .p_2()
                                    .border_1()
                                    .border_color(rgb(t.accent))
                                    .bg(rgb(t.background))
                                    .child(self.backlog.draft.clone()),
                            )
                        }),
                )
                .child(Self::row_button(
                    place,
                    id,
                    "Park",
                    Event::Park,
                    matches!(place.1, Place::Go | Place::Triage),
                    t,
                    cx,
                ))
                .on_key_down(cx.listener(move |s, e: &KeyDownEvent, _, cx| {
                    let event = match e.keystroke.key.as_str() {
                        "enter" => Event::Park,
                        "escape" => Event::Cancel,
                        _ => return,
                    };
                    cx.stop_propagation();
                    s.park_event(key.clone(), &target, event, cx);
                })),
        )
    }
    fn row_button(
        place: (&std::path::Path, Place),
        id: &str,
        label: &'static str,
        event: Event,
        rail: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let target = id.to_owned();
        let key = (place.0.to_owned(), place.1);
        let button_id = SharedString::from(format!("{id}-{label}"));
        let button = if rail {
            if event == Event::Park {
                crate::kit::primary(t, button_id, label.into(), crate::kit::State::Rest)
            } else {
                crate::kit::secondary(t, button_id, label.into(), crate::kit::State::Rest)
            }
        } else {
            t.button(
                button_id,
                label.into(),
                label == "Park" || (place.1 == Place::Epic && event != Event::Cancel),
            )
        };
        button
            .when(place.1 == Backlog, |b| {
                b.focusable()
                    .tab_stop(true)
                    .flex_none()
                    .focus_visible(|s| s.border_color(rgb(t.accent)))
            })
            .map(crate::hit!(format!("{id} {label}")))
            .map(crate::hit!(format!("backlog {label} {id}")))
            .on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                s.park_event(key.clone(), &target, event, cx);
            }))
    }
    fn backlog_button(
        place: (&std::path::Path, Place),
        id: &str,
        label: &'static str,
        event: Event,
        tier: ActionTier,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let target = id.to_owned();
        let key = (place.0.to_owned(), place.1);
        let button_id = SharedString::from(format!("{id}-{label}"));
        let button = match tier {
            ActionTier::Secondary => {
                crate::kit::secondary(t, button_id, label.into(), crate::kit::State::Rest)
            }
            ActionTier::DestructiveSecondary => crate::kit::control(
                t,
                button_id,
                label.into(),
                crate::kit::Kind::Secondary,
                t.colors[2],
                crate::kit::State::Rest,
            )
            .border_color(rgb(t.colors[2]))
            .text_color(rgb(t.colors[2])),
        };
        button
            .w_full()
            .when(label == "Approve", |b| {
                b.map(crate::hit!(format!("{label} {id}")))
            })
            .map(crate::hit!(format!("{id} {label}")))
            .map(crate::hit!(format!("backlog {label} {id}")))
            .on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                s.park_event(key.clone(), &target, event, cx);
            }))
    }
    pub(crate) fn finished_action(
        &self,
        repo: &Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.finished_controls(repo, id, true, t, cx)
    }

    pub(crate) fn begin_close_epic(&mut self, root: PathBuf, id: &str, cx: &mut Context<Self>) {
        self.park_event((root, Place::Epic), id, Event::Close, cx);
    }

    pub(crate) fn epic_confirmation(
        &self,
        repo: &Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let place = (repo.root.as_path(), Place::Epic);
        let row = self.parked_row(place).filter(|row| row.id == id)?;
        if row.state == State::Reason {
            self.park_field(id, place, t, cx)
        } else if row.state == State::Confirming {
            self.finished_controls(repo, id, false, t, cx)
        } else {
            None
        }
    }

    pub(crate) fn finished_controls(
        &self,
        repo: &Repository,
        id: &str,
        with_count: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let count = repo.finished_epic(id)?;
        let place = (repo.root.as_path(), Place::Epic);
        let state = self
            .parked_row(place)
            .filter(|r| r.id == id)
            .map(|r| r.state);
        let button = |label, event| Self::row_button(place, id, label, event, !with_count, t, cx);
        // Leave the center of a compact map tile available for opening the epic.
        let line = div()
            .flex()
            .justify_between()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_xs();
        let label = format!("Finished · {count} closed");
        match state {
            Some(State::Writing | State::Done) => None,
            // The text gets the card width (min_w_0) and wraps; the decision pair sits below it.
            Some(State::Confirming) => Some(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .text_xs()
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .map(crate::hit!(format!("close confirmation {id}")))
                            .child("Close epic? Undo reopens without restoring approval."),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(button("Confirm", Event::Confirm))
                            .child(button("Cancel", Event::Cancel)),
                    ),
            ),
            _ if !with_count => {
                use crate::{menu::row, theme::Icon};
                let key = (repo.root.clone(), Place::Epic);
                let target = id.to_owned();
                let close = row::Item::action("Close epic", Icon::Error, move |s, _, cx| {
                    s.park_event(key.clone(), &target, Event::Close, cx);
                })
                .danger();
                Some(row::rail(
                    &format!("finished-{}", repo.root.display()),
                    id,
                    div(),
                    vec![close],
                    t,
                    cx,
                ))
            }
            _ => Some(
                line.child(
                    div()
                        .text_color(rgb(t.closed))
                        .map(crate::hit!(label.clone()))
                        .child(label),
                )
                .child(button("Close epic", Event::Close)),
            ),
        }
    }

    pub(crate) fn epic_message(
        &self,
        repo: &Repository,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.park_message((&repo.root, Place::Epic), t, cx)
    }

    pub(crate) fn park_message(
        &self,
        place: (&std::path::Path, Place),
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let row = self.parked_row(place)?;
        let mut line = div().flex().items_center().gap_2().text_xs().px_2().py_1();
        if row.state == State::Done && row.receipt.is_some() {
            let id = row.id.clone();
            let key = (place.0.to_owned(), place.1);
            if place.1 == Place::Triage {
                return Some(crate::go::receipts::row(
                    format!("{id} Undo"),
                    row.message.clone(),
                    t,
                    cx,
                    move |s, cx| s.park_event(key.clone(), &id, Event::Undo, cx),
                ));
            }
            let message = row.approved_title.as_ref().map_or_else(
                || format!("{id} · {}", row.message),
                |title| format!("Approved {id} · {title}"),
            );
            return Some(
                crate::go::receipts::row(
                    format!("backlog Undo {id}"),
                    message,
                    t,
                    cx,
                    move |s, cx| s.park_event(key.clone(), &id, Event::Undo, cx),
                )
                .when(row.approved_title.is_some(), |d| {
                    d.map(crate::hit!("Approved"))
                }),
            );
        }
        match row.state {
            State::Writing => Some(line.child("Saving…")),
            State::Failed | State::Done => {
                let id = &row.id;
                let message = format!("{id} · {}", row.message);
                if place.1 == Backlog && row.state == State::Failed {
                    line = line
                        .rounded_md()
                        .py_2()
                        .bg(rgb(t.wash(t.colors[2], 12)))
                        .text_color(rgb(t.colors[2]));
                }
                line = line.child(div().min_w_0().child(message));
                if row.receipt.is_some() {
                    line = line.child(Self::row_button(
                        place,
                        id,
                        "Undo",
                        Event::Undo,
                        true,
                        t,
                        cx,
                    ));
                }
                if row.state == State::Failed {
                    line = line.child(Self::row_button(
                        place,
                        id,
                        "Dismiss",
                        Event::Cancel,
                        place.1 == Place::Go,
                        t,
                        cx,
                    ));
                }
                Some(line)
            }
            State::Reason
            | State::Idle
            | State::Confirming
            | State::Locked
            | State::Asking
            | State::Asked
            | State::Unreachable
            | State::Uncertain => None,
        }
    }
    pub(super) fn triage_backlog_actions(
        &self,
        repo: &Repository,
        ticket: &docket_core::Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        use crate::{menu::row, theme::Icon};
        let key = (repo.root.as_path(), Place::Triage);
        let id = &ticket.id;
        let row = self.parked_row(key).filter(|row| &row.id == id);
        if row.is_some_and(|row| {
            matches!(
                row.state,
                State::Reason | State::Confirming | State::Writing | State::Failed
            )
        }) {
            return None;
        }
        if ticket.is_backlogged() {
            if repo.can_use_epic_approval(ticket) {
                return Some(div().child(Self::row_button(
                    key,
                    id,
                    "Bring back",
                    Event::BringBack,
                    true,
                    t,
                    cx,
                )));
            }
            let (root, target) = (repo.root.clone(), id.clone());
            return Some(
                div().child(
                    crate::kit::primary(
                        t,
                        "triage-bring-back",
                        "Bring back".into(),
                        crate::kit::State::Rest,
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.triage_backlog_reader(&root, &target, cx);
                    })),
                ),
            );
        }
        if ticket.status() == docket_core::Status::Closed {
            return None;
        }
        let (root, target) = (repo.root.clone(), id.clone());
        let park = row::Item::action("Move to Backlog", Icon::Archive, move |s, w, cx| {
            s.begin_park(&root, Place::Triage, &target, t, w, cx);
        });
        let (root, target) = (repo.root.clone(), id.clone());
        let close = row::Item::action("Close as stale", Icon::Error, move |s, _, cx| {
            s.park_event((root.clone(), Place::Triage), &target, Event::Close, cx);
        })
        .danger();
        Some(div().children(row::footer_menu(
            "triage-page",
            id,
            vec![park, close],
            t,
            cx,
        )))
    }

    pub(super) fn triage_backlog_notice(
        &self,
        repo: &Repository,
        ticket: &docket_core::Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let key = (repo.root.as_path(), Place::Triage);
        let id = &ticket.id;
        let row = self.parked_row(key).filter(|row| &row.id == id)?;
        let cancel = || Self::row_button(key, id, "Cancel", Event::Cancel, true, t, cx);
        match row.state {
            State::Reason => Some(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .children(self.park_field(id, key, t, cx))
                    .child(cancel()),
            ),
            State::Confirming => Some(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .child(format!("Close {} as stale?", ticket.title)),
                    )
                    .child(cancel())
                    .child(Self::row_button(
                        key,
                        id,
                        "Confirm close",
                        Event::Confirm,
                        true,
                        t,
                        cx,
                    )),
            ),
            State::Failed => {
                let (root, target, edit) = (repo.root.clone(), id.clone(), row.attempted);
                let retry = crate::kit::secondary(
                    t,
                    "triage-retry-backlog",
                    "Try again".into(),
                    crate::kit::State::Rest,
                )
                .tooltip(move |_, cx| {
                    cx.new(|_| crate::connection::Tip("Review the change and try again".into(), t))
                        .into()
                })
                .on_click(cx.listener(move |s, _, w, cx| match edit {
                    Some(Triage::Park) => s.begin_park(&root, Place::Triage, &target, t, w, cx),
                    Some(Triage::CloseStale) => {
                        s.park_event((root.clone(), Place::Triage), &target, Event::Close, cx);
                    }
                    Some(Triage::BringBack) => {
                        s.park_event((root.clone(), Place::Triage), &target, Event::BringBack, cx);
                    }
                    None => s.park_event((root.clone(), Place::Triage), &target, Event::Undo, cx),
                    Some(Triage::CloseFinished | Triage::MarkGo | Triage::StillWanted) => (),
                }));
                Some(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .child("Couldn't save that. Nothing changed.")
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(t.muted))
                                        .child(row.message.clone()),
                                ),
                        )
                        .child(cancel())
                        .child(retry),
                )
            }
            State::Idle
            | State::Writing
            | State::Done
            | State::Locked
            | State::Asking
            | State::Asked
            | State::Unreachable
            | State::Uncertain => self.park_message(key, t, cx),
        }
    }

    #[cfg(test)]
    pub(crate) fn parity_backlog(repo: &Repository) -> BTreeSet<String> {
        groups::plan(repo, repo.backlog())
            .into_iter()
            .flat_map(|group| {
                group
                    .parked
                    .map(|epic| epic.id.clone())
                    .into_iter()
                    .chain(group.rows.into_iter().map(|(row, _)| row.ticket.id.clone()))
            })
            .collect()
    }

    pub(crate) fn backlog_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let focus = self.backlog.focus.get_or_init(|| cx.focus_handle()).clone();
        let desk = self.desk_focus.clone();
        let mut list = div()
            .id("backlog-list")
            .track_focus(&focus)
            .child(
                gpui::canvas(
                    move |_, w, app| {
                        if desk.as_ref().is_some_and(|root| root.is_focused(w)) {
                            focus.focus(w, app);
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute(),
            )
            .on_key_down(cx.listener(|_, e: &KeyDownEvent, w, cx| {
                if e.keystroke.key == "tab" {
                    if e.keystroke.modifiers.shift {
                        w.focus_prev(cx);
                    } else {
                        w.focus_next(cx);
                    }
                    cx.stop_propagation();
                }
            }))
            .px_4()
            .track_scroll(&self.scroll.backlog)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        let mut empty = true;
        for repo in self.ticket_repos() {
            let rows = repo.backlog();
            let count = rows.len();
            let feedback = self.backlog_feedback(repo, t, cx);
            let message = self.park_message((&repo.root, Backlog), t, cx);
            let epic_feedback = self.epic_park_backlog_feedback(&repo.root, t, cx);
            if count == 0 && message.is_none() && feedback.is_none() && epic_feedback.is_none() {
                continue;
            }
            empty &= count == 0;
            list = list.child(
                div()
                    .id(SharedString::from(repo.root.to_string_lossy().into_owned()))
                    .when(self.all_projects(), |d| {
                        d.child(Self::section(&repo.root, count, t))
                    })
                    .children(message)
                    .children(feedback)
                    .children(epic_feedback)
                    .child(self.backlog_groups(repo, rows, t, cx)),
            );
        }
        let mut panel = div().flex().flex_col().flex_1().min_w_0().text_sm();
        if empty {
            panel = panel.child(div().px_4().py_3().child(
                "Nothing is parked here. Choose Move to Backlog in Work approvals or Triage to park a ticket.",
            ));
        }
        panel.child(crate::scroll_cue::wrap(
            list,
            &self.scroll.backlog,
            t.background,
            t,
        ))
    }
    fn backlog_row(
        &self,
        repo: &Repository,
        row: &docket_core::backlog::Parked<'_>,
        mark: Mark,
        last: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let pending = mark == Mark::New;
        let root = repo.root.clone();
        let id = &row.ticket.id;
        let (actions, note, included) = if pending {
            self.new_actions(
                crate::go::Source::Local(repo),
                row.ticket,
                crate::go::ProposalSurface::Backlog,
                t,
                cx,
            )
        } else {
            (self.kept_actions(repo, row.ticket, t, cx), None, None)
        };
        let target = id.clone();
        let epic = row.ticket.ticket_type == docket_core::TicketType::Epic;
        let problem = docket_core::work_approval::incomplete(row.ticket);
        let text = |value: String| crate::selection::Pane::Backlog.plain(cx, value);
        let reason = row.reason.filter(|r| !pending && *r != "Kept in Backlog");
        let dated = row.parked.filter(|_| !pending);
        let (status, tone) = match mark {
            Mark::New => ("New", t.needs_you),
            Mark::Kept => ("Kept", t.muted),
            Mark::WithEpic => ("Parked with epic", t.muted),
        };
        let meta = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_xs()
            .text_color(rgb(t.muted))
            .map(crate::hit!(format!("backlog meta {id}")))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_family(crate::theme::mono(cx))
                    .child(text(id.clone())),
            )
            .when(epic, |d| {
                d.child(t.pill(t.accent).child("Epic"))
                    .when_some(included, |d, count| {
                        let noun = if count == 1 { "child" } else { "children" };
                        d.child(format!("{count} {noun}"))
                    })
            })
            .child(
                t.pill(tone)
                    .map(crate::hit!(format!("backlog status {id} {status}")))
                    .child(status),
            )
            .when_some(dated, |d, date| d.child(text(date.to_owned())));
        let title = div()
            .id(SharedString::from(format!("read-backlog-{id}")))
            .map(crate::hit!(format!("read backlog {id}")))
            .cursor_pointer()
            .max_w(px(740.))
            .text_color(rgb(t.foreground))
            .hover(|d| d.underline().text_color(rgb(t.accent)))
            .child(text(row.ticket.title.clone()))
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.target_project(&root) {
                    s.activate(crate::Event::Pick, Some(target.clone()), cx);
                }
            }));
        let detail = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(meta)
            .child(title)
            .when_some(reason.filter(|_| mark != Mark::WithEpic), |d, r| {
                d.child(text(r.to_owned()))
            })
            .children(note);
        div()
            .map(crate::hit!(format!("backlog row {id}")))
            .when(!last, |d| d.border_b_1().border_color(rgb(t.border)))
            .px_2()
            .py_2()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_4()
                    .child(detail)
                    .child(actions.flex_none()),
            )
            .when_some(problem, |d, problem| {
                d.child(self.proposal_notice(&repo.root, &problem, t, cx))
            })
    }

    fn kept_actions(
        &self,
        repo: &Repository,
        ticket: &docket_core::Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let key = (repo.root.as_path(), Backlog);
        let id = &ticket.id;
        let inherit = repo.can_use_epic_approval(ticket);
        let problem = docket_core::work_approval::incomplete(ticket);
        let button = |label, event, tier| Self::backlog_button(key, id, label, event, tier, t, cx);
        let actions = action_column();
        if self
            .parked_row(key)
            .is_some_and(|r| r.id == *id && r.state == State::Confirming)
        {
            actions
                .child(button("Cancel", Event::Cancel, ActionTier::Secondary))
                .child(button(
                    "Confirm close",
                    Event::Confirm,
                    ActionTier::DestructiveSecondary,
                ))
        } else {
            use crate::{menu::row, theme::Icon};
            let (label, approval) = if inherit {
                ("Use epic approval", Event::BringBack)
            } else {
                ("Approve", Event::MarkGo)
            };
            let make = |label, icon, event| {
                let key = (repo.root.clone(), Backlog);
                let target = id.clone();
                row::Item::action(label, icon, move |s, _, cx| {
                    s.park_event(key.clone(), &target, event, cx);
                })
            };
            let mut items = Vec::new();
            if inherit {
                items.push(if problem.is_some() {
                    row::Item::refused("Approve on its own", Icon::Check, "Proposal incomplete")
                } else {
                    make("Approve on its own", Icon::Check, Event::MarkGo)
                });
            }
            let primary = if problem.is_some() {
                items.push(Self::ask_for_proposal(&repo.root, id));
                crate::kit::secondary(
                    t,
                    SharedString::from(format!("{id}-{label}")),
                    label.into(),
                    crate::kit::State::Disabled,
                )
                .map(crate::hit!(format!("backlog {label} {id}")))
            } else {
                button(label, approval, ActionTier::Secondary).w_auto()
            };
            items.push(row::Item::copy(id));
            items.push(make("Close as stale", Icon::Error, Event::Close).danger());
            row::rail(
                &format!("kept-{}", repo.root.display()),
                id,
                div().child(primary),
                items,
                t,
                cx,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn park_and_close_require_their_own_inline_confirmation() {
        for row in TABLE {
            for &from in row.from {
                let effect = |e| step(from, row.event).is_ok_and(|s| s.effects.contains(&e));
                assert_eq!(
                    effect(Effect::Postpone),
                    from == State::Reason && row.event == Event::Park
                );
                assert_eq!(
                    effect(Effect::Notify),
                    from == State::Locked && matches!(row.event, Event::BringBack | Event::MarkGo)
                );
                assert_eq!(
                    effect(Effect::Finish),
                    from == State::Confirming && row.event == Event::Confirm
                );
            }
        }
    }
}
