//! One inline reason editor; each checkout keeps its own action receipts.
use crate::{Shell, editor::Editor, theme::Theme};
use docket_core::{Repository, Role, Triage, TriageReceipt, question::delivery::Wake};
use gpui::{Div, Entity, KeyDownEvent, SharedString, div, prelude::*, rgb};
use std::{collections::BTreeMap, path::PathBuf, time::Instant};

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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Place {
    Epic,
    Go,
}

#[derive(Clone)]
struct Decision {
    state: State,
    id: String,
    receipt: Option<Box<TriageReceipt>>,
    approved_title: Option<String>,
    message: String,
}
#[derive(Default, Clone)]
pub(super) struct Panel {
    rows: BTreeMap<(PathBuf, Place), Decision>,
    pub(super) editor: Option<Entity<Editor>>,
    draft: String,
}
impl Panel {
    pub(super) fn snapshot(&self) -> Self {
        Self {
            rows: self.rows.clone(),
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
                    .flat_map(|repo| repo.list(None, None))
                    .filter(|ticket| {
                        ticket.on_board() && ticket.column() == docket_core::column::Column::Backlog
                    })
                    .map(|ticket| ticket.id.clone())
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
        let repos = self.ticket_repos();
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
        receipt: Option<Box<TriageReceipt>>,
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
                            let written = Repository::record_triage(&target, &ticket, a, &reason, Some(seen), Role::Owner);
                            written.map(|(ticket, saved)| {
                                if a == Triage::MarkGo {
                                    crate::jev::after_go(&target);
                                }
                                (Some(Box::new(saved)), ticket.is_backlogged())
                            })
                            .map_err(|e| crate::model::approval_error(&e))
                        }
                        None => receipt
                            .ok_or("No saved edit.")?
                            .undo(&target, Role::Owner)
                            .map(|()| (None, false))
                            .map_err(|e| crate::model::approval_error(&e)),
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
                            Some(Triage::Park) => "Parked in Backlog",
                            Some(Triage::BringBack) if parked => {
                                "Still in Backlog: no approved epic. Choose Approve to bring it back."
                            }
                            Some(Triage::BringBack) => "Using epic approval",
                            Some(Triage::MarkGo) => "Approved",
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
                    place.1 == Place::Go,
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
            .when(place.1 == Place::Epic, |b| b.tab_stop(true))
            .map(crate::hit!(format!("{id} {label}")))
            .map(crate::hit!(format!("backlog {label} {id}")))
            .on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                s.park_event(key.clone(), &target, event, cx);
            }))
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
        let line = div().flex().items_center().gap_2().text_xs();
        let label = format!("Finished · {count} closed");
        match state {
            Some(State::Writing | State::Done) => None,
            Some(State::Confirming) => Some(
                line.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .map(crate::hit!(format!("close confirmation {id}")))
                        .child("Close epic? Undo reopens without restoring approval."),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .self_start()
                        .gap_2()
                        .child(button("Cancel", Event::Cancel))
                        .child(button("Confirm", Event::Confirm)),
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
                        .flex_1()
                        .min_w_0()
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
