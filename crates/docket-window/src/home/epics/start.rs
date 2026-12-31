use crate::{Shell, kit, model::Checkout, theme::Theme};
use docket_core::{
    Repository, Ticket,
    column::{Column, Move},
};
use gpui::{Div, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(super) const BUTTON_WIDTH: f32 = 160.;

#[derive(Clone, Default)]
pub(super) struct Start {
    pending: bool,
    pub(super) last_epic: Option<(PathBuf, String)>,
    // The file watcher can lag behind a successful save. Do not offer the same
    // version again, but do offer a card put back in Backlog with a newer move.
    saved: BTreeMap<PathBuf, BTreeMap<String, Option<Move>>>,
    pub(super) report: Option<Report>,
}

#[derive(Clone, Default)]
pub(super) struct Report {
    ready: usize,
    blocked: usize,
    failures: Vec<String>,
}

impl Start {
    pub(super) fn includes(&self, repo: &Repository, ticket: &Ticket) -> bool {
        ticket.column() == Column::Backlog
            && ticket.on_board()
            && ticket.schedulable()
            && !self
                .saved
                .get(&repo.root)
                .and_then(|moves| moves.get(&ticket.id))
                .is_some_and(|at| at.as_ref() == ticket.column_move())
    }

    pub(super) fn observe(&mut self, repos: &[Checkout]) {
        self.saved.retain(|root, moves| {
            let Some(repo) = repos
                .iter()
                .find(|repo| &repo.root == root)
                .and_then(Checkout::readable)
            else {
                return false;
            };
            moves.retain(|id, at| {
                repo.get(id)
                    .is_some_and(|ticket| at.as_ref() == ticket.column_move())
            });
            !moves.is_empty()
        });
    }

    pub(super) fn feedback(&self, t: Theme) -> Option<Div> {
        let (text, failures) = if self.pending {
            ("Moving tickets…".into(), &[][..])
        } else {
            let report = self.report.as_ref()?;
            (
                format!(
                    "{} moved to Ready, {} waiting on other tickets",
                    report.ready, report.blocked
                ),
                report.failures.as_slice(),
            )
        };
        Some(
            div()
                .flex_none()
                .border_t_1()
                .border_color(rgb(t.border))
                .px_2()
                .py_1()
                .child(
                    div()
                        .id("epic-start-status")
                        .role(gpui::Role::Status)
                        .map(crate::hit!(text.clone()))
                        .child(text),
                )
                .when(!failures.is_empty(), |panel| {
                    panel.child(
                        div()
                            .id("epic-start-errors")
                            .max_h(px(84.))
                            .overflow_y_scroll()
                            .text_color(rgb(super::super::board::column_ink(Column::Blocked, t)))
                            .children(failures.iter().map(|failure| {
                                div()
                                    .map(crate::hit!(failure.clone()))
                                    .child(failure.clone())
                            })),
                    )
                }),
        )
    }
}

impl Shell {
    pub(super) fn epic_start_button(
        &self,
        row: usize,
        repo: &Repository,
        epic: &Ticket,
        count: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let pending = self.home.picker.start.pending;
        let label = format!("Move all to Ready ({count})");
        let (root, id) = (repo.root.clone(), epic.id.clone());
        let state = if pending {
            kit::State::Disabled
        } else {
            kit::State::Rest
        };
        kit::secondary(t, ("start-epic", row), label.clone(), state)
            .flex_none()
            .w(px(BUTTON_WIDTH))
            .text_xs()
            .aria_label(format!("{label}: {}", epic.title))
            .when(!pending, |button| {
                button.on_click(cx.listener(move |s, _, w, cx| {
                    s.start_epic(&root, &id, w, cx);
                }))
            })
    }

    fn start_epic(&mut self, root: &Path, epic: &str, w: &mut Window, cx: &mut Context<Self>) {
        let start = &self.home.picker.start;
        if start.pending {
            return;
        }
        let Some(repo) = self
            .ticket_repos()
            .into_iter()
            .find(|repo| repo.root == root)
        else {
            return;
        };
        let Some(target) = repo
            .get(epic)
            .filter(|ticket| ticket.ticket_type == docket_core::TicketType::Epic)
        else {
            return;
        };
        let jobs: Vec<_> = repo
            .list(None, None)
            .into_iter()
            .filter(|ticket| {
                start.includes(repo, ticket)
                    && Self::epic_includes(Some((repo, target)), repo, ticket)
            })
            .map(|ticket| {
                (
                    ticket.id.clone(),
                    ticket.column_move().cloned(),
                    self.prepare_backlog_move(repo, ticket),
                )
            })
            .collect();
        if jobs.is_empty() {
            return;
        }
        if let Some(query) = self
            .home
            .picker
            .menu
            .as_ref()
            .and_then(|menu| menu.query.as_ref())
        {
            query.read(cx).focus.clone().focus(w, cx);
        }
        self.home.picker.start.pending = true;
        self.home.picker.start.last_epic = Some((root.to_owned(), epic.into()));
        self.home.picker.start.report = None;
        cx.notify();
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let (report, saved) = cx
                .background_spawn(async move {
                    let mut report = Report::default();
                    let mut saved = BTreeMap::new();
                    for (id, expected, save) in jobs {
                        match save() {
                            Ok(column) => {
                                if column == Column::Ready {
                                    report.ready = report.ready.saturating_add(1);
                                } else {
                                    report.blocked = report.blocked.saturating_add(1);
                                }
                                saved.insert(id, expected);
                            }
                            Err(error) => {
                                report.failures.push(format!("{id} did not move: {error}"));
                            }
                        }
                    }
                    (report, saved)
                })
                .await;
            drop(this.update(cx, |s, cx| {
                let showing = s.home.picker.menu.is_some()
                    && s.ticket_repos().iter().any(|repo| repo.root == root);
                let start = &mut s.home.picker.start;
                start.pending = false;
                start.saved.entry(root).or_default().extend(saved);
                if showing {
                    start.report = Some(report);
                }
                cx.notify();
            }));
        })
        .detach();
    }
}
