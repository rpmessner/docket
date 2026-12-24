//! One scrolling board, with fixed headings aligned to the nonempty state lanes.
pub(crate) mod sections;
pub(crate) mod standalone;
use crate::{Event, Shell, list::mode, overview::Item, theme::Theme};
use crate::{display_state::Display, theme::Icon};
use docket_core::graph::{
    EpicGroup, State,
    dashboard::{
        BoardWaits, Card, Header, Lane, Scope, Unreadable, display_board, projects_with_waits,
    },
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

// Not a legal ticket ID. Keep an unassigned focus distinct from the whole board.
pub(crate) const UNASSIGNED: &str = "@none";

pub(crate) use docket_core::graph::dashboard::{Project, projects};

pub(crate) type Dashboard<'a> = docket_core::graph::dashboard::Dashboard<'a, 6>;

pub(crate) struct TicketBoard<'a> {
    pub lanes: Dashboard<'a>,
    pub handoffs: Vec<Card<'a>>,
}

type Row<'a> = docket_core::graph::dashboard::Row<'a, 6>;

fn visible_lane(header: &Header, mode: mode::State) -> bool {
    mode.visible(header.lane.state())
        && (header.count > 0
            || !matches!(header.lane, Lane::SlotWait | Lane::Tickets(State::Stalled)))
}

fn count_cell() -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(69.))
        .min_w_0()
        .truncate()
}

pub(super) fn map_heading(name: &str, title: String, t: Theme) -> Div {
    let row = div().text_size(px(13.)).line_height(px(18.));
    if name == "Finished" {
        return row.text_color(rgb(t.muted)).child(
            div()
                .map(crate::hit!("Board heading Finished"))
                .child(title),
        );
    }
    let label = title.replacen(" (", " epics (", 1);
    row.flex()
        .items_center()
        .pr_2()
        .gap_1()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .map(crate::hit!(format!("Board heading {name}")))
                .child(label),
        )
        .children(crate::list::COLUMNS.into_iter().map(|state| {
            count_cell()
                .gap(px(3.))
                .text_size(px(11.5))
                .text_color(rgb(t.color(state)))
                .child(t.state_mark_sized(state, 10.))
                .child(state.label())
        }))
}

impl Item for Project {
    const BOARD: bool = true;
    fn id(&self) -> &str {
        self.id.as_deref().unwrap_or(UNASSIGNED)
    }
    fn group(&self) -> EpicGroup {
        self.summary.group
    }
    fn content(&self, t: Theme, badge: Option<Div>, _selected: bool) -> Div {
        let row = div().flex().items_center().gap_1();
        let title = if self.id.is_none() {
            "No epic".to_owned()
        } else {
            self.title.clone()
        };
        let number = self.id.as_ref().map(|id| {
            div()
                .flex()
                .when(badge.is_some(), Styled::flex_wrap)
                .items_center()
                .gap_1()
                .min_w_0()
                .child(
                    t.ticket_id_cached(div().min_w_0().truncate(), true)
                        .child(id.clone()),
                )
                .map(crate::hit!(format!("Reveal number {id}")))
                .child(crate::number::beside_number(id, t))
                .children(badge)
        });
        if self.group() == EpicGroup::Finished {
            return row
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(title)
                        .map(crate::hit!(format!("title {}", self.id()))),
                )
                .children(number)
                .when(self.id.is_none(), |d| {
                    d.child(format!("{} closed", self.summary.closed))
                });
        }
        let row = row.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(title)
                .children(number),
        );
        if self.counts == [0; 4] {
            return row.child(div().text_xs().text_color(rgb(t.muted)).child(format!(
                "{}/{} closed",
                self.summary.closed, self.summary.total
            )));
        }
        row.children(
            crate::list::COLUMNS
                .into_iter()
                .zip(self.counts)
                .map(|(state, count)| {
                    let cell = count_cell().h(px(34.)).rounded(px(4.));
                    if state == State::Closed && count != self.summary.closed {
                        return cell;
                    }
                    let color = t.color(state);
                    cell.bg(rgb(if count == 0 {
                        t.inset_fill()
                    } else {
                        t.wash(color, 12)
                    }))
                    .map(crate::hit!(format!("{} {state:?} {count}", self.id())))
                    .text_color(rgb(if count == 0 { t.muted } else { color }))
                    .child(count.to_string())
                }),
        )
    }
}

