//! Decisions scrolls in whole tabs. Pixel scrolling would clip labels and counts.
use super::{
    Event as Nav, Shell, Theme,
    panes::{tab, tab_row},
};
use crate::menu::{Subject, mark};
use gpui::{AvailableSpace, Div, MouseButton, Pixels, Window, prelude::*, px, size};
use std::ops::Range;

// Answered never contributes a pending count, so its chevron needs no badge slot.
const EDGE: u32 = 40;
fn edge_width(hidden: &[Item]) -> u32 {
    match hidden {
        [] => 0,
        [item] if item.event.is_none() => 24,
        _ => EDGE,
    }
}

pub(super) struct Item {
    pub label: &'static str,
    pub event: Option<Nav>,
    pub active: bool,
    pub count: usize,
    pub unread: bool,
}
impl Item {
    fn button(&self, t: Theme, selected: bool) -> gpui::Stateful<Div> {
        if self.event.is_some() {
            super::panes::decision_tab(t, self.label, selected, self.count)
                .when(self.unread, |tab| {
                    tab.child(Theme::spot(t.identity).map(crate::hit!("Needs you unread")))
                })
        } else {
            tab(t, self.label, selected)
                .flex_none()
                // History shows the exact total as plain muted text, not an attention badge.
                .when(self.count > 0, |d| {
                    d.child(
                        gpui::div()
                            .map(crate::hit!(format!("{} count {}", self.label, self.count)))
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_color(gpui::rgb(t.muted))
                            .child(format!("({})", self.count)),
                    )
                })
        }
    }
}

// Keep the leading tab stable while dragging. Trade trailing padding
// for another whole tab only if that actually saves a scroll.
fn fit_tabs(widths: &mut Vec<(u32, u32)>, width: u32) -> bool {
    let saving = (Theme::TAB_PAD - Theme::SNUG_TAB_PAD) * 2;
    let mut compact = widths.clone();
    for (tab, _) in compact.iter_mut().skip(1) {
        *tab = tab.saturating_sub(saving);
    }
    let snug =
        (0..widths.len()).any(|start| end(&compact, start, width) > end(widths, start, width));
    if snug {
        *widths = compact;
    }
    snug
}

// Keep checking through the last tab: fitting it frees the right chevron.
// group() has two 4 px gutters. The tabs carry their own padding.
fn end(widths: &[(u32, u32)], start: usize, width: u32) -> usize {
    let mut used = 8_u32;
    if start > 0 {
        used = used.saturating_add(EDGE);
    }
    let mut end = start.saturating_add(1);
    for (i, &(w, reserve)) in widths.iter().enumerate().skip(start) {
        used = used.saturating_add(w);
        let next = i.saturating_add(1);
        if used.saturating_add(reserve) <= width {
            end = next;
        }
    }
    end
}

docket_fsm::machine! {
    states { Idle, Pressed, Dragging }
    events { Press, Swipe, Release }
    effects { Remember, Scroll }
    refusals { NoPress }
    transitions {
        Idle | Pressed | Dragging + Press => Pressed / [Remember];
        Pressed | Dragging + Swipe => Dragging / [Scroll, Remember];
        Idle | Pressed | Dragging + Release => Idle;
    }
    refuse { Idle + Swipe => NoPress; }
}

#[derive(Clone)]
pub(crate) struct Strip {
    first: usize,
    context: Option<(usize, usize, u32)>,
    state: State,
    origin: Pixels,
    wheel: Pixels,
}
impl Default for Strip {
    fn default() -> Self {
        Self {
            first: 0,
            context: None,
            state: State::Idle,
            origin: px(0.),
            wheel: px(0.),
        }
    }
}
impl Strip {
    fn visible(
        &mut self,
        widths: &[(u32, u32)],
        repo: usize,
        active: usize,
        width: u32,
    ) -> Range<usize> {
        let context = (repo, active, width);
        let reveal = self.context.replace(context) != Some(context);
        let last = (0..widths.len())
            .find(|&i| end(widths, i, width) == widths.len())
            .unwrap_or_default();
        self.first = self.first.min(last);
        if reveal {
            self.gesture(Event::Release, px(0.));
            self.wheel = px(0.);
            self.first = self.first.min(active);
            while self.first < last && end(widths, self.first, width) <= active {
                self.first = self.first.saturating_add(1);
            }
        }
        self.first..end(widths, self.first, width)
    }
    fn advance(&mut self, right: bool) {
        self.first = if right {
            self.first.saturating_add(1)
        } else {
            self.first.saturating_sub(1)
        };
    }
    fn gesture(&mut self, event: Event, x: Pixels) {
        let Ok(next) = step(self.state, event) else {
            return;
        };
        self.state = next.to;
        for effect in next.effects {
            match effect {
                Effect::Remember => self.origin = x,
                Effect::Scroll => self.advance(x < self.origin),
            }
        }
    }
}

fn edge_label(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=99 => Some(count.to_string()),
        _ => Some("99+".into()),
    }
}
fn edge(t: Theme, hidden: &[Item], right: bool, cx: &Context<Shell>) -> gpui::Stateful<Div> {
    let label = if right { "›" } else { "‹" };
    let active = hidden.iter().any(|item| item.active);
    let count = hidden
        .iter()
        .filter(|item| item.event.is_some())
        .fold(0usize, |sum, item| sum.saturating_add(item.count));
    tab(t, label, active)
        .w(Pixels::from(f64::from(edge_width(hidden))))
        .when(right, Styled::ml_auto)
        .text_size(px(18.))
        .line_height(px(20.))
        .px_0()
        .gap_0p5()
        .justify_center()
        .flex_none()
        .map(crate::hit!(format!("{label} active {active}")))
        .when_some(edge_label(count), |d, n| {
            d.child(
                t.dot(n)
                    .when(count > 99, |d| d.w(px(26.)))
                    .map(crate::hit!(format!("{label} pending {count}"))),
            )
        })
        .on_click(cx.listener(move |s: &mut Shell, _, _, cx| {
            if s.strip.state != State::Dragging {
                s.strip.advance(right);
                cx.notify();
            }
        }))
}

