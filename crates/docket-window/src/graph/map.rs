use super::{Diagram, Shell, Theme, Viewport};
mod links;
use docket_core::graph::EpicGroup;
use gpui::{Div, FocusHandle, ScrollHandle, div, prelude::*, rgb};
use std::collections::BTreeMap;

docket_fsm::machine! {
    states { Map, Focus }
    events { Open, Return, Filter, FollowVisible, FollowHidden, BackMap, BackFocus }
    effects { Fit, Rewind, Save, Reveal, Restore, ClearLinks }
    refusals { AlreadyHere }
    transitions {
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

#[derive(Default)]
pub(super) struct Overview {
    mode: Option<State>,
    filter: Option<EpicGroup>,
    scroll: ScrollHandle,
    tiles: BTreeMap<String, FocusHandle>,
    expanded: Option<String>,
    highlight: Option<String>,
    history: Vec<links::Origin>,
}

fn columns(width: u32) -> usize {
    match width {
        0..=499 => 1,
        500..=749 => 2,
        750..=999 => 3,
        _ => 4,
    }
}

impl Overview {
    pub(super) fn load(&mut self, count: usize, requested: bool) {
        if self.mode.is_none() && count > 0 {
            self.mode = Some(if requested || count <= 2 {
                State::Focus
            } else {
                State::Map
            });
        }
    }
    pub(super) fn includes(&self, group: EpicGroup) -> bool {
        self.filter.is_none_or(|f| f == group)
    }
}

impl Viewport {
    pub(crate) fn at_map() -> Self {
        Self {
            map: Overview {
                mode: Some(State::Map),
                ..Overview::default()
            },
            ..Self::default()
        }
    }
    pub(crate) fn on_map(&self) -> bool {
        self.map.mode == Some(State::Map)
    }
    pub(crate) fn map_filter(&self) -> &'static str {
        FILTERS
            .into_iter()
            .find(|(_, group)| *group == self.map.filter)
            .map_or("All", |(name, _)| name)
    }
    pub(crate) fn map_offset(&self) -> f32 {
        self.map.scroll.offset().y.into()
    }
    fn groups(&self) -> impl Iterator<Item = (&'static str, Vec<&Diagram>)> {
        FILTERS.into_iter().filter_map(|(name, group)| {
            let group = group.filter(|g| self.map.includes(*g))?;
            let items: Vec<_> = self
                .diagrams()
                .iter()
                .filter(|d| d.summary.group == group)
                .collect();
            (!items.is_empty()).then_some((name, items))
        })
    }
    pub(super) fn reveal_tile(&self, window: &gpui::Window, width: u32) {
        self.scroll_to(width, |d| {
            self.map
                .tiles
                .get(&d.id)
                .is_some_and(|h| h.is_focused(window))
        });
    }
    fn scroll_to(&self, width: u32, matches: impl Fn(&Diagram) -> bool) {
        let mut row = 0_usize;
        for (_, items) in self.groups() {
            row = row.saturating_add(1);
            for chunk in items.chunks(columns(width)) {
                if chunk.iter().any(|d| matches(d)) {
                    self.map.scroll.scroll_to_item(row);
                    return;
                }
                row = row.saturating_add(1);
            }
        }
    }
    pub(super) fn prepare_tiles(&mut self, window: &mut gpui::Window, cx: &mut Context<Shell>) {
        if !self.on_map()
            && self.capture_motion.is_none()
            && self.map.tiles.values().any(|h| h.is_focused(window))
            && let Some(root) = &self.batch.root
        {
            root.focus(window, cx);
        }
        if self.on_map()
            && self.capture_motion.is_none()
            && let Some(Ok(diagrams)) = &self.diagrams
        {
            for d in diagrams {
                self.map
                    .tiles
                    .entry(d.id.clone())
                    .or_insert_with(|| cx.focus_handle().tab_stop(true));
            }
        }
    }
}

impl Shell {
    pub(crate) fn epic_map(
        &mut self,
        filter: Option<&str>,
        epic: Option<&str>,
    ) -> Result<(), String> {
        if !self.screen.graph() || !self.finder_visible() {
            return Err("Open Graph first.".into());
        }
        let g = &self.graph;
        let (event, index, group) = if let Some(id) = epic {
            let index = g
                .diagrams()
                .iter()
                .position(|d| d.id == id)
                .ok_or("Unknown epic.")?;
            (Event::Open, index, g.map.filter)
        } else if let Some(name) = filter {
            let (_, group) = FILTERS
                .into_iter()
                .find(|(label, _)| label.eq_ignore_ascii_case(name))
                .ok_or("Unknown epic filter.")?;
            (Event::Filter, g.current, group)
        } else {
            (Event::Return, g.current, g.map.filter)
        };
        self.move_graph(event, index, group, None)
    }

    fn move_graph(
        &mut self,
        event: Event,
        index: usize,
        group: Option<EpicGroup>,
        source: Option<&str>,
    ) -> Result<(), String> {
        let mode = self.graph.map.mode.ok_or("No epics to show.")?;
        let next = step(mode, event).map_err(|_already| "Already on the epic map.")?;
        let width = self.ticket_width();
        // The map control is also visible alongside a ticket or its document.
        // Validate first so a refused request leaves the reader untouched.
        if self.screen == crate::State::GraphDocument {
            self.transition(super::Nav::Close, None)?;
        }
        if self.screen == crate::State::GraphReading {
            self.transition(super::Nav::Close, None)?;
        }
        self.cancel_gesture();
        let g = &mut self.graph;
        g.dismiss_batch();
        g.playback = super::motion::Playback::default();
        g.map.mode = Some(next.to);
        for effect in next.effects {
            match effect {
                Effect::ClearLinks => {
                    g.map.history.clear();
                    g.map.highlight = None;
                }
                Effect::Save => {
                    g.save_origin(mode, source.ok_or("Missing source epic.")?);
                }
                Effect::Reveal => {
                    if let Some(d) = g.diagrams().get(index) {
                        g.scroll_to(width, |item| item.id == d.id);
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
                    g.reset();
                }
                Effect::Rewind => {
                    g.map.expanded = None;
                    g.map.filter = group;
                    g.map.scroll.set_offset(gpui::Point::default());
                }
            }
        }
        Ok(())
    }
}

impl Viewport {
    pub(super) fn map_bar(&self, t: Theme, cx: &Context<Shell>) -> Div {
        let mut row = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .text_sm()
            .px_4()
            .py_2()
            .flex_none();
        for (label, group) in FILTERS {
            row = row.child(
                t.filter(label, self.map.filter == group)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        drop(s.epic_map(Some(label), None));
                        cx.notify();
                    })),
            );
        }
        row
    }

    pub(super) fn tiles(&self, width: u32, t: Theme, cx: &Context<Shell>) -> Div {
        let columns = columns(width);
        let mut list = div()
            .id("epic-map")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .px_4()
            .pb_4()
            .track_scroll(&self.map.scroll)
            .overflow_y_scroll();
        let mut groups = self.groups().peekable();
        if groups.peek().is_none() {
            list = list.child("No matching epics. Choose All to see every epic.");
        }
        for (name, items) in groups {
            list = list.child(
                div()
                    .flex_none()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child(format!("{name} · {}", items.len())),
            );
            for chunk in items.chunks(columns) {
                let mut line = div()
                    .grid()
                    .grid_cols(u16::try_from(columns).unwrap_or(1))
                    .gap_2()
                    .flex_none();
                for d in chunk {
                    line = line.child(self.tile(d, t, cx));
                }
                list = list.child(line);
            }
        }
        div().flex().flex_col().flex_1().min_h_0().child(list)
    }

    fn tile(&self, d: &Diagram, t: Theme, cx: &Context<Shell>) -> impl IntoElement + use<> {
        let id = d.id.clone();
        let key = id.clone();
        let summary = &d.summary;
        let mut tile = div()
            .id(gpui::SharedString::from(id.clone()))
            .flex()
            .flex_col()
            .gap_1()
            .min_w_0()
            .px_3()
            .map(|el| {
                if summary.group == EpicGroup::Finished {
                    el.py_1()
                } else {
                    el.py_2()
                }
            })
            .rounded_md()
            .border_1()
            .border_color(rgb(if self.map.highlight.as_ref() == Some(&id) {
                t.accent
            } else {
                t.border
            }))
            .bg(rgb(t.surface))
            .cursor_pointer()
            .text_sm()
            .map(crate::hit!(format!("tile-{id}")))
            .hover(|s| s.border_color(rgb(t.accent)))
            .when_some(self.map.tiles.get(&id), InteractiveElement::track_focus)
            .focus(|s| s.border_color(rgb(t.accent)))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") && !e.is_held {
                    drop(s.epic_map(None, Some(&key)));
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |s, _, _, cx| {
                drop(s.epic_map(None, Some(&id)));
                cx.notify();
            }));
        let mut heading = div().flex().items_center().gap_2();
        if summary.group == EpicGroup::Active {
            let opacity = std::time::Duration::from_millis(d.light)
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
        heading = heading.child(div().flex_1().min_w_0().child(d.title.clone()));
        if summary.group == EpicGroup::Finished {
            tile = tile.child(
                heading.child(
                    div()
                        .text_color(rgb(t.muted))
                        .child(summary.total.to_string()),
                ),
            );
        } else {
            tile = tile.child(heading).child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(format!("{}/{} done", summary.closed, summary.total))
                    .child(format!("{} ready", summary.ready))
                    .child(format!("{} Go", summary.go)),
            );
        }
        tile.when_some(self.needs(d, t, cx), ParentElement::child)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_transitions() {
        for row in TABLE {
            for &from in row.from {
                let next = step(from, row.event);
                let (target, effects): (_, &[Effect]) = match row.event {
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
