//! The dependency canvas owns its camera, gesture, and selected chain.
mod diagram;
mod lanes;
mod paint;
#[cfg(test)]
mod tests;

use crate::{Event as Nav, Shell, theme::Theme};
pub(super) use diagram::Key;
use diagram::{Diagram, WIDTH};
use docket_platform::graph_input::{self, Input};
use docket_wire::{Detail, Transition};
use gpui::{
    Bounds, Div, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollEvent, canvas, div, point, prelude::*, px, rgb,
};
use std::path::{Path, PathBuf};

type Pos = Point<i64>;
fn difference(a: Pos, b: Pos) -> Pos {
    point(a.x.saturating_sub(b.x), a.y.saturating_sub(b.y))
}
fn sum(a: Pos, b: Pos) -> Pos {
    point(a.x.saturating_add(b.x), a.y.saturating_add(b.y))
}
fn pixels(v: i64) -> Pixels {
    Pixels::from(f64::from(i32::try_from(v).unwrap_or(if v < 0 {
        i32::MIN
    } else {
        i32::MAX
    })))
}
fn position(p: Point<Pixels>) -> Pos {
    p.map(|v| i64::from(u32::from(v)))
}

// Translation stays in hundredths of a pixel until rasterization.
#[derive(Clone, Copy)]
pub(super) struct Camera {
    offset: Pos,
    percent: i64,
    pinch_remainder: i64,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            offset: Pos::default(),
            percent: 100,
            pinch_remainder: 0,
        }
    }
}
#[derive(Clone, Copy, Default)]
pub(super) enum Framing {
    #[default]
    Opening,
    Fit,
    Manual(Camera),
}
impl Camera {
    const READABLE: i64 = 65;
    const MIN: i64 = 25;
    const MAX: i64 = 300;

    fn fit(frame: Pos, extent: Pos) -> Self {
        let ratio =
            |space: i64, length: i64| space.saturating_mul(100).checked_div(length).unwrap_or(100);
        let percent = ratio(frame.x, extent.x)
            .min(ratio(frame.y, extent.y))
            .clamp(Self::MIN, 100);
        let slack = difference(
            frame.map(|v| v.saturating_mul(100)),
            extent.map(|v| v.saturating_mul(percent)),
        );
        Self {
            offset: slack.map(|v| v.max(0).div_euclid(2)),
            percent,
            pinch_remainder: 0,
        }
    }
    fn opening(frame: Pos, extent: Pos, attention: Option<(Pos, Pos)>) -> Self {
        let mut fitted = Self::fit(frame, extent);
        if !fitted.below_readable() {
            // Leave more breathing room below the chain than above it.
            fitted.offset.y /= 2;
            return fitted;
        }
        let Some((min, max)) = attention else {
            return fitted;
        };
        let available = frame.map(|v| v.saturating_mul(100));
        let size = difference(max, min).map(|v| v.saturating_mul(Self::READABLE));
        let inset = if size.x > available.x || size.y > available.y {
            Pos::default()
        } else {
            difference(available, size).map(|v| v.div_euclid(2))
        };
        Self {
            offset: difference(inset, min.map(|v| v.saturating_mul(Self::READABLE))),
            percent: Self::READABLE,
            pinch_remainder: 0,
        }
    }
    fn below_readable(self) -> bool {
        self.percent < Self::READABLE
    }
    fn project(self, p: Pos) -> Pos {
        sum(p.map(|v| v.saturating_mul(self.percent)), self.offset)
            .map(|v| v.saturating_add(50).div_euclid(100))
    }
    fn length(self, n: i64) -> i64 {
        n.saturating_mul(self.percent)
            .saturating_add(50)
            .div_euclid(100)
            .max(1)
    }
    fn pan(&mut self, from: Pos, to: Pos) {
        self.offset = sum(
            self.offset,
            difference(to, from).map(|v| v.saturating_mul(100)),
        );
    }
    fn zoom(&mut self, anchor: Pos, inward: bool) {
        self.pinch_remainder = 0;
        self.zoom_to(
            anchor,
            self.percent.saturating_add(if inward { 10 } else { -10 }),
        );
    }
    fn pinch(&mut self, anchor: Pos, basis_points: i64) {
        let change = self
            .percent
            .saturating_mul(basis_points)
            .saturating_add(self.pinch_remainder);
        let steps = change.saturating_add(5000).div_euclid(10_000);
        self.zoom_to(anchor, self.percent.saturating_add(steps));
        self.pinch_remainder = match self.percent {
            Self::MIN if change < 0 => 0,
            Self::MAX if change > 0 => 0,
            _ => change.saturating_sub(steps.saturating_mul(10_000)),
        };
    }
    fn zoom_to(&mut self, anchor: Pos, percent: i64) {
        let old = self.percent;
        self.percent = percent.clamp(Self::MIN, Self::MAX);
        if self.percent == old {
            return;
        }
        let center = anchor.map(|v| v.saturating_mul(100));
        let relative = difference(center, self.offset).map(|v| {
            v.saturating_mul(self.percent)
                .checked_div(old)
                .unwrap_or_default()
        });
        self.offset = difference(center, relative);
    }
    fn card_bounds(self, card: &diagram::Card) -> (Pos, Pos) {
        (
            self.project(card.origin),
            self.project(sum(card.origin, point(WIDTH, card.height))),
        )
    }
}