impl Shell {
    pub(crate) fn dashboard<'a>(&self, repo: &'a docket_core::Repository) -> TicketBoard<'a> {
        let scope = self.graph.board_epic().map_or(Scope::All, |id| {
            Scope::Project((id != UNASSIGNED).then_some(id))
        });
        self.scoped_dashboard(repo, scope)
    }

    fn scoped_dashboard<'a>(
        &self,
        repo: &'a docket_core::Repository,
        scope: Scope<'_>,
    ) -> TicketBoard<'a> {
        let mut waits = self.board_waits(repo);
        waits.slots.retain(|id, _| !self.open_build.remote(id));
        let live = self.open_build.card_live(self.live.as_ref());
        let mut board = display_board(repo, live.as_deref(), scope, &waits);
        let review: std::collections::BTreeSet<_> = repo.review_edges().map(|(_, id)| id).collect();
        let mut handoffs = Vec::new();
        for row in &mut board.rows {
            let mut moved = Vec::new();
            for (header, cell) in board.headers.iter_mut().zip(&mut row.cells) {
                // Done keeps its capped list and uncapped count from Core.
                if header.lane.state() == State::Closed {
                    continue;
                }
                for mut card in std::mem::take(&mut cell.cards) {
                    let display =
                        if self.open_build.remote(&card.ticket.id) && card.unreadable.is_none() {
                            Display::Ticket(State::Building)
                        } else {
                            self.ticket_display(repo, card.ticket)
                        };
                    let next = match display {
                        Display::Handoff(_) => None,
                        Display::Ticket(State::Ready) => {
                            Some(match waits.slots.get(&card.ticket.id) {
                                Some(docket_core::capacity::SlotWait::LimitUnset) => {
                                    Lane::Tickets(State::Blocked)
                                }
                                Some(_) => Lane::SlotWait,
                                None => Lane::Tickets(State::Ready),
                            })
                        }
                        Display::Ticket(_) | Display::Unreadable(_) | Display::Stalled(_) => {
                            Some(Lane::Tickets(display.state()))
                        }
                    };
                    if matches!(display, Display::Stalled(_) | Display::Handoff(_)) {
                        if let Some(label) = display.reason() {
                            card.detail = format!("{} · {label}", card.ticket.id);
                            card.compact = None;
                        }
                    } else if review.contains(card.ticket.id.as_str())
                        && card.unreadable.is_none()
                        && !self.open_build.remote(&card.ticket.id)
                    {
                        card.detail = format!("{} · in review", card.ticket.id);
                        card.compact = Some("in review".into());
                    } else if next != Some(header.lane) && !card.waiting {
                        card.detail.clone_from(&card.ticket.id);
                        card.compact = None;
                    }
                    if next == Some(header.lane) {
                        cell.cards.push(card);
                    } else if let Some(lane) = next {
                        moved.push((lane, card));
                    } else {
                        handoffs.push(card);
                    }
                }
                header.count = header
                    .count
                    .saturating_sub(cell.count.saturating_sub(cell.cards.len()));
                cell.count = cell.cards.len();
            }
            for (lane, card) in moved {
                if let Some((header, cell)) = board
                    .headers
                    .iter_mut()
                    .zip(&mut row.cells)
                    .find(|(header, _)| header.lane == lane)
                {
                    header.count = header.count.saturating_add(1);
                    cell.count = cell.count.saturating_add(1);
                    cell.cards.push(card);
                }
            }
        }
        handoffs.sort_by(|a, b| {
            (a.ticket.priority, &a.ticket.id).cmp(&(b.ticket.priority, &b.ticket.id))
        });
        crate::results::label_board(self.checkout_questions(&repo.root), &mut board);
        TicketBoard {
            lanes: board,
            handoffs,
        }
    }

    // The epic map has no Stalled or handoff lane. Keep its assignment grouping.
    fn board_claims(
        &self,
        repo: &docket_core::Repository,
    ) -> Option<std::collections::BTreeSet<String>> {
        let mut claims = self.open_build.card_live(self.live.as_ref())?.into_owned();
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
    fn board_waits(&self, repo: &docket_core::Repository) -> BoardWaits {
        BoardWaits {
            slots: self.slot_waits(repo),
            unreadable_questions: self
                .model
                .iter()
                .flat_map(|m| m.partial_questions(&repo.root))
                .filter_map(|row| row.ticket.clone())
                .collect(),
        }
    }

    pub(super) fn unreadable_record(
        &self,
        repo: &docket_core::Repository,
        ticket: &docket_core::Ticket,
    ) -> Option<Unreadable> {
        let question = self.model.as_ref().is_some_and(|m| {
            m.partial_questions(&repo.root)
                .iter()
                .any(|row| row.ticket.as_ref() == Some(&ticket.id))
        });
        Unreadable::for_ticket(repo, ticket, question)
    }

    fn board_tiles(&self, repo: &docket_core::Repository) -> Vec<Project> {
        let mut projects = projects_with_waits(
            repo,
            self.board_claims(repo).as_ref(),
            &self.board_waits(repo),
        );
        projects.retain(|p| !repo.parked_epics().iter().any(|group| group.id == p.id()));
        projects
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
                .children(self.epic_park_feedback(&repo.root, t, cx))
                .children(self.epic_message(repo, t, cx))
                .child(self.board_overview(repo, &projects, t, cx))
        } else {
            let lanes = t.board(&self.dashboard(repo), repo, self, false, cx);
            if let Some(feedback) = self.epic_park_feedback(&repo.root, t, cx) {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(feedback)
                    .child(lanes)
            } else {
                lanes
            }
        };
        self.graph.map_keys(content, cx)
    }
    fn grouped_board(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut list = div()
            .id("all-boards")
            .flex_1()
            .min_h_0()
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
                        .children(self.epic_park_feedback(&repo.root, t, cx))
                        .children(self.epic_message(repo, t, cx))
                        .child(self.graph.map.group_rows(
                            &tiles,
                            |p, _| {
                                let body = div()
                                    .child(p.content(t, self.coverage_chip(repo, p.id(), t), false))
                                    .children(self.epic_park_trigger(repo, p.id(), t, cx))
                                    .children(self.finished_action(repo, p.id(), t, cx));
                                let inline = self.epic_park_inline(&repo.root, p.id(), t, cx);
                                let standalone = self.standalone_tiles(repo, p, t, cx);
                                let below = if inline.is_some() || standalone.is_some() {
                                    Some(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .children(inline)
                                            .children(standalone),
                                    )
                                } else {
                                    None
                                };
                                (body, below)
                            },
                            crate::overview::TileSource::Local(Some(&repo.root)),
                            None,
                            t,
                            cx,
                        )),
                );
            } else {
                let board = self.scoped_dashboard(repo, Scope::All);
                let [blocked, _, _, _, _, closed] = &board.lanes.headers;
                done = done.saturating_add(closed.count);
                let count = board
                    .lanes
                    .headers
                    .iter()
                    .map(|h| h.count)
                    .fold(board.handoffs.len(), usize::saturating_add);
                if count == 0 || (!mode.visible(State::Ready) && blocked.count == 0) {
                    continue;
                }
                list = list.child(
                    section
                        .child(Self::section(&repo.root, count, t))
                        .children(self.epic_park_feedback(&repo.root, t, cx))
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
            .child(crate::scroll_cue::wrap(
                list.when(empty, |d| d.child("No matching tickets.")),
                &self.scroll.board,
                t.background,
                t,
            ));
        self.graph.map_keys(content, cx)
    }
}

