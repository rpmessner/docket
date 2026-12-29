use super::{Action, Shell, approved::activate, view::card::problem};
use crate::{
    Event, kit,
    menu::row,
    theme::{Icon, Theme},
};
use docket_core::{Approval, Decision, Repository, Ticket};
use gpui::{Div, Stateful, Window, div, prelude::*, rgb};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Approve,
    Separate,
    Remove,
    Move,
}

#[derive(Default)]
struct PauseControls {
    notice: Option<Div>,
    action: Option<row::Item>,
    confirming: bool,
}

#[derive(Default)]
struct FirstControls {
    action: Option<Div>,
    notice: Option<Div>,
    menu: Option<row::Item>,
}

struct Panel<'a> {
    id: &'a str,
    items: &'static [Choice],
    approval_gap: Option<String>,
    far: Option<crate::machines::Work>,
    label: String,
    color: u32,
    sign: Option<Icon>,
    lock: Option<&'static str>,
    pause: PauseControls,
    first: FirstControls,
}
impl Choice {
    fn label(self) -> &'static str {
        match self {
            Self::Approve => "Approve",
            Self::Separate => "Approve separately",
            Self::Remove => "Remove approval",
            Self::Move => "Move to Backlog",
        }
    }
}

pub(super) fn choices(ticket: &Ticket) -> &'static [Choice] {
    use Choice::{Approve, Move, Remove, Separate};
    match ticket.decision() {
        Decision::Go(Approval::Own { .. }) => &[Remove, Move],
        Decision::Go(Approval::Inherited { .. }) => &[Separate, Move],
        Decision::Go(Approval::Settings { .. }) | Decision::Undecided => &[Approve, Move],
        Decision::Backlog { .. } => &[Approve],
    }
}

/// What the reader's approval line says, in what colour and with what sign. A ticket the
/// project's settings started is a placeholder: muted, with no sign, and never "Approved".
fn reading(decision: &Decision, t: Theme) -> (String, u32, Option<Icon>) {
    match decision {
        Decision::Go(Approval::Own { .. }) => {
            ("Approved".into(), t.colors[1], Some(Icon::Approved))
        }
        Decision::Go(Approval::Inherited { go_from }) => (
            format!("Approved through epic {go_from}"),
            t.colors[1],
            Some(Icon::Approved),
        ),
        Decision::Go(Approval::Settings { .. }) => {
            ("Starts by project settings".into(), t.muted, None)
        }
        Decision::Undecided => ("Not decided".into(), t.needs_you, Some(Icon::Square)),
        Decision::Backlog { .. } => ("Backlog".into(), t.muted, None),
    }
}

impl Shell {
    fn choose_approval(
        &mut self,
        id: String,
        choice: Choice,
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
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

    #[cfg(test)]
    pub(crate) fn fixture_error(&mut self, id: &str) {
        self.go.reader_feedback = Some(id.into());
        self.go.error = Some(
            "Approval not saved. The ticket changed on disk. Check the ticket and try again."
                .into(),
        );
    }

    pub(crate) fn reader_approval(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let (label, color, sign) = reading(ticket.decision(), t);
        let lock = match self.build_reading(id) {
            None => Some("Build state unknown"),
            Some(true) => Some("Actions are locked during a build."),
            Some(false) => None,
        };
        let gaps = docket_core::work_approval::check(ticket).gaps;
        let approval_gap =
            (!gaps.is_empty()).then(|| gaps.iter().map(problem).collect::<Vec<_>>().join(" "));
        let panel = self.approval_panel(
            Panel {
                id,
                items: choices(ticket),
                approval_gap,
                far: None,
                label,
                color,
                sign,
                lock,
                pause: PauseControls {
                    notice: self.pause_notice(repo, ticket, t, cx),
                    action: self.pause_action(repo, ticket),
                    confirming: self.pause_question_open(repo, ticket),
                },
                first: FirstControls {
                    action: self.first_control(repo, ticket, t, cx),
                    notice: self.first_notice(repo, ticket, t, cx),
                    menu: self.first_menu(repo, ticket),
                },
            },
            t,
            cx,
        );
        self.reader_feedback(panel, repo, id, t, cx)
    }

    pub(crate) fn far_reader_approval(
        &self,
        row: &docket_core::remote::TicketRow,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        use Choice::{Approve, Move, Remove, Separate};
        if row.status == "closed" {
            return None;
        }
        let id = &row.id;
        let target = self.machines.work_control(id)?;
        let (label, color, sign, items): (String, _, _, &'static [Choice]) =
            match row.approved_by.as_ref() {
                Some(source) if source == id => (
                    "Approved".into(),
                    t.colors[1],
                    Some(Icon::Approved),
                    &[Remove, Move],
                ),
                Some(source) => (
                    format!("Approved through epic {source}"),
                    t.colors[1],
                    Some(Icon::Approved),
                    &[Separate, Move],
                ),
                None if row.backlogged? => ("Backlog".into(), t.muted, None, &[Approve]),
                None => (
                    "Not decided".into(),
                    t.needs_you,
                    Some(Icon::Square),
                    &[Approve, Move],
                ),
            };
        let lock = (!target.enabled).then_some("Check build state and refresh before acting.");
        Some(self.approval_panel(
            Panel {
                id,
                items,
                approval_gap: (!row.complete?).then(|| "The proposal is incomplete.".into()),
                far: Some(target),
                label,
                color,
                sign,
                lock,
                pause: PauseControls::default(),
                first: FirstControls::default(),
            },
            t,
            cx,
        ))
    }

    fn approval_panel(&self, mut panel: Panel<'_>, t: Theme, cx: &Context<Self>) -> Div {
        let refusal = panel.refusal();
        let approve = Self::approve_button(&panel, refusal.as_deref(), t, cx);
        let more = panel.more_actions(t);
        let (chat, error) = if panel.far.is_some() {
            self.machines.reader_chat(panel.id, t, cx)
        } else {
            self.reader_chat(panel.id, t, cx)
        }
        .map_or((None, None), |(button, error)| (Some(button), error));
        let Panel {
            id,
            far,
            label,
            color,
            sign,
            pause,
            first,
            ..
        } = panel;
        let scope = far.as_ref().map_or_else(
            || format!("reader-local-{:?}", self.ticket_index()),
            |target| target.row_scope("reader"),
        );
        let tools = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .max_w_full()
            .items_center()
            .gap_1()
            .children(chat)
            .children(approve)
            .children(first.action)
            .children(row::footer_menu(&scope, id, more, t, cx));
        #[cfg(test)]
        let hit = format!("reader {label}");
        div()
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
            .children(pause.notice)
            .children(first.notice)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .min_w_0()
                            .mr_auto()
                            .child(kit::status_receipt(label, color, sign).map(crate::hit!(hit)))
                            .when_some(refusal, |d, reason| {
                                d.child(
                                    div()
                                        .px_2()
                                        .text_color(rgb(t.foreground))
                                        .map(crate::hit!(reason.clone()))
                                        .child(reason),
                                )
                            }),
                    )
                    .when(!pause.confirming, |line| line.child(tools)),
            )
            .children(error)
    }

