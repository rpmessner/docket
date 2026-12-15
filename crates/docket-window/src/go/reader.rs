use super::{Action, Shell, approved::activate};
use crate::{Event, theme::Theme};
use docket_core::{Approval, Decision, Repository, Ticket};
use gpui::{Div, SharedString, div, prelude::*, rgb};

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
        choice: Choice,
        t: Theme,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.go.menu.take() else {
            return;
        };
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
        let label = match ticket.decision() {
            Decision::Go(Approval::Own { .. }) => "Approved".into(),
            Decision::Go(Approval::Inherited { go_from }) => {
                format!("Approved through epic {go_from}")
            }
            Decision::Undecided => "Not decided".into(),
            Decision::Backlog { .. } => "Backlog".into(),
        };
        let open = self.go.menu.as_ref() == Some(id);
        let lock = match self.build_reading(id) {
            None => Some("Build state unknown"),
            Some(true) => Some("Both actions are locked during a build."),
            Some(false) => None,
        };
        let button = t
            .button("reader-approval", "Approval".into(), false)
            .focusable()
            .tab_stop(true)
            .focus_visible(|b| b.border_1().border_color(rgb(t.accent)))
            .text_color(rgb(t.accent))
            .gap_2()
            .child(if open { "⌃" } else { "⌄" })
            .on_click(cx.listener(|s, _, _, cx| s.toggle_approval(cx)))
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                if activate(e) {
                    s.toggle_approval(cx);
                    cx.stop_propagation();
                }
            }));
        let mut panel = div().flex_none().flex().flex_col().gap_1().text_xs().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .min_w_0()
                        .text_color(rgb(if repo.go_source(id).is_some() {
                            t.closed
                        } else {
                            t.muted
                        }))
                        .map(crate::hit!(format!("reader {label}")))
                        .child(label),
                )
                .child(button),
        );
        if let Some(reason) = lock {
            panel = panel.child(
                div()
                    .text_color(rgb(t.colors[0]))
                    .map(crate::hit!(reason))
                    .child(reason),
            );
        }
        if open {
            panel = panel.child(Self::approval_items(ticket, lock.is_some(), t, cx));
        }
        self.reader_feedback(panel, repo, id, t, cx)
    }

    fn approval_items(ticket: &Ticket, locked: bool, t: Theme, cx: &Context<Self>) -> Div {
        let complete = docket_core::work_approval::check(ticket).gaps.is_empty();
        let mut menu = div()
            .flex()
            .flex_col()
            .self_end()
            .gap_1()
            .p_1()
            .bg(rgb(t.background))
            .rounded_md();
        for &choice in choices(ticket) {
            let disabled =
                locked || (!complete && matches!(choice, Choice::Approve | Choice::Separate));
            let item = t.compact_button(
                SharedString::from(format!("reader-{}", choice.label())),
                choice.label().into(),
                false,
            );
            menu = menu.child(if disabled {
                item.opacity(0.5).cursor_default()
            } else {
                item.focusable()
                    .tab_stop(true)
                    .focus_visible(|b| b.border_1().border_color(rgb(t.accent)))
                    .on_click(cx.listener(move |s, _, w, cx| s.choose_approval(choice, t, w, cx)))
                    .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, w, cx| {
                        if activate(e) {
                            s.choose_approval(choice, t, w, cx);
                            cx.stop_propagation();
                        }
                    }))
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
