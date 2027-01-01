use super::{nonnegative_age, stack};
use crate::{
    Shell,
    home::{Link, Ticket, work::parents},
    theme::{Icon, Theme, WarningTone},
};
use docket_core::{
    Repository, Ticket as Record,
    board_evidence::{Cause, Wait},
    column::{Column, Event, Move},
    graph::State,
    slots::line::Slot,
};
use gpui::{Div, Stateful, div, prelude::*, px, rgb};
use jiff::Timestamp;

fn ordinal(place: usize) -> String {
    let suffix = match (place % 100, place % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{place}{suffix}")
}

fn metadata(ticket: &Record, gate_running: bool, slot: Slot, now: Timestamp) -> Option<String> {
    match ticket.column() {
        Column::Review if gate_running => Some("Tests running".into()),
        Column::Review | Column::InProgress => {
            nonnegative_age(now.duration_since(ticket.column_move()?.at()).as_secs())
                .map(crate::view::elapsed_label)
        }
        Column::Ready => match slot {
            Slot::Granted { .. } => Some("Starting".into()),
            Slot::Queued { place: 1, .. } => Some("Next".into()),
            Slot::Queued { place, .. } => Some(ordinal(place)),
            Slot::None | Slot::Lapsed { .. } => None,
        },
        Column::Backlog | Column::Blocked | Column::Done => None,
    }
}

fn saved_wait<'a>(
    ticket: &'a Record,
    blocker: Option<Wait<'a>>,
    ask: Option<Wait<'a>>,
) -> Option<Wait<'a>> {
    let moved = ticket.column_move()?;
    let explanation = moved.public_reason()?;
    let cause = if let Some(url) = moved.pull() {
        Cause::Pull { url }
    } else if let Some(id) = moved.wait_target().filter(|id| id.contains("-q-")) {
        Cause::Question { id }
    } else if let Some(id) = moved.wait_target().filter(|id| id.contains("-s-")) {
        Cause::Step { id }
    } else if let Some(id) = moved
        .wait_target()
        .filter(|id| ticket.blocked_by.iter().any(|b| b == id))
    {
        Cause::Ticket { id }
    } else if moved.cause() == Event::ScheduleBlocked {
        return blocker;
    } else if let Some(wait) = ask
        && let Cause::Question { id } = wait.cause
        && explanation
            .strip_prefix("Waiting for the owner to answer ")
            .and_then(|reason| reason.strip_suffix('.'))
            == Some(id)
    {
        return Some(wait);
    } else {
        Cause::Other
    };
    Some(Wait {
        cause,
        explanation,
        since: Some(moved.at()),
    })
}

fn blocked_link(repo: &Repository, ticket: &Record, cause: Cause<'_>) -> Option<Link> {
    let target = |id: &str| Ticket {
        root: Some(repo.root.clone()),
        id: id.into(),
    };
    match cause {
        Cause::Ticket { id } => repo
            .get(id)
            .map(|_| target(id))
            .or_else(|| {
                Some(Ticket {
                    root: ticket.foreign_blockers.get(id)?.repo.clone(),
                    id: id.into(),
                })
            })
            .map(Link::Ticket),
        Cause::Question { id } => Some(Link::Question(target(id))),
        Cause::Step { id } => Some(Link::Step(target(id))),
        Cause::Pull { url } => Some(Link::Pull(target(url))),
        Cause::Owner | Cause::Date { .. } | Cause::Machine { .. } | Cause::Other => None,
    }
}

fn blocked_line(
    repo: &Repository,
    ticket: &Record,
    wait: Option<Wait<'_>>,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    let orange = t.warning_banner(WarningTone::Orange).ink;
    let (message, ink) = match wait {
        Some(Wait {
            cause: Cause::Ticket { id },
            ..
        }) => {
            let title = repo
                .get(id)
                .map(|t| t.title.as_str())
                .or_else(|| ticket.foreign_blockers.get(id)?.title.as_deref())
                .unwrap_or(id);
            (format!("Waits for “{title}”"), orange)
        }
        Some(Wait {
            cause: Cause::Owner | Cause::Question { .. } | Cause::Step { .. } | Cause::Pull { .. },
            explanation,
            ..
        }) => (format!("You: {explanation}"), t.color(State::Ready)),
        _ => (
            ticket
                .column_move()
                .and_then(Move::public_reason)
                .or(wait.map(|w| w.explanation))
                .unwrap_or("No recorded reason")
                .to_owned(),
            orange,
        ),
    };
    let line = div()
        .text_size(px(12.))
        .line_height(px(15.))
        .line_clamp(2)
        .text_color(rgb(ink))
        .map(crate::hit!(message.clone()))
        .child(message.clone());
    match wait.and_then(|w| blocked_link(repo, ticket, w.cause)) {
        None => line,
        Some(target) => div().child(
            crate::kit::flat_button(t, "board-wait", &message, line)
                .hover(Styled::underline)
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    s.home_link(&target, cx);
                })),
        ),
    }
}

