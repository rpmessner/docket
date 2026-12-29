use super::{Diagram, Shell, Status, Theme, Viewport, Work, stages::Counts};
mod links;
use crate::overview::{Effect, Event, Item, Overview, State};
use docket_core::{
    Repository,
    graph::{self, EpicGroup},
};
use gpui::{Div, div, prelude::*, rgb};
use std::collections::BTreeMap;

// The map can hide the graph Escape will reopen. Board's No project
// tile also hides a real epic, which the next Graph click must resume.
pub(crate) struct MapPosition {
    map: Overview,
    current: Option<String>,
    parked: Option<String>,
    board_only: bool,
}

impl Viewport {
    pub(crate) fn at_map() -> Self {
        Self {
            map: Overview::at_map(),
            ..Self::default()
        }
    }
    pub(crate) fn reset_board(&mut self) {
        if self.board_has_map() {
            self.map = Overview::at_map();
            self.board_only = false;
        } else {
            *self = Self::at_map();
        }
    }
    pub(super) fn board_has_map(&self) -> bool {
        self.projects().iter().filter(|p| p.id.is_some()).count() >= 3
    }
    pub(crate) fn current_epic(&self) -> Option<String> {
        self.diagram().map(|d| d.id.clone())
    }
    pub(crate) fn on_map(&self) -> bool {
        self.map.on_map()
    }
    pub(crate) fn board_epic(&self) -> Option<&str> {
        if self.on_map() {
            None
        } else if self.board_only {
            Some(crate::board::UNASSIGNED)
        } else {
            self.parked_epic.as_deref()
        }
    }
    pub(crate) fn map_position(&self) -> MapPosition {
        MapPosition {
            map: self.map.snapshot(),
            current: self.current_epic(),
            parked: self.parked_epic.clone(),
            board_only: self.board_only,
        }
    }
    pub(crate) fn restore_map(&mut self, position: &MapPosition) {
        // The reader, if any, is restored separately. Don't depend on a tab reset.
        self.selected = None;
        self.map = position.map.snapshot();
        self.parked_epic.clone_from(&position.parked);
        self.board_only = position.board_only;
        if let Some(index) = self
            .diagrams()
            .iter()
            .position(|d| Some(&d.id) == position.current.as_ref())
        {
            self.current = index;
        }
    }
    pub(crate) fn map_keys(&self, content: Div, cx: &Context<Shell>) -> Div {
        content
            .when_some(self.batch.root.as_ref(), InteractiveElement::track_focus)
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, window, cx| {
                if s.screen.graph()
                    && e.keystroke.modifiers == gpui::Modifiers::default()
                    && let Some(event) = match e.keystroke.key.as_str() {
                        "left" => Some(super::Nav::Previous),
                        "right" => Some(super::Nav::Next),
                        _ => None,
                    }
                    && s.graph.available(event, None)
                {
                    drop(s.transition(event, None));
                    cx.notify();
                } else if e.keystroke.key == "escape"
                    && !s.desk.layout.reading()
                    && !s.divider.dragging()
                {
                    if s.screen.graph() {
                        drop(s.graph_back());
                    } else if s.cancel_epic_park(cx) {
                        cx.stop_propagation();
                        return;
                    } else if !s.graph.on_map() {
                        drop(s.epic_map(None, None));
                    }
                    cx.notify();
                } else if e.keystroke.key == "tab" && !s.desk.layout.reading() {
                    if e.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    let g = &s.graph;
                    if s.screen.graph() {
                        g.map.reveal_tile(g.diagrams(), window, s.ticket_width());
                    } else if g.on_map() && !s.all_projects() {
                        s.reveal_board_overview(window);
                    } else {
                        g.map.reveal_tile(g.projects(), window, s.ticket_width());
                    }
                    cx.notify();
                }
            }))
    }
}

