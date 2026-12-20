//! One return position, filter and keyboard grid for both ticket maps.
use crate::{Shell, theme::Theme};
use docket_core::graph::EpicGroup;
use gpui::{Div, FocusHandle, ScrollHandle, div, prelude::*, px, rgb};
use std::collections::BTreeMap;

docket_fsm::machine! {
    states { Map, Focus }
    events { GraphTab, BoardMap, BoardFocus, Open, Return, Filter, FollowVisible, FollowHidden, BackMap, BackFocus }
    effects { Fit, Rewind, Save, Reveal, Restore, ClearLinks }
    refusals { AlreadyHere }
    transitions {
        Map | Focus + GraphTab => Focus;
        Map | Focus + BoardMap => Map;
        Map | Focus + BoardFocus => Focus;
        Map | Focus + Open => Focus / [ClearLinks, Fit];
        Focus + Return => Map / [ClearLinks];
        Map | Focus + FollowVisible => Map / [Save, Reveal];
        Map | Focus + FollowHidden => Focus / [Save, Fit];
        Map | Focus + BackMap => Map / [Restore];
        Map | Focus + BackFocus => Focus / [Restore];
        Map | Focus + Filter => Map / [ClearLinks, Rewind];
    }
    refuse { Map + Return => AlreadyHere; }
}

const FILTERS: [(&str, Option<EpicGroup>); 5] = [
    ("All", None),
    ("Active", Some(EpicGroup::Active)),
    ("Cross-blocked", Some(EpicGroup::CrossBlocked)),
    ("Idle", Some(EpicGroup::Idle)),
    ("Finished", Some(EpicGroup::Finished)),
];

#[derive(Clone)]
pub(crate) struct Origin {
    pub mode: State,
    pub id: String,
    pub offset: gpui::Point<gpui::Pixels>,
    pub expanded: Option<String>,
    pub camera: Option<crate::graph::Camera>,
}

#[derive(Clone, Default)]
pub(crate) struct Overview {
    mode: Option<State>,
    board_mode: Option<State>,
    pub filter: Option<EpicGroup>,
    pub scroll: ScrollHandle,
    pub expanded: Option<String>,
    pub highlight: Option<String>,
    hovered: Option<String>,
    focused: Option<String>,
    pub history: Vec<Origin>,
    requested: gpui::Pixels,
    tiles: BTreeMap<String, FocusHandle>,
}

