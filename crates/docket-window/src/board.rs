//! Keep the column headings outside the single scrolling stack of project rows.
use crate::theme::Icon;
use crate::{Event, Shell, list::mode, overview::Item, theme::Theme};
use docket_core::graph::{
    EpicGroup, State,
    dashboard::{Card, Dashboard, Row, Scope, project_board_with_waits, projects_with_waits},
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

// Not a legal ticket ID. Keep an unassigned focus distinct from the whole board.
pub(crate) const UNASSIGNED: &str = "@none";

pub(crate) use docket_core::graph::dashboard::{Project, projects};

impl Item for Project {
    fn id(&self) -> &str {
        self.id.as_deref().unwrap_or(UNASSIGNED)
    }
    fn group(&self) -> EpicGroup {
        self.summary.group
    }
    fn content(&self, t: Theme) -> Div {
        let total = self.summary.total;
        let done = self.summary.closed;
        let title = div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().flex_1().min_w_0().child(if self.id.is_none() {
                "No epic".to_owned()
            } else {
                self.title.clone()
            }));
        let number = div().flex_none().text_color(rgb(t.muted));
        if self.group() == EpicGroup::Finished {
            let count = if self.id.is_none() {
                format!("{total} closed")
            } else {
                total.to_string()
            };
            return title.child(number.child(count));
        }
        if self.counts == [0; 4] {
            return title.child(number.text_xs().child(format!("{done}/{total} closed")));
        }
        let mut lanes = div().grid().grid_cols(2).gap_1().text_xs();
        for ((state, label), count) in crate::list::COLUMNS
            .into_iter()
            .zip(["Blocked", "Ready", "Building", "Done"])
            .zip(self.counts)
        {
            if state == State::Closed && count != done {
                continue;
            }
            lanes = lanes.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .flex_none()
                            .size_2()
                            .rounded_full()
                            .bg(rgb(t.color(state))),
                    )
                    .child(format!("{label} {count}")),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(title.child(number.text_xs().child(format!("{done}/{total} done"))))
            .child(lanes)
    }
}

