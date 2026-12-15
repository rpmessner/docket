use super::{Action, Shell, approved::activate};
use crate::{
    Event, kit,
    theme::{Icon, Theme},
};
use docket_core::{Approval, Decision, Repository, Ticket};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Approve,
    Separate,
    Remove,
    Move,
}

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Self::Approve => "Approve",
            Self::Separate => "Approve separately",
            Self::Remove => "Remove Go",
            Self::Move => "Move to Backlog",
        }
    }
}

pub(super) fn choices(ticket: &Ticket) -> &'static [Choice] {
    use Choice::{Approve, Move, Remove, Separate};
    match ticket.decision() {
        Decision::Go(Approval::Own { .. }) => &[Remove, Move],
        Decision::Go(Approval::Inherited { .. }) => &[Separate, Move],
        Decision::Undecided => &[Approve, Move],
        Decision::Backlog { .. } => &[Approve],
    }
}

impl Shell {
    fn toggle_approval(&mut self, cx: &mut Context<Self>) {
        if self.go.menu.take().is_none() {
            self.go.menu = self.ticket_id().map(str::to_owned);
        }
        cx.notify();
    }

    fn choose_approval(
        &mut self,
        id: String,
        choice: Choice,
        t: Theme,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let menu = self.go.menu.take();
        if choice != Choice::Move && menu.as_ref() != Some(&id) {
            return;
        }
        cx.notify();
        let Some(index) = self.ticket_index() else {
            return;
        };
        let Some(repo) = self
            .model
            .as_ref()
            .and_then(|m| m.repos.get(index)?.readable())
        else {
            return;
        };
        let Some(ticket) = repo.get(&id) else { return };
        if self.ticket_id() != Some(&id)
            || self.screen.document()
            || ticket.status() == docket_core::Status::Closed
            || !choices(ticket).contains(&choice)
            || self.build_reading(&id) != Some(false)
        {
            return;
        }
        self.evidence.error = None;
        self.go.reader_feedback = None;
        let action = match choice {
            Choice::Remove => Action::Remove(id.clone()),
            Choice::Move if matches!(ticket.decision(), Decision::Undecided) => {
                let root = repo.root.clone();
                self.begin_park(&root, crate::backlog::Place::Go, &id, t, w, cx);
                return;
            }
            Choice::Move => Action::Park(id.clone()),
            Choice::Approve
                if ticket.is_backlogged() && repo.new_tickets().iter().any(|row| row.id == id) =>
            {
                Action::Approve(id.clone())
            }
            Choice::Approve if ticket.is_backlogged() => {
                self.approve_parked(repo.root.clone(), &id, cx);
                return;
            }
            Choice::Approve
                if repo
                    .waiting_go(self.live.as_ref())
                    .iter()
                    .any(|row| row.id == id) =>
            {
                Action::All(std::collections::BTreeSet::from([id.clone()]))
            }
            Choice::Separate | Choice::Approve => {
                // Inherited work and epics with children are not waiting rows.
                self.evidence.error = self.pointer_transition(Event::Go, Some(id)).err();
                return;
            }
        };
        let from = self.current();
        self.go_action_at(index, &action, cx);
        if choice != Choice::Move {
            let event = if choice == Choice::Remove {
                Event::Ungo
            } else {
                Event::Go
            };
            self.log_transition(from, event, Some(id.clone()), self.go.error.as_ref());
        }
        self.go.reader_feedback = Some(id);
    }