#[derive(Clone, Copy)]
pub(crate) enum TileSource<'a> {
    Local(Option<&'a std::path::Path>),
    Far(&'a str),
}

pub(crate) trait Item {
    const BOARD: bool = false;
    fn id(&self) -> &str;
    fn group(&self) -> EpicGroup;
    fn content(&self, t: Theme, badge: Option<Div>, selected: bool) -> Div;
}

// Pick in map order without changing the order of the arrow buttons.
pub(crate) fn first_epic(groups: impl ExactSizeIterator<Item = EpicGroup>) -> usize {
    if groups.len() < 3 {
        return 0;
    }
    groups
        .enumerate()
        .min_by_key(|(_, group)| FILTERS.iter().position(|(_, g)| *g == Some(*group)))
        .map_or(0, |(index, _)| index)
}

fn group_title(name: &str, items: &[&impl Item]) -> String {
    if items
        .first()
        .is_some_and(|d| d.id() == crate::board::UNASSIGNED)
    {
        name.to_owned()
    } else {
        format!("{name} {}", Theme::count_bracket(items.len()))
    }
}

fn columns(width: u32, board: bool) -> usize {
    if board {
        return 1;
    }
    match width {
        0..=599 => 1,
        600..=899 => 2,
        900..=1199 => 3,
        _ => 4,
    }
}

impl Overview {
    // Freeze the scroll position, not the live handle or rendered focus grid.
    pub(crate) fn snapshot(&self) -> Self {
        let scroll = ScrollHandle::default();
        scroll.set_offset(self.scroll.offset());
        Self {
            mode: self.mode,
            board_mode: self.board_mode,
            filter: self.filter,
            scroll,
            requested: self.requested,
            expanded: self.expanded.clone(),
            highlight: self.highlight.clone(),
            hovered: self.hovered.clone(),
            focused: self.focused.clone(),
            history: self.history.clone(),
            tiles: BTreeMap::new(),
        }
    }
    pub(crate) fn at_map() -> Self {
        Self {
            mode: Some(State::Map),
            ..Self::default()
        }
    }
    pub(crate) fn load(&mut self, count: usize) {
        if self.mode.is_none() && count > 0 {
            self.mode = Some(if count <= 2 { State::Focus } else { State::Map });
        }
    }
    pub(crate) fn load_graph(&mut self, count: usize) {
        if self.mode.is_none() {
            self.load(count);
            if count >= 3 {
                self.graph_tab();
            }
        }
    }
    pub(crate) fn graph_tab(&mut self) {
        self.board_mode = self.board_mode.or(self.mode);
        drop(self.navigate(Event::GraphTab, None));
    }
    pub(crate) fn leave_graph(&mut self) {
        if let Some(mode) = self.board_mode.take()
            && self.history.is_empty()
        {
            let event = match mode {
                State::Map => Event::BoardMap,
                State::Focus => Event::BoardFocus,
            };
            drop(self.navigate(event, None));
        }
    }
    pub(crate) fn includes(&self, group: EpicGroup) -> bool {
        self.filter.is_none_or(|f| f == group)
    }
    pub(crate) fn on_map(&self) -> bool {
        self.mode == Some(State::Map)
    }
    pub(crate) fn filter(&self) -> &'static str {
        FILTERS
            .into_iter()
            .find(|(_, group)| *group == self.filter)
            .map_or("All", |(name, _)| name)
    }
    // The two grids can have different heights. GPUI clamps at the bottom;
    // carry the requested position across that clamp until the owner scrolls.
    pub(crate) fn transfer_scroll(&mut self) {
        let mut offset = self.scroll.offset();
        if offset.y.abs() == self.scroll.max_offset().y && self.requested < offset.y {
            offset.y = self.requested;
            self.scroll.set_offset(offset);
        } else {
            self.requested = offset.y;
        }
    }
    pub(crate) fn offset(&self) -> f32 {
        self.scroll.offset().y.into()
    }

    pub(crate) fn request(
        &self,
        filter: Option<&str>,
        open: bool,
    ) -> Result<(Event, Option<EpicGroup>), String> {
        Ok(if open {
            (Event::Open, self.filter)
        } else if let Some(name) = filter {
            let (_, group) = FILTERS
                .into_iter()
                .find(|(label, _)| label.eq_ignore_ascii_case(name))
                .ok_or("Unknown epic filter.")?;
            (Event::Filter, group)
        } else {
            (Event::Return, self.filter)
        })
    }
    pub(crate) fn navigate(
        &mut self,
        event: Event,
        group: Option<EpicGroup>,
    ) -> Result<(State, Step), String> {
        let mode = self.mode.ok_or("No epics to show.")?;
        let next = step(mode, event).map_err(|_already| "Already on the epic map.")?;
        self.mode = Some(next.to);
        if next.effects.contains(&Effect::ClearLinks) {
            self.history.clear();
            self.highlight = None;
        }
        if next.effects.contains(&Effect::Rewind) {
            self.expanded = None;
            self.filter = group;
            self.requested = gpui::Pixels::default();
            self.scroll.set_offset(gpui::Point::default());
        }
        Ok((mode, next))
    }
    pub(crate) fn group_items<'a, I: Item>(
        &self,
        items: &'a [I],
        group: EpicGroup,
    ) -> impl DoubleEndedIterator<Item = (usize, &'a I)> {
        let included = self.includes(group);
        items.iter().enumerate().filter(move |(_, item)| {
            included && item.id() != crate::board::UNASSIGNED && item.group() == group
        })
    }
    fn groups<'a, I: Item>(
        &self,
        items: &'a [I],
    ) -> impl Iterator<Item = (&'static str, Vec<&'a I>)> {
        let epics = FILTERS.into_iter().filter_map(|(name, group)| {
            let items: Vec<_> = self
                .group_items(items, group?)
                .map(|(_, item)| item)
                .collect();
            (!items.is_empty()).then_some((name, items))
        });
        let outside = items
            .iter()
            .find(|d| d.id() == crate::board::UNASSIGNED)
            .filter(|d| self.includes(d.group()))
            .map(|d| ("Outside epics", vec![d]));
        epics.chain(outside)
    }
    pub(crate) fn tile_focused(&self, id: &str, window: &gpui::Window) -> bool {
        self.tiles.get(id).is_some_and(|h| h.is_focused(window))
    }
    pub(crate) fn reveal_tile(&self, items: &[impl Item], window: &gpui::Window, width: u32) {
        self.scroll_to(items, width, |d| self.tile_focused(d.id(), window));
    }
    pub(crate) fn scroll_to<I: Item>(&self, items: &[I], width: u32, matches: impl Fn(&I) -> bool) {
        let mut row = 0_usize;
        for (_, items) in self.groups(items) {
            row = row.saturating_add(1);
            for chunk in items.chunks(columns(width, I::BOARD)) {
                if chunk.iter().any(|d| matches(d)) {
                    self.scroll.scroll_to_item(row);
                    return;
                }
                row = row.saturating_add(1);
            }
        }
    }
    pub(crate) fn prepare_tiles(
        &mut self,
        items: &[impl Item],
        root: Option<&FocusHandle>,
        window: &mut gpui::Window,
        cx: &mut Context<Shell>,
    ) {
        self.focused = self
            .tiles
            .iter()
            .find(|(_, h)| h.is_focused(window))
            .map(|(id, _)| id.clone());
        if self.on_map() {
            for d in items {
                self.tiles
                    .entry(d.id().to_owned())
                    .or_insert_with(|| cx.focus_handle().tab_stop(true));
            }
        } else if self.tiles.values().any(|h| h.is_focused(window))
            && let Some(root) = root
        {
            root.focus(window, cx);
        }
    }
    pub(crate) fn map_bar(&self, t: Theme, cx: &Context<Shell>) -> Div {
        let mut row = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .text_sm()
            .px_4()
            .py_2()
            .flex_none();
        for (label, group) in FILTERS {
            row = row.child(t.filter(label, self.filter == group).on_click(cx.listener(
                move |s, _, _, cx| {
                    if s.machines.selected.is_some() {
                        s.machines.far_map(Some(label));
                    } else {
                        drop(s.epic_map(Some(label), None));
                    }
                    cx.notify();
                },
            )));
        }
        row
    }
    pub(crate) fn tiles<I: Item>(
        &self,
        items: &[I],
        source: TileSource<'_>,
        width: u32,
        t: Theme,
        cx: &Context<Shell>,
        extras: impl Fn(&I) -> (Option<Div>, Option<Div>, Option<Div>),
    ) -> Div {
        let columns = columns(width, I::BOARD);
        let mut list = self.map_list().gap_2();
        let mut groups = self.groups(items).peekable();
        if groups.peek().is_none() {
            list = list.child("No matching epics. Choose All to see every epic.");
        }
        for (name, items) in groups {
            let title = group_title(name, &items);
            let heading = if I::BOARD {
                crate::board::map_heading(name, title, t)
            } else {
                div().text_sm().text_color(rgb(t.muted)).child(title)
            };
            list = list.child(
                heading
                    .flex_none()
                    .map(crate::hit!(format!("map group {name}"))),
            );
            for chunk in items.chunks(columns) {
                let mut line = div()
                    .grid()
                    .grid_cols(u16::try_from(columns).unwrap_or(1))
                    .gap_2()
                    .flex_none();
                for d in chunk {
                    let (badge, links, below) = extras(d);
                    let summary = self
                        .tile(
                            *d,
                            source,
                            d.content(t, badge, self.selected(d.id())),
                            I::BOARD,
                            t,
                            cx,
                        )
                        .when_some(links, |tile, needs| tile.gap_1().child(needs));
                    line = line.child(summary).children(below);
                }
                list = list.child(line);
            }
        }
        self.map_viewport(list, t)
    }
    pub(crate) fn map_list(&self) -> gpui::Stateful<Div> {
        div()
            .id("epic-map")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .px_4()
            .pb_4()
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
    }
    pub(crate) fn map_viewport(&self, list: gpui::Stateful<Div>, t: Theme) -> Div {
        crate::scroll_cue::wrap(list, &self.scroll, t.background, t)
            .map(crate::hit!("overview viewport"))
    }
    pub(crate) fn group_tiles(
        &self,
        items: &[crate::board::Project],
        content: impl Fn(&crate::board::Project, bool) -> Div,
        root: &std::path::Path,
        width: u32,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        self.group_rows(
            items,
            |item, selected| (content(item, selected), None),
            TileSource::Local(Some(root)),
            Some(width),
            t,
            cx,
        )
    }
    // All projects uses Project summaries for both Graph's grid and Board's rows.
    pub(crate) fn group_rows(
        &self,
        items: &[crate::board::Project],
        content: impl Fn(&crate::board::Project, bool) -> (Div, Option<Div>),
        source: TileSource<'_>,
        graph_width: Option<u32>,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let mut grid = div().flex().flex_col().gap_2().py_2();
        let board = graph_width.is_none();
        let columns = columns(graph_width.unwrap_or_default(), board);
        for (label, group) in self.groups(items) {
            let heading = group_title(label, &group);
            grid = grid.child(if board {
                crate::board::map_heading(label, heading, t)
            } else {
                div().text_xs().text_color(rgb(t.muted)).child(heading)
            });
            for chunk in group.chunks(columns) {
                grid = grid.child(
                    div()
                        .grid()
                        .grid_cols(u16::try_from(columns).unwrap_or(1))
                        .gap_2()
                        .children(chunk.iter().map(|d| {
                            let (body, below) = content(d, self.selected(d.id()));
                            let mut tile = self.tile(*d, source, body, board, t, cx);
                            for blocker in &d.summary.blockers {
                                let prefix = blocker
                                    .repo
                                    .as_ref()
                                    .map_or_else(String::new, |name| format!("{name} · "));
                                tile = tile.child(div().text_xs().text_color(rgb(t.muted)).child(
                                    format!(
                                        "Needs {prefix}{}",
                                        blocker.epic_title.as_ref().unwrap_or(&blocker.ticket)
                                    ),
                                ));
                            }
                            if let Some(rows) = below {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(tile)
                                    .child(rows)
                                    .into_any_element()
                            } else {
                                tile.into_any_element()
                            }
                        })),
                );
            }
        }
        grid
    }
    // A card shows its copy control while it is highlighted, hovered or focused.
    pub(crate) fn selected(&self, id: &str) -> bool {
        [&self.highlight, &self.hovered, &self.focused]
            .iter()
            .any(|v| v.as_deref() == Some(id))
    }
    pub(crate) fn tile<I: Item>(
        &self,
        d: &I,
        source: TileSource<'_>,
        content: Div,
        board: bool,
        t: Theme,
        cx: &Context<Shell>,
    ) -> gpui::Stateful<Div> {
        let id = d.id().to_owned();
        let target = id.clone();
        let tracked = matches!(source, TileSource::Local(None));
        let (path, project) = match source {
            TileSource::Local(root) => (root.map(std::path::Path::to_owned), None),
            TileSource::Far(key) => (None, Some(key.to_owned())),
        };
        let far = project.is_some();
        let open = move |s: &mut Shell| {
            if let Some(key) = &project {
                s.machines.open_far_epic(key, &target);
            } else {
                s.open_tile(path.as_deref(), &target);
            }
        };
        let press = open.clone();
        let hover = id.clone();
        div()
            .id(gpui::SharedString::from(id.clone()))
            .flex()
            .flex_col()
            .min_w_0()
            .px_3()
            .map(|el| {
                if d.group() == EpicGroup::Finished {
                    el.py_1()
                } else {
                    el.py_2()
                }
            })
            .rounded_md()
            .border_1()
            .border_color(rgb(if self.highlight.as_ref() == Some(&id) {
                t.accent
            } else {
                t.border
            }))
            .bg(rgb(t.surface))
            .cursor_pointer()
            .text_sm()
            .when(board, |tile| {
                let finished = d.group() == EpicGroup::Finished;
                let bg = if finished { t.chrome } else { t.surface };
                tile.group("board-number")
                    .p(px(7.))
                    .rounded(px(5.))
                    .text_size(px(13.))
                    .line_height(px(18.))
                    .bg(rgb(bg))
                    .when(self.highlight.as_ref() != Some(&id), |tile| {
                        tile.border_color(rgb(bg))
                    })
            })
            .map(crate::hit!(format!("tile-{id}")))
            .hover(|s| s.border_color(rgb(t.accent)))
            .when(!tracked, |d| d.focusable().tab_stop(true))
            .when_some(
                self.tiles.get(&id).filter(|_| tracked),
                InteractiveElement::track_focus,
            )
            .focus(|s| s.border_color(rgb(t.accent)))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") && !e.is_held {
                    press(s);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |s, _, _, cx| {
                open(s);
                cx.notify();
            }))
            .child(content)
            .on_hover(cx.listener(move |s, over, _, cx| {
                if far {
                    return;
                }
                let current = &mut s.graph.map.hovered;
                if *over {
                    *current = Some(hover.clone());
                } else if current.as_ref() == Some(&hover) {
                    *current = None;
                }
                cx.notify();
            }))
            // Graph cards draw their own ID and copy control; the group reveals the copy icon.
            .when(!board, |tile| tile.group("ticket-number"))
    }
}

