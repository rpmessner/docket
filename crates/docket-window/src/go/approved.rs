use super::{Action, Receipt, Shell, pickup::Approved};
use crate::{
    selection::Pane::Go as GoText,
    theme::{Icon, Theme},
};
use docket_core::{
    Repository, Ticket, graph,
    pickup::Pickup,
    question::{Kind, State as QuestionState},
};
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
        if graph::building(ticket, self.live.as_ref()) {
            super::State::Locked
        } else {
            self.go.state()
        }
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
                    .child(if open { "⌄" } else { "›" })
                    .child("Approved")
                    .child(div().text_color(rgb(t.closed)).child(count.to_string()))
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
        let (label, color) = match row.state {
            Pickup::Building => ("Building", t.accent),
            Pickup::Held => ("Held", t.colors[0]),
            Pickup::WaitingOnYou => ("Waiting on you", t.needs_you),
            _ if blocked => ("Blocked", t.colors[2]),
            Pickup::Unclaimed => ("Ready", t.closed),
            Pickup::TurnEnded
            | Pickup::BuildBlocked
            | Pickup::BuildError
            | Pickup::WaitingForSlot => (row.state.label(), t.muted),
        };
        div()
            .rounded_sm()
            .px_1()
            .text_color(rgb(color))
            .bg(rgb(t.wash(color, 15)))
            .map(crate::hit!(format!("{label} {}", row.ticket.id)))
            .child(label)
    }

    pub(super) fn design_notice(
        &self,
        repo: &Repository,
        row: &Approved<'_>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let q = self.checkout_questions(&repo.root).iter().find(|q| {
            q.header.kind == Kind::Design
                && q.header.ticket.as_ref() == Some(&row.ticket.id)
                && matches!(
                    q.header.status,
                    QuestionState::Open | QuestionState::SetAside
                )
        })?;
        let id = q.header.id.clone();
        let key_id = id.clone();
        Some(
            div()
                .flex()
                .flex_col()
                .px_3()
                .py_2()
                .rounded_md()
                .border_l_4()
                .border_color(rgb(t.needs_you))
                .bg(rgb(t.wash(t.needs_you, 12)))
                .child(
                    line()
                        .text_color(rgb(t.needs_you))
                        .child(Icon::Question.draw(17., t.needs_you))
                        .child("Needs design approval"),
                )
                .child(
                    line()
                        .child(GoText.plain(cx, "Waiting for your choice."))
                        .child(
                            t.compact_button(
                                SharedString::from(format!("design-{id}")),
                                "Open question".into(),
                                true,
                            )
                            .focusable()
                            .tab_stop(true)
                            .map(crate::hit!(format!("Open question {}", row.ticket.id)))
                            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                                if activate(e) {
                                    s.activate(
                                        crate::Event::ShowQuestions,
                                        Some(key_id.clone()),
                                        cx,
                                    );
                                    cx.stop_propagation();
                                }
                            }))
                            .on_click(cx.listener(
                                move |s, _, _, cx| {
                                    s.activate(crate::Event::ShowQuestions, Some(id.clone()), cx);
                                },
                            )),
                        ),
                ),
        )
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
        let mut controls = line().mt_1().text_xs();
        for (label, disabled, action) in [
            (
                "Remove Go",
                locked || inherited.is_some(),
                Action::Remove(ticket.id.clone()),
            ),
            ("Move to Backlog", locked, Action::Park(ticket.id.clone())),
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
            controls.child(
                div()
                    .text_color(rgb(t.colors[0]))
                    .map(crate::hit!(format!("locked {}", ticket.id)))
                    .map(crate::hit!("Both actions are locked during a build."))
                    .child("Both actions are locked during a build."),
            )
        } else if let Some(source) = inherited {
            controls.child(format!("Approved through epic {}", source.id))
        } else {
            controls
        }
    }
}