impl Shell {
    pub(crate) fn dashboard<'a>(&self, repo: &'a docket_core::Repository) -> Dashboard<'a> {
        let scope = self.graph.board_epic().map_or(Scope::All, |id| {
            Scope::Project((id != UNASSIGNED).then_some(id))
        });
        self.scoped_dashboard(repo, scope)
    }

    fn scoped_dashboard<'a>(
        &self,
        repo: &'a docket_core::Repository,
        scope: Scope<'_>,
    ) -> Dashboard<'a> {
        let mut board = project_board_with_waits(
            repo,
            self.board_claims(repo).as_ref(),
            scope,
            &self.slot_waits(repo),
        );
        let review: std::collections::BTreeSet<_> = repo.review_edges().map(|(_, id)| id).collect();
        let mut count = 0_usize;
        for row in &mut board.rows {
            for (header, cell) in board.headers.iter().zip(&mut row.cells) {
                for card in &mut cell.cards {
                    if header.state != State::Closed
                        && let Some(build) = self.terminals.get(&card.ticket.id)
                        && build.turn != docket_core::herdr::Turn::Building
                    {
                        let state = self.model.as_ref().map_or_else(
                            || docket_core::pickup::Pickup::from(build.turn),
                            |model| {
                                model
                                    // Show the stopped turn, not its next dispatch requirement.
                                    .pickup_with_design(
                                        &self.pulls,
                                        &repo.root,
                                        card.ticket,
                                        false,
                                        Some(build),
                                        None,
                                    )
                                    .state
                            },
                        );
                        let label = state.label();
                        card.detail.clone_from(&card.ticket.id);
                        card.compact = Some(if state == docket_core::pickup::Pickup::TurnEnded {
                            format!("{label} · awaiting coordinator")
                        } else {
                            label.into()
                        });
                    } else if review.contains(card.ticket.id.as_str()) {
                        card.detail = format!("{} · in review", card.ticket.id);
                        card.compact = Some("in review".into());
                        if header.state == State::Ready {
                            count = count.saturating_add(1);
                        }
                    }
                }
            }
        }
        let [_, ready, _, _] = &mut board.headers;
        if count > 0 {
            ready.title = if count == ready.count {
                "In review"
            } else {
                "Ready / in review"
            };
        }
        board
    }
    // Only the Board groups stopped claims with running builds. Preserve real waits.
    fn board_claims(
        &self,
        repo: &docket_core::Repository,
    ) -> Option<std::collections::BTreeSet<String>> {
        let mut claims = self.live.clone()?;
        for (id, build) in &self.terminals {
            if build.turn != docket_core::herdr::Turn::Building
                && let Some(ticket) = repo.get(id)
                && docket_core::graph::state(repo, ticket, self.live.as_ref()) == State::Ready
            {
                claims.insert(id.clone());
            }
        }
        Some(claims)
    }
    fn board_tiles(&self, repo: &docket_core::Repository) -> Vec<Project> {
        projects_with_waits(
            repo,
            self.board_claims(repo).as_ref(),
            &self.slot_waits(repo),
        )
    }
    pub(crate) fn board_view(
        &self,
        repo: &docket_core::Repository,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        if self.all_projects() && self.graph.board_epic().is_none() {
            return self.grouped_board(t, cx);
        }
        let map = &self.graph.map;
        let content = if self.graph.on_map() && !self.graph.projects().is_empty() {
            let projects = self.board_tiles(repo);
            div()
                .flex()
                .flex_col()
                .size_full()
                .child(map.map_bar(t, cx))
                .children(self.epic_message(repo, t, cx))
                .child(map.tiles(&projects, self.ticket_width(), t, cx, |p| {
                    self.finished_action(repo, p.id(), t, cx)
                }))
        } else {
            t.board(&self.dashboard(repo), repo, self, false, cx)
        };
        self.graph.map_keys(content, cx)
    }
    fn grouped_board(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut list = div()
            .id("all-boards")
            .size_full()
            .track_scroll(&self.scroll.board)
            .overflow_y_scroll()
            .px_4();
        let mut empty = true;
        let mut done = 0_usize;
        let mode = self.filters().board;
        for repo in self.ticket_repos() {
            let mut tiles = self.board_tiles(repo);
            let pages = tiles.iter().filter(|p| p.id.is_some()).count();
            let section = div().id(SharedString::from(repo.root.to_string_lossy().into_owned()));
            if pages >= 3 {
                for tile in &tiles {
                    let [_, _, _, closed] = tile.counts;
                    done = done.saturating_add(closed);
                }
                if !mode.visible(State::Ready) {
                    tiles.retain(|tile| tile.counts.first().is_some_and(|n| *n > 0));
                    if tiles.is_empty() {
                        continue;
                    }
                }
                list = list.child(
                    section
                        .child(Self::section(&repo.root, tiles.len(), t))
                        .children(self.epic_message(repo, t, cx))
                        .child(self.graph.map.group_tiles(
                            &tiles,
                            |p| {
                                div().child(p.content(t)).children(self.finished_action(
                                    repo,
                                    p.id(),
                                    t,
                                    cx,
                                ))
                            },
                            &repo.root,
                            self.ticket_width(),
                            t,
                            cx,
                        )),
                );
            } else {
                let board = self.scoped_dashboard(repo, Scope::All);
                let [blocked, _, _, closed] = &board.headers;
                done = done.saturating_add(closed.count);
                let count = board
                    .headers
                    .iter()
                    .map(|h| h.count)
                    .fold(0, usize::saturating_add);
                if count == 0 || (!mode.visible(State::Ready) && blocked.count == 0) {
                    continue;
                }
                list = list.child(
                    section
                        .child(Self::section(&repo.root, count, t))
                        .child(t.board(&board, repo, self, true, cx)),
                );
            }
            empty = false;
        }
        let content = div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .px_4()
                    .pb_2()
                    .child(t.board_heading(mode, done, false, cx)),
            )
            .child(list.when(empty, |d| d.child("No matching tickets.")));
        self.graph.map_keys(content, cx)
    }
}

const COLUMN_GAP: f32 = 12.;
const CARD_GAP: f32 = 8.;
const LINE_HEIGHT: f32 = 19.;
const STRIPE_WIDTH: f32 = 3.;

const BAR_MAX_FRACTION: f32 = 0.3;
const BAR_WIDTH: f32 = 160.;
const BAR_HEIGHT: f32 = 6.;

use crate::selection::Pane::Board;
fn columns() -> Div {
    div().flex().gap(px(COLUMN_GAP))
}

fn column() -> Div {
    div().flex().flex_1().min_w_0()
}

impl Theme {
    pub(super) fn color(self, state: State) -> u32 {
        let [building, ready, blocked] = self.colors;
        match state {
            State::Closed => self.closed,
            State::Building => building,
            State::Ready => ready,
            State::Blocked => blocked,
        }
    }

