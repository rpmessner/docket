use super::{Diagram, Shell, Status, Theme, Viewport, Work, stages::Counts};
mod links;
use crate::overview::{Effect, Event, Item, Overview, State};
use docket_core::{
    Repository,
    column::Column,
    graph::{self, EpicGroup},
};
use gpui::{Div, div, prelude::*, rgb};
use std::collections::BTreeMap;

// The map can hide the graph Escape will reopen.
pub(crate) struct MapPosition {
    map: Overview,
    current: Option<String>,
    parked: Option<String>,
}

impl Viewport {
    pub(crate) fn at_map() -> Self {
        Self {
            map: Overview::at_map(),
            ..Self::default()
        }
    }
    pub(crate) fn current_epic(&self) -> Option<String> {
        self.diagram().map(|d| d.id.clone())
    }
    pub(crate) fn on_map(&self) -> bool {
        self.map.on_map()
    }
    pub(crate) fn map_position(&self) -> MapPosition {
        MapPosition {
            map: self.map.snapshot(),
            current: self.current_epic(),
            parked: self.parked_epic.clone(),
        }
    }
    pub(crate) fn restore_map(&mut self, position: &MapPosition) {
        // The reader, if any, is restored separately. Don't depend on a tab reset.
        self.selected = None;
        self.map = position.map.snapshot();
        self.parked_epic.clone_from(&position.parked);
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
                    drop(s.graph_back());
                    cx.notify();
                } else if e.keystroke.key == "tab" && !s.desk.layout.reading() {
                    if e.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    let g = &s.graph;
                    if !s.all_projects() {
                        g.map.reveal_tile(g.diagrams(), window, s.ticket_width());
                    }
                    cx.notify();
                }
            }))
    }
}

pub(super) fn saved_summary(
    mut summary: graph::Summary,
    repo: &Repository,
    id: &str,
    columns: impl Iterator<Item = Column>,
) -> graph::Summary {
    summary.closed = 0;
    summary.total = 0;
    summary.ready = 0;
    summary.go = 0;
    let mut working = false;
    for column in columns {
        summary.total = summary.total.saturating_add(1);
        match column {
            Column::Done => summary.closed = summary.closed.saturating_add(1),
            Column::Ready => summary.ready = summary.ready.saturating_add(1),
            Column::InProgress | Column::Review => working = true,
            Column::Backlog | Column::Blocked => (),
        }
    }
    summary.blockers.retain(|blocker| {
        repo.get(&blocker.ticket)
            .is_none_or(|ticket| ticket.column() != Column::Done)
    });
    let epic = repo.get(id).map(docket_core::Ticket::column);
    summary.group = if epic == Some(Column::Done) {
        EpicGroup::Finished
    } else if summary.ready > 0
        || working
        || matches!(
            epic,
            Some(Column::Ready | Column::InProgress | Column::Review)
        )
    {
        EpicGroup::Active
    } else if !summary.blockers.is_empty() {
        EpicGroup::CrossBlocked
    } else {
        EpicGroup::Idle
    };
    summary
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
            let mut tiles = graph::dashboard::projects(repo, self.live.as_ref());
            if self.saved_columns_view() {
                let mut child_columns = BTreeMap::<&str, Vec<Column>>::new();
                for ticket in repo.list(None, None) {
                    if let Some(parent) = ticket.parent.as_deref() {
                        child_columns
                            .entry(parent)
                            .or_default()
                            .push(ticket.column());
                    }
                }
                for tile in &mut tiles {
                    if let Some(id) = tile.id.as_deref() {
                        tile.summary = saved_summary(
                            tile.summary.clone(),
                            repo,
                            id,
                            child_columns.get(id).into_iter().flatten().copied(),
                        );
                    }
                }
            }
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
                                    (if self.saved_columns_view() {
                                        graph_tile(
                                            &p.summary,
                                            p.id(),
                                            p.title.clone(),
                                            100,
                                            selected,
                                            t,
                                            repo.get(p.id()).map(docket_core::Ticket::column),
                                        )
                                    } else {
                                        p.content(t, None, selected)
                                    })
                                    .children(counts.get(p.id()).and_then(|c| c.row(p.id(), t))),
                                )
                                .when(!self.saved_columns_view(), |tile| {
                                    tile.children(self.finished_action(repo, p.id(), t, cx))
                                })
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
        if !self.screen.graph() || !self.finder_visible() {
            return Err("Open Graph first.".into());
        }
        let g = &mut self.graph;
        let index = epic
            .map(|id| {
                g.diagrams()
                    .iter()
                    .position(|d| d.id == id)
                    .ok_or("Unknown epic.")
            })
            .transpose()?;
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
        let width = self.ticket_width();
        self.begin_visit();
        let (mode, next) = self.graph.map.navigate(event, group)?;
        if self.screen.document() {
            self.transition(super::Nav::Close, None)?;
        }
        if self.screen == crate::State::GraphReading {
            self.transition(super::Nav::Close, None)?;
        }
        self.cancel_gesture();
        let g = &mut self.graph;
        g.dismiss_batch();
        g.playback = super::motion::Playback::default();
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
                    g.current = index;
                    self.selected = g.diagram().map(|d| d.id.clone());
                    g.open_epic_camera();
                }
            }
        }
        Ok(())
    }
}

impl Item for graph::dashboard::Project {
    fn id(&self) -> &str {
        self.id.as_deref().unwrap_or_default()
    }
    fn group(&self) -> EpicGroup {
        self.summary.group
    }
    fn content(&self, t: Theme, _: Option<Div>, selected: bool) -> Div {
        graph_tile(
            &self.summary,
            self.id(),
            self.title.clone(),
            100,
            selected,
            t,
            None,
        )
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
            self.saved_column,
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
    column: Option<Column>,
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
    heading = heading
        .child(
            div()
                .flex_1()
                .min_w_0()
                .map(crate::hit!(format!("tile title {id}")))
                .child(title),
        )
        .when_some(column, |heading, col| {
            heading.child(t.pill(crate::home::column_ink(col, t)).child(col.label()))
        });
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
        let mut counts = format!(
            "{}/{} done · {} ready",
            summary.closed, summary.total, summary.ready
        );
        if column.is_none() {
            use std::fmt::Write as _;
            let _format = write!(counts, " · {} approved", summary.go);
        }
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