impl Theme {
    pub(crate) fn map_return(self, cx: &Context<Shell>) -> gpui::Stateful<Div> {
        self.button("epic-map-return", "Epic map".into(), false)
            .on_click(cx.listener(|s, _, _, cx| {
                if s.machines.selected.is_some() {
                    s.machines.far_map(None);
                } else {
                    drop(s.epic_map(None, None));
                }
                cx.notify();
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_reveal_follows_highlight_hover_and_focus() {
        let mut overview = Overview::default();
        assert!(!overview.selected("harb-1"));
        overview.highlight = Some("harb-1".into());
        assert!(overview.selected("harb-1"));
        assert!(!overview.selected("harb-2"));
        overview.highlight = None;
        overview.hovered = Some("harb-1".into());
        assert!(overview.selected("harb-1"));
        overview.hovered = None;
        overview.focused = Some("harb-1".into());
        assert!(overview.selected("harb-1"));
    }

    #[test]
    fn graph_first_uses_map_order_not_arrow_order() {
        use EpicGroup::{Active, CrossBlocked, Finished, Idle};
        assert_eq!(first_epic([Idle, Active].into_iter()), 0);
        assert_eq!(
            first_epic([Idle, CrossBlocked, Active, Active].into_iter()),
            2
        );
        assert_eq!(first_epic([Finished, Idle, CrossBlocked].into_iter()), 2);
        assert_eq!(first_epic([Finished; 3].into_iter()), 0);
    }

    #[test]
    fn graph_first_from_board_and_reselection() {
        let mut overview = Overview::default();
        overview.load(3);
        assert!(overview.on_map());
        overview.graph_tab();
        assert!(!overview.on_map());
        overview.graph_tab();
        assert!(!overview.on_map());
        overview.leave_graph();
        assert!(overview.on_map());
        overview.navigate(Event::Open, None).unwrap();
        overview.graph_tab();
        overview.navigate(Event::Return, None).unwrap();
        overview.leave_graph();
        assert!(!overview.on_map());

        let mut direct = Overview::default();
        direct.load_graph(3);
        assert!(!direct.on_map());
        direct.leave_graph();
        assert!(direct.on_map());
    }

    #[test]
    fn map_transitions() {
        for row in TABLE {
            for &from in row.from {
                let next = step(from, row.event);
                let (target, effects): (_, &[Effect]) = match row.event {
                    Event::GraphTab | Event::BoardFocus => (State::Focus, &[]),
                    Event::BoardMap => (State::Map, &[]),
                    Event::Open => (State::Focus, &[Effect::ClearLinks, Effect::Fit]),
                    Event::Return if from == State::Map => {
                        assert_eq!(next, Err(Refused::AlreadyHere));
                        continue;
                    }
                    Event::Return => (State::Map, &[Effect::ClearLinks]),
                    Event::Filter => (State::Map, &[Effect::ClearLinks, Effect::Rewind]),
                    Event::FollowVisible => (State::Map, &[Effect::Save, Effect::Reveal]),
                    Event::FollowHidden => (State::Focus, &[Effect::Save, Effect::Fit]),
                    Event::BackMap => (State::Map, &[Effect::Restore]),
                    Event::BackFocus => (State::Focus, &[Effect::Restore]),
                };
                let next = next.expect("transition");
                assert_eq!(next.to, target);
                assert_eq!(next.effects, effects);
            }
        }
    }
}