    pub(crate) fn reader_approval(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let (label, color, sign): (String, _, _) = match ticket.decision() {
            Decision::Go(Approval::Own { .. }) => {
                ("Approved".into(), t.colors[1], Some(Icon::Approved))
            }
            Decision::Go(Approval::Inherited { go_from }) => (
                format!("Approved through epic {go_from}"),
                t.colors[1],
                Some(Icon::Approved),
            ),
            Decision::Undecided => ("Not decided".into(), t.needs_you, Some(Icon::Square)),
            Decision::Backlog { .. } => ("Backlog".into(), t.muted, None),
        };
        let open = self.go.menu.as_ref() == Some(id);
        let lock = match self.build_reading(id) {
            None => Some("Build state unknown"),
            Some(true) => Some("Both actions are locked during a build."),
            Some(false) => None,
        };
        let button = kit::control(
            t,
            "reader-approval",
            "Approval".into(),
            kit::Kind::Menu,
            t.accent,
            open.into(),
        )
        .text_color(rgb(t.accent))
        .w(px(132.))
        .justify_between()
        .border_color(rgb(t.accent))
        .on_click(cx.listener(|s, _, _, cx| s.toggle_approval(cx)));
        let trigger = div()
            .relative()
            .flex_none()
            .child(button)
            .when(open, |slot| {
                slot.child(gpui::deferred(
                    div()
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .w(px(184.))
                        .pb(px(36.))
                        .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                            s.go.menu = None;
                            cx.notify();
                        }))
                        .child(Self::approval_items(ticket, lock.is_some(), t, cx)),
                ))
            });
        let panel = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .text_xs()
            .bg(rgb(t.surface))
            .px(self.reader_gutter())
            .py_3()
            .border_t_1()
            .border_color(rgb(t.border))
            .map(crate::hit!("reader footer"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .text_color(rgb(color))
                                    .map(crate::hit!(format!("reader {label}")))
                                    .when_some(sign, |row, icon| row.child(icon.draw(14., color)))
                                    .child(label),
                            )
                            .when_some(lock, |d, reason| {
                                d.child(
                                    div()
                                        .text_color(rgb(t.colors[0]))
                                        .map(crate::hit!(reason))
                                        .child(reason),
                                )
                            }),
                    )
                    .child(if choices(ticket).contains(&Choice::Move) {
                        Self::reader_actions(id, trigger, lock.is_some(), t, cx)
                    } else {
                        trigger
                    }),
            );
        self.reader_feedback(panel, repo, id, t, cx)
    }

    fn reader_actions(id: &str, trigger: Div, locked: bool, t: Theme, cx: &Context<Self>) -> Div {
        let state = if locked {
            kit::State::Disabled
        } else {
            kit::State::Rest
        };
        let button = kit::secondary(t, "reader-park", Choice::Move.label().into(), state)
            .px_2()
            .text_size(px(12.));
        let id = id.to_owned();
        div()
            .flex()
            .flex_wrap()
            .max_w_full()
            .items_center()
            .gap_2()
            .child(if locked {
                button.map(crate::hit!(Choice::Move.label()))
            } else {
                button.on_click(cx.listener(move |s, _, w, cx| {
                    s.choose_approval(id.clone(), Choice::Move, t, w, cx);
                }))
            })
            .child(trigger)
    }

    fn bind_choice(
        button: gpui::Stateful<Div>,
        id: &str,
        choice: Choice,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let click_id = id.to_owned();
        let key_id = id.to_owned();
        button
            .focusable()
            .tab_stop(true)
            .focus_visible(|row| row.bg(rgb(t.border)).text_color(rgb(t.accent)))
            .on_click(cx.listener(move |s, _, w, cx| {
                s.choose_approval(click_id.clone(), choice, t, w, cx);
            }))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, w, cx| {
                if activate(e) {
                    s.choose_approval(key_id.clone(), choice, t, w, cx);
                    cx.stop_propagation();
                }
            }))
    }

    fn approval_items(ticket: &Ticket, locked: bool, t: Theme, cx: &Context<Self>) -> Div {
        let complete = docket_core::work_approval::check(ticket).gaps.is_empty();
        let mut menu = div()
            .flex()
            .flex_col()
            .w_full()
            .occlude()
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.background))
            .rounded_md()
            .shadow_lg()
            .map(crate::hit!("approval overlay"));
        for &choice in choices(ticket) {
            if choice == Choice::Move {
                continue;
            }
            let disabled =
                locked || (!complete && matches!(choice, Choice::Approve | Choice::Separate));
            let item = div()
                .id(SharedString::from(format!("reader-{}", choice.label())))
                .px_3()
                .py_2()
                .text_color(rgb(t.foreground))
                .map(crate::hit!(choice.label()))
                .child(choice.label());
            menu = menu.child(if disabled {
                item.text_color(rgb(t.muted)).opacity(0.6).cursor_default()
            } else {
                Self::bind_choice(
                    item.cursor_pointer().hover(|row| row.bg(rgb(t.border))),
                    &ticket.id,
                    choice,
                    t,
                    cx,
                )
            });
        }
        menu
    }

    fn reader_feedback(
        &self,
        mut panel: Div,
        repo: &Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        if self.go.reader_feedback.as_deref() == Some(id) {
            if let Some(error) = &self.go.error {
                panel = panel.child(
                    div()
                        .text_color(rgb(t.colors[2]))
                        .map(crate::hit!("reader error"))
                        .child(error.clone()),
                );
            } else if let Some(receipt) = &self.go.receipt
                && self.go.receipt_root.as_ref() == Some(&repo.root)
            {
                panel = panel.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(receipt.message())
                        .child(Self::go_undo(t, cx)),
                );
            }
        } else {
            panel = panel.children(self.reader_park(repo, id, t, cx));
        }
        panel
    }
}