docket_fsm::machine! {
    states { Idle, Pressed, Panning }
    events { Press, Drag, Release, Cancel }
    effects { Remember, Pan, Pick }
    refusals { NoPress }
    transitions {
        Idle | Pressed | Panning + Press => Pressed / [Remember];
        Pressed | Panning + Drag => Panning / [Pan, Remember];
        Pressed + Release => Idle / [Pick];
        Panning + Release => Idle;
        Idle | Pressed | Panning + Cancel => Idle;
    }
    refuse { Idle + Drag => NoPress; Idle + Release => NoPress; }
}

#[derive(Clone, PartialEq, Eq)]
struct Scope {
    roots: Vec<PathBuf>,
    epic: Option<(PathBuf, String)>,
}

pub(super) struct Viewport {
    scope: Option<Scope>,
    diagram: Option<Diagram>,
    stale: bool,
    pub(super) focus: Option<gpui::FocusHandle>,
    pub(super) controls: graph_input::Controls,
    anchor: Option<Pos>,
    origin: Pos,
    frame: Pos,
    pub(super) framing: Framing,
    gesture: State,
    last: Pos,
    press: (State, Pos),
    pub(super) selected: Option<Key>,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            scope: None,
            diagram: None,
            stale: true,
            focus: None,
            controls: graph_input::NATIVE,
            anchor: None,
            origin: Pos::default(),
            frame: Pos::default(),
            framing: Framing::Opening,
            gesture: State::Idle,
            last: Pos::default(),
            press: (State::Idle, Pos::default()),
            selected: None,
        }
    }
}
impl Viewport {
    pub(super) fn invalidate(&mut self) {
        self.stale = true;
    }

