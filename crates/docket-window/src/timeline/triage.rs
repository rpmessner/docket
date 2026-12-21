use super::Timeline;
use crate::{
    Shell, kit,
    theme::{Icon, Theme},
};
use docket_core::{Repository, Role, Triage, TriageReceipt, question::delivery::Wake};
use gpui::{Div, FocusHandle, KeyDownEvent, Window, div, prelude::*, rgb};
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
    pub(super) groups: BTreeMap<(PathBuf, String), FocusHandle>,
    pub(super) focused: Option<(PathBuf, String)>,
    pub(super) hovered: Option<(PathBuf, String)>,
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
                .take()
                .is_some_and(|h| h.contains_focused(w, cx))
                && let Some(root) = &self.desk_focus
            {
                root.focus(w, cx);
            }
            self.triage.focused = None;
            self.triage.hovered = None;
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
                    .entry((root.clone(), row.id.clone()))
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
        let has_rows = self.ticket_repos().iter().any(|repo| {
            self.model
                .as_ref()
                .and_then(|m| m.timelines.get(&repo.root))
                .is_some_and(|chart| !chart.rows.is_empty() || !chart.done.is_empty())
        });
        // On entry the previous tab can still own focus. On later frames
        // reclaim only the desk fallback, never a row or the divider.
        if has_rows
            && (self.triage.focus.is_none()
                || w.focused(cx).is_none()
                || self.desk_focus.as_ref().is_some_and(|h| h.is_focused(w)))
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
        repo: &Repository,
        chart: &'a Timeline,
    ) -> Vec<&'a super::Row> {
        use docket_core::{
            TicketType,
            graph::{self, State},
        };
        let mut rows: Vec<_> = chart.rows.iter().collect();
        let (slots, mut work): (Vec<_>, Vec<_>) = rows
            .iter()
            .enumerate()
            .filter_map(|(index, &row)| {
                let ticket = repo
                    .get(&row.id)
                    .filter(|t| t.ticket_type != TicketType::Epic)?;
                let state = graph::display_state(repo, ticket, self.live.as_ref());
                let order = State::DISPLAY_ORDER.iter().position(|s| *s == state);
                Some((index, ((ticket.is_backlogged(), order), row)))
            })
            .unzip();
        work.sort_by_key(|(key, _)| *key);
        for (slot, (_, row)) in slots.into_iter().zip(work) {
            if let Some(target) = rows.get_mut(slot) {
                *target = row;
            }
        }
        let decisions = self.triage.rows.get(&repo.root);
        rows.extend(chart.done.iter().filter(|row| {
            decisions
                .and_then(|d| d.get(&row.id))
                .is_none_or(|d| d.receipt.is_none())
        }));
        if let Some(decisions) = decisions {
            for d in decisions.values() {
                if d.receipt.is_some() && !chart.rows.iter().any(|r| r.id == d.row.id) {
                    rows.insert(d.index.min(rows.len()), &d.row);
                }
            }
        }
        rows
    }
    fn decide(&mut self, root: PathBuf, id: &str, event: Event, cx: &mut Context<Self>) {
        let Some(repo) = self.ticket_repos().into_iter().find(|r| r.root == root) else {
            return;
        };
        if self
            .triage
            .rows
            .get(&root)
            .is_none_or(|rows| !rows.contains_key(id))
        {
            let Some(chart) = self.model.as_ref().and_then(|m| m.timelines.get(&root)) else {
                return;
            };
            if repo
                .get(id)
                .is_none_or(|t| t.status() == docket_core::Status::Closed)
            {
                return;
            }
            let Some((index, row)) = self
                .displayed_rows(repo, chart)
                .into_iter()
                .enumerate()
                .find(|(_, r)| r.id == id)
            else {
                return;
            };
            let decision = Decision {
                state: State::Idle,
                row: row.clone(),
                index,
                receipt: None,
                message: String::new(),
            };
            self.triage
                .rows
                .entry(root.clone())
                .or_default()
                .insert(id.to_owned(), decision);
        }
        let rows = self.triage.rows.entry(root.clone()).or_default();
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
                                Triage::MarkGo => "Approved",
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
    pub(super) fn actions(
        &self,
        repo: Option<&Repository>,
        far: Option<&crate::machines::Work>,
        t: Theme,
        shown: bool,
        cx: &Context<Shell>,
    ) -> Div {
        // All tips end just before the first 32px target (4px gutters).
        let tool = |name: &'static str, icon, event: Option<Event>, left| {
            let id = self.id.clone();
            let root = repo.map(|repo| repo.root.clone());
            let target = far.cloned();
            let enabled = root.is_some() || target.as_ref().is_some_and(|w| w.enabled);
            div()
                .flex_none()
                .map(crate::hit!(format!("{id} {name}")))
                .child(
                    kit::icon_button(
                        t,
                        name,
                        name,
                        icon,
                        32.,
                        if enabled {
                            kit::State::Rest
                        } else {
                            kit::State::Disabled
                        },
                        cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            if let Some(target) = &target {
                                if event == Some(Event::Keep) {
                                    target.send(
                                        s,
                                        "still_wanted",
                                        docket_core::remote::Args::Empty {},
                                        cx,
                                    );
                                } else {
                                    target.prompt(s, event.is_none(), t, w, cx);
                                }
                                return;
                            }
                            let Some(root) = &root else {
                                return;
                            };
                            if let Some(event) = event {
                                s.decide(root.clone(), &id, event, cx);
                            } else {
                                s.begin_park(root, crate::backlog::Place::Timeline, &id, t, w, cx);
                            }
                        }),
                    )
                    .tip_at(left, -4.),
                )
        };
        div()
            .flex()
            .flex_none()
            .gap_1()
            // Hidden is opacity only: the actions keep their width, so hover never reflows the title.
            .when(!shown, |d| d.opacity(0.))
            .child(tool("Still wanted", Icon::Check, Some(Event::Keep), -148.))
            .when(
                repo.is_none_or(|repo| repo.open_ticket(&self.id).is_some()),
                |d| d.child(tool("Move to Backlog", Icon::Layers, None, -184.)),
            )
            .child(tool(
                "Close as stale",
                Icon::Error,
                Some(Event::Close),
                -220.,
            ))
    }

    pub(super) fn feedback(
        &self,
        shell: &Shell,
        repo: &Repository,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        if let Some(field) = shell.timeline_park(repo, &self.id, t, cx) {
            return Some(field);
        }
        let d = shell
            .triage
            .rows
            .get(&repo.root)
            .and_then(|rows| rows.get(&self.id))?;
        let button = |label: &'static str, event| {
            let id = self.id.clone();
            let root = repo.root.clone();
            kit::secondary(t, label, label.into(), kit::State::Rest)
                .map(crate::hit!(format!("{id} {label}")))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.decide(root.clone(), &id, event, cx);
                }))
        };
        let bar = div().flex().items_center().justify_end().gap_1().text_xs();
        Some(match d.state {
            State::Idle => return None,
            State::Confirming => bar
                .child(button("Cancel", Event::Cancel))
                .child(button("Confirm close", Event::Close)),
            State::Writing => bar.child("Saving…"),
            State::Done => {
                let root = repo.root.clone();
                let id = self.id.clone();
                crate::go::receipts::row(
                    format!("{id} Undo"),
                    d.message.clone(),
                    t,
                    cx,
                    move |s, cx| s.decide(root.clone(), &id, Event::Undo, cx),
                )
            }
            State::Failed => bar
                .child(
                    div()
                        .min_w_0()
                        .text_color(rgb(t.colors[2]))
                        .child(d.message.clone()),
                )
                .child(if d.receipt.is_some() {
                    button("Undo", Event::Undo)
                } else {
                    button("Dismiss", Event::Cancel)
                }),
        })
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
