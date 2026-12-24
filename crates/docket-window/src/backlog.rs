//! One inline reason editor; each checkout keeps its own action receipts.
use crate::{Shell, editor::Editor, theme::Theme};
use docket_core::{Repository, Role, Triage, TriageReceipt, question::delivery::Wake};
use gpui::{Div, Entity, KeyDownEvent, SharedString, div, prelude::*, px, rgb};
use std::{collections::BTreeMap, path::PathBuf, time::Instant};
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

#[derive(Clone, Copy)]
enum ActionTier {
    Primary,
    Secondary,
    DestructiveSecondary,
    QuietLink,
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
    Timeline,
    Backlog,
}
use Place::{Backlog, Timeline};

#[derive(Clone)]
struct Decision {
    state: State,
    id: String,
    receipt: Option<TriageReceipt>,
    approved_title: Option<String>,
    message: String,
}
#[derive(Default, Clone)]
pub(super) struct Panel {
    rows: BTreeMap<(PathBuf, Place), Decision>,
    requests: BTreeMap<(PathBuf, String), notice::Request>,
    focus: std::cell::OnceCell<gpui::FocusHandle>,
    pub(super) editor: Option<Entity<Editor>>,
    draft: String,
}
impl Panel {
    pub(super) fn snapshot(&self) -> Self {
        Self {
            rows: self.rows.clone(),
            requests: self.requests.clone(),
            focus: std::cell::OnceCell::new(),
            editor: None,
            draft: self.draft.clone(),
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
        let Some(repo) = self.ticket_repos().into_iter().find(|r| r.root == key.0) else {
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
        receipt: Option<TriageReceipt>,
        reason: String,
        reviewed: Option<docket_core::Ticket>,
        cx: &Context<Self>,
    ) {
        let (root, place) = key.clone();
        cx.spawn(async move |this, cx| {
            let target = root.clone();
            let ticket = id.clone();
            let approved_title = reviewed.as_ref().filter(|_| edit == Some(Triage::MarkGo)).map(|t| t.title.clone());
            let result = cx
                .background_spawn(async move {
                    match edit {
                        Some(a) => {
                            let seen = reviewed.as_ref().ok_or("Ticket no longer available.")?;
                            Repository::record_triage(
                                &target,
                                &ticket,
                                a,
                                &reason,
                                Some(seen),
                                Role::Owner,
                            )
                            .map(|(ticket, saved)| {
                                if a == Triage::MarkGo {
                                    crate::jev::after_go(&target);
                                }
                                (Some(saved), ticket.is_backlogged())
                            })
                            .map_err(|e| crate::go::approval_error(&e))
                        }
                        None => receipt
                            .ok_or("No saved edit.")?
                            .undo(&target, Role::Owner)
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
                    Ok((Some(_), _)) => Event::Saved,
                    Ok((None, _)) => Event::Restored,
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
                            Some(Triage::Park) => "Parked in Backlog",
                            Some(Triage::BringBack) if parked => {
                                "Still in Backlog: no approved epic. Choose Approve to bring it back."
                            }
                            Some(Triage::BringBack) => "Using epic approval",
                            Some(Triage::MarkGo) => "Approved",
                            Some(Triage::CloseStale) => "Closed as stale",
                            Some(Triage::CloseFinished) => "Epic closed",
                            Some(Triage::StillWanted) => "Still wanted",
                            None => "",
                        }
                        .into();
                        s.backlog.rows.retain(|(path, source), other| {
                            *source == place
                                || *path != root
                                || other.id != id
                                || other.state == State::Writing
                        });
                        s.triage.last_write = Some(Instant::now());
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
                    matches!(place.1, Place::Go | Timeline),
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
            ActionTier::Primary => {
                crate::kit::primary(t, button_id, label.into(), crate::kit::State::Rest)
            }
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
            ActionTier::QuietLink => crate::kit::control(
                t,
                button_id,
                label.into(),
                crate::kit::Kind::Link,
                t.colors[2],
                crate::kit::State::Rest,
            )
            .h(px(26.))
            .mt(px(2.))
            .bg(gpui::transparent_black())
            .border_color(gpui::transparent_black())
            .text_color(rgb(t.muted)),
        };
        button
            .w_full()
            .when(matches!(label, "Approve" | "Close as stale"), |b| {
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
            _ if !with_count => Some(line.child(button("Close epic", Event::Close))),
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
            if place.1 == Timeline {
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
                let message = if place.1 == Timeline {
                    row.message.clone()
                } else {
                    format!("{id} · {}", row.message)
                };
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
                        matches!(place.1, Place::Go | Timeline),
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
    pub(crate) fn timeline_park(
        &self,
        repo: &Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let key = (repo.root.as_path(), Timeline);
        self.parked_row(key).filter(|r| r.id == id)?;
        self.park_field(id, key, t, cx)
            .or_else(|| self.park_message(key, t, cx))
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
            let epic_feedback = self.epic_park_backlog_feedback(&repo.root, t);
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
                "Nothing is parked here. Choose Move to Backlog in Work approvals or Timeline to park a ticket.",
            ));
        }
        panel.child(crate::scroll_cue::wrap(
            list,
            &self.scroll.backlog,
            t.background,
            t,
        ))
    }
    fn backlog_groups(
        &self,
        repo: &Repository,
        mut rows: Vec<docket_core::backlog::Parked<'_>>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let groups = repo.parked_epics();
        let mut grouped = std::collections::BTreeSet::new();
        let mut list = div();
        for group in groups {
            if let Some(card) = self.parked_epic_card(repo, group, t, cx) {
                grouped.insert(&group.id);
                grouped.extend(&group.members);
                list = list.child(card);
            }
        }
        rows.retain(|row| !grouped.contains(&row.ticket.id));
        list.child(self.backlog_rows(repo, rows, t, cx))
    }

    fn backlog_rows(
        &self,
        repo: &Repository,
        rows: Vec<docket_core::backlog::Parked<'_>>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let new: std::collections::BTreeSet<_> =
            repo.new_tickets().into_iter().map(|t| &t.id).collect();
        let (fresh, kept): (Vec<_>, Vec<_>) = rows
            .into_iter()
            .partition(|row| new.contains(&row.ticket.id));
        let mut list = div();
        for (pending, label, color, group) in [
            (true, "New, not decided", t.needs_you, fresh),
            (false, "Kept in Backlog", t.muted, kept),
        ] {
            if group.is_empty() {
                continue;
            }
            let count = group.len();
            list = list
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .h(px(36.))
                        .bg(rgb(t.wash(color, 8)))
                        .text_color(rgb(color))
                        .map(crate::hit!(format!("{label} {count}")))
                        .child(label)
                        .child(t.pill(color).child(count.to_string())),
                )
                .children(
                    group
                        .into_iter()
                        .map(|row| self.backlog_row(repo, &row, pending, t, cx)),
                );
        }
        list
    }

    fn backlog_row(
        &self,
        repo: &Repository,
        row: &docket_core::backlog::Parked<'_>,
        pending: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let root = repo.root.clone();
        let id = &row.ticket.id;
        let (actions, note, included) = if pending {
            self.new_actions(crate::go::Source::Local(repo), row.ticket, true, t, cx)
        } else {
            (self.kept_actions(repo, row.ticket, t, cx), None, None)
        };
        let target = id.clone();
        let epic = row.ticket.ticket_type == docket_core::TicketType::Epic;
        let problem = docket_core::work_approval::incomplete(row.ticket);
        let inherit = repo.can_use_epic_approval(row.ticket);
        let text = |value: String| crate::selection::Pane::Backlog.plain(cx, value);
        let reason = row.reason.filter(|r| !pending && *r != "Kept in Backlog");
        let dated = row.parked.filter(|_| !pending);
        let number = match (dated, reason) {
            (Some(date), Some(_)) => format!("{id} · Parked {date}"),
            _ => id.clone(),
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
                    .child(text(number)),
            )
            .when(epic, |d| {
                d.child(t.pill(t.accent).child("Epic"))
                    .when_some(included, |d, count| {
                        let noun = if count == 1 { "child" } else { "children" };
                        d.child(format!("{count} {noun}"))
                    })
            })
            .when_some(dated.filter(|_| reason.is_none()), |d, date| {
                d.child(format!("Kept {date}"))
            });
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
            .when_some(
                crate::go::epic(repo, row.ticket).filter(|_| !pending),
                |d, parent| {
                    let line = div()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .child(text(parent.title.clone()));
                    d.child(crate::number::rail_line(line, id, &parent.id, t))
                },
            )
            .when_some(reason, |d, r| d.child(text(r.to_owned())))
            .children(note);
        div()
            .map(crate::hit!(format!("backlog row {id}")))
            .border_b_1()
            .border_color(rgb(t.border))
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
                d.child(self.proposal_notice(&repo.root, &problem, inherit, t, cx))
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
            let approval = |label, event, tier| {
                if problem.is_some() {
                    Self::locked_button(&repo.root, id, label, event, t, cx).into_any_element()
                } else {
                    button(label, event, tier).into_any_element()
                }
            };
            actions
                .when(inherit, |a| {
                    a.child(approval(
                        "Use epic approval",
                        Event::BringBack,
                        ActionTier::Primary,
                    ))
                    .child(approval(
                        "Approve",
                        Event::MarkGo,
                        ActionTier::Secondary,
                    ))
                })
                .when(!inherit, |a| {
                    a.child(approval("Approve", Event::MarkGo, ActionTier::Primary))
                })
                .child(button(
                    "Close as stale",
                    Event::Close,
                    ActionTier::QuietLink,
                ))
        }
    }
}