impl Shell {
    fn tab_range(
        &mut self,
        items: &[Item],
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> (usize, bool, Range<usize>) {
        let width = self.decision_width();
        let active = items
            .iter()
            .position(|item| item.active)
            .unwrap_or_default();
        let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let mut widths: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let mut button = item
                    .button(t, true)
                    .font_family(crate::theme::font(cx))
                    .into_any_element();
                let tab = u32::from(button.layout_as_root(space, w, cx).width.ceil());
                let hidden = items.get(i.saturating_add(1)..).unwrap_or_default();
                (tab, edge_width(hidden))
            })
            .collect();
        let snug = fit_tabs(&mut widths, width);
        let visible = self.strip.visible(&widths, self.repo, active, width);
        (active, snug, visible)
    }
    fn pick_decision_tab(
        &mut self,
        label: &str,
        event: Option<Nav>,
        far: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.strip.state == State::Dragging {
            return;
        }
        if far {
            if let Some(event) = event {
                self.far_decision(event, cx);
            }
        } else if label == "Needs you" {
            self.show_needs_you(w, cx);
        } else if label == "Inbox" {
            self.show_messages(cx);
        } else if label == "Results" {
            self.show_results(cx);
        } else if let Some(event) = event {
            self.navigate(event, cx);
        } else {
            self.show_answers(cx);
        }
    }
    pub(crate) fn decision_tabs(
        &mut self,
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let far = self.machines.selected.is_some();
        let reading = if far {
            self.machines.reading()
        } else {
            self.desk.layout.reading()
        };
        let items = self.decision_items();
        let (active, snug, visible) = self.tab_range(&items, t, w, cx);
        let mut tabs = tab_row(t).flex_nowrap().map(crate::hit!("Decision strip"));
        if let Some(hidden) = items.get(..visible.start).filter(|h| !h.is_empty()) {
            tabs = tabs.child(edge(t, hidden, false, cx));
        }
        for (i, item) in items
            .iter()
            .enumerate()
            .filter(|(i, _)| visible.contains(i))
        {
            let event = item.event;
            let label = item.label;
            let disabled = far && (matches!(label, "Inbox" | "Results") || event.is_none());
            let button = item
                .button(t, i == active && !reading)
                .when(snug && i != 0, |d| {
                    d.px(Pixels::from(f64::from(Theme::SNUG_TAB_PAD)))
                })
                .when(
                    !far && label != "Needs you" && (i != active || reading),
                    |d| d.child(mark(cx, Subject::Tab(item.label, event))),
                )
                .map(crate::hit!(format!("tab {} {}", item.label, item.count)));
            if disabled {
                let reason = format!("{} is not available from another machine yet.", item.label);
                tabs = tabs.child(button.cursor_default().opacity(0.5).tooltip(move |_, cx| {
                    cx.new(|_| crate::connection::Tip(reason.clone(), t)).into()
                }));
                continue;
            }
            let button = button.on_click(cx.listener(move |s, _, w, cx| {
                s.pick_decision_tab(label, event, far, w, cx);
            }));
            tabs = tabs.child(button);
        }
        if let Some(hidden) = items.get(visible.end..).filter(|h| !h.is_empty()) {
            tabs = tabs.child(edge(t, hidden, true, cx));
        }
        if visible.len() == items.len() {
            return tabs;
        }
        tabs.on_scroll(cx.listener(|s, e: &gpui::ScrollEvent, _, cx| {
            let delta = e.delta.pixel_delta(px(40.));
            let amount = if delta.x.abs() > delta.y.abs() {
                delta.x
            } else {
                delta.y
            };
            s.strip.wheel = [s.strip.wheel, amount].into_iter().sum();
            if s.strip.wheel.abs() >= px(20.) {
                s.strip.advance(s.strip.wheel < px(0.));
                s.strip.wheel = px(0.);
                cx.notify();
            }
            cx.stop_propagation();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|s, e: &gpui::MouseDownEvent, _, _| {
                s.strip.gesture(Event::Press, e.position.x);
            }),
        )
        .on_mouse_move(cx.listener(|s, e: &gpui::MouseMoveEvent, _, cx| {
            if s.strip.state != State::Idle
                && e.dragging()
                && u32::from(e.position.x).abs_diff(u32::from(s.strip.origin)) >= 32
            {
                s.strip.gesture(Event::Swipe, e.position.x);
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|s, _, _, _| s.strip.gesture(Event::Release, px(0.))),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|s, _, _, _| s.strip.gesture(Event::Release, px(0.))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_counts_cap_only_above_ninety_nine() {
        assert_eq!(edge_label(0), None);
        assert_eq!(edge_label(12).as_deref(), Some("12"));
        assert_eq!(edge_label(99).as_deref(), Some("99"));
        assert_eq!(edge_label(100).as_deref(), Some("99+"));
    }

    #[test]
    fn swiping_requires_a_press() {
        for row in TABLE {
            for &state in row.from {
                assert_eq!(
                    step(state, row.event).is_err(),
                    state == State::Idle && row.event == Event::Swipe
                );
            }
        }
    }
}
