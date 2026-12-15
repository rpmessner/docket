use super::{Action, Receipt, Shell, pickup::Approved};
use crate::theme::{Icon, Theme};
use docket_core::{Repository, Ticket, graph, pickup::Pickup};
use gpui::{Div, SharedString, div, prelude::*, rgb};

docket_fsm::machine! {
    states { Open, Closed }
    events { Toggle }
    effects {}
    refusals {}
    transitions {
        Open + Toggle => Closed / [];
        Closed + Toggle => Open / [];
    }
    refuse {}
}

pub(super) struct Disclosure(State);
impl Default for Disclosure {
    fn default() -> Self {
        Self(State::Open)
    }
}

pub(super) fn activate(event: &gpui::KeyDownEvent) -> bool {
    !event.is_held && matches!(event.keystroke.key.as_str(), "enter" | "space")
}

fn line() -> Div {
    div().flex().items_center().gap_2().flex_wrap()
}

impl Shell {
    pub(crate) fn approval_tab(
        &mut self,
        e: &gpui::KeyDownEvent,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.decisions_visible() && e.keystroke.key == "tab" {
            if e.keystroke.modifiers.shift {
                w.focus_prev(cx);
            } else {
                w.focus_next(cx);
            }
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(super) fn include_blocked<'a>(
        &self,
        repo: &'a Repository,
        approved: &mut Vec<Approved<'a>>,
    ) {
        if let Some(model) = &self.model {
            let listed: std::collections::BTreeSet<_> =
                approved.iter().map(|row| &row.ticket.id).collect();
            approved.extend(
                repo.list(None, None)
                    .into_iter()
                    .filter(|ticket| {
                        !listed.contains(&ticket.id) && repo.go_source(&ticket.id).is_some()
                    })
                    .map(|ticket| {
                        model.pickup(
                            &self.pulls,
                            &repo.root,
                            ticket,
                            graph::building(ticket, self.live.as_ref()),
                            self.terminals.get(&ticket.id),
                        )
                    }),
            );
        }
        approved.retain(|row| repo.finished_epic(&row.ticket.id).is_none());
    }

    fn toggle_approved(&mut self, cx: &mut Context<Self>) {
        let Ok(next) = step(self.go.disclosure.0, Event::Toggle);
        self.go.disclosure.0 = next.to;
        cx.notify();
    }

    pub(super) fn withdrawal_state(&self, ticket: &Ticket) -> super::State {
        if self.build_reading(&ticket.id) == Some(false) {
            self.go.state()
        } else {
            super::State::Locked
        }
    }

    fn show_approved(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.go.disclosure.0 == State::Closed {
            self.toggle_approved(cx);
        }
        self.go.scroll.scroll_to_top_of_item(index);
        cx.notify();
    }

    pub(super) fn approved_summary(
        count: usize,
        index: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        line()
            .flex_none()
            .mx_3()
            .my_1()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(t.surface))
            .text_xs()
            .child("Approved")
            .child(
                div()
                    .text_color(rgb(t.color(graph::State::Ready)))
                    .child(count.to_string()),
            )
            .child(div().flex_1())
            .child(
                t.compact_button("show-approved", "Show".into(), false)
                    .text_color(rgb(t.accent))
                    .gap_2()
                    .child(Icon::Down.draw(13., t.accent))
                    .map(crate::hit!(format!("Show approved {count}")))
                    .focusable()
                    .tab_stop(true)
                    .tab_index(1)
                    .focus_visible(|s| s.border_1().border_color(rgb(t.accent)))
                    .on_click(cx.listener(move |s, _, _, cx| s.show_approved(index, cx)))
                    .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                        if activate(e) {
                            s.show_approved(index, cx);
                            cx.stop_propagation();
                        }
                    })),
            )
    }

    pub(super) fn approved_section(
        &self,
        repo: &Repository,
        rows: &[Approved<'_>],
        t: Theme,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let receipt = self
            .go
            .receipt
            .as_ref()
            .filter(|saved| matches!(saved, Receipt::Withdrawn(..)));
        if rows.is_empty() && receipt.is_none() {
            return Vec::new();
        }
        let open = self.go.disclosure.0 == State::Open;
        let count = rows.len();
        let mut section = vec![
            div().child(
                line()
                    .id("approved-disclosure")
                    .cursor_pointer()
                    .rounded_md()
                    .bg(rgb(t.surface))
                    .px_3()
                    .py_2()
                    .text_xs()
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(|s| s.border_1().border_color(rgb(t.accent)))
                    .map(crate::hit!(format!("Approved {count}")))
                    .child(if open { Icon::Down } else { Icon::Right }.draw(14., t.foreground))
                    .child("Approved")
                    .child(
                        div()
                            .text_color(rgb(t.color(graph::State::Ready)))
                            .child(count.to_string()),
                    )
                    .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                        if activate(e) {
                            s.toggle_approved(cx);
                            cx.stop_propagation();
                        }
                    }))
                    .on_click(cx.listener(|s, _, _, cx| s.toggle_approved(cx))),
            ),
        ];
        if let Some(saved) = receipt {
            section.push(
                line()
                    .bg(rgb(t.surface))
                    .rounded_md()
                    .px_3()
                    .py_2()
                    .justify_between()
                    .child(
                        line().child(Icon::Approved.draw(15., t.closed)).child(
                            div()
                                .map(crate::hit!(saved.message()))
                                .child(saved.message()),
                        ),
                    )
                    .child(Self::go_undo(t, cx)),
            );
        }
        if open {
            section.extend(rows.iter().map(|row| self.approved_row(repo, row, t, cx)));
        }
        section
    }

    pub(super) fn approval_badge(&self, repo: &Repository, row: &Approved<'_>, t: Theme) -> Div {
        let blocked = graph::state(repo, row.ticket, self.live.as_ref()) == graph::State::Blocked;
        let (label, color) = match (self.build_reading(&row.ticket.id), row.state) {
            (None, _) => ("Build state unknown", t.needs_you),
            (Some(true), _) => ("Building", t.color(graph::State::Building)),
            // Pickup also uses Building for a held in-progress claim without a live turn.
            (Some(false), Pickup::Held | Pickup::Building) => ("Held", t.needs_you),
            (Some(false), Pickup::WaitingOnYou | Pickup::NeedsDesign) => {
                ("Waiting on you", t.needs_you)
            }
            _ if blocked => ("Blocked", t.color(graph::State::Blocked)),
            (Some(false), Pickup::Unclaimed) => ("Ready", t.color(graph::State::Ready)),
            (
                Some(false),
                Pickup::InReview
                | Pickup::TurnEnded
                | Pickup::BuildBlocked
                | Pickup::BuildError
                | Pickup::WaitingForSlot,
            ) => (row.state.label(), t.muted),
        };
        div()
            .rounded_sm()
            .px_1()
            .text_color(rgb(color))
            .bg(rgb(t.wash(color, 15)))
            .map(crate::hit!(format!("{label} {}", row.ticket.id)))
            .child(label)
    }

    pub(super) fn withdrawal_controls(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let locked = super::step(self.withdrawal_state(ticket), super::Event::Start).is_err();
        let inherited = repo
            .go_source(&ticket.id)
            .filter(|source| source.id != ticket.id);
        let choices = super::reader::choices(ticket);
        let mut controls = line().mt_1().text_xs();
        for (label, disabled, action) in [
            (
                "Remove Go",
                locked || !choices.contains(&super::reader::Choice::Remove),
                Action::Remove(ticket.id.clone()),
            ),
            (
                "Move to Backlog",
                locked || !choices.contains(&super::reader::Choice::Move),
                Action::Park(ticket.id.clone()),
            ),
        ] {
            let key_action = action.clone();
            let button = t.compact_button(
                SharedString::from(format!("{label} {}", ticket.id)),
                label.into(),
                false,
            );
            controls = controls.child(if disabled {
                button.opacity(0.5).cursor_default()
            } else {
                button
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(|s| s.border_1().border_color(rgb(t.accent)))
                    .map(crate::hit!(format!("{label} {}", ticket.id)))
                    .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                        if activate(e) {
                            s.go_action(&key_action, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, _, cx| s.go_action(&action, cx)))
            });
        }
        if locked {
            let reason = if self.build_reading(&ticket.id).is_none() {
                "Build state unknown"
            } else {
                "Both actions are locked during a build."
            };
            controls.child(
                div()
                    .text_color(rgb(t.colors[0]))
                    .map(crate::hit!(format!("locked {}", ticket.id)))
                    .map(crate::hit!(reason))
                    .child(reason),
            )
        } else if let Some(source) = inherited {
            controls.child(format!("Approved through epic {}", source.id))
        } else {
            controls
        }
    }
}
