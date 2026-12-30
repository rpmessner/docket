use super::{nonnegative_age, stack};
use crate::{
    Shell,
    home::{Link, Ticket, work::parents},
    theme::{Icon, Theme, WarningTone},
};
use docket_core::{
    Repository, Ticket as Record, TicketType,
    column::{Column, Move},
    graph::State,
    ticket_state::{self, Answer, Cause, Deck, Wait},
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

struct Caption {
    stage: Option<String>,
    progress: Option<String>,
}

fn metadata(repo: &Repository, ticket: &Record, status: Answer<'_>, now: Timestamp) -> Caption {
    let age = || {
        status
            .age_seconds(now)
            .and_then(nonnegative_age)
            .or_else(|| nonnegative_age(now.duration_since(ticket.column_move()?.at()).as_secs()))
            .map(crate::view::elapsed_label)
    };
    let detail = match ticket.column() {
        Column::Review => match status.reason {
            Some(ticket_state::TESTS_RUNNING) => Some(ticket_state::TESTS_RUNNING.into()),
            Some(stage)
                if status.state == Some(ticket_state::State::FinishingUp)
                    && stage != "Finishing up" =>
            {
                Some(stage.into())
            }
            _ => age(),
        },
        Column::Ready => match status.deck {
            Some(Deck::Starting) => Some("Starting".into()),
            Some(Deck::Queued { place: 1 }) => Some("Next".into()),
            Some(Deck::Queued { place }) => Some(ordinal(place)),
            Some(Deck::Unranked) | None => None,
        },
        Column::InProgress => age(),
        Column::Backlog | Column::Blocked | Column::Done => None,
    };
    let progress = (ticket.ticket_type == TicketType::Epic).then(|| {
        let (done, total) = repo
            .list(None, None)
            .into_iter()
            .filter(|child| child.parent.as_deref() == Some(&ticket.id))
            .fold((0_usize, 0_usize), |(done, total), child| {
                (
                    done.saturating_add(usize::from(child.column() == Column::Done)),
                    total.saturating_add(1),
                )
            });
        format!("{done}/{total} done")
    });
    Caption {
        stage: detail,
        progress,
    }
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
        let facts = self.ticket_facts(repo, ticket);
        let status = ticket_state::decide(&facts, now);
        let blocked = (ticket.column() == Column::Blocked)
            .then(|| blocked_line(repo, ticket, facts.wait.or(facts.blocker), t, cx));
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
            .child(self.board_card_meta(repo, ticket, metadata(repo, ticket, status, now), t, cx));
        let id = gpui::SharedString::from(format!("board:{}:{}", repo.root.display(), ticket.id));
        let label = format!("{} · {}", ticket.id, ticket.title);
        let element = crate::kit::flat_button(t, id, &label, face)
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
        caption: Caption,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let build = self
            .open_build
            .home_terminal(&ticket.id)
            .and_then(|term| self.home_build_action(&ticket.id, term, t, cx))
            .or_else(|| {
                self.build_action(&ticket.id, crate::open_build::Placement::Home, t, cx)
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
                    .children(
                        caption
                            .stage
                            .map(|stage| div().min_w_0().truncate().child(stage)),
                    )
                    .child(
                        div()
                            .flex_none()
                            .whitespace_nowrap()
                            .child(ticket.id.clone()),
                    )
                    .children(
                        caption
                            .progress
                            .map(|progress| div().min_w_0().truncate().child(progress)),
                    ),
            )
            .when(ticket.priority < 2, |line| {
                line.child(format!("P{}", ticket.priority))
            })
            .children(build)
            .child(crate::number::beside_number(&ticket.id, t))
            .children(epic_badge(repo, ticket, t, cx))
    }
}
