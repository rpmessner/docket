mod card;
mod moves;

use super::work::parents;
use crate::{
    Shell,
    theme::{Icon, Theme},
};
use docket_core::{
    Repository, Ticket,
    column::Column,
    graph::State,
    slots::line::{QueueOrder, Slot},
};
use gpui::{Div, FocusHandle, FontWeight, ScrollHandle, Stateful, div, prelude::*, px, rgb};

pub(crate) const COLUMNS: [Column; 6] = [
    Column::Backlog,
    Column::Ready,
    Column::InProgress,
    Column::Review,
    Column::Blocked,
    Column::Done,
];

#[derive(Default)]
pub(super) struct Board {
    open_edge: Option<Column>,
    edge_focus: [Option<FocusHandle>; 6],
    scroll: [ScrollHandle; 6],
    epic_menu: bool,
    epic_scroll: ScrollHandle,
    keyboard: Option<moves::Keyboard>,
    reason: Option<moves::Reason>,
    pending: Option<(std::path::PathBuf, String)>,
    message: Option<(bool, String)>,
}

impl Board {
    pub(super) fn reset_scroll(&self) {
        for handle in &self.scroll {
            handle.set_offset(gpui::Point::default());
        }
    }

    pub(super) fn snapshot(&self) -> Self {
        Self {
            open_edge: self.open_edge,
            scroll: self.scroll.each_ref().map(super::snapshot_scroll),
            epic_menu: self.epic_menu,
            epic_scroll: super::snapshot_scroll(&self.epic_scroll),
            message: self.message.clone(),
            ..Self::default()
        }
    }
}

pub(crate) fn column_ink(column: Column, t: Theme) -> u32 {
    match column {
        Column::Backlog | Column::Done => t.muted,
        Column::Ready => t.identity,
        Column::InProgress => t.color(State::Ready),
        Column::Review => t.color(State::Building),
        Column::Blocked => t.color(State::Blocked),
    }
}

fn nonnegative_age(seconds: i64) -> Option<u64> {
    (seconds >= 0).then(|| seconds.unsigned_abs())
}

fn stack() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}

fn edge_label(column: Column, t: Theme) -> gpui::Svg {
    let label = column.label();
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="58"><text transform="translate(3 1) rotate(90)" font-family="Liberation Sans, Arial, sans-serif" font-size="12" font-weight="600">{label}</text></svg>"#
    );
    gpui::svg()
        .data(svg.as_bytes())
        .w(px(14.))
        .h(px(58.))
        .text_color(rgb(t.muted))
}

pub(crate) fn board_control(
    t: Theme,
    id: &'static str,
    label: String,
    ink: u32,
    chevron: bool,
) -> Stateful<Div> {
    let aria = label.clone();
    let face = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(4.))
        .h(px(27.))
        .px(px(8.))
        .max_w(px(210.))
        .rounded(px(5.))
        .border_1()
        .border_color(rgb(if ink == t.foreground {
            t.control_border()
        } else {
            ink
        }))
        .bg(rgb(t.wash(ink, 5)))
        .text_color(rgb(ink))
        .child(div().min_w_0().truncate().child(label))
        .when(chevron, |d| d.child(Icon::Down.draw(12., ink)));
    crate::kit::flat_button(t, id, &aria, face).hover(|d| d.bg(rgb(t.wash(ink, 12))))
}

