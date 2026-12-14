use super::{Diagram, Shell, Theme, Viewport};
use crate::overview::{Item, Overview};
use docket_core::graph::EpicGroup;
use gpui::{Div, div, prelude::*, rgb};

impl Viewport {
    pub(crate) fn at_map() -> Self {
        Self {
            map: Overview::at_map(),
            ..Self::default()
        }
    }
    pub(crate) fn on_map(&self) -> bool {
        self.map.on_map()
    }
    pub(crate) fn board_epic(&self) -> Option<&str> {
        self.parked_epic.as_deref().filter(|_| !self.on_map())
    }
    pub(crate) fn map_keys(&self, content: Div, cx: &Context<Shell>) -> Div {
        content
            .when_some(self.batch.root.as_ref(), InteractiveElement::track_focus)
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, window, cx| {
                if e.keystroke.key == "escape" && !s.graph.on_map() && !s.divider.dragging() {
                    drop(s.epic_map(None, None));
                    cx.notify();
                } else if e.keystroke.key == "tab" {
                    if e.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    let g = &s.graph;
                    if s.screen.graph() {
                        g.map.reveal_tile(g.diagrams(), window, s.ticket_width());
                    } else {
                        g.map.reveal_tile(g.projects(), window, s.ticket_width());
                    }
                    cx.notify();
                }
            }))
    }
}

impl Shell {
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
            g.map.load(g.projects().len(), false);
        }
        let fit = g.map.navigate(filter, index)?;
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
            g.parked_epic = fit
                .and_then(|i| g.projects().get(i))
                .map(|p| p.id().to_owned());
            self.scroll.board = gpui::ScrollHandle::default();
        }
        if let Some(index) = fit {
            if !board {
                g.current = index;
                self.selected = g.diagram().map(|d| d.id.clone());
            }
            g.reset();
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
    fn content(&self, t: Theme) -> Div {
        let summary = self.summary;
        let mut heading = div().flex().items_center().gap_2();
        if summary.group == EpicGroup::Active {
            let opacity = std::time::Duration::from_millis(self.light)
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
        heading = heading.child(div().flex_1().min_w_0().child(self.title.clone()));
        if summary.group == EpicGroup::Finished {
            heading.child(
                div()
                    .text_color(rgb(t.muted))
                    .child(summary.total.to_string()),
            )
        } else {
            div().flex().flex_col().gap_1().child(heading).child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(format!("{}/{} done", summary.closed, summary.total))
                    .child(format!("{} ready", summary.ready))
                    .child(format!("{} Go", summary.go)),
            )
        }
    }
}