const COLUMN_GAP: f32 = 8.;
const CARD_GAP: f32 = 5.;
const LINE_HEIGHT: f32 = 18.;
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
    pub(super) fn filter(self, label: &'static str, active: bool) -> gpui::Stateful<Div> {
        crate::kit::control(
            self,
            label,
            label.into(),
            crate::kit::Kind::Secondary,
            self.accent,
            active.into(),
        )
        .tab_stop(false)
        .h(px(22.))
        .px(px(7.))
        .rounded(px(6.))
        .text_size(px(11.5))
        .when(!active, |d| d.text_color(rgb(self.muted)))
        .when(active, |d| d.border_color(rgb(self.accent)))
    }
    pub(crate) fn board_heading(
        self,
        mode: mode::State,
        done: usize,
        has_projects: bool,
        cx: &Context<Shell>,
    ) -> Div {
        let blocked = !mode.visible(State::Ready);
        let shown = mode.visible(State::Closed);
        div()
            .flex()
            .items_center()
            .gap_2()
            .pt_1()
            .flex_wrap()
            .when(has_projects, |el| el.child(self.map_return(cx)))
            .child(div().flex_1())
            .when(!shown, |d| {
                let count = Self::count_bracket(done);
                d.child(
                    div()
                        .text_xs()
                        .text_color(rgb(self.muted))
                        .map(crate::hit!(format!("Done count {count}")))
                        .child(format!("Done {count}")),
                )
            })
            .children(
                [
                    ("Blocked only", blocked, mode::Event::Blocked),
                    ("Show Done", shown, mode::Event::Done),
                ]
                .map(|(label, checked, event)| {
                    self.filter(label, checked)
                        .aria_toggled(if checked {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                        .child(div().w(px(12.)).when(checked, |slot| {
                            slot.map(crate::hit!(format!("{label} check")))
                                .child(Icon::Check.draw(12., self.accent))
                        }))
                        .on_click(cx.listener(move |s, _, _, cx| s.board_filter(event, cx)))
                }),
            )
    }
    fn cell(
        self,
        cell: &docket_core::graph::dashboard::Cell<'_>,
        epic: Option<&str>,
        lane: Lane,
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let cards = div().flex().flex_col().gap(px(CARD_GAP)).children(
            cell.cards
                .iter()
                .map(|card| self.card(card, Some(lane), repo, shell, cx)),
        );
        let hidden = cell.count.saturating_sub(cell.cards.len());
        if hidden == 0 {
            return cards;
        }
        let epic = epic.map(str::to_owned);
        let state = lane.state();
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
    pub(crate) fn lane_title(self, title: &'static str, count: usize, color: u32) -> Div {
        #[cfg(test)]
        let label = format!("{title} ({count})");
        let state = State::DISPLAY_ORDER
            .into_iter()
            .find(|s| s.label() == title);
        let heading = column()
            .map(crate::hit!(label))
            .items_center()
            .gap_1()
            .px_2()
            .text_color(rgb(color))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .when_some(state, |d, st| d.child(self.state_mark_sized(st, 12.)))
            .child(div().flex_1().min_w_0().child(title))
            .child(
                div()
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(rgb(self.muted))
                    .child(Self::count_bracket(count)),
            );
        if count == 0 {
            heading.text_size(px(11.5)).flex_none()
        } else {
            heading
                .min_h(px(29.))
                .rounded(px(5.))
                .bg(rgb(self.wash(color, 10)))
        }
    }
    fn lane_titles(self, headers: &[Header], mode: mode::State) -> Div {
        let mut headings = columns();
        let mut legend = columns();
        let single = headers
            .iter()
            .filter(|h| visible_lane(h, mode) && h.count > 0)
            .count()
            == 1;
        for header in headers.iter().filter(|h| visible_lane(h, mode)) {
            let color = match header.lane {
                Lane::Tickets(state) => self.color(state),
                Lane::SlotWait => self.muted,
            };
            let heading = self.lane_title(header.lane.title(), header.count, color);
            if header.count == 0 {
                legend = legend.child(heading);
            } else {
                headings = headings.child(heading);
            }
        }
        if single {
            return columns()
                .items_center()
                .flex_none()
                .pb(px(CARD_GAP))
                .child(headings.flex_1())
                .child(legend);
        }
        div()
            .flex()
            .flex_none()
            .flex_col()
            .pt_2()
            .pb(px(CARD_GAP))
            .child(legend)
            .child(headings)
    }
    pub(crate) fn empty_board(self, mode: mode::State, cx: &Context<Shell>) -> Div {
        let headers = crate::list::COLUMNS.map(|state| Header {
            lane: Lane::Tickets(state),
            count: 0,
        });
        Self::board_frame()
            .size_full()
            .px_4()
            .child(self.board_heading(mode, 0, false, cx))
            .child(self.lane_titles(&headers, mode))
            .children(self.board_notice(mode, 0, Some("No open work."), cx))
    }

    fn board_frame() -> Div {
        div()
            .flex()
            .flex_col()
            .text_size(px(13.))
            .line_height(px(LINE_HEIGHT))
    }

    fn board_notice(
        self,
        mode: mode::State,
        blocked: usize,
        empty: Option<&'static str>,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        if !mode.visible(State::Ready) && blocked == 0 {
            Some(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_3()
                    .child("Nothing is blocked.")
                    .child(self.filter("Clear filters", false).on_click(
                        cx.listener(|s, _, _, cx| s.board_filter(mode::Event::Clear, cx)),
                    )),
            )
        } else {
            empty.map(|text| div().map(crate::hit!(text)).py_3().child(text))
        }
    }

    fn board(
        self,
        ticket_board: &TicketBoard<'_>,
        repo: &docket_core::Repository,
        shell: &Shell,
        inline: bool,
        cx: &Context<Shell>,
    ) -> Div {
        let board = &ticket_board.lanes;
        let mode = shell.filters().board;
        let [blocked, _, _, _, _, done] = &board.headers;
        let scroll = &shell.scroll;
        let headings = self.lane_titles(&board.headers, mode);
        let mut rows = div()
            .id("projects")
            .when(!inline, |d| {
                d.track_scroll(&scroll.board)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
            })
            .pb_4();
        rows = rows.children(self.board_notice(mode, blocked.count, board.empty, cx));
        rows = rows.child(self.lanes(board, repo, shell, cx));
        if mode.visible(State::Ready) && !ticket_board.handoffs.is_empty() {
            rows = rows.child(self.handoff_shelf(&ticket_board.handoffs, repo, shell, cx));
        }
        let included = |row: &&Row<'_>| {
            mode.visible(State::Ready) || row.cells.first().is_some_and(|cell| cell.count > 0)
        };
        rows = rows.children(
            board
                .rows
                .iter()
                .filter(included)
                .filter(|r| r.done == r.total)
                .map(|row| self.finished_project(row, repo, shell, cx)),
        );
        if mode.visible(State::Ready) {
            rows = rows.children(self.finished_summary(board, repo, shell, inline));
        }
        let mut board_view = Self::board_frame()
            .when(!inline, |d| {
                d.size_full().px_4().child(self.board_heading(
                    mode,
                    done.count,
                    !shell.graph.projects().is_empty(),
                    cx,
                ))
            })
            .children(shell.epic_message(repo, self, cx));
        if let [row] = board.rows.as_slice()
            && row.done != row.total
            && included(&row)
        {
            board_view = board_view.child(self.project(row, repo, shell, cx));
        } else {
            rows = rows.children(
                board
                    .rows
                    .iter()
                    .filter(included)
                    .filter(|r| r.done != r.total)
                    .map(|row| self.project(row, repo, shell, cx)),
            );
        }
        let body = if inline {
            rows.into_any_element()
        } else {
            crate::scroll_cue::wrap(rows, &scroll.board, self.background, self)
                .map(crate::hit!("board viewport"))
                .into_any_element()
        };
        board_view.child(headings).child(body)
    }

    fn lanes(
        self,
        board: &Dashboard<'_>,
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let mode = shell.filters().board;
        let mut lanes = columns();
        for (index, header) in board.headers.iter().enumerate() {
            if header.count == 0 || !visible_lane(header, mode) {
                continue;
            }
            let mut lane = column().flex_col().gap(px(CARD_GAP));
            for row in &board.rows {
                if let Some(cell) = row.cells.get(index).filter(|cell| cell.count > 0) {
                    lane = lane.child(self.cell(cell, row.epic_id, header.lane, repo, shell, cx));
                }
            }
            lanes = lanes.child(lane);
        }
        lanes
    }

    fn handoff_shelf(
        self,
        handoffs: &[Card<'_>],
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let title = format!("Coordinator handoff ({})", handoffs.len());
        div()
            .mt_4()
            .p_2()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(self.border))
            .bg(rgb(self.chrome))
            .child(
                div()
                    .pb_2()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .map(crate::hit!(title.clone()))
                    .child(title),
            )
            .children(handoffs.chunks(3).map(|row| {
                columns().pb_1().children(row.iter().map(|card| {
                    column()
                        .flex_col()
                        .child(self.card(card, None, repo, shell, cx))
                }))
            }))
    }

    fn finished_project(
        self,
        row: &Row<'_>,
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        div()
            .bg(rgb(self.chrome))
            .px_2()
            .mt_2()
            .child(self.project(row, repo, shell, cx))
            .children(
                row.epic_id
                    .and_then(|id| shell.finished_action(repo, id, self, cx))
                    .map(Styled::pb_1),
            )
    }
    fn finished_summary(
        self,
        board: &Dashboard<'_>,
        repo: &docket_core::Repository,
        shell: &Shell,
        inline: bool,
    ) -> Option<gpui::Stateful<Div>> {
        let text = board.finished.as_ref()?;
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
        Some(
            div()
                .id("finished")
                .when(!inline, |d| d.track_scroll(&shell.scroll.finished))
                .overflow_x_scroll()
                .on_scroll(docket_platform::keep_horizontal_scroll)
                .whitespace_nowrap()
                .text_xs()
                .text_color(rgb(self.muted))
                .py_2()
                .child(self.finished_numbers(summary, board, repo, shell)),
        )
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
            row = row.child(div().child(label).when_some(project.id, |d, id| {
                crate::number::rail_line(d, &id, &id, self)
            }));
        }
        if format!("Finished projects: {}", labels.join(" · ")) == summary {
            row
        } else {
            div().child(summary)
        }
    }

    fn project(
        self,
        row: &Row<'_>,
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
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
            .flex_1()
            .flex()
            .items_center()
            .gap_1()
            .child(Icon::Layers.draw(14., self.identity))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(Board.plain(cx, name.to_owned())),
            );
        let mut heading = columns().py_1().items_center();
        if let Some(id) = row.epic_id {
            let id = id.to_owned();
            let root = repo.root.clone();
            heading = heading.child(
                title
                    .children(shell.coverage_chip(repo, &id, self))
                    .id(SharedString::from(id.clone()))
                    .map(|row| crate::number::rail_reveal(row, &id, self))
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

    fn card_number(
        self,
        card: &Card<'_>,
        state: Option<State>,
        compact: bool,
        cx: &Context<Shell>,
    ) -> Div {
        let approved = crate::go::wording(card.ticket).label.is_some();
        let id = &card.ticket.id;
        let show_copy = card
            .compact
            .as_ref()
            .is_some_and(|label| !label.starts_with(id));
        div()
            .flex()
            .items_center()
            .gap_1()
            .flex_wrap()
            .when_some(state, |row, state| {
                row.child(self.state_mark_sized(state, 12.))
            })
            .when(approved || !compact, |number| {
                number.child(div().flex().items_center().w(px(15.)).when(approved, |d| {
                    d.child(Icon::Approved.draw(15., self.color(State::Ready)))
                }))
            })
            .when(compact && show_copy, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(28.))
                        .child(crate::number::beside_number(id, self)),
                )
            })
            .child(
                self.ticket_id_style(div().min_w_0(), true, cx)
                    .child(Board.plain(cx, id.clone())),
            )
            .when(!compact && show_copy, |d| {
                d.child(crate::number::beside_number(id, self))
            })
    }

    fn card(
        self,
        card: &Card<'_>,
        lane: Option<Lane>,
        repo: &docket_core::Repository,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let state = lane.map(Lane::state);
        let color = state.map_or(self.muted, |st| self.color(st));
        let compact = shell.ticket_width() < 800;
        let id = card.ticket.id.clone();
        let root = repo.root.clone();
        let key_root = root.clone();
        let key_id = id.clone();
        let action = (state != Some(State::Closed) && card.unreadable.is_none())
            .then(|| shell.build_action(&id, crate::open_build::Placement::Board, self, cx))
            .flatten();
        let mark = state.filter(|s| *s != State::Building || !shell.open_build.ended(&id));
        let number = self
            .card_number(card, mark, compact, cx)
            .children(shell.badge(repo, &id, self, cx));
        let number = if let Some(action) = action {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .justify_between()
                .child(number)
                .child(action.into_element())
        } else {
            number
        };
        div()
            .id(SharedString::from(id.clone()))
            .map(crate::hit!(id.clone()))
            .child(crate::menu::mark(
                cx,
                crate::menu::Subject::Board(root.clone(), id.clone()),
            ))
            .group("board-number")
            .focusable()
            .tab_stop(true)
            .focus(|style| style.bg(rgb(self.border)))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space")
                    && !e.is_held
                    && s.target_project(&key_root)
                {
                    s.activate(Event::Pick, Some(key_id.clone()), cx);
                    cx.stop_propagation();
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, Board.padding(cx))
            .rounded(px(5.))
            .text_size(px(13.))
            .bg(rgb(self.surface))
            .when(
                shell.ticket_id() == Some(&id) && !shell.selection.active(Board),
                |card| card.bg(rgb(self.wash(self.accent, 15))),
            )
            .border_l(px(STRIPE_WIDTH))
            .border_color(rgb(color))
            .px_2()
            .py_1()
            .cursor_pointer()
            .when(!shell.selection.active(Board), |card| {
                card.hover(|s| s.bg(rgb(self.border)))
            })
            .on_click(cx.listener(move |shell, _, _, cx| {
                if shell.target_project(&root) {
                    shell.activate(Event::Pick, Some(id.clone()), cx);
                }
            }))
            .child(number)
            .child(Board.plain(cx, card.ticket.title.clone()))
            .children(
                self.card_status(card, lane, compact, cx)
                    .into_iter()
                    .flatten(),
            )
    }

    fn card_status(
        self,
        card: &Card<'_>,
        lane: Option<Lane>,
        compact: bool,
        cx: &Context<Shell>,
    ) -> [Option<Div>; 2] {
        let state = lane.map(Lane::state);
        let slot = lane == Some(Lane::SlotWait);
        let color = if slot || card.unreadable.is_some() {
            self.muted
        } else {
            state.map_or(self.muted, |st| self.color(st))
        };
        let detail = card
            .detail
            .split_once(" · ")
            .filter(|_| state != Some(State::Closed))
            .map(|(_, detail)| {
                let detail = if slot && compact { "Slot wait" } else { detail };
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(color))
                    .map(crate::hit!(format!("board {} · {detail}", card.ticket.id)))
                    .when(slot, |d| {
                        d.flex()
                            .items_center()
                            .gap_1()
                            .child(Icon::Layers.draw(11., color))
                    })
                    .child(Board.plain(cx, detail.to_owned()))
            });
        let warning = card.unreadable.map(|unreadable| {
            div().flex().mt_1().child(
                self.pill(self.needs_you)
                    .map(crate::hit!(format!(
                        "{} {}",
                        unreadable.label(),
                        card.ticket.id
                    )))
                    .child(unreadable.label()),
            )
        });
        [detail, warning]
    }
}
