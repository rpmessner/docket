//! Selection endpoints are UTF-8 offsets in pane-local text blocks. Only the
//! current frame owns layouts; never hit-test an unpainted (e.g. measured) row.
use crate::Shell;
use gpui::{
    AnyElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollHandle, StyledText, TextLayout, TextRun, Window, prelude::*, rgb,
};
use std::{collections::BTreeMap, ops::Range};
fn distance(a: Pixels, b: Pixels) -> u32 {
    u32::from(a).abs_diff(u32::from(b))
}
fn dragged(origin: Point<Pixels>, p: Point<Pixels>) -> bool {
    distance(origin.x, p.x) > 4 || distance(origin.y, p.y) > 4
}
mod element;

docket_fsm::machine! {
    states { Idle, Pressed, Dragging, Selected }
    events { Press, Expand, Move, Release, Clear }
    effects { Reset, Extend, Primary }
    refusals { NoPress }
    transitions {
        Idle | Pressed | Dragging | Selected + Press => Pressed;
        Idle | Pressed | Dragging | Selected + Expand => Dragging;
        Pressed | Dragging + Move => Dragging / [Extend];
        Pressed + Release => Idle / [Reset];
        Dragging + Release => Selected / [Primary];
        Idle | Pressed | Dragging | Selected + Clear => Idle / [Reset];
    }
    refuse {
        Idle | Selected + Release => NoPress;
        Idle | Selected + Move => NoPress;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Pane {
    Reader,
    Title,
    Board,
    List,
    Answers,
    Go,
    Backlog,
    Status,
    Notices,
    PullCard,
    Pulls,
    Questions,
    Steps,
    Preview,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Edge {
    block: usize,
    byte: usize,
}
#[derive(Clone)]
struct Span {
    pane: Pane,
    anchor: Edge,
    head: Edge,
    origin: Point<Pixels>,
    pointer: Point<Pixels>,
    question: Option<String>,
}
impl Span {
    fn range(&self, pane: Pane, block: usize, text: &str) -> Option<Range<usize>> {
        let start = self.anchor.min(self.head);
        let end = self.anchor.max(self.head);
        if pane != self.pane || !(start.block..=end.block).contains(&block) {
            return None;
        }
        let from = if block == start.block { start.byte } else { 0 };
        let to = if block == end.block {
            end.byte
        } else {
            text.len()
        };
        text.get(from..to).map(|_| from..to)
    }
}
struct Block {
    // A wrapped step command keeps its original separators in the text.
    continuation: bool,
    text: gpui::SharedString,
    layout: TextLayout,
    hit: Option<gpui::HitboxId>,
}
impl Block {
    fn index(&self, p: Point<Pixels>) -> usize {
        let byte = self
            .layout
            .index_for_position(p)
            .unwrap_or_else(std::convert::identity);
        self.text.floor_char_boundary(byte.min(self.text.len()))
    }
}

pub(super) struct Selection {
    state: State,
    span: Option<Span>,
    click_origin: Option<Point<Pixels>>,
    color: u32,
    blocks: BTreeMap<Pane, BTreeMap<usize, Block>>,
}
impl Default for Selection {
    fn default() -> Self {
        Self {
            state: State::Idle,
            span: None,
            click_origin: None,
            color: 0,
            blocks: BTreeMap::default(),
        }
    }
}
impl Selection {
    #[cfg(test)]
    pub(super) fn list_layouts(&self) -> Vec<TextLayout> {
        self.pane_layouts(Pane::List)
    }
    #[cfg(test)]
    pub(super) fn pane_layouts(&self, pane: Pane) -> Vec<TextLayout> {
        self.blocks[&pane]
            .values()
            .map(|block| block.layout.clone())
            .collect()
    }

    pub(super) fn frame(&mut self, color: u32) {
        self.color = color;
        // The uniform list only constructs visible rows. Keep the previously
        // traversed rows for copying, but never hit-test last frame's layout.
        let keep = self.span.as_ref().map(|s| s.pane);
        self.blocks.retain(|pane, items| {
            if keep != Some(*pane) || !matches!(pane, Pane::List | Pane::Answers) {
                return false;
            }
            for block in items.values_mut() {
                block.hit = None;
            }
            true
        });
    }
    pub(super) fn snapshot(&self) -> Self {
        Self {
            state: self.state,
            span: self.span.clone(),
            ..Self::default()
        }
    }
    // GPUI can emit a click after dragging out of a button and back onto it.
    pub(super) fn is_click(&self, event: &gpui::ClickEvent) -> bool {
        match event {
            gpui::ClickEvent::Mouse(e) => {
                self.click_origin == Some(e.down.position)
                    && !dragged(e.down.position, e.up.position)
            }
            gpui::ClickEvent::Keyboard(_) | gpui::ClickEvent::Touch(_) => true,
        }
    }
    pub(super) fn active(&self, pane: Pane) -> bool {
        self.span
            .as_ref()
            .is_some_and(|s| s.pane == pane && s.anchor != s.head)
    }
    // The question card normally engages on press, before its child controls.
    // On static text, postpone the visit until we know this was a click.
    pub(super) fn defer_question(&mut self, id: &str) -> bool {
        let Some(span) = self.span.as_mut().filter(|s| s.pane == Pane::Questions) else {
            return false;
        };
        span.question = Some(id.to_owned());
        true
    }
    pub(super) fn clear(&mut self) {
        self.apply(Event::Clear);
    }
    fn apply(&mut self, event: Event) -> bool {
        let Ok(next) = step(self.state, event) else {
            return false;
        };
        self.state = next.to;
        for effect in next.effects {
            match effect {
                Effect::Reset => self.span = None,
                Effect::Extend => self.extend(),
                Effect::Primary => return true,
            }
        }
        false
    }
}
impl Pane {
    // A row's clickable padding has no text hitbox. Bubble only if no child
    // handled the press, and snap the anchor to the nearest text edge.
    pub(super) fn padding(
        self,
        cx: &Context<Shell>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
        cx.listener(move |shell, e: &MouseDownEvent, _, _| {
            let selection = &mut shell.selection;
            if selection.span.is_none()
                && let Some(anchor) = selection.nearest(self, e.position)
            {
                selection.span = Some(Span {
                    pane: self,
                    anchor,
                    head: anchor,
                    origin: e.position,
                    pointer: e.position,
                    question: None,
                });
                selection.apply(Event::Press);
            }
        })
    }
    pub(super) fn plain(
        self,
        cx: &Context<Shell>,
        text: impl Into<gpui::SharedString>,
    ) -> AnyElement {
        self.styled(cx, text.into(), None, std::convert::identity)
    }
    pub(super) fn styled<E: Element>(
        self,
        cx: &Context<Shell>,
        text: gpui::SharedString,
        runs: Option<Vec<TextRun>>,
        wrap: impl FnOnce(StyledText) -> E + 'static,
    ) -> AnyElement {
        self.at(cx, None, false, text, runs, wrap)
    }
    pub(super) fn command_part(
        cx: &Context<Shell>,
        text: String,
        continuation: bool,
    ) -> AnyElement {
        Self::Steps.at(
            cx,
            None,
            continuation,
            text.into(),
            None,
            std::convert::identity,
        )
    }
    pub(super) fn list_cell(self, cx: &Context<Shell>, index: usize, text: String) -> AnyElement {
        self.at(
            cx,
            Some(index),
            false,
            text.into(),
            None,
            std::convert::identity,
        )
    }
    pub(super) fn list_cell_runs(
        self,
        cx: &Context<Shell>,
        index: usize,
        text: String,
        runs: Vec<TextRun>,
    ) -> AnyElement {
        self.at(
            cx,
            Some(index),
            false,
            text.into(),
            Some(runs),
            std::convert::identity,
        )
    }
    fn at<E: Element>(
        self,
        cx: &Context<Shell>,
        order: Option<usize>,
        continuation: bool,
        text: gpui::SharedString,
        runs: Option<Vec<TextRun>>,
        wrap: impl FnOnce(StyledText) -> E + 'static,
    ) -> AnyElement {
        let shell = cx.entity();
        let pane = self;
        element::Deferred(Box::new(move |cx| {
            shell.update(cx, |s, cx| {
                let selection = &mut s.selection;
                let items = selection.blocks.entry(pane).or_default();
                let index = order.unwrap_or(items.len());
                let range = selection
                    .span
                    .as_ref()
                    .and_then(|s| s.range(pane, index, &text))
                    .filter(|r| !r.is_empty());
                let mut styled = StyledText::new(text.clone());
                if let Some(runs) = runs {
                    styled = styled.with_runs(match range {
                        Some(range) => highlight(runs, range, selection.color),
                        None => runs,
                    });
                } else if let Some(range) = range {
                    styled = styled.with_highlights([(
                        range,
                        gpui::HighlightStyle {
                            background_color: Some(rgb(selection.color).into()),
                            ..Default::default()
                        },
                    )]);
                }
                let layout = styled.layout().clone();
                items.insert(
                    index,
                    Block {
                        continuation,
                        text,
                        layout: layout.clone(),
                        hit: None,
                    },
                );
                element::Selectable {
                    inner: wrap(styled),
                    shell: cx.entity(),
                    pane,
                    index,
                    layout,
                }
                .into_any_element()
            })
        }))
        .into_any_element()
    }
}
impl Selection {
    pub(super) fn menu_anchor(
        &self,
        pointer: Option<(Point<Pixels>, &Window)>,
    ) -> Option<Point<Pixels>> {
        let span = self.span.as_ref()?;
        let blocks = self.blocks.get(&span.pane)?;
        blocks.iter().find_map(|(&n, b)| {
            let range = span.range(span.pane, n, &b.text)?;
            if range.is_empty() {
                return None;
            }
            match pointer {
                Some((p, w)) => (b.hit.is_some_and(|h| h.is_hovered(w))
                    && range.contains(&b.index(p)))
                .then_some(p),
                None => b.hit.map(|_| b.layout.bounds().bottom_left()),
            }
        })
    }
    pub(super) fn text(&self) -> Option<String> {
        let span = self.span.as_ref()?;
        let parts = self.blocks.get(&span.pane)?.iter().filter_map(|(&n, b)| {
            let part = b.text.get(span.range(span.pane, n, &b.text)?)?;
            Some((b.continuation, part))
        });
        let mut text = String::new();
        for (index, (continuation, part)) in parts.enumerate() {
            if index != 0 && !continuation {
                text.push('\n');
            }
            text.push_str(part);
        }
        (!text.is_empty()).then_some(text)
    }
    fn press(&self, e: &MouseDownEvent, w: &Window) -> Option<Span> {
        let p = e.position;
        for (&pane, items) in &self.blocks {
            for (&block, b) in items {
                if !b.hit.is_some_and(|id| id.is_hovered(w)) {
                    continue;
                }
                let byte = b.index(p);
                let mut anchor = Edge { block, byte };
                let mut head = anchor;
                if e.modifiers.shift
                    && let Some(old) = self.span.as_ref().filter(|s| s.pane == pane)
                {
                    anchor = old.anchor;
                } else if e.click_count >= 2 {
                    let delimiter = |c: char| {
                        if e.click_count == 2 {
                            !(c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
                        } else {
                            c == '\n'
                        }
                    };
                    let before = b.text.get(..byte)?;
                    let after = b.text.get(byte..)?;
                    anchor.byte = before
                        .rsplit_once(delimiter)
                        .map_or(0, |(_, tail)| byte.saturating_sub(tail.len()));
                    head.byte = byte.saturating_add(after.find(delimiter).unwrap_or(after.len()));
                }
                return Some(Span {
                    pane,
                    anchor,
                    head,
                    origin: p,
                    pointer: p,
                    question: None,
                });
            }
        }
        None
    }
    fn extend(&mut self) {
        if let Some(s) = &self.span
            && let Some(head) = self.nearest(s.pane, s.pointer)
            && let Some(span) = &mut self.span
        {
            span.head = head;
        }
    }
    fn nearest(&self, pane: Pane, p: Point<Pixels>) -> Option<Edge> {
        let nearest = self
            .blocks
            .get(&pane)?
            .iter()
            .filter(|(_, b)| b.hit.is_some())
            .min_by_key(|(_, b)| {
                let r = b.layout.bounds();
                (
                    distance(p.y, p.y.clamp(r.top(), r.bottom())),
                    distance(p.x, p.x.clamp(r.left(), r.right())),
                )
            });
        nearest.map(|(&block, b)| Edge {
            block,
            byte: b.index(p),
        })
    }
    fn moved(&mut self, p: Point<Pixels>) {
        if let Some(s) = &mut self.span
            && (s.pointer != p)
        {
            s.pointer = p;
            if self.state == State::Dragging || dragged(s.origin, p) {
                self.apply(Event::Move);
            }
        }
    }
}

// GPUI's delayed highlights and explicit markdown runs are mutually exclusive.
fn highlight(runs: Vec<TextRun>, range: Range<usize>, color: u32) -> Vec<TextRun> {
    let mut result = Vec::new();
    let mut pos = 0usize;
    for run in runs {
        let end = pos.saturating_add(run.len);
        for stop in [range.start.min(end), range.end.min(end), end] {
            if stop <= pos {
                continue;
            }
            let mut part = run.clone();
            part.len = stop.saturating_sub(pos);
            if range.contains(&pos) {
                part.background_color = Some(rgb(color).into());
            }
            result.push(part);
            pos = stop;
        }
    }
    result
}
impl Shell {
    pub(super) fn text_down(&mut self, e: &MouseDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if e.button != MouseButton::Left || self.divider.dragging() {
            return;
        }
        self.selection.click_origin = Some(e.position);
        let span = self.selection.press(e, w);
        if self.selection.span.is_some() {
            cx.notify();
        }
        if let Some(span) = span {
            let expand = e.click_count >= 2 || span.anchor != span.head;
            self.selection.span = Some(span);
            self.selection
                .apply(if expand { Event::Expand } else { Event::Press });
            if expand {
                cx.notify();
            }
        } else {
            self.selection.clear();
        }
    }
    pub(super) fn text_move(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self
            .selection
            .click_origin
            .is_some_and(|from| dragged(from, e.position))
        {
            self.selection.click_origin = None;
        }
        if !matches!(self.selection.state, State::Pressed | State::Dragging) {
            return;
        }
        if e.dragging() {
            self.selection.moved(e.position);
        } else {
            self.selection.clear();
        }
        cx.notify();
    }
    pub(super) fn text_up(&mut self, e: &MouseUpEvent, cx: &mut Context<Self>) -> bool {
        if e.button != MouseButton::Left
            || !matches!(self.selection.state, State::Pressed | State::Dragging)
        {
            return false;
        }
        self.selection.moved(e.position);
        let question = self.selection.span.as_mut().and_then(|s| s.question.take());
        if !self.selection.apply(Event::Release) {
            if let Some(id) = question {
                self.engage_question(id, cx);
            }
            return false;
        }
        if let Some(text) = self.selection.text() {
            docket_platform::select_text(cx, &text);
        }
        cx.notify();
        cx.stop_propagation();
        true
    }
    pub(super) fn text_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.selection.span.is_none() {
            return;
        }
        match e.keystroke.key.as_str() {
            "escape" => self.selection.clear(),
            _ if docket_platform::shortcut(cx, &e.keystroke)
                == Some(docket_platform::Shortcut::Copy) =>
            {
                if let Some(text) = self.selection.text() {
                    docket_platform::copy_text(cx, &text);
                }
            }
            _ => return,
        }
        cx.notify();
        cx.stop_propagation();
        w.prevent_default();
    }
    pub(super) fn scroll_selection(&self, w: &Window, this: gpui::WeakEntity<Self>) {
        let Some(s) = self
            .selection
            .span
            .as_ref()
            .filter(|_| self.selection.state == State::Dragging)
        else {
            return;
        };
        if s.pane == Pane::Answers && self.machines.selected.is_none() {
            let scroll = &self.inbox.answers.scroll;
            let bounds = scroll.viewport_bounds();
            let depth = scroll.scroll_px_offset_for_scrollbar().y.abs();
            let step = if s.pointer.y < bounds.top() && depth > gpui::px(0.) {
                gpui::px(-12.)
            } else if s.pointer.y > bounds.bottom() && depth < scroll.max_offset_for_scrollbar().y {
                gpui::px(12.)
            } else {
                return;
            };
            w.on_next_frame(move |_, cx| {
                if let Some(shell) = this.upgrade() {
                    shell.update(cx, |s, cx| {
                        if s.selection.state == State::Dragging {
                            s.inbox.answers.scroll.scroll_by(step);
                            s.selection.extend();
                            cx.notify();
                        }
                    });
                }
            });
            return;
        }
        let scroll: &ScrollHandle = match s.pane {
            pane if self.machines.selected.is_some() => {
                let Some(handle) = self.machines.selection_scroll(pane) else {
                    return;
                };
                handle
            }
            Pane::Reader => &self.scroll.drawer,
            Pane::Pulls => &self.scroll.pulls,
            Pane::PullCard => &self.scroll.pull_card,
            Pane::Questions if self.desk.answers == crate::answered::State::Detail => {
                &self.scroll.answer
            }
            Pane::Questions => &self.scroll.questions,
            Pane::Steps => &self.steps.scroll,
            Pane::Preview => &self.scroll.preview,
            Pane::Board => &self.scroll.board,
            Pane::Go => &self.go.scroll,
            Pane::Backlog => &self.scroll.backlog,
            Pane::List => &self.list_scroll.0.borrow().base_handle,
            Pane::Notices => &self.scroll.notices,
            Pane::Answers | Pane::Title | Pane::Status => return,
        };
        let bounds = scroll.bounds();
        let mut offset = scroll.offset();
        let depth = u32::from(offset.y.abs());
        let next = if s.pointer.y < bounds.top() {
            depth.saturating_sub(12)
        } else if s.pointer.y > bounds.bottom() {
            depth
                .saturating_add(12)
                .min(u32::from(scroll.max_offset().y))
        } else {
            return;
        };
        offset.y = Pixels::from(f64::from(
            i32::try_from(next).unwrap_or(i32::MAX).saturating_neg(),
        ));
        if offset != scroll.offset() {
            let handle = scroll.clone();
            w.on_next_frame(move |_, cx| {
                if let Some(shell) = this.upgrade() {
                    shell.update(cx, |s, cx| {
                        if s.selection.state == State::Dragging {
                            handle.set_offset(offset);
                            s.selection.extend();
                            cx.notify();
                        }
                    });
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_release_after_selection_publishes_primary() {
        for row in TABLE {
            for from in row.from {
                let result = step(*from, row.event);
                assert_eq!(result, row.result);
                assert_eq!(
                    result.is_ok_and(|next| next.effects.contains(&Effect::Primary)),
                    *from == State::Dragging && row.event == Event::Release
                );
            }
        }
    }
}