impl Shell {
    pub(crate) fn open_tile(&mut self, root: Option<&std::path::Path>, id: &str) {
        if let Some(root) = root {
            if !self.all_projects() || !self.target_project(root) {
                return;
            }
            self.prepare();
        }
        drop(self.epic_map(None, Some(id)));
    }
    fn epic_stage_counts<'a>(&'a self, repo: &'a Repository) -> BTreeMap<&'a str, Counts<'a>> {
        let stages = self.model.as_ref().and_then(|m| m.stages.get(&repo.root));
        let mut counts = BTreeMap::<_, Counts<'_>>::new();
        for ticket in repo.list(None, None) {
            if let Some(parent) = ticket.parent.as_deref()
                && graph::state(repo, ticket, self.live.as_ref()) == Status::Building
            {
                counts
                    .entry(parent)
                    .or_default()
                    .add(stages.and_then(|s| s.get(&ticket.id)));
            }
        }
        counts
    }

    pub(crate) fn grouped_graph(&self, t: Theme, cx: &Context<Self>) -> Div {
        let map = &self.graph.map;
        let mut list = div()
            .id("grouped-graph")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&map.scroll)
            .px_4();
        let mut empty = true;
        for repo in self.ticket_repos() {
            let mut tiles = crate::board::projects(repo, self.live.as_ref());
            tiles.retain(|p| p.id.is_some() && map.includes(p.summary.group));
            if tiles.is_empty() {
                continue;
            }
            empty = false;
            let counts = self.epic_stage_counts(repo);
            list = list.child(
                div()
                    .id(gpui::SharedString::from(
                        repo.root.to_string_lossy().into_owned(),
                    ))
                    .child(Self::section(&repo.root, tiles.len(), t))
                    .children(self.epic_message(repo, t, cx))
                    .child(map.group_tiles(
                        &tiles,
                        |p, selected| {
                            div()
                                .child(
                                    graph_tile(
                                        &p.summary,
                                        p.id(),
                                        p.title.clone(),
                                        100,
                                        selected,
                                        t,
                                    )
                                    .children(counts.get(p.id()).and_then(|c| c.row(p.id(), t))),
                                )
                                .children(self.finished_action(repo, p.id(), t, cx))
                        },
                        &repo.root,
                        self.ticket_width(),
                        t,
                        cx,
                    )),
            );
        }
        self.graph.map_keys(
            div()
                .flex()
                .flex_col()
                .size_full()
                .child(
                    map.map_bar(t, cx)
                        .child(super::factory::toggle(false, t, cx)),
                )
                .child(crate::scroll_cue::wrap(
                    list.when(empty, |d| d.child("No matching epics.")),
                    &map.scroll,
                    t.background,
                    t,
                )),
            cx,
        )
    }
    pub(crate) fn epic_map(
        &mut self,
        filter: Option<&str>,
        epic: Option<&str>,
    ) -> Result<(), String> {
        let board = self.finder() == crate::State::Dashboard;
        if !(board || self.screen.graph()) || !self.finder_visible() {
            return Err("Open Board or Graph first.".into());
        }
        let g = &mut self.graph;
        let index = epic
            .map(|id| {
                if board {
                    g.projects().iter().position(|p| p.id() == id)
                } else {
                    g.diagrams().iter().position(|d| d.id == id)
                }
                .ok_or("Unknown epic.")
            })
            .transpose()?;
        if board {
            g.map.load(g.projects().len());
        }
        let (event, group) = g.map.request(filter, index.is_some())?;
        let index = index.unwrap_or(g.current);
        self.move_graph(event, index, group, None)
    }

    fn move_graph(
        &mut self,
        event: Event,
        index: usize,
        group: Option<EpicGroup>,
        source: Option<&str>,
    ) -> Result<(), String> {
        let board = self.finder() == crate::State::Dashboard;
        let width = self.ticket_width();
        self.begin_visit();
        let (mode, next) = self.graph.map.navigate(event, group)?;
        if self.screen.document() {
            self.transition(super::Nav::Close, None)?;
        }
        if matches!(
            self.screen,
            crate::State::GraphReading | crate::State::Reading
        ) {
            self.transition(super::Nav::Close, None)?;
        }
        self.cancel_gesture();
        let g = &mut self.graph;
        g.dismiss_batch();
        g.playback = super::motion::Playback::default();
        if board {
            g.board_only = false;
            if !g.board_has_map() {
                g.parked_epic = None;
            }
            self.scroll.board = gpui::ScrollHandle::default();
        }
        for effect in next.effects {
            match effect {
                Effect::ClearLinks | Effect::Rewind => (), // Applied by Overview.
                Effect::Save => g.save_origin(mode, source.ok_or("Missing source epic.")?),
                Effect::Reveal => {
                    if let Some(d) = g.diagrams().get(index) {
                        g.map.scroll_to(g.diagrams(), width, |item| item.id == d.id);
                        g.map.highlight = Some(d.id.clone());
                    }
                }
                Effect::Restore => {
                    g.restore_origin(index);
                    self.selected = g.diagram().map(|d| d.id.clone());
                }
                Effect::Fit => {
                    if board {
                        let id = g.projects().get(index).map(Item::id);
                        if id == Some(crate::board::UNASSIGNED) && g.board_has_map() {
                            // No project has no graph. Keep the last real epic and camera.
                            g.board_only = true;
                            continue;
                        }
                        g.parked_epic = id.map(str::to_owned);
                    } else {
                        g.current = index;
                        self.selected = g.diagram().map(|d| d.id.clone());
                    }
                    g.open_epic_camera();
                }
            }
        }
        Ok(())
    }
}