fn epic_badge(
    repo: &Repository,
    ticket: &Record,
    t: Theme,
    cx: &Context<Shell>,
) -> Option<Stateful<Div>> {
    let epic = parents(repo, ticket).next()?;
    let root = repo.root.clone();
    let id = epic.id.clone();
    let label = format!("Filter to {}", epic.title);
    Some(
        crate::kit::flat_button(
            t,
            "board-epic-badge",
            &label,
            div().ml_auto().child(Icon::Layers.draw(11., t.muted)),
        )
        .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(label.clone(), t)).into())
        .on_click(cx.listener(move |s, _, _, cx| {
            cx.stop_propagation();
            s.open_home_epic(root.clone(), id.clone(), cx);
        })),
    )
}

impl Shell {
    pub(crate) fn graph_owner_wait(&self, repo: &Repository, ticket: &Record) -> Option<String> {
        if ticket.column() != Column::Blocked {
            return None;
        }
        let wait = self.saved_card_wait(repo, ticket)?;
        matches!(
            wait.cause,
            Cause::Owner | Cause::Question { .. } | Cause::Step { .. } | Cause::Pull { .. }
        )
        .then(|| format!("You: {}", wait.explanation))
    }

    fn saved_card_wait<'a>(&'a self, repo: &'a Repository, ticket: &'a Record) -> Option<Wait<'a>> {
        saved_wait(
            ticket,
            self.status_blockers(repo, ticket).next(),
            self.status_asks(repo, ticket).next(),
        )
    }

    pub(super) fn board_card(
        &self,
        repo: &Repository,
        ticket: &Record,
        t: Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let key = Ticket {
            root: Some(repo.root.clone()),
            id: ticket.id.clone(),
        };
        let now = self.ticket_clock();
        let blocked = (ticket.column() == Column::Blocked).then(|| {
            let wait = self.saved_card_wait(repo, ticket);
            blocked_line(repo, ticket, wait, t, cx)
        });
        let gate_running = self
            .build_record(repo, ticket)
            .is_some_and(|record| record.pending_gate_at.is_some());
        let caption = metadata(
            ticket,
            gate_running,
            self.status_slot(repo, &ticket.id),
            now,
        );
        let face = stack()
            .group("card-number")
            .flex_none()
            .gap(px(2.))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.wash(t.foreground, 5)))
            .map(crate::hit!(format!("Board card {}", ticket.id)))
            .child(
                div()
                    .line_height(px(17.))
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(ticket.title.clone()),
            )
            .children(blocked)
            .child(self.board_card_meta(repo, ticket, caption, t, cx));
        let id = gpui::SharedString::from(format!("board:{}:{}", repo.root.display(), ticket.id));
        let label = format!("{} · {}", ticket.id, ticket.title);
        let previous_wait = ticket
            .previous_wait()
            .map(|wait| format!("Previous wait ({}): {}", wait.waits_on, wait.reason));
        let element = crate::kit::flat_button(t, id, &label, face)
            .when_some(previous_wait, |d, note| {
                d.tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(note.clone(), t)).into())
            })
            .hover(|d| d.bg(rgb(t.wash(t.foreground, 9))))
            .on_click(cx.listener(move |s, _, _, cx| {
                s.cancel_board_move(cx);
                s.home_ticket(&key, cx);
            }));
        self.board_card_input(element, self.move_card(repo, ticket), t, cx)
    }

    fn board_card_meta(
        &self,
        repo: &Repository,
        ticket: &Record,
        caption: Option<String>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let build = self
            .open_build
            .home_terminal(&ticket.id)
            .and_then(|term| self.home_build_action(&ticket.id, term, t, cx))
            .or_else(|| {
                self.build_action(&ticket.id, t, cx)
                    .map(crate::open_build::Action::into_element)
            });
        div()
            .flex()
            .gap(px(6.))
            .items_center()
            .text_size(px(11.))
            .line_height(px(15.))
            .text_color(rgb(t.muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .children(caption.map(|stage| div().min_w_0().truncate().child(stage)))
                    .child(
                        div()
                            .flex_none()
                            .whitespace_nowrap()
                            .child(ticket.id.clone()),
                    )
                    .when(ticket.priority < 2, |line| {
                        line.child(div().flex_none().child(format!("P{}", ticket.priority)))
                    }),
            )
            .children(build)
            .child(crate::number::beside_number(&ticket.id, t))
            .children(epic_badge(repo, ticket, t, cx))
    }
}
