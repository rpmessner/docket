//! In-flight work under the Board's No epic summary.

use super::{Event, Project, Shell, Theme};
use docket_core::{
    Repository, TicketType,
    graph::{self, State},
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Candidate<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub lane: State,
    pub parked: bool,
    pub owner: bool,
    pub review: bool,
}

struct Selection<'a> {
    visible: Vec<Candidate<'a>>,
    total: usize,
}

fn select<'a>(rows: impl IntoIterator<Item = Candidate<'a>>) -> Selection<'a> {
    let mut visible: Vec<_> = rows
        .into_iter()
        .filter(|r| {
            !r.parked
                && r.lane != State::Closed
                && (r.owner || r.lane == State::Building || r.review)
        })
        .collect();
    visible.sort_by_key(|r| (!r.owner, r.lane != State::Building));
    let total = visible.len();
    visible.truncate(3);
    Selection { visible, total }
}

impl Shell {
    pub(super) fn standalone_tiles(
        &self,
        repo: &Repository,
        project: &Project,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if project.id.is_some() {
            return None;
        }
        let model = self.model.as_ref()?;
        let root = &repo.root;
        let owners = owner_ids(
            model.questions.get(root).into_iter().flatten(),
            model.steps.get(root).into_iter().flatten(),
        );
        let reviews = self.pulls.ticket_reviews(root);
        let rows = repo
            .list(None, None)
            .into_iter()
            .filter(|ticket| {
                ticket.ticket_type != TicketType::Epic
                    && !ticket
                        .parent
                        .as_deref()
                        .and_then(|id| repo.get(id))
                        .is_some_and(|p| p.ticket_type == TicketType::Epic && !p.is_backlogged())
            })
            .map(|ticket| Candidate {
                id: &ticket.id,
                title: &ticket.title,
                lane: graph::state(repo, ticket, self.live.as_ref()),
                parked: ticket.is_backlogged(),
                owner: owners.contains(ticket.id.as_str())
                    || repo.owner_hold(&ticket.id, self.live.as_ref()).is_some(),
                review: reviews.contains_key(&ticket.id),
            });
        let path = root.clone();
        tiles(rows, t, cx, move |shell, id, cx| {
            if shell.target_project(&path) {
                if let Some(id) = id {
                    shell.activate(Event::Pick, Some(id.to_owned()), cx);
                } else {
                    shell.view_standalone(cx);
                }
            }
        })
    }
}

pub(crate) fn owner_ids<'a>(
    questions: impl Iterator<Item = &'a docket_core::question::Question>,
    steps: impl Iterator<Item = &'a docket_core::steps::OwnerStep>,
) -> BTreeSet<&'a str> {
    questions
        .filter(|q| crate::questions::waiting(q))
        .filter_map(|q| q.header.ticket.as_deref())
        .chain(
            steps
                .filter(|s| s.state == docket_core::steps::State::Open)
                .filter_map(|s| s.ticket.as_deref()),
        )
        .collect()
}

pub(crate) fn tiles<'a>(
    rows: impl IntoIterator<Item = Candidate<'a>>,
    t: Theme,
    cx: &Context<Shell>,
    open: impl Fn(&mut Shell, Option<&str>, &mut Context<Shell>) + Clone + 'static,
) -> Option<Div> {
    let Selection { visible, total } = select(rows);
    if total == 0 {
        return None;
    }
    let button = |id: Option<String>| {
        let name = format!("standalone-{}", id.as_deref().unwrap_or("all"));
        let click = open.clone();
        let press = open.clone();
        let key = id.clone();
        div()
            .map(crate::hit!(name.clone()))
            .id(SharedString::from(name))
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .focus(|style| style.bg(rgb(t.border)))
            .hover(|style| style.bg(rgb(t.border)))
            .on_key_down(cx.listener(move |shell, e: &gpui::KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") && !e.is_held {
                    press(shell, key.as_deref(), cx);
                    cx.stop_propagation();
                }
            }))
            .on_click(cx.listener(move |shell, _, _, cx| click(shell, id.as_deref(), cx)))
    };
    let mut names = div()
        .flex()
        .flex_col()
        .gap_2()
        .text_size(px(13.))
        .line_height(px(18.));
    for row in visible {
        let (label, color) = if row.owner {
            ("Needs you", t.needs_you)
        } else if row.lane == State::Building {
            ("Building", t.color(State::Building))
        } else {
            ("In review", t.color(State::Ready))
        };
        let number = t
            .ticket_id_cached(div().line_height(px(14.)), true)
            .child(row.id.to_owned());
        #[cfg(test)]
        let number = number.child(crate::input_tests::text_style_target(row.id.to_owned()));
        names = names.child(
            button(Some(row.id.to_owned()))
                .flex()
                .items_center()
                .bg(rgb(t.surface))
                .rounded(px(5.))
                .px(px(8.))
                .py_1()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(row.title.to_owned())
                        .child(number),
                )
                .child(
                    div()
                        .flex_none()
                        .w(px(85.))
                        .text_color(rgb(color))
                        .child(label),
                ),
        );
    }
    if total > 3 {
        names = names.child(
            button(None)
                .pl(px(8.))
                .text_color(rgb(t.accent))
                .child(format!("View all {total} in flight")),
        );
    }
    Some(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_selection() {
        let ready = Candidate {
            id: "a",
            title: "A",
            lane: State::Ready,
            parked: false,
            owner: false,
            review: false,
        };
        let done = Candidate {
            lane: State::Closed,
            review: true,
            ..ready
        };
        let building = Candidate {
            lane: State::Building,
            ..ready
        };
        let review = Candidate {
            review: true,
            ..ready
        };
        let owner = Candidate {
            owner: true,
            ..review
        };
        for rows in [
            vec![],
            vec![done],
            vec![
                ready,
                Candidate {
                    parked: true,
                    ..owner
                },
            ],
        ] {
            assert_eq!(select(rows).total, 0);
        }
        let two = select([ready, review, done, building]);
        assert_eq!(two.total, 2);
        assert_eq!(two.visible, [building, review]);
        let seven = select([review, building, review, owner, building, review, review]);
        assert_eq!(seven.total, 7);
        assert_eq!(seven.visible, [owner, building, building]);
    }
}
