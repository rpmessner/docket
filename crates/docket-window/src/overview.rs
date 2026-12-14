//! One return position, filter and keyboard grid for both ticket maps.
use crate::{Shell, theme::Theme};
use docket_core::graph::EpicGroup;
use gpui::{Div, FocusHandle, ScrollHandle, div, prelude::*, rgb};
use std::collections::BTreeMap;

docket_fsm::machine! {
    states { Map, Focus }
    events { Open, Return, Filter }
    effects { Fit, Rewind }
    refusals { AlreadyHere }
    transitions {
        Map | Focus + Open => Focus / [Fit];
        Focus + Return => Map / [];
        Map | Focus + Filter => Map / [Rewind];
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
pub(crate) struct Overview {
    mode: Option<State>,
    filter: Option<EpicGroup>,
    scroll: ScrollHandle,
    requested: gpui::Pixels,
    tiles: BTreeMap<String, FocusHandle>,
}

pub(crate) trait Item {
    fn id(&self) -> &str;
    fn group(&self) -> EpicGroup;
    fn content(&self, t: Theme) -> Div;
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
    pub(crate) fn at_map() -> Self {
        Self {
            mode: Some(State::Map),
            ..Self::default()
        }
    }
    pub(crate) fn load(&mut self, count: usize, requested: bool) {
        if self.mode.is_none() && count > 0 {
            self.mode = Some(if requested || count <= 2 {
                State::Focus
            } else {
                State::Map
            });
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

    // Resolve the target before touching the reader or the stored position.
    pub(crate) fn navigate(
        &mut self,
        filter: Option<&str>,
        index: Option<usize>,
    ) -> Result<Option<usize>, String> {
        let mode = self.mode.ok_or("No epics to show.")?;
        let (event, group) = if index.is_some() {
            (Event::Open, self.filter)
        } else if let Some(name) = filter {
            let (_, group) = FILTERS
                .into_iter()
                .find(|(label, _)| label.eq_ignore_ascii_case(name))
                .ok_or("Unknown epic filter.")?;
            (Event::Filter, group)
        } else {
            (Event::Return, self.filter)
        };
        let next = step(mode, event).map_err(|_already| "Already on the epic map.")?;
        self.mode = Some(next.to);
        let mut fit = None;
        for effect in next.effects {
            match effect {
                Effect::Fit => fit = index,
                Effect::Rewind => {
                    self.filter = group;
                    self.requested = gpui::Pixels::default();
                    self.scroll.set_offset(gpui::Point::default());
                }
            }
        }
        Ok(fit)
    }
    fn groups<'a, I: Item>(
        &self,
        items: &'a [I],
    ) -> impl Iterator<Item = (&'static str, Vec<&'a I>)> {
        FILTERS.into_iter().filter_map(|(name, group)| {
            let group = group.filter(|g| self.includes(*g))?;
            let items: Vec<_> = items.iter().filter(|d| d.group() == group).collect();
            (!items.is_empty()).then_some((name, items))
        })
    }
    pub(crate) fn reveal_tile(&self, items: &[impl Item], window: &gpui::Window, width: u32) {
        let mut row = 0_usize;
        for (_, items) in self.groups(items) {
            row = row.saturating_add(1);
            for chunk in items.chunks(columns(width)) {
                if chunk
                    .iter()
                    .any(|d| self.tiles.get(d.id()).is_some_and(|h| h.is_focused(window)))
                {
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
                    drop(s.epic_map(Some(label), None));
                    cx.notify();
                },
            )));
        }
        row
    }
    pub(crate) fn tiles(
        &self,
        items: &[impl Item],
        width: u32,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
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
            .track_scroll(&self.scroll)
            .overflow_y_scroll();
        let mut groups = self.groups(items).peekable();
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
                    line = line.child(self.tile(*d, t, cx));
                }
                list = list.child(line);
            }
        }
        div().flex().flex_col().flex_1().min_h_0().child(list)
    }
    fn tile(&self, d: &impl Item, t: Theme, cx: &Context<Shell>) -> gpui::Stateful<Div> {
        let id = d.id().to_owned();
        let key = id.clone();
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
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .cursor_pointer()
            .text_sm()
            .map(crate::hit!(format!("tile-{id}")))
            .hover(|s| s.border_color(rgb(t.accent)))
            .when_some(self.tiles.get(&id), InteractiveElement::track_focus)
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
            }))
            .child(d.content(t))
    }
}

impl Theme {
    pub(crate) fn map_return(self, cx: &Context<Shell>) -> gpui::Stateful<Div> {
        self.button("epic-map-return", "Epic map".into(), false)
            .on_click(cx.listener(|s, _, _, cx| {
                drop(s.epic_map(None, None));
                cx.notify();
            }))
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
                match row.event {
                    Event::Open => assert_eq!(next.expect("focus").to, State::Focus),
                    Event::Return => assert_eq!(next.is_ok(), from == State::Focus),
                    Event::Filter => assert_eq!(next.expect("filter").to, State::Map),
                }
            }
        }
    }
}