impl Shell {
    pub(crate) fn board_pull_notice(
        &self,
        t: Theme,
        compact: bool,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        let scope = self.home_scope();
        let age = scope.iter().find_map(|root| {
            self.pulls
                .home_pull_outage(root)
                .map(|outage| outage.age)
                .or_else(|| self.home.landed.get(root)?.error.map(|_| None))
        })?;
        let label = "Pull details unavailable. Retry";
        let tip = age.and_then(nonnegative_age).map_or_else(
            || label.to_owned(),
            |age| {
                format!(
                    "{label}. Last read {} ago.",
                    crate::view::elapsed_label(age)
                )
            },
        );
        let button = if compact {
            crate::kit::flat_button(
                t,
                "board-pull-notice",
                label,
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(27.))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(t.needs_you))
                    .child(Icon::Refresh.draw(14., t.needs_you)),
            )
        } else {
            board_control(
                t,
                "board-pull-notice",
                "Pull details unavailable".into(),
                t.needs_you,
                false,
            )
        };
        Some(
            button
                .aria_label(label)
                .map(crate::hit!("Pull details unavailable"))
                .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(tip.clone(), t)).into())
                .on_click(cx.listener(|s, _, _, cx| {
                    let scope = s.home_scope();
                    s.home.landed.retain(|root, _| !scope.contains(root));
                    s.retry_home_pulls(&scope, cx);
                })),
        )
    }

    pub(crate) fn board_epic_control(&self, t: Theme, compact: bool, cx: &Context<Self>) -> Div {
        let label = self
            .home_epic()
            .map_or_else(|| "Epic: all".into(), |(_, e)| format!("Epic: {}", e.title));
        div()
            .relative()
            .flex_none()
            .child(
                board_control(t, "board-epic", label, t.foreground, true)
                    .when(compact, |button| button.max_w(px(132.)))
                    .map(crate::hit!("Epic filter"))
                    .aria_expanded(self.home.board.epic_menu)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.home.board.epic_menu = !s.home.board.epic_menu;
                        s.home.board.epic_scroll = ScrollHandle::new();
                        cx.notify();
                    })),
            )
            .children(self.epic_picker(t, cx))
    }

    pub(crate) fn dismiss_board_epics(&mut self, cx: &mut Context<Self>) -> bool {
        if !std::mem::take(&mut self.home.board.epic_menu) {
            return false;
        }
        cx.notify();
        true
    }

    fn epic_picker(&self, t: Theme, cx: &Context<Self>) -> Option<impl IntoElement> {
        if !self.home.board.epic_menu {
            return None;
        }
        let options = self.ticket_repos().into_iter().flat_map(|repo| {
            repo.list(None, Some("epic"))
                .into_iter()
                .map(move |e| (repo, e))
        });
        let all = crate::kit::secondary(
            t,
            "epic-all",
            "All tickets".into(),
            (self.home_epic().is_none()).into(),
        )
        .on_click(cx.listener(|s, _, _, cx| {
            s.dismiss_board_epics(cx);
            s.return_home_epic(cx);
        }));
        let menu = stack()
            .id("epic-filter-menu")
            .occlude()
            .absolute()
            .top_full()
            .mt_1()
            .right_0()
            .w(px(288.))
            .max_h(px(290.))
            .p(px(6.))
            .gap(px(4.))
            .overflow_y_scroll()
            .track_scroll(&self.home.board.epic_scroll)
            .rounded(px(6.))
            .shadow_lg()
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.chrome))
            .child(all)
            .children(options.map(|(repo, epic)| {
                let root = repo.root.clone();
                let id = epic.id.clone();
                let current = self
                    .home_epic()
                    .is_some_and(|(r, e)| r.root == root && e.id == id);
                crate::kit::secondary(
                    t,
                    gpui::SharedString::from(format!("{}/{id}", root.display())),
                    epic.title.clone(),
                    current.into(),
                )
                .justify_start()
                .overflow_hidden()
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.dismiss_board_epics(cx);
                    s.open_home_epic(root.clone(), id.clone(), cx);
                }))
            }));
        Some(gpui::deferred(menu))
    }

    pub(crate) fn board_view(&mut self, t: Theme, cx: &mut Context<Self>) -> Div {
        for (col, focus) in COLUMNS.into_iter().zip(&mut self.home.board.edge_focus) {
            if matches!(col, Column::Done | Column::Backlog) && focus.is_none() {
                *focus = Some(cx.focus_handle().tab_stop(true));
            }
        }
        let epic = self.home_epic();
        let project_order = self
            .model
            .as_ref()
            .map_or_default(crate::view::Picker::project_order);
        let mut cards = COLUMNS.map(|_| Vec::new());
        for repo in self.ticket_repos() {
            for ticket in repo
                .list(None, None)
                .into_iter()
                .filter(|ticket| ticket.on_board())
            {
                if epic.is_some_and(|(project, epic)| {
                    project.root != repo.root || !parents(repo, ticket).any(|p| p.id == epic.id)
                }) {
                    continue;
                }
                if let Some(index) = COLUMNS.iter().position(|&col| col == ticket.column())
                    && let Some(lane) = cards.get_mut(index)
                {
                    lane.push((repo, ticket));
                }
            }
        }
        if let Some(ready) = cards.get_mut(1) {
            ready.sort_by_cached_key(|(repo, ticket)| {
                let deck = match self.status_slot(repo, &ticket.id) {
                    Slot::Granted { .. } => QueueOrder::Starting,
                    Slot::Queued { place, .. } => QueueOrder::Queued { place },
                    Slot::None | Slot::Lapsed { .. } => QueueOrder::Unranked,
                };
                let project = project_order.iter().position(|root| *root == repo.root);
                (
                    deck,
                    ticket.priority,
                    project.unwrap_or(usize::MAX),
                    ticket.created.clone(),
                )
            });
        }
        let mut lanes = div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .gap(px(6.))
            .overflow_hidden();
        let scrolls = self
            .home
            .epic
            .as_ref()
            .filter(|_| epic.is_some())
            .map_or(&self.home.board.scroll, |epic| &epic.board_scroll);
        for (index, (((column, cards), scroll), focus)) in COLUMNS
            .into_iter()
            .zip(cards)
            .zip(scrolls)
            .zip(&self.home.board.edge_focus)
            .enumerate()
        {
            let lane = Lane {
                column,
                cards,
                scroll,
                focus: focus.as_ref(),
                index,
            };
            lanes = lanes.child(self.board_lane(lane, t, cx));
        }
        stack()
            .relative()
            .flex_1()
            .gap(px(5.))
            .on_key_down(crate::kit::tab_key)
            .children(epic.and_then(|(repo, epic)| self.home_epic_coordinator(repo, epic, t, cx)))
            .child(lanes)
            .children(self.board_feedback(t, cx))
    }

    fn board_lane(&self, lane: Lane<'_>, t: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let Lane {
            column,
            cards,
            scroll,
            focus,
            index,
        } = lane;
        let folded = matches!(column, Column::Backlog | Column::Done)
            && self.home.board.open_edge != Some(column);
        let count = cards.len();
        let panel = stack()
            .id(("board-column", index))
            .rounded(px(8.))
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .map(crate::hit!(format!("Column {} ({count})", column.label())))
            .map(crate::hit!(format!("Column {}", column.label())));
        let panel = if folded {
            fold_button(panel, column, count, focus, t, cx)
        } else {
            let head = column_heading(column, count, index, focus, t, cx);
            let body = stack()
                .id(("board-cards", index))
                .track_scroll(scroll)
                .flex_1()
                .overflow_y_scroll()
                .px(px(6.))
                .pb(px(6.))
                .gap(px(5.))
                .children(
                    cards
                        .into_iter()
                        .map(|(repo, ticket)| self.board_card(repo, ticket, t, cx)),
                );
            // Opening an edge adds a fifth full lane. Give the longest heading
            // room at compact widths where the other lanes can still share the rest.
            panel
                .flex_1()
                .when(
                    column == Column::InProgress
                        && self.home.board.open_edge.is_some()
                        && self.single_width() >= 600,
                    |panel| panel.min_w(px(126.)),
                )
                .child(head)
                .child(if count == 0 {
                    body.into_any_element()
                } else {
                    crate::scroll_cue::wrap(body, scroll, t.surface, t).into_any_element()
                })
        };
        self.board_drop_zone(panel, column, t, cx)
    }
}

