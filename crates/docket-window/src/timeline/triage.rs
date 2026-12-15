use super::Timeline;
use crate::{Shell, theme::Theme};
use docket_core::{Repository, Role, Triage, TriageReceipt, question::delivery::Wake};
use gpui::{FocusHandle, KeyDownEvent, SharedString, Window, div, prelude::*, px, rgb};
use std::{collections::BTreeMap, path::PathBuf, time::Instant};

docket_fsm::machine! {
    states { Idle, Confirming, Writing, Done, Failed }
    events { Keep, Close, Cancel, Undo, Saved, Restored, Error }
    effects { Note, Finish, Restore }
    refusals { Busy, NoReceipt, NotWriting, NotChoosing }
    transitions {
        Idle + Keep => Writing / [Note];
        Idle + Close => Confirming;
        Confirming + Close => Writing / [Finish];
        Confirming | Failed + Cancel => Idle;
        Done | Failed + Undo => Writing / [Restore];
        Writing + Saved => Done;
        Writing + Restored => Idle;
        Writing + Error => Failed;
    }
    refuse {
        Writing + Keep => Busy;
        Writing + Close => Busy;
        Writing + Cancel => Busy;
        Writing + Undo => Busy;
        Idle | Confirming + Undo => NoReceipt;
        Idle | Confirming | Done | Failed + Saved => NotWriting;
        Idle | Confirming | Done | Failed + Restored => NotWriting;
        Idle | Confirming | Done | Failed + Error => NotWriting;
        Confirming | Done | Failed + Keep => NotChoosing;
        Done | Failed + Close => NotChoosing;
        Idle | Done + Cancel => NotChoosing;
    }
}

#[derive(Clone)]
struct Decision {
    state: State,
    row: super::Row,
    index: usize,
    receipt: Option<TriageReceipt>,
    message: String,
}
#[derive(Default, Clone)]
pub(crate) struct Decisions {
    rows: BTreeMap<PathBuf, BTreeMap<String, Decision>>,
    pub(crate) last_write: Option<Instant>,
    pub(super) focus: Option<FocusHandle>,
    groups: BTreeMap<String, FocusHandle>,
    focused: Option<String>,
    capture: bool,
}
impl Decisions {
    pub(crate) fn snapshot(&self) -> Self {
        Self {
            focus: None,
            groups: BTreeMap::new(),
            capture: true,
            ..self.clone()
        }
    }
}

impl Shell {
    pub(crate) fn prepare_timeline(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.triage.capture {
            return;
        }
        if !self.screen.timeline() || !self.finder_visible() {
            if self
                .triage
                .focus
                .as_ref()
                .is_some_and(|h| h.contains_focused(w, cx))
                && let Some(root) = &self.desk_focus
            {
                root.focus(w, cx);
            }
            self.triage.focused = None;
            self.triage.groups.clear();
            return;
        }
        let roots: Vec<_> = self.ticket_repos().iter().map(|r| r.root.clone()).collect();
        for root in roots {
            let Some(chart) = self.model.as_ref().and_then(|m| m.timelines.get(&root)) else {
                continue;
            };
            for row in &chart.rows {
                self.triage
                    .groups
                    .entry(row.id.clone())
                    .or_insert_with(|| cx.focus_handle());
            }
        }
        if self.triage.focus.is_some() {
            self.triage.focused = self
                .triage
                .groups
                .iter()
                .find(|(_, h)| h.contains_focused(w, cx))
                .map(|(id, _)| id.clone());
        }
        if w.focused(cx).is_none()
            || (self.desk.layout.narrow()
                && self.desk_focus.as_ref().is_some_and(|h| h.is_focused(w)))
        {
            self.triage
                .focus
                .get_or_insert_with(|| cx.focus_handle())
                .focus(w, cx);
        }
    }
    // A successful close removes the ticket from the open query. Keep its
    // receipt in the same slot until Undo or the end of this window session.
    pub(super) fn displayed_rows<'a>(
        &'a self,
        root: &std::path::Path,
        chart: &'a Timeline,
    ) -> Vec<&'a super::Row> {
        let mut rows: Vec<_> = chart.rows.iter().collect();
        if let Some(decisions) = self.triage.rows.get(root) {
            for d in decisions.values() {
                if d.receipt.is_some() && !chart.contains(&d.row.id) {
                    rows.insert(d.index.min(rows.len()), &d.row);
                }
            }
        }
        rows
    }
    fn decide(&mut self, root: PathBuf, id: &str, event: Event, cx: &mut Context<Self>) {
        if !self.ticket_repos().iter().any(|r| r.root == root) {
            return;
        }
        let rows = self.triage.rows.entry(root.clone()).or_default();
        if !rows.contains_key(id) {
            let Some((index, row)) = self
                .model
                .as_ref()
                .and_then(|m| m.timelines.get(&root))
                .and_then(|c| c.rows.iter().enumerate().find(|(_, r)| r.id == id))
            else {
                return;
            };
            rows.insert(
                id.to_owned(),
                Decision {
                    state: State::Idle,
                    row: row.clone(),
                    index,
                    receipt: None,
                    message: String::new(),
                },
            );
        }
        let Some(d) = rows.get_mut(id) else { return };
        let Ok(next) = step(d.state, event) else {
            return;
        };
        d.state = next.to;
        cx.notify();
        if d.state == State::Idle {
            rows.remove(id);
            return;
        }
        let Some(effect) = next.effects.first() else {
            return;
        };
        let action = match effect {
            Effect::Note => Some(Triage::StillWanted),
            Effect::Finish => Some(Triage::CloseStale),
            Effect::Restore => None,
        };
        let receipt = d.receipt.clone();
        Self::write_decision(root, id.to_owned(), action, receipt, cx);
    }
    fn write_decision(
        root: PathBuf,
        id: String,
        action: Option<Triage>,
        receipt: Option<TriageReceipt>,
        cx: &Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let target = root.clone();
            let ticket = id.clone();
            let result = cx
                .background_spawn(async move {
                    match action {
                        Some(edit) => Repository::triage(&target, &ticket, edit, Role::Owner)
                            .map(|(_, receipt)| Some(receipt))
                            .map_err(|e| crate::model::cause(&e)),
                        None => receipt
                            .ok_or("No saved edit.")?
                            .undo(&target, Role::Owner)
                            .map(|()| None)
                            .map_err(|e| crate::model::cause(&e)),
                    }
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                let Some(rows) = shell.triage.rows.get_mut(&root) else {
                    return;
                };
                let Some(d) = rows.get_mut(&id) else { return };
                let outcome = match &result {
                    Ok(Some(_)) => Event::Saved,
                    Ok(None) => Event::Restored,
                    Err(_) => Event::Error,
                };
                let Ok(next) = step(d.state, outcome) else {
                    return;
                };
                d.state = next.to;
                match result {
                    Ok(saved) => {
                        if let Some(edit) = action {
                            d.message = match edit {
                                Triage::StillWanted => "Still wanted · Note saved",
                                Triage::Park => "Parked in Backlog",
                                Triage::BringBack => "Brought back",
                                Triage::MarkGo => "Marked go",
                                Triage::CloseStale => "Closed as stale",
                                Triage::CloseFinished => "Epic closed",
                            }
                            .into();
                            d.receipt = saved;
                        } else {
                            rows.remove(&id);
                        }
                        shell.triage.last_write = Some(Instant::now());
                        let address = shell.model.as_ref().and_then(|m| m.coordinator(&root));
                        Self::wake(&root, address, Wake::Triage(id, action), cx);
                    }
                    Err(reason) => d.message = reason,
                }
                cx.notify();
            }));
        })
        .detach();
    }
}