    pub(super) fn filter(self, label: &'static str, active: bool) -> gpui::Stateful<Div> {
        div()
            .id(label)
            .map(crate::hit!(label))
            .flex()
            .items_center()
            .text_size(px(11.5))
            .font_weight(gpui::FontWeight::MEDIUM)
            .h(px(22.))
            .px(px(7.))
            .rounded(px(6.))
            .text_color(rgb(if active { self.accent } else { self.muted }))
            .bg(rgb(if active {
                self.wash(self.accent, 14)
            } else {
                self.surface
            }))
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(|d| d.underline().border_color(rgb(self.accent)))
            .child(label)
    }
    fn board_heading(
        self,
        mode: mode::State,
        done: usize,
        has_projects: bool,
        cx: &Context<Shell>,
    ) -> Div {
        let blocked = !mode.visible(State::Ready);
        let shown = mode.visible(State::Closed);
        let mut bar = div()
            .flex()
            .items_center()
            .gap_2()
            .pt_1()
            .flex_wrap()
            .when(has_projects, |el| el.child(self.map_return(cx)))
            .child(div().flex_1())
            .when(!shown, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(rgb(self.muted))
                        .child(format!("Done {done}")),
                )
            });
        for (label, active, event) in [
            (
                if blocked { "All work" } else { "Blocked only" },
                blocked,
                mode::Event::Blocked,
            ),
            (
                if shown { "Hide Done" } else { "Show Done" },
                shown,
                mode::Event::Done,
            ),
        ] {
            bar = bar.child(
                self.filter(label, active)
                    .on_click(cx.listener(move |s, _, _, cx| s.board_filter(event, cx))),
            );
        }
        bar
    }
    fn cell(
        self,
        cell: &docket_core::graph::dashboard::Cell<'_>,
        epic: Option<&str>,
        state: State,
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let cards = column().flex_col().gap(px(CARD_GAP)).children(
            cell.cards
                .iter()
                .map(|card| self.card(card, state, repo, shell, cx)),
        );
        let hidden = cell.count.saturating_sub(cell.cards.len());
        if hidden == 0 {
            return cards.children(
                cell.note
                    .clone()
                    .map(|text| div().text_xs().text_color(rgb(self.muted)).child(text)),
            );
        }
        let epic = epic.map(str::to_owned);
        cards.child(
            div()
                .id(SharedString::from(format!("more-{state:?}-{epic:?}")))
                .text_xs()
                .py_1()
                .cursor_pointer()
                .underline()
                .text_color(rgb(self.accent))
                .hover(|d| d.text_color(rgb(self.foreground)))
                .map(crate::hit!("View all"))
                .child(format!("+{hidden} more · View all {}", cell.count))
                .on_click(cx.listener(move |s, _, _, cx| s.view_all(epic.as_deref(), state, cx))),
        )
    }
    fn lane_titles(self, board: &Dashboard<'_>, mode: mode::State, colors: [u32; 4]) -> Div {
        let mut headings = columns()
            .flex_none()
            .flex_wrap()
            .py_1()
            .text_xs()
            .text_color(rgb(self.muted));
        for (header, color) in board.headers.iter().zip(colors) {
            if !mode.visible(header.state) {
                continue;
            }
            #[cfg(test)]
            let label = format!("{} ({})", header.title, header.count);
            headings = headings.child(
                div()
                    .flex()
                    .map(crate::hit!(label.clone()))
                    .items_center()
                    .gap(px(7.))
                    .px(px(8.))
                    .h(px(26.))
                    .text_size(px(11.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(color))
                    .child(self.state_mark(header.state))
                    .child(header.title.to_string())
                    .child(
                        div()
                            .text_color(rgb(self.muted))
                            .child(header.count.to_string()),
                    ),
            );
        }
        headings
    }
    fn board(
        self,
        board: &Dashboard<'_>,
        repo: &docket_core::Repository,
        shell: &Shell,
        inline: bool,
        cx: &Context<Shell>,
    ) -> Div {
        let mode = shell.filters().board;
        let [blocked, _, _, done] = &board.headers;
        let scroll = &shell.scroll;
        let colors = board.headers.each_ref().map(|h| self.color(h.state));
        let headings = self.lane_titles(board, mode, colors);
        let mut rows = div()
            .id("projects")
            .when(!inline, |d| {
                d.track_scroll(&scroll.board)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
            })
            .pb_4();
        if !mode.visible(State::Ready) && blocked.count == 0 {
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_3()
                    .child("Nothing is blocked.")
                    .child(self.filter("Clear filters", false).on_click(
                        cx.listener(|s, _, _, cx| s.board_filter(mode::Event::Clear, cx)),
                    )),
            );
        } else if let Some(text) = board.empty {
            rows = rows.child(div().py_3().child(text));
        }
        for row in &board.rows {
            let mut cards = columns();
            if !mode.visible(State::Ready) && row.cells.first().is_none_or(|c| c.count == 0) {
                continue;
            }
            for (cell, header) in row.cells.iter().zip(&board.headers) {
                if header.count > 0 && mode.visible(header.state) {
                    cards =
                        cards.child(self.cell(cell, row.epic_id, header.state, repo, shell, cx));
                }
            }
            rows = rows.child(
                div()
                    .border_t_1()
                    .border_color(rgb(self.border))
                    .pb_3()
                    .child(
                        self.project(row, &repo.root, cx).when_some(
                            row.epic_id
                                .and_then(|id| shell.finished_action(repo, id, self, cx)),
                            |heading, action| heading.py_1().flex_wrap().child(action),
                        ),
                    )
                    .when(row.done != row.total || mode.visible(State::Closed), |d| {
                        d.child(cards)
                    }),
            );
        }
        if mode.visible(State::Ready)
            && let Some(text) = &board.finished
        {
            // Core appends the unassigned group last. Leave epic titles intact.
            let summary = text
                .rsplit_once("No project (")
                .filter(|(prefix, count)| {
                    (prefix.ends_with(" · ") || *prefix == "Finished projects: ")
                        && count
                            .strip_suffix(')')
                            .is_some_and(|n| n.parse::<usize>().is_ok())
                })
                .map_or_else(
                    || text.clone(),
                    |(prefix, count)| format!("{prefix}No epic ({count}"),
                );
            rows = rows.child(
                div()
                    .id("finished")
                    .when(!inline, |d| d.track_scroll(&scroll.finished))
                    .overflow_x_scroll()
                    .whitespace_nowrap()
                    .text_xs()
                    .text_color(rgb(self.muted))
                    .py_2()
                    .child(self.finished_numbers(summary, board, repo, shell)),
            );
        }
        div()
            .flex()
            .flex_col()
            .when(!inline, |d| {
                d.size_full().px_4().child(self.board_heading(
                    mode,
                    done.count,
                    !shell.graph.projects().is_empty(),
                    cx,
                ))
            })
            .children(shell.epic_message(repo, self, cx))
            .child(headings)
            .child(rows)
    }

    fn finished_numbers(
        self,
        summary: String,
        board: &Dashboard<'_>,
        repo: &docket_core::Repository,
        shell: &Shell,
    ) -> Div {
        // Closed lanes are omitted from Dashboard.rows. Resolve them from the same project's
        // counts and IDs, not by splitting titles (which may contain separators or repeat).
        let mut projects = shell.board_tiles(repo);
        projects.sort_by_key(|p| {
            p.id.as_ref()
                .and_then(|id| repo.get(id))
                .map(|ticket| ticket.created.clone())
        });
        let mut row = div().flex().gap_2().child("Finished projects:");
        let mut labels = Vec::new();
        for project in projects {
            let [0, 0, 0, count] = project.counts else {
                continue;
            };
            if count == 0
                || board
                    .rows
                    .iter()
                    .any(|lane| lane.epic_id == project.id.as_deref())
            {
                continue;
            }
            if !labels.is_empty() {
                row = row.child("·");
            }
            let title = if project.id.is_some() {
                project.title.as_str()
            } else {
                "No epic"
            };
            let label = format!("{title} ({count})");
            labels.push(label.clone());
            row = row.child(
                div()
                    .child(label)
                    .when_some(project.id, |d, id| crate::number::line(d, &id, self)),
            );
        }
        if format!("Finished projects: {}", labels.join(" · ")) == summary {
            row
        } else {
            div().child(summary)
        }
    }

    fn project(self, row: &Row<'_>, root: &std::path::Path, cx: &Context<Shell>) -> Div {
        let mut bar = div()
            .flex()
            .h(px(BAR_HEIGHT))
            .w(px(BAR_WIDTH))
            .max_w(gpui::relative(BAR_MAX_FRACTION))
            .rounded_full()
            .overflow_hidden();
        for (count, color, part) in [
            (row.done, self.closed, "done"),
            (row.total.saturating_sub(row.done), self.border, "remaining"),
        ] {
            bar = bar.child(
                div()
                    .h_full()
                    .flex_basis(px(0.))
                    .flex_grow(f32::from(u16::try_from(count).unwrap_or(u16::MAX)))
                    .map(crate::hit!(format!("progress {} {part}", row.title)))
                    .id(SharedString::from(format!(
                        "{}-{part}",
                        row.epic_id.unwrap_or(UNASSIGNED)
                    )))
                    .bg(rgb(color)),
            );
        }
        let name = if row.epic_id.is_none() {
            "No epic"
        } else {
            row.title
        };
        let title = div()
            .min_w_0()
            .truncate()
            .flex()
            .items_center()
            .gap_1()
            .child(Icon::Layers.draw(13., self.muted))
            .child(Board.plain(cx, name.to_owned()));
        let mut heading = columns().py_1().items_center();
        if let Some(id) = row.epic_id {
            let id = id.to_owned();
            let root = root.to_owned();
            heading = heading.child(
                title
                    .id(SharedString::from(id.clone()))
                    .map(|row| crate::number::reveal(row, &id, false, self))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(self.accent)))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        if shell.target_project(&root) {
                            shell.activate(Event::ShowGraph, Some(id.clone()), cx);
                        }
                    })),
            );
        } else {
            heading = heading.child(title);
        }
        heading.child(bar).child(
            div()
                .flex_none()
                .text_xs()
                .text_color(rgb(self.muted))
                .whitespace_nowrap()
                .child(row.progress.clone()),
        )
    }

    fn card(
        self,
        card: &Card<'_>,
        state: State,
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let color = self.color(state);
        let id = card.ticket.id.clone();
        let waiting = card.waiting;
        let stopped = card.ticket.status() != docket_core::Status::Closed
            && shell
                .terminals
                .get(&id)
                .is_some_and(|b| b.turn != docket_core::herdr::Turn::Building);
        let root = repo.root.clone();
        div()
            .id(SharedString::from(id.clone()))
            .map(crate::hit!(id.clone()))
            .child(crate::menu::mark(
                cx,
                crate::menu::Subject::Board(root.clone(), id.clone()),
            ))
            .when(
                card.compact
                    .as_ref()
                    .is_some_and(|label| !label.starts_with(&id)),
                |row| crate::number::reveal(row, &id, shell.ticket_id() == Some(&id), self),
            )
            .on_mouse_down(gpui::MouseButton::Left, Board.padding(cx))
            .rounded(px(7.))
            .text_size(px(13.))
            .bg(rgb(self.surface))
            .when(
                shell.ticket_id() == Some(&id) && !shell.selection.active(Board),
                |card| card.bg(rgb(self.border)).text_color(rgb(self.accent)),
            )
            .border_l(px(STRIPE_WIDTH))
            .border_color(rgb(color))
            .px_2()
            .py(px(6.))
            .cursor_pointer()
            .when(!shell.selection.active(Board), |card| {
                card.hover(|s| s.bg(rgb(self.border)))
            })
            .on_click(cx.listener(move |shell, _, _, cx| {
                if shell.target_project(&root) {
                    shell.activate(Event::Pick, Some(id.clone()), cx);
                }
            }))
            .child(
                div()
                    .truncate()
                    .line_height(px(LINE_HEIGHT))
                    .child(Board.plain(cx, card.ticket.title.clone())),
            )
            .when(
                !waiting
                    && !stopped
                    && docket_core::graph::stale_claim(card.ticket, shell.live.as_ref()),
                |card| {
                    card.child(
                        div()
                            .text_xs()
                            .line_height(px(LINE_HEIGHT))
                            .child(Board.plain(cx, "claimed, nothing running")),
                    )
                },
            )
            .when_some(card.compact.as_ref().filter(|_| stopped), |d, reason| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(rgb(self.muted))
                        .child(Board.plain(cx, reason.clone())),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(self.metadata(card, cx)))
                    .when(!waiting, |d| {
                        d.children(Shell::go_marker(repo, &card.ticket.id, self))
                    })
                    .children(shell.badge(repo, &card.ticket.id, self, cx))
                    .child(self.state_mark(state)),
            )
    }

    fn metadata(self, card: &Card<'_>, cx: &Context<Shell>) -> Div {
        let shell = cx.entity();
        let id = card.ticket.id.clone();
        let full = card.detail.clone();
        let compact = card.compact.clone();
        div()
            .text_size(px(11.5))
            .font_family(crate::theme::mono(cx))
            .line_height(px(LINE_HEIGHT))
            .text_color(rgb(self.muted))
            .child(
                gpui::container_query(move |size, window, cx| {
                    let style = window.text_style();
                    let font_size = style.font_size.to_pixels(window.rem_size());
                    let text = std::iter::once(full)
                        .chain(compact)
                        .find(|text| {
                            let run = style.to_run(text.len());
                            window
                                .text_system()
                                .layout_line(text.clone(), font_size, &[run], None)
                                .width
                                <= size.width
                        })
                        .unwrap_or(id);
                    div()
                        .w_full()
                        .truncate()
                        .map(crate::hit!(format!("board {text}")))
                        .child(shell.update(cx, |_, cx| Board.plain(cx, text)))
                })
                .h(px(LINE_HEIGHT)),
            )
    }
}
