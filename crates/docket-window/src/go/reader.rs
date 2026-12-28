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

#[derive(Default)]
struct PauseControls {
    notice: Option<Div>,
    trigger: Option<gpui::Stateful<Div>>,
    confirming: bool,
}

#[derive(Default)]
struct FirstControls {
    action: Option<Div>,
    notice: Option<Div>,
    menu: Option<gpui::Stateful<Div>>,
}

struct Panel<'a> {
    id: &'a str,
    items: &'static [Choice],
    complete: bool,
    far: Option<crate::machines::Work>,
    label: String,
    color: u32,
    sign: Option<Icon>,
    lock: Option<&'static str>,
    open: bool,
    pause: PauseControls,
    first: FirstControls,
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
    fn toggle_approval(&mut self, cx: &mut Context<Self>) {
        self.close_first_preview();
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
        let open = self.go.menu.as_ref() == Some(id);
        let lock = match self.build_reading(id) {
            None => Some("Build state unknown"),
            Some(true) => Some("Both actions are locked during a build."),
            Some(false) => None,
        };
        let panel = self.approval_panel(
            Panel {
                id,
                items: choices(ticket),
                complete: docket_core::work_approval::check(ticket).gaps.is_empty(),
                far: None,
                label,
                color,
                sign,
                lock,
                open,
                pause: PauseControls {
                    notice: self.pause_notice(repo, ticket, t, cx),
                    trigger: self.pause_trigger(repo, ticket, t, cx),
                    confirming: self.pause_question_open(repo, ticket),
                },
                first: FirstControls {
                    action: self.first_control(repo, ticket, t, cx),
                    notice: self.first_notice(repo, ticket, t, cx),
                    menu: if open {
                        self.first_menu(repo, ticket, t, cx)
                    } else {
                        None
                    },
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
                complete: row.complete?,
                far: Some(target),
                label,
                color,
                sign,
                lock,
                open: self.machines.reader_menu(id),
                pause: PauseControls::default(),
                first: FirstControls::default(),
            },
            t,
            cx,
        ))
    }

    fn approval_trigger(panel: &mut Panel<'_>, t: Theme, cx: &Context<Self>) -> Div {
        let first_menu = panel.first.menu.take();
        let Panel {
            id,
            items,
            complete,
            far,
            lock,
            open,
            ..
        } = panel;
        let open = *open;
        let remote = far.is_some();
        let menu_id = id.to_string();
        let button = kit::dropdown(t, "reader-approval", None, "Approval".into(), open.into())
            .w(px(132.))
            .justify_between()
            .on_click(cx.listener(move |s, _, _, cx| {
                if remote {
                    s.machines.set_reader_menu((!open).then(|| menu_id.clone()));
                    cx.notify();
                } else {
                    s.toggle_approval(cx);
                }
            }));
        div()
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
                        .on_mouse_down_out(cx.listener(move |s, _, _, cx| {
                            if remote {
                                s.machines.set_reader_menu(None);
                            } else {
                                s.go.menu = None;
                            }
                            cx.notify();
                        }))
                        .child(
                            Self::approval_items(
                                id,
                                items,
                                *complete,
                                far.as_ref(),
                                lock.is_some(),
                                t,
                                cx,
                            )
                            .children(first_menu),
                        ),
                ))
            })
    }
    fn approval_panel(&self, mut panel: Panel<'_>, t: Theme, cx: &Context<Self>) -> Div {
        let trigger = Self::approval_trigger(&mut panel, t, cx);
        let (chat, error) = if panel.far.is_some() {
            self.machines.reader_chat(panel.id, t, cx)
        } else {
            self.reader_chat(panel.id, t, cx)
        }
        .map_or((None, None), |(button, error)| (Some(button), error));
        let Panel {
            id,
            items,
            far,
            label,
            color,
            sign,
            lock,
            pause,
            first,
            ..
        } = panel;
        // In a split reader where the controls need two rows, use the space
        // beside Chat rather than pushing the ticket body up by a third row.
        let first_action = first
            .action
            .map(|action| div().tab_group().tab_index(3).tab_stop(false).child(action));
        let (first_by_chat, first_after_pause) = if self.decision_width() < 480 {
            (first_action, None)
        } else {
            (None, first_action)
        };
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
                            .min_w_0()
                            .mr_auto()
                            .child(kit::status_receipt(label, color, sign).map(crate::hit!(hit)))
                            .when_some(lock, |d, reason| {
                                d.child(
                                    div()
                                        .text_color(rgb(t.colors[0]))
                                        .map(crate::hit!(reason))
                                        .child(reason),
                                )
                            }),
                    )
                    .when(!pause.confirming, |row| {
                        // Pause follows the existing Approval and Chat tab stops.
                        row.children(
                            chat.map(|button| button.tab_index(1).tab_stop(false).tab_group()),
                        )
                        .children(first_by_chat)
                        .child(if items.contains(&Choice::Move) {
                            Self::reader_actions(
                                id,
                                trigger,
                                lock.is_some(),
                                far,
                                pause.trigger,
                                t,
                                cx,
                            )
                            .children(first_after_pause)
                        } else {
                            trigger.children(first_after_pause)
                        })
                    }),
            )
            .children(error)
    }

    fn reader_actions(
        id: &str,
        trigger: Div,
        locked: bool,
        far: Option<crate::machines::Work>,
        pause: Option<gpui::Stateful<Div>>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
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
            .justify_end()
            .max_w_full()
            .items_center()
            .gap_2()
            .child(if locked {
                button.map(crate::hit!(Choice::Move.label()))
            } else {
                button.on_click(cx.listener(move |s, _, w, cx| {
                    if let Some(target) = &far {
                        target.prompt(s, true, t, w, cx);
                    } else {
                        s.choose_approval(id.clone(), Choice::Move, t, w, cx);
                    }
                }))
            })
            .child(trigger)
            .children(pause.map(|button| button.tab_index(2)))
    }

    fn bind_choice(
        button: gpui::Stateful<Div>,
        id: &str,
        choice: Choice,
        far: Option<crate::machines::Work>,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let id = id.to_owned();
        let select = move |s: &mut Shell, w: &mut gpui::Window, cx: &mut Context<Shell>| {
            if let Some(target) = &far {
                if !s.machines.reader_menu(&id) {
                    return;
                }
                s.machines.set_reader_menu(None);
                target.send(
                    s,
                    if choice == Choice::Remove {
                        "clear_go"
                    } else {
                        "mark_go"
                    },
                    docket_core::remote::Args::Empty {},
                    cx,
                );
            } else {
                s.choose_approval(id.clone(), choice, t, w, cx);
            }
        };
        let click = select.clone();
        button
            .focusable()
            .tab_stop(true)
            .focus_visible(|row| row.bg(rgb(t.border)).text_color(rgb(t.accent)))
            .on_click(cx.listener(move |s, _, w, cx| {
                click(s, w, cx);
            }))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, w, cx| {
                if activate(e) {
                    select(s, w, cx);
                    cx.stop_propagation();
                }
            }))
    }

    fn approval_items(
        id: &str,
        items: &[Choice],
        complete: bool,
        far: Option<&crate::machines::Work>,
        locked: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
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
        for &choice in items {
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
                    id,
                    choice,
                    far.cloned(),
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
            } else if let Some(saved) = self.go.latest(&repo.root) {
                panel = panel.child(saved.row(false, t, cx));
            }
        } else {
            panel = panel.children(self.reader_park(repo, id, t, cx));
        }
        panel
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