impl Item for Diagram {
    fn id(&self) -> &str {
        &self.id
    }
    fn group(&self) -> EpicGroup {
        self.summary.group
    }
    fn content(&self, t: Theme, _: Option<Div>, selected: bool) -> Div {
        let mut counts = Counts::default();
        for card in self
            .cards
            .iter()
            .filter(|c| c.state == Work(Status::Building))
        {
            counts.add(card.stage.as_ref());
        }
        graph_tile(
            &self.summary,
            &self.id,
            self.title.clone(),
            self.light,
            selected,
            t,
        )
        .children(counts.row(&self.id, t))
    }
}
fn graph_tile(
    summary: &graph::Summary,
    id: &str,
    title: String,
    light: u64,
    selected: bool,
    t: Theme,
) -> Div {
    let finished = summary.group == EpicGroup::Finished;
    let mut heading = div()
        .flex()
        .gap_2()
        .when(finished, Styled::items_start)
        .when(!finished, Styled::items_center);
    if summary.group == EpicGroup::Active {
        let opacity = std::time::Duration::from_millis(light)
            .div_duration_f32(std::time::Duration::from_millis(100));
        heading = heading.child(
            div()
                .flex_none()
                .size_2()
                .rounded_full()
                .bg(rgb(t.accent))
                .opacity(opacity),
        );
    }
    heading = heading.child(
        div()
            .flex_1()
            .min_w_0()
            .map(crate::hit!(format!("tile title {id}")))
            .child(title),
    );
    let id_row = div()
        .flex()
        .items_center()
        .gap_1()
        .text_xs()
        .child(t.ticket_id_cached(div(), true).child(id.to_owned()))
        .child(crate::number::tile_copy(id, selected, t));
    if finished {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                heading.child(
                    div()
                        .flex_none()
                        .text_color(rgb(t.muted))
                        .child(Theme::count_bracket(summary.total)),
                ),
            )
            .child(id_row)
    } else {
        let counts = format!(
            "{}/{} done · {} ready · {} approved",
            summary.closed, summary.total, summary.ready, summary.go
        );
        div().flex().flex_col().gap_1().child(heading).child(
            div()
                .flex()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap_x_2()
                .text_xs()
                .text_color(rgb(t.muted))
                .child(div().child(counts))
                .child(id_row),
        )
    }
}