    fn camera(&self) -> Camera {
        match self.framing {
            Framing::Opening => self.diagram.as_ref().map_or_else(Camera::default, |d| {
                Camera::opening(self.frame, d.extent, d.attention)
            }),
            Framing::Fit => self
                .diagram
                .as_ref()
                .map_or_else(Camera::default, |d| Camera::fit(self.frame, d.extent)),
            Framing::Manual(camera) => camera,
        }
    }
    pub(super) fn state(&self) -> (Option<&str>, i64, [i64; 2]) {
        let camera = self.camera();
        (
            self.selected.as_ref().map(|key| key.id.as_str()),
            camera.percent,
            [camera.offset.x, camera.offset.y],
        )
    }
    pub(super) fn card_root(&self, id: &str, preferred: Option<&Path>) -> Option<PathBuf> {
        let mut matches = self
            .diagram
            .as_ref()?
            .cards
            .iter()
            .filter(|card| card.key.id == id);
        let first = matches.next()?;
        let candidate = if preferred == Some(&first.key.root) {
            Some(first)
        } else {
            matches
                .clone()
                .find(|card| preferred == Some(&card.key.root))
                .or_else(|| matches.next().is_none().then_some(first))
        };
        candidate.map(|card| card.key.root.clone())
    }
    pub(super) fn clear(&mut self) {
        self.selected = None;
    }
    pub(super) fn open_scope(&mut self) {
        self.clear();
        self.framing = Framing::Opening;
        self.invalidate();
    }
    fn step_selection(&mut self, backwards: bool) {
        let Some(diagram) = &self.diagram else { return };
        let index = self.selected.as_ref().and_then(|key| diagram.index(key));
        let last = diagram.cards.len().saturating_sub(1);
        let next = if backwards {
            index.and_then(|i| i.checked_sub(1)).unwrap_or(last)
        } else {
            index
                .filter(|&i| i < last)
                .map_or(0, |i| i.saturating_add(1))
        };
        let Some(card) = diagram.cards.get(next) else {
            return;
        };
        let mut camera = self.camera();
        let (min, max) = camera.card_bounds(card);
        let reveal = |low: i64, high: i64, viewport: i64| {
            if low < 0 {
                low.saturating_neg()
            } else if high > viewport {
                viewport.saturating_sub(high)
            } else {
                0
            }
        };
        let shift = point(
            reveal(min.x, max.x, self.frame.x),
            reveal(min.y, max.y, self.frame.y),
        );
        if shift != Pos::default() {
            camera.pan(Pos::default(), shift);
            self.framing = Framing::Manual(camera);
        }
        self.selected = Some(card.key.clone());
    }
    pub(super) fn apply(&mut self, event: Nav, target: Option<&str>, root: Option<&Path>) {
        match event {
            Nav::Next | Nav::Previous => self.step_selection(event == Nav::Previous),
            Nav::Toggle | Nav::Pick => {
                self.selected = target.zip(root).map(|(id, root)| Key {
                    id: id.into(),
                    root: root.into(),
                });
            }
            Nav::Close => self.clear(),
            Nav::Reset => {
                self.framing = Framing::Fit;
                self.clear();
            }
            Nav::ZoomIn | Nav::ZoomOut => {
                let mut camera = self.camera();
                camera.zoom(
                    self.anchor
                        .take()
                        .unwrap_or_else(|| self.frame.map(|v| v.div_euclid(2))),
                    event == Nav::ZoomIn,
                );
                self.framing = Framing::Manual(camera);
            }
            Nav::Home
            | Nav::OpenDocument
            | Nav::Back
            | Nav::ShowGraph
            | Nav::ShowQuestions
            | Nav::ShowSteps
            | Nav::ShowPulls
            | Nav::ShowList
            | Nav::Switch
            | Nav::Inspect
            | Nav::Accept
            | Nav::Choose
            | Nav::Write
            | Nav::AskEvidence
            | Nav::Defer
            | Nav::Reopen
            | Nav::Resend
            | Nav::Mark => (),
        }
    }
    fn pointer(&mut self, event: Event, p: Point<Pixels>) -> Gesture {
        let at = difference(position(p), self.origin);
        let delta = difference(at, self.last);
        let mut action = Gesture {
            from: self.gesture,
            hit: None,
            refused: false,
        };
        if event == Event::Drag
            && self.gesture == State::Pressed
            && delta.x.abs().max(delta.y.abs()) <= 4
        {
            return action;
        }
        let Ok(next) = step(self.gesture, event) else {
            action.refused = true;
            return action;
        };
        if event == Event::Press {
            self.press = (self.gesture, at);
        }
        self.gesture = next.to;
        let mut camera = self.camera();
        for effect in next.effects {
            match effect {
                Effect::Remember => self.last = at,
                Effect::Pan => {
                    camera.pan(self.last, at);
                    self.framing = Framing::Manual(camera);
                }
                Effect::Pick => {
                    action.hit = self
                        .diagram
                        .as_ref()
                        .and_then(|d| {
                            d.cards.iter().find(|card| {
                                let (min, max) = camera.card_bounds(card);
                                (min.x..max.x).contains(&at.x) && (min.y..max.y).contains(&at.y)
                            })
                        })
                        .map(|card| card.key.clone());
                }
            }
        }
        action
    }
    pub(super) fn render(&self, t: Theme, cx: &Context<Shell>) -> Div {
        let Some(diagram) = &self.diagram else {
            return div()
                .p_4()
                .child("Could not draw these links. Check the tickets and reopen Graph.");
        };
        let n = diagram.unlinked;
        let caption = if n == 1 {
            "1 more card isn’t waiting on anything and isn’t holding anything up".into()
        } else {
            format!("{n} more cards aren’t waiting on anything and aren’t holding anything up")
        };
        let link = crate::kit::flat_button(
            t,
            "graph-board-link",
            "Show on board",
            div()
                .text_color(rgb(t.color(docket_core::graph::State::Ready)))
                .child("Show on board"),
        )
        .hover(Styled::underline)
        .on_click(cx.listener(|s, _, _, cx| {
            if s.select_home().is_ok() {
                cx.notify();
            }
        }));
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(6.))
            .mb(px(6.))
            .child(self.surface(t, diagram, cx))
            .when(n > 0, |body| {
                body.child(
                    div()
                        .flex()
                        .flex_none()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(6.))
                        .min_h(px(34.))
                        .px_3()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(rgb(t.border))
                        .bg(rgb(t.chrome))
                        .text_color(rgb(t.muted))
                        .child(div().map(crate::hit!(caption.clone())).child(caption))
                        .child(link),
                )
            })
            .on_key_down(crate::kit::tab_key)
    }
    fn surface(
        &self,
        t: Theme,
        diagram: &Diagram,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let camera = self.camera();
        let selected = self.selected.as_ref().and_then(|key| diagram.index(key));
        let chain = selected.map(|index| diagram.chain(index));
        div()
            .map(crate::hit!("Graph surface"))
            .id("dependency-graph")
            .tab_index(0)
            .aria_label("Dependency graph. Arrow keys pick a card; Enter opens it.")
            .focus_visible(move |style| style.border_color(rgb(t.accent)))
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .rounded(px(8.))
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.chrome))
            .cursor(gpui::CursorStyle::OpenHand)
            .when_some(self.focus.as_ref(), InteractiveElement::track_focus)
            .on_key_down(cx.listener(Shell::graph_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, w, cx| {
                    if let Some(focus) = s.graph.focus.clone() {
                        focus.focus(w, cx);
                    }
                    s.gesture(Event::Press, e.position, false);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, e: &MouseUpEvent, _, cx| {
                    s.gesture(Event::Release, e.position, e.click_count == 2);
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|s, e: &MouseUpEvent, _, _| {
                    s.gesture(Event::Cancel, e.position, false);
                }),
            )
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if e.dragging() && s.graph.gesture != State::Idle {
                    s.gesture(Event::Drag, e.position, false);
                    cx.notify();
                }
            }))
            .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                if let Some(input) = s.graph.controls.scroll(e) {
                    if matches!(input, Input::Pan(_)) {
                        cx.stop_propagation();
                    }
                    s.graph_input(input);
                    cx.notify();
                }
            }))
            .on_pinch(cx.listener(|s, e: &gpui::PinchEvent, _, cx| {
                if !s.divider.dragging()
                    && let Some(input) = s.graph.controls.pinch(e)
                {
                    s.graph_input(input);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(edge_layer(camera, t, chain.clone(), cx))
            .when(diagram.cards.is_empty(), |d| {
                d.child(
                    div()
                        .p_4()
                        .text_color(rgb(t.muted))
                        .child("No linked cards."),
                )
            })
            .children(diagram.cards.iter().enumerate().map(|(i, card)| {
                camera.card(
                    t,
                    card,
                    selected == Some(i),
                    chain.as_ref().is_some_and(|chain| !chain.lights(i)),
                )
            }))
    }
}

fn edge_layer(
    camera: Camera,
    t: Theme,
    chain: Option<diagram::Chain>,
    cx: &Context<Shell>,
) -> impl IntoElement + use<> {
    let measured = cx.processor(|s, bounds: Bounds<Pixels>, _, cx| {
        s.graph.origin = position(bounds.origin);
        let frame = position(point(bounds.size.width, bounds.size.height));
        if frame != s.graph.frame {
            s.graph.frame = frame;
            let entity = cx.entity_id();
            cx.defer(move |app| app.notify(entity));
        }
    });
    let shell = cx.entity();
    canvas(measured, move |bounds, (), window, app| {
        let g = &shell.read(app).graph;
        if let Some(d) = &g.diagram {
            d.paint(camera, chain.as_ref(), t, bounds.origin, window);
        }
    })
    .absolute()
    .size_full()
}

impl Camera {
    fn card(self, t: Theme, card: &diagram::Card, picked: bool, faded: bool) -> Div {
        let (min, max) = self.card_bounds(card);
        let size = difference(max, min).map(pixels);
        let xy = min.map(pixels);
        let unit = |n| pixels(self.length(n));
        let ink = crate::home::column_ink(card.column, t);
        #[cfg(test)]
        let id = &card.key.id;
        let label = card.column.label();
        let title = div()
            .text_size(unit(diagram::TITLE))
            .line_height(unit(diagram::TITLE_LINE))
            .map(crate::hit!(format!("node {id} title")))
            .child(card.title.clone());
        let status = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_1()
            .text_size(unit(11))
            .line_height(unit(15))
            .child(
                div()
                    .text_color(rgb(ink))
                    .font_weight(FontWeight::SEMIBOLD)
                    .map(crate::hit!(format!("Graph node {id} {label}")))
                    .child(label),
            )
            .when(card.holds_up > 0, |d| {
                let caption = format!("holds up {}", card.holds_up);
                d.child(
                    div()
                        .text_color(rgb(t.muted))
                        .map(crate::hit!(format!("{id} {caption}")))
                        .child(caption),
                )
            });
        div()
            .absolute()
            .top(xy.y)
            .left(xy.x)
            .w(size.x)
            .h(size.y)
            .map(crate::hit!(id.clone()))
            .map(crate::hit!(format!(
                "{id} {}",
                if picked {
                    "picked"
                } else if faded {
                    "faded"
                } else {
                    "lit"
                }
            )))
            .overflow_hidden()
            .cursor_pointer()
            .rounded(unit(6))
            .border_1()
            .border_color(rgb(if picked { t.foreground } else { t.border }))
            .when(picked, |d| {
                d.shadow(vec![
                    gpui::BoxShadow::new(px(0.), px(0.), rgb(t.foreground).into())
                        .spread_radius(px(1.)),
                ])
            })
            .bg(rgb(t.wash(t.foreground, 5)))
            .hover(|d| d.bg(rgb(t.wash(t.foreground, 9))))
            .when(faded, |d| d.opacity(0.30))
            .child(
                div()
                    .absolute()
                    .top(unit(1))
                    .bottom(unit(1))
                    .left_0()
                    .w(unit(3))
                    .rounded(unit(2))
                    .bg(rgb(ink)),
            )
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(unit(2))
                    .px(unit(11))
                    .child(title)
                    .children(card.wait.as_ref().map(|text| {
                        div()
                            .text_size(unit(diagram::REASON))
                            .line_height(unit(diagram::REASON_LINE))
                            .text_color(rgb(t.color(docket_core::graph::State::Ready)))
                            .child(text.clone())
                    }))
                    .child(status),
            )
    }
}

struct Gesture {
    from: State,
    hit: Option<Key>,
    refused: bool,
}
impl Shell {
    fn graph_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        match e.keystroke.key.as_str() {
            "left" | "up" => self.graph.step_selection(true),
            "right" | "down" => self.graph.step_selection(false),
            "escape" if !self.screen.drawer() => self.graph.clear(),
            "+" | "=" => self.graph.apply(Nav::ZoomIn, None, None),
            "-" => self.graph.apply(Nav::ZoomOut, None, None),
            "0" => self.graph.apply(Nav::Reset, None, None),
            "enter" => {
                if let Some(key) = self.graph.selected.clone() {
                    drop(self.open_graph_ticket(key));
                }
            }
            _ => return,
        }
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn graph_input(&mut self, input: Input) {
        match input {
            Input::Pinch {
                position: p,
                basis_points,
            } => {
                let mut camera = self.graph.camera();
                camera.pinch(difference(position(p), self.graph.origin), basis_points);
                self.graph.framing = Framing::Manual(camera);
            }
            Input::Pan(delta) => {
                let mut camera = self.graph.camera();
                camera.offset = sum(camera.offset, delta);
                self.graph.framing = Framing::Manual(camera);
            }
            Input::Wheel {
                position: p,
                inward,
            } => {
                self.graph.anchor = Some(difference(position(p), self.graph.origin));
                self.wheel_zoom(if inward { Nav::ZoomIn } else { Nav::ZoomOut });
            }
        }
    }
    pub(super) fn prepare_graph(&mut self, window: &gpui::Window, cx: &mut Context<Self>) {
        if !self.screen.graph() {
            return;
        }
        let scope = Scope {
            roots: self
                .ticket_repos()
                .iter()
                .map(|repo| repo.root.clone())
                .collect(),
            epic: self
                .home_epic()
                .map(|(repo, ticket)| (repo.root.clone(), ticket.id.clone())),
        };
        if self.graph.scope.as_ref() != Some(&scope) {
            self.cancel_gesture();
            self.graph.scope = Some(scope);
            self.graph.invalidate();
        }
        if self.graph.stale {
            let font = gpui::font(crate::theme::font(cx));
            self.graph.diagram = Diagram::new(self, window, &font);
            if self.graph.selected.as_ref().is_some_and(|key| {
                self.graph
                    .diagram
                    .as_ref()
                    .and_then(|d| d.index(key))
                    .is_none()
            }) {
                self.graph.clear();
            }
            self.graph.stale = false;
        }
        if self.graph.focus.is_none() {
            self.graph.focus = Some(cx.focus_handle().tab_stop(true));
        }
    }
    fn open_graph_ticket(&mut self, key: Key) -> Result<(), String> {
        if self.target_project(&key.root) {
            let id = key.id.clone();
            self.pointer_transition(Nav::Toggle, Some(id))?;
            self.graph.selected = Some(key);
            Ok(())
        } else {
            Err("Ticket project unavailable".into())
        }
    }
    pub(super) fn graph_back(&mut self) -> Result<(), String> {
        if !self.screen.graph() || !self.finder_visible() {
            return Err("Open Graph first.".into());
        }
        if self.screen.drawer() {
            return self.transition(Nav::Close, None);
        }
        self.graph.clear();
        Ok(())
    }
    pub(super) fn cancel_gesture(&mut self) {
        if self.graph.gesture != State::Idle {
            self.gesture(Event::Cancel, Point::default(), false);
        }
    }
    fn gesture(&mut self, event: Event, p: Point<Pixels>, open: bool) {
        if event == Event::Press {
            self.flush_wheel();
        }
        let action = self.graph.pointer(event, p);
        if action.refused {
            self.record(Detail::Gesture(Transition {
                state: format!("{:?}", action.from),
                event: format!("{event:?}"),
                next: format!("{:?}", self.graph.gesture),
                refused: Some("NoPress".into()),
                target: None,
            }));
        } else if action.from == State::Pressed
            && self.graph.gesture == State::Panning
            && event == Event::Drag
        {
            self.record(Detail::Gesture(Transition {
                state: format!("{:?}", self.graph.press.0),
                event: format!("{:?}", Event::Press),
                next: format!("{:?}", action.from),
                refused: None,
                target: None,
            }));
        } else if action.from == State::Pressed && event == Event::Release {
            self.handled_release = true;
            self.click(action.hit.as_ref().map(|key| key.id.as_str()));
            if open && let Some(key) = action.hit.clone() {
                drop(self.open_graph_ticket(key));
            } else {
                self.graph.selected = action
                    .hit
                    .filter(|key| Some(key) != self.graph.selected.as_ref());
            }
        } else if action.from == State::Panning && matches!(event, Event::Release | Event::Cancel) {
            self.handled_release = true;
            let delta = difference(self.graph.last, self.graph.press.1);
            self.record(Detail::DragEnd {
                pan: self.graph.state().2,
                delta: Some([delta.x, delta.y]),
            });
        }
    }
}