impl super::Row {
    pub(super) fn controls(
        &self,
        shell: &Shell,
        repo: &Repository,
        t: Theme,
        picked: bool,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let d = shell
            .triage
            .rows
            .get(&repo.root)
            .and_then(|rows| rows.get(&self.id));
        let state = d.map_or(State::Idle, |d| d.state);
        let button = |label: &'static str, event, width, color| {
            let id = self.id.clone();
            let root = repo.root.clone();
            div()
                .id(label)
                .map(crate::hit!(format!("{id} {label}")))
                .focusable()
                .tab_stop(true)
                .flex()
                .flex_none()
                .justify_center()
                .items_center()
                .rounded_md()
                .h(px(30.))
                .w(px(width))
                .border_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.surface))
                .text_color(rgb(color))
                .hover(|s| s.bg(rgb(t.border)))
                .focus_visible(|s| s.border_color(rgb(t.accent)))
                .cursor_pointer()
                .child(label)
                .on_click(cx.listener(move |shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.decide(root.clone(), &id, event, cx);
                }))
        };
        let bar = div()
            .id(SharedString::from(format!("triage-{}", self.id)))
            .rounded_md()
            .p(px(4.))
            .flex()
            .items_center()
            .gap(px(4.))
            .text_xs()
            .whitespace_nowrap()
            .bg(rgb(t.background))
            .when_some(
                shell.triage.groups.get(&self.id),
                InteractiveElement::track_focus,
            );
        if let Some(field) = shell.timeline_park(repo, &self.id, t, cx) {
            return bar
                .w_full()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(field);
        }
        match state {
            State::Idle => bar
                .when(
                    !picked && shell.triage.focused.as_ref() != Some(&self.id),
                    |s| s.opacity(0.).group_hover("timeline-row", |s| s.opacity(1.)),
                )
                .child(button("Still wanted", Event::Keep, 94., t.foreground))
                .when(repo.open_ticket(&self.id).is_some(), |b| {
                    b.child(Shell::park_button(
                        &self.id,
                        (&repo.root, crate::backlog::Place::Timeline),
                        t,
                        cx,
                    ))
                })
                .child(button("Close as stale", Event::Close, 110., t.foreground)),
            State::Confirming => bar
                .child(button("Cancel", Event::Cancel, 74., t.foreground))
                .child(button("Confirm close", Event::Close, 110., t.foreground)),
            State::Writing => bar.child("Saving…"),
            State::Done | State::Failed => {
                let undo = d.is_some_and(|d| d.receipt.is_some());
                bar.max_w_full()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .px_2()
                            .text_color(rgb(if state == State::Done {
                                t.muted
                            } else {
                                t.foreground
                            }))
                            .child(d.map_or_else(String::new, |d| d.message.clone())),
                    )
                    .child(if undo {
                        button("Undo", Event::Undo, 64., t.accent)
                    } else {
                        button("Dismiss", Event::Cancel, 74., t.foreground)
                    })
            }
        }
    }
}

pub(super) fn tab(_: &mut Shell, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Shell>) {
    if e.keystroke.key == "tab" {
        if e.keystroke.modifiers.shift {
            w.focus_prev(cx);
        } else {
            w.focus_next(cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_confirmed_close_can_finish() {
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                assert_eq!(
                    result.is_ok_and(|next| next.effects.contains(&Effect::Finish)),
                    from == State::Confirming && row.event == Event::Close
                );
            }
        }
    }
}