    fn approve_button(
        panel: &Panel<'_>,
        refusal: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        if !panel.items.contains(&Choice::Approve) {
            return None;
        }
        let button = kit::primary(
            t,
            "reader-approve",
            Choice::Approve.label().into(),
            if refusal.is_some() {
                kit::State::Disabled
            } else {
                kit::State::Rest
            },
        );
        if let Some(reason) = refusal {
            return Some(
                button
                    .map(crate::hit!("Approve"))
                    .aria_description(reason.to_owned()),
            );
        }
        let select = panel.select(Choice::Approve, t);
        let click = select.clone();
        Some(
            button
                .on_click(cx.listener(move |s, _, w, cx| click(s, w, cx)))
                .on_key_down(cx.listener(move |s, event: &gpui::KeyDownEvent, w, cx| {
                    if activate(event) {
                        select(s, w, cx);
                        w.prevent_default();
                        cx.stop_propagation();
                    }
                })),
        )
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
            } else if let Some(saved) = self.go.latest(&repo.root) {
                panel = panel.child(saved.row(false, t, cx));
            }
        } else {
            panel = panel.children(self.reader_park(repo, id, t, cx));
        }
        panel
    }
}

impl Panel<'_> {
    fn refusal(&self) -> Option<String> {
        if let Some(lock) = self.lock {
            Some(lock.into())
        } else if self.items.contains(&Choice::Approve) || self.items.contains(&Choice::Separate) {
            self.approval_gap
                .as_ref()
                .map(|gap| format!("Can’t approve yet. {gap}"))
        } else {
            None
        }
    }

    fn select(
        &self,
        choice: Choice,
        t: Theme,
    ) -> impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + Clone + 'static + use<> {
        let id = self.id.to_owned();
        let far = self.far.clone();
        move |s, w, cx| match (&far, choice) {
            (Some(target), Choice::Move) => target.prompt(s, true, t, w, cx),
            (Some(target), _) => target.send(
                s,
                if choice == Choice::Remove {
                    "clear_go"
                } else {
                    "mark_go"
                },
                docket_core::remote::Args::Empty {},
                cx,
            ),
            (None, _) => s.choose_approval(id.clone(), choice, t, w, cx),
        }
    }

    fn more_actions(&mut self, t: Theme) -> Vec<row::Item> {
        let mut more: Vec<_> = self
            .pause
            .action
            .take()
            .into_iter()
            .chain(self.first.menu.take())
            .collect();
        for (choice, icon) in [
            (Choice::Separate, Icon::Approved),
            (Choice::Move, Icon::Archive),
            (Choice::Remove, Icon::Minus),
        ] {
            if !self.items.contains(&choice) {
                continue;
            }
            let refusal = self.lock.or_else(|| {
                (choice == Choice::Separate && self.approval_gap.is_some())
                    .then_some("The proposal is incomplete.")
            });
            let item = if let Some(reason) = refusal {
                row::Item::refused(choice.label(), icon, reason)
            } else {
                row::Item::action(choice.label(), icon, self.select(choice, t))
            };
            more.push(if choice == Choice::Remove {
                item.danger()
            } else {
                item
            });
        }
        more
    }
}

#[cfg(test)]
mod reading_tests {
    use super::*;
    use docket_core::StartedBy;

    #[test]
    fn a_settings_started_ticket_never_reads_as_the_owners_go() {
        let t = Theme::default();
        let settings = Decision::Go(Approval::Settings {
            started_by: StartedBy::Settings,
        });
        let (label, color, sign) = reading(&settings, t);
        assert_eq!(label, "Starts by project settings");
        assert!(sign.is_none(), "no approved tick");
        assert_ne!(color, t.colors[1], "not the approved colour");
        assert_ne!(label, reading(&Decision::Undecided, t).0);
        // The list, board and drawer read "approved" from the wording's label.
        assert!(crate::go::decision_wording(&settings).label.is_none());
        assert_eq!(crate::go::decision_wording(&settings).action, "Approve");
    }
}