struct Lane<'a> {
    column: Column,
    cards: Vec<(&'a Repository, &'a Ticket)>,
    scroll: &'a ScrollHandle,
    focus: Option<&'a FocusHandle>,
    index: usize,
}

fn fold_button(
    panel: Stateful<Div>,
    col: Column,
    count: usize,
    focus: Option<&FocusHandle>,
    t: Theme,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let face = panel
        .w(px(34.))
        .flex_none()
        .items_center()
        .gap(px(6.))
        .pt(px(8.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(count.to_string()),
        )
        .child(edge_label(col, t));
    let label = format!("Open {} ({count})", col.label());
    crate::kit::button_face(t, &label, face)
        .when_some(focus, InteractiveElement::track_focus)
        .hover(|d| d.bg(rgb(t.chrome)))
        .on_click(cx.listener(move |s, _, _, cx| {
            s.home.board.open_edge = Some(col);
            cx.notify();
        }))
}

fn column_heading(
    col: Column,
    count: usize,
    index: usize,
    focus: Option<&FocusHandle>,
    t: Theme,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    div()
        .id(("board-heading", index))
        .flex()
        .items_center()
        .flex_none()
        .h(px(30.))
        .gap(px(7.))
        .px(px(9.))
        .whitespace_nowrap()
        .overflow_hidden()
        .child(
            div()
                .size(px(7.))
                .flex_none()
                .rounded_full()
                .bg(rgb(column_ink(col, t))),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .child(col.label()),
        )
        .child(div().text_color(rgb(t.muted)).child(count.to_string()))
        .when_some(focus, |header, focus| {
            crate::kit::button_face(t, &format!("Fold {}", col.label()), header)
                .track_focus(focus)
                .on_click(cx.listener(|s, _, _, cx| {
                    s.home.board.open_edge = None;
                    cx.notify();
                }))
        })
}
