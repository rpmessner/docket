//! The core owns the route. This view converts slots to pixels and handles gestures.
pub(super) mod batch;
mod breadcrumb;
mod diagram;
mod factory;
mod map;
pub(super) use map::MapPosition;
mod motion;
mod paint;
pub(crate) mod stages;
mod status;
#[cfg(test)]
mod tests;

use crate::{
    Event as Nav, Shell,
    display_state::{Display, ORDER, StatusLabel},
    theme::Theme,
};
use diagram::{Diagram, HEIGHT, WIDTH};
use docket_core::ticket_state::State as TicketState;
use docket_core::{
    Repository,
    graph::{
        self,
        DiagramState::{self, Backlog, Work},
        State as Status,
    },
};
use docket_platform::graph_input::{self, Input};
use docket_wire::{Detail, Transition};
use gpui::{
    Bounds, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    ScrollEvent, canvas, div, point, prelude::*, px, rgb,
};
use std::collections::BTreeSet;

#[cfg(test)]
fn measured_target(label: String, element: impl IntoElement, cx: &Context<Shell>) -> Div {
    let shell = cx.entity();
    div()
        .on_children_prepainted(move |bounds, _, app| {
            if let Some(b) = bounds.first() {
                shell.update(app, |shell, _| {
                    shell.graph.graph_targets.insert(label.clone(), b.center());
                });
            }
        })
        .child(element)
}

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
    // Retain sub-percent magnification between small trackpad updates.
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
        let fitted = Self::fit(frame, extent);
        let Some((min, max)) = attention.filter(|_| fitted.below_readable()) else {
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

pub(super) struct Viewport {
    batch: batch::Batch,
    pub(super) saved_columns: bool,
    jump: breadcrumb::Jump,
    pub(crate) map: crate::overview::Overview,
    #[cfg(test)]
    pub(crate) graph_targets: std::collections::BTreeMap<String, Point<Pixels>>,
    diagrams: Option<std::io::Result<Vec<Diagram>>>,
    playback: motion::Playback,
    pub(super) capture_motion: Option<bool>,
    pub(super) controls: graph_input::Controls,
    anchor: Option<Pos>,
    current: usize,
    parked_epic: Option<String>,
    factory: factory::View,
    origin: Pos,
    frame: Pos,
    pub(super) framing: Framing,
    gesture: State,
    last: Pos,
    press: (State, Pos),
    selected: Option<String>,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            batch: batch::Batch::default(),
            saved_columns: false,
            jump: breadcrumb::Jump::default(),
            map: crate::overview::Overview::default(),
            #[cfg(test)]
            graph_targets: std::collections::BTreeMap::new(),
            diagrams: None,
            playback: motion::Playback::default(),
            capture_motion: None,
            controls: graph_input::NATIVE,
            anchor: None,
            current: 0,
            parked_epic: None,
            factory: factory::View::default(),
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
    // The shell reuses its selection for the other finder. Keep the epic by
    // ID, not diagram index: reloads can reorder epics while Graph is hidden.
    pub(super) fn park(&mut self, epic: Option<String>) {
        self.parked_epic = if self.on_map() && !self.many_epics() {
            None
        } else {
            epic
        };
        self.selected = None;
        self.invalidate();
    }
    pub(super) fn many_epics(&self) -> bool {
        self.diagrams().len() >= 3
    }
    pub(super) fn resume(&mut self) -> Option<String> {
        self.parked_epic.take()
    }
    pub(super) fn invalidate(&mut self) {
        self.diagrams = None;
    }
    // Never re-read documents or run layout on mouse movement. The shell
    // invalidates the projection on repo, file and live-status changes.
    pub(super) fn prepare(
        &mut self,
        repo: &Repository,
        live: Option<&BTreeSet<String>>,
        card_live: Option<&BTreeSet<String>>,
        requested: &mut Option<String>,
        stages: Option<&stages::Stages>,
    ) -> Option<Gesture> {
        if self.diagrams.is_some() {
            return None;
        }
        let mut cancelled = None;
        self.diagrams = Some(graph::build(repo, None, card_live).map(|mut graph| {
            graph
                .epics
                .sort_by_key(|e| e.nodes.iter().all(|n| matches!(n.state, Status::Closed)));
            let prior = graph
                .epics
                .iter()
                .position(|e| Some(e.id) == requested.as_deref());
            if prior.is_none() {
                if self.gesture != State::Idle {
                    cancelled = self.pointer(Event::Cancel, Point::default());
                }
                self.framing = Framing::Opening;
            }
            self.map.load_graph(graph.epics.len());
            let ready = repo.unmarked_ready(live);
            self.batch.ready = graph
                .epics
                .iter()
                .flat_map(|epic| &epic.nodes)
                .filter(|node| ready.contains(&node.ticket.id))
                .map(|node| node.ticket.id.clone())
                .collect();
            let review = repo.review_edges().map(|(_, id)| id).collect();
            let diagrams: Vec<_> = graph
                .epics
                .iter()
                .map(|epic| {
                    let mut diagram = Diagram::new(epic, repo, &review, card_live, stages);
                    if self.saved_columns {
                        diagram.use_saved_columns(repo);
                    }
                    diagram
                })
                .collect();
            self.current = prior.unwrap_or_else(|| {
                crate::overview::first_epic(diagrams.iter().map(|d| d.summary.group))
            });
            *requested = diagrams.get(self.current).map(|d| d.id.clone());
            diagrams
        }));
        self.refresh_jump();
        cancelled
    }
    fn diagrams(&self) -> &[Diagram] {
        match &self.diagrams {
            Some(Ok(diagrams)) => diagrams,
            None | Some(Err(_)) => &[],
        }
    }
    fn diagram(&self) -> Option<&Diagram> {
        self.diagrams().get(self.current)
    }
    fn adjacent_epic(&self, event: Nav) -> Option<usize> {
        if self.on_map() {
            return None;
        }
        let mut peers = self.peers(self.diagram()?);
        let (index, _) = if event == Nav::Previous {
            peers.rfind(|(i, _)| *i < self.current)
        } else {
            peers.find(|(i, _)| *i > self.current)
        }?;
        Some(index)
    }
    fn camera(&self) -> Camera {
        match self.framing {
            Framing::Opening => self.diagram().map_or_else(Camera::default, |d| {
                Camera::opening(self.frame, d.extent, d.attention)
            }),
            Framing::Fit => self
                .diagram()
                .map_or_else(Camera::default, |d| Camera::fit(self.frame, d.extent)),
            Framing::Manual(camera) => camera,
        }
    }
    pub(super) fn state(&self) -> (Option<&str>, i64, [i64; 2]) {
        let camera = self.camera();
        (
            self.selected.as_deref(),
            camera.percent,
            [camera.offset.x, camera.offset.y],
        )
    }
    pub(super) fn available(&self, event: Nav, target: Option<&str>) -> bool {
        if self.on_map() && matches!(event, Nav::Toggle | Nav::ZoomIn | Nav::ZoomOut | Nav::Reset) {
            return false;
        }
        match event {
            Nav::Toggle => self
                .diagram()
                .is_some_and(|d| d.cards.iter().any(|c| Some(c.id.as_str()) == target)),
            Nav::Next | Nav::Previous => self.adjacent_epic(event).is_some(),
            Nav::ZoomIn | Nav::ZoomOut | Nav::Reset => self.diagram().is_some(),
            Nav::ShowSteps
            | Nav::Home
            | Nav::ShowGraph
            | Nav::ShowQuestions
            | Nav::ShowTriage
            | Nav::ShowPulls
            | Nav::ShowList
            | Nav::Switch
            | Nav::ShowGo
            | Nav::ShowBacklog
            | Nav::Pick
            | Nav::OpenDocument
            | Nav::Back
            | Nav::Inspect
            | Nav::Accept
            | Nav::Choose
            | Nav::Write
            | Nav::AskEvidence
            | Nav::Defer
            | Nav::Reopen
            | Nav::Resend
            | Nav::Mark
            | Nav::Go
            | Nav::Ungo
            | Nav::Close => true,
        }
    }
    pub(super) fn apply(&mut self, event: Nav, target: Option<&str>, epic: &mut Option<String>) {
        match event {
            Nav::Next | Nav::Previous => {
                let Some(index) = self.adjacent_epic(event) else {
                    return;
                };
                self.current = index;
                self.playback = motion::Playback::default();
                *epic = self.diagram().map(|d| d.id.clone());
                self.open_epic_camera();
            }
            Nav::Toggle | Nav::Pick => self.selected = target.map(str::to_owned),
            Nav::Close => self.selected = None,
            Nav::Reset => {
                self.framing = Framing::Fit;
                self.selected = None;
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
            Nav::ShowSteps
            | Nav::Home
            | Nav::ShowGraph
            | Nav::ShowQuestions
            | Nav::ShowTriage
            | Nav::ShowPulls
            | Nav::ShowList
            | Nav::Switch
            | Nav::ShowGo
            | Nav::ShowBacklog
            | Nav::Go
            | Nav::Ungo
            | Nav::OpenDocument
            | Nav::Inspect
            | Nav::Accept
            | Nav::Choose
            | Nav::Write
            | Nav::AskEvidence
            | Nav::Defer
            | Nav::Reopen
            | Nav::Resend
            | Nav::Mark
            | Nav::Back => (),
        }
    }
    fn open_epic_camera(&mut self) {
        self.framing = Framing::Opening;
        self.selected = None;
    }
    fn pointer(&mut self, event: Event, p: Point<Pixels>) -> Option<Gesture> {
        let at = difference(position(p), self.origin);
        let delta = difference(at, self.last);
        if event == Event::Drag
            && self.gesture == State::Pressed
            // Stay at the press point until the first real drag, so Pan
            // includes the entire displacement, not just the last move.
            && delta.x.abs().max(delta.y.abs()) <= 4
        {
            return None;
        }
        let mut action = Gesture {
            from: self.gesture,
            hit: None,
            refused: false,
        };
        let Ok(next) = step(self.gesture, event) else {
            action.refused = true;
            return Some(action);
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
                    let hit = self.diagram().and_then(|d| {
                        d.cards.iter().find(|card| {
                            let (min, max) = camera.card_bounds(card.origin);
                            (min.x..max.x).contains(&at.x) && (min.y..max.y).contains(&at.y)
                        })
                    });
                    action.hit = hit.map(|c| c.id.clone());
                }
            }
        }
        Some(action)
    }
    pub(super) fn render(&self, t: Theme, shell: &Shell, cx: &Context<Shell>) -> Div {
        if shell.all_projects() && self.on_map() {
            return match self.factory.mode {
                factory::State::Flow => factory::render(shell, t, cx),
                factory::State::EpicMap => shell.grouped_graph(t, cx),
            };
        }
        if let Some(Err(error)) = &self.diagrams {
            return div().p_4().child(format!(
                "Could not draw the graph: {error}. Check the tickets and reopen Graph."
            ));
        }
        let Some(diagram) = self.diagram() else {
            return div()
                .p_4()
                .child("This repo has no epics. Find tickets without a parent on Home.");
        };
        let bar = if self.on_map() {
            self.map.map_bar(t, cx)
        } else {
            // Keep the existing batch action first in Graph's tab order.
            self.focus_bar(t, diagram, shell, cx)
                .tab_group()
                .tab_index(1)
                .tab_stop(false)
        };
        self.content(bar.flex_none(), t, diagram, shell, cx)
    }
    fn content(
        &self,
        bar: Div,
        t: Theme,
        diagram: &Diagram,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        div()
            .flex()
            .flex_col()
            .size_full()
            // The toolbar is a stop between the batch preview and the shortcuts it hides.
            .when(!self.on_map(), |pane| {
                pane.tab_group().tab_index(0).tab_stop(false)
            })
            .child(bar)
            .map(|el| self.map_keys(el, cx))
            .children(self.back_link(t, cx))
            .children(
                shell
                    .repo()
                    .and_then(|repo| shell.epic_message(repo, t, cx)),
            )
            .when(!shell.saved_columns_view(), |el| {
                el.child(self.batch_bar(t, diagram, cx))
            })
            .map(|el| {
                if self.on_map() {
                    el.child(
                        self.map
                            .tiles(self.diagrams(), shell.ticket_width(), t, cx, |d| {
                                let links = shell
                                    .repo()
                                    .filter(|_| !shell.saved_columns_view())
                                    .and_then(|repo| shell.finished_action(repo, &d.id, t, cx))
                                    .or_else(|| self.needs(d, t, cx));
                                (None, links, None)
                            }),
                    )
                } else {
                    el.children(
                        shell
                            .repo()
                            .filter(|_| !shell.saved_columns_view())
                            .and_then(|repo| shell.finished_action(repo, &diagram.id, t, cx))
                            .map(Styled::px_4),
                    )
                    .when_some(self.needs(diagram, t, cx), |el, needs| {
                        el.child(
                            div()
                                .id(("focus-needs", self.current))
                                .px_4()
                                .max_h(px(112.))
                                .overflow_y_scroll()
                                .child(needs),
                        )
                    })
                    .child(self.surface(t, diagram, shell, cx))
                    .child(legend(
                        t,
                        shell.ticket_width(),
                        shell.saved_columns_view(),
                    ))
                }
            })
    }
    fn surface(&self, t: Theme, diagram: &Diagram, view: &Shell, cx: &Context<Shell>) -> Div {
        let camera = self.camera();
        let selected = self
            .selected
            .as_ref()
            .filter(|id| diagram.cards.iter().any(|c| &c.id == *id));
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
        let focus = selected.cloned();
        let edges = canvas(measured, move |bounds, (), window, app| {
            if let Some(d) = shell.read(app).graph.diagram() {
                d.paint(camera, focus.as_deref(), t, bounds.origin, window);
            }
        })
        .absolute()
        .size_full();
        div()
            .map(crate::hit!("Graph surface"))
            .tab_group()
            .tab_index(2)
            .tab_stop(false)
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .cursor(gpui::CursorStyle::OpenHand)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, _| {
                    s.gesture(Event::Press, e.position);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, e: &MouseUpEvent, _, cx| {
                    s.gesture(Event::Release, e.position);
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|s, e: &MouseUpEvent, _, _| s.gesture(Event::Cancel, e.position)),
            )
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if e.dragging() && s.graph.gesture != State::Idle {
                    s.gesture(Event::Drag, e.position);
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
            .child(edges)
            .children(self.surface_nodes(t, diagram, selected, view, cx))
    }

    fn surface_nodes(
        &self,
        t: Theme,
        diagram: &Diagram,
        selected: Option<&String>,
        view: &Shell,
        cx: &Context<Shell>,
    ) -> Vec<Div> {
        let camera = self.camera();
        let mut nodes = Vec::new();
        for card in &diagram.cards {
            let faded = selected.is_some_and(|id| {
                id != &card.id
                    && !diagram
                        .lines
                        .iter()
                        .any(|l| l.touches(id) && l.touches(&card.id))
            });
            let preview = self.batch.previewing();
            let highlighted = self.batch.ready.contains(&card.id);
            let badge = view
                .repo()
                .filter(|_| !camera.below_readable())
                .and_then(|repo| view.badge(repo, &card.id, t, cx));
            let action = (card.state != Work(Status::Closed)
                && camera.shortcut_fits(preview, badge.is_some()))
            .then(|| view.build_action(&card.id, crate::open_build::Placement::Graph, t, cx))
            .flatten();
            let (chosen, faded) = if preview {
                (highlighted, !highlighted)
            } else {
                (selected == Some(&card.id), faded)
            };
            let reading = view.graph_status(card);
            let mut node = camera.card(t, card, &reading, (chosen, faded), badge.is_some(), action);
            if let Some(badge) = badge {
                #[cfg(test)]
                let badge = measured_target(format!("badge-{}", card.id), badge, cx);
                node = node.child(badge.absolute().right_0().top_0());
            }
            nodes.push(node);
        }
        nodes
    }
}
pub(super) struct Gesture {
    from: State,
    hit: Option<String>,
    refused: bool,
}
impl Shell {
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
    pub(super) fn prepare_graph(
        &mut self,
        start: std::time::Instant,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let visible = self.finder_visible() && self.screen.graph() && self.repo().is_some();
        if self.graph.capture_motion.is_none() {
            self.graph
                .jump
                .prepare(visible && !self.graph.on_map(), window, cx);
        }
        self.graph
            .map
            .prepare_picker(visible && self.graph.on_map(), window, cx);
        // Combined tiles use summaries, not the hidden project’s animated diagrams.
        let animate = visible && !(self.all_projects() && self.graph.on_map());
        self.graph.animate(animate, self.started, start, cx);
        let has_graph = visible
            && ((self.all_projects() && self.graph.on_map()) || self.graph.diagram().is_some());
        if has_graph {
            // In narrow mode there is no divider to forward Tab into Graph.
            let desk_focused = self
                .desk_focus
                .as_ref()
                .is_some_and(|h| h.is_focused(window))
                && self.current() == crate::State::Graph;
            let g = &mut self.graph;
            g.prepare_batch(window, desk_focused, cx);
            if g.capture_motion.is_none()
                && let Some(Ok(diagrams)) = &g.diagrams
            {
                g.map
                    .prepare_tiles(diagrams, g.batch.root.as_ref(), window, cx);
            }
        }
    }
    pub(super) fn cancel_gesture(&mut self) {
        self.gesture(Event::Cancel, Point::default());
    }
    pub(super) fn cancelled(&mut self, action: Gesture) {
        self.observe_gesture(Event::Cancel, action);
    }
    fn gesture(&mut self, event: Event, p: Point<Pixels>) {
        if event == Event::Press {
            self.flush_wheel();
        }
        if event == Event::Cancel && self.graph.gesture == State::Idle {
            return;
        }
        let Some(action) = self.graph.pointer(event, p) else {
            return;
        };
        self.observe_gesture(event, action);
    }
    fn observe_gesture(&mut self, event: Event, action: Gesture) {
        if action.refused {
            self.record(Detail::Gesture(Transition {
                state: format!("{:?}", action.from),
                event: format!("{event:?}"),
                next: format!("{:?}", self.graph.gesture),
                refused: Some("NoPress".into()),
                target: None,
            }));
        } else if action.from == State::Pressed && event == Event::Drag {
            // Only now can we tell this was the start of a pan, not a click.
            self.record(Detail::Gesture(Transition {
                state: format!("{:?}", self.graph.press.0),
                event: format!("{:?}", Event::Press),
                next: format!("{:?}", action.from),
                refused: None,
                target: None,
            }));
        } else if action.from == State::Pressed && event == Event::Release {
            if action.hit.is_none() || action.hit == self.graph.selected {
                if self.screen.drawer() {
                    drop(self.pointer_transition(Nav::Close, None));
                }
            } else {
                drop(self.pointer_transition(Nav::Toggle, action.hit));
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
fn status_order(saved: bool) -> impl Iterator<Item = (StatusLabel, &'static str)> {
    crate::home::BOARD_COLUMNS
        .into_iter()
        .filter(move |_| saved)
        .map(|col| (StatusLabel::from_column(col), col.label()))
        .chain(
            ORDER
                .into_iter()
                .map(Some)
                .chain([None])
                .filter(move |_| !saved)
                .map(|state| {
                    let label = StatusLabel(state);
                    (label, label.label())
                }),
        )
}

impl Shell {
    pub(super) fn saved_columns_view(&self) -> bool {
        !self.watched() && (self.home_finder() || self.screen.list() || self.screen.graph())
    }
    fn graph_status(&self, card: &diagram::Card) -> Display {
        self.graph_status_in(self.repo(), card)
    }

    fn graph_status_in(&self, repo: Option<&Repository>, card: &diagram::Card) -> Display {
        if let Some(repo) = repo
            && let Some(ticket) = repo.get(&card.id)
        {
            return if self.saved_columns_view() {
                self.saved_ticket_display(repo, ticket)
            } else {
                self.ticket_display(repo, ticket)
            };
        }
        let state = match card.state {
            Work(Status::Building) => Some(TicketState::Building),
            Work(Status::Ready) => Some(TicketState::OnDeck),
            Work(Status::Closed) => Some(TicketState::Done),
            Work(Status::Blocked) => Some(TicketState::Blocked),
            Work(Status::Stalled) => Some(TicketState::Stuck),
            Backlog => None,
        };
        Display {
            status: StatusLabel(state),
            column: None,
            reason: None,
            #[cfg(test)]
            raw_reason: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn parity_graph(
        &self,
        repo: &Repository,
    ) -> std::collections::BTreeMap<String, crate::display_state::ParityStatus> {
        let live = self.open_build.card_live(self.live.as_ref());
        let built = graph::build(repo, None, live.as_deref())
            .expect("Graph builds from the frozen repository");
        let review = repo.review_edges().map(|(_, id)| id).collect();
        built
            .epics
            .iter()
            .flat_map(|epic| {
                Diagram::new(epic, repo, &review, live.as_deref(), None)
                    .cards
                    .into_iter()
                    .map(|card| {
                        let status = self.graph_status_in(Some(repo), &card).parity();
                        (card.id, status)
                    })
            })
            .collect()
    }
}

fn legend(t: Theme, width: u32, saved: bool) -> Div {
    let [_, _, blocked] = t.colors;
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap_2()
        .when(width < 660, Styled::gap_y_1)
        .px_4()
        .py_2()
        .text_xs()
        .text_color(rgb(t.muted));
    for (state, label) in status_order(saved) {
        row = row.child(
            div()
                .flex()
                .gap_1()
                .items_center()
                .child(state.mark(t, 11.))
                .map(crate::hit!(format!("Graph legend {label}")))
                .child(label),
        );
    }
    row = row.child(
        div()
            .flex()
            .gap_1()
            .items_center()
            .child(div().w(px(20.)).h(px(2.)).bg(rgb(blocked)))
            .child("Open blocker"),
    );
    let dashed = div()
        .flex()
        .items_center()
        .gap(px(2.))
        .w(px(20.))
        .child(div().w(px(5.)).h(px(2.)).bg(rgb(t.muted)))
        .child(div().w(px(5.)).h(px(2.)).bg(rgb(t.muted)))
        .child(div().w(px(5.)).h(px(2.)).bg(rgb(t.muted)));
    row = row.child(
        div()
            .flex()
            .gap_1()
            .items_center()
            .child(dashed)
            .child("Closed blocker")
            .map(crate::hit!("Graph legend Closed blocker")),
    );
    row.child(div().flex_1()).child(match graph_input::NATIVE {
        graph_input::Controls::Trackpad => "Scroll or drag to pan · Pinch or wheel to zoom",
        graph_input::Controls::Wheel => "Drag to pan · Scroll to zoom",
    })
}
impl Camera {
    // Borrow at most three pixels per side from the row gap. Keep the card
    // centered on its tracks and use the same rectangle for picking.
    fn card_bounds(self, origin: Pos) -> (Pos, Pos) {
        let center = self.project(sum(origin, point(0, HEIGHT / 2)));
        let natural = self.length(HEIGHT);
        let height = if natural >= 21 {
            natural.max(27)
        } else {
            natural
        };
        let top = difference(center, point(0, height.div_euclid(2)));
        let right = self.project(sum(origin, point(WIDTH, 0))).x;
        (top, point(right, top.y.saturating_add(height)))
    }
    // "unblocks N": muted, on the title line; compact cards have no title
    // line and keep it in the header.
    fn card_unblocks(self, card: &diagram::Card, closed: bool) -> Option<String> {
        (pixels(self.length(WIDTH)) >= px(155.)
            && !card.in_review
            && !closed
            && card.state != Work(Status::Building)
            && card.unblocks > 0)
            .then(|| format!("unblocks {}", card.unblocks))
    }

    fn card_secondary(
        self,
        t: Theme,
        card: &diagram::Card,
        closed: bool,
        compact: bool,
    ) -> Option<Div> {
        let unit = |n| pixels(self.length(n));
        // Below this card width the ID needs the whole row, so the secondary
        // labels drop out together, as "unblocks" always has.
        if unit(WIDTH) < px(155.) {
            return None;
        }
        if card.stage.as_ref().is_some_and(|stage| stage.off_graph) {
            return Some(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(t.foreground))
                    .map(crate::hit!(format!("node {} Off graph", card.id)))
                    .child("Off graph"),
            );
        }
        compact
            .then(|| self.card_unblocks(card, closed))
            .flatten()
            .map(|label| div().min_w_0().truncate().child(label))
    }

    const PULSE_PAD: u16 = 3;

    fn card_status(
        self,
        t: Theme,
        card: &diagram::Card,
        reading: &Display,
    ) -> Option<gpui::AnyElement> {
        if pixels(self.length(WIDTH)) < px(155.) {
            return None;
        }
        let status = reading.status;
        let label = reading.label();
        let content = div()
            .ml_auto()
            .flex_none()
            .text_color(rgb(status.emphasis(t)))
            .map(crate::hit!(format!("Graph node {} {label}", card.id)))
            .child(label);
        Some(match &reading.reason {
            Some(reason) => status::Reason {
                id: card.id.clone(),
                label,
                content,
                explanation: reason.clone(),
                theme: t,
            }
            .into_any_element(),
            None => content.into_any_element(),
        })
    }

    fn card_mark(self, t: Theme, card: &diagram::Card, status: StatusLabel) -> Div {
        let color = status.color(t);
        let mark_len = if self.below_readable() {
            9
        } else {
            u16::try_from(self.length(12).clamp(10, 16)).unwrap_or(12)
        };
        status
            .mark(t, f32::from(mark_len))
            .relative()
            .map(crate::hit!(format!("node {} mark", card.id)))
            .when(!self.below_readable() && card.sample.light > 0, |dot| {
                let ring_len = mark_len.saturating_add(Self::PULSE_PAD.saturating_mul(2));
                let pulse_offset =
                    f32::from(i16::try_from(Self::PULSE_PAD).unwrap_or(3).saturating_neg());
                let opacity = std::time::Duration::from_millis(card.sample.light)
                    .div_duration_f32(std::time::Duration::from_millis(100));
                dot.child(
                    div()
                        .absolute()
                        .top(px(pulse_offset))
                        .left(px(pulse_offset))
                        .size(px(f32::from(ring_len)))
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(color).opacity(opacity))
                        .map(crate::hit!(format!("node {} pulse", card.id))),
                )
            })
    }

    fn shortcut_fits(self, preview: bool, badge: bool) -> bool {
        !preview
            && !badge
            && !self.below_readable()
            && self.length(WIDTH) >= 142
            && self.length(HEIGHT) >= 42
    }

    fn card(
        self,
        t: Theme,
        card: &diagram::Card,
        reading: &Display,
        (chosen, faded): (bool, bool),
        badge: bool,
        action: Option<crate::open_build::Action>,
    ) -> Div {
        use crate::open_build::Action;
        let (head, tail) = match action {
            Some(Action::Open(button)) => (Some(button), None),
            Some(Action::Remote(notice) | Action::Ended(notice)) => (None, Some(notice)),
            None => (None, None),
        };
        let closed = reading.status.0 == Some(TicketState::Done);
        let (min, max) = self.card_bounds(card.origin);
        let p = min.map(pixels);
        let dimensions = difference(max, min).map(pixels);
        let unit = |n| pixels(self.length(n));
        let compact = dimensions.y < px(27.);
        let mark = self.card_mark(t, card, reading.status);
        let node = div()
            .absolute()
            .left(p.x)
            .top(p.y)
            .w(dimensions.x)
            .h(dimensions.y)
            .overflow_hidden()
            .cursor_pointer()
            .border_color(rgb(if chosen { t.accent } else { t.border }))
            .bg(rgb(if chosen { t.border } else { t.surface }))
            .hover(|s| s.bg(rgb(t.border)))
            .when(faded, |s| s.opacity(0.35))
            .map(crate::hit!(card.id.clone()));
        let id = div()
            .flex_none()
            .min_w_0()
            .truncate()
            .font_family(crate::theme::mono_cached())
            .map(crate::hit!(format!("node {} id", card.id)))
            .child(card.id.clone());
        if self.below_readable() {
            let font_size = if self.percent >= 35 { 9. } else { 8. };
            return node
                .flex()
                .items_center()
                .justify_center()
                .gap(px(3.))
                .px(px(2.))
                .border_b_1()
                .child(mark.flex_none())
                .child(
                    id.text_color(rgb(t.foreground))
                        .text_size(px(font_size))
                        .line_height(px(10.)),
                );
        }
        let meta = div()
            .when(badge, Styled::pr_3)
            .flex()
            .items_center()
            .gap(unit(6).max(px(f32::from(Self::PULSE_PAD.saturating_add(2)))))
            .text_color(rgb(t.muted))
            .text_size(unit(11).max(if unit(WIDTH) < px(75.) {
                px(8.)
            } else {
                px(9.)
            }))
            .line_height(unit(16).max(px(9.)))
            .child(mark)
            .child(
                id.text_color(rgb(t.accent))
                    .text_size(unit(11).max(px(10.))),
            )
            .children(self.card_secondary(t, card, closed, compact))
            .children(self.card_status(t, card, reading))
            .children(head.map(Styled::ml_auto));
        node.rounded(unit(6))
            .px(unit(8).max(px(6.)))
            .when(!compact && dimensions.y < px(36.), |s| s.gap(px(2.)))
            .flex()
            .flex_col()
            .justify_center()
            .border_1()
            .child(meta)
            .when(!compact, |s| {
                s.child(self.card_title(t, card, tail, self.card_unblocks(card, closed)))
            })
    }

    fn card_title(
        self,
        t: Theme,
        card: &diagram::Card,
        tail: Option<Div>,
        unblocks: Option<String>,
    ) -> Div {
        let unit = |n| pixels(self.length(n));
        let title = div()
            .text_size(pixels(self.length(12)).max(px(10.)))
            .line_height(pixels(self.length(18)).max(px(10.)))
            .text_color(rgb(
                if card.state == Work(Status::Closed) || card.finished {
                    t.muted
                } else {
                    t.foreground
                },
            ))
            .truncate()
            .map(crate::hit!(format!("node {} title", card.id)))
            .child(card.title.clone());
        if tail.is_some() || unblocks.is_some() {
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(title.min_w_0().flex_1())
                .children(unblocks.map(|label| {
                    div()
                        .flex_none()
                        .text_size(unit(11).max(px(10.)))
                        .text_color(rgb(t.muted))
                        .map(crate::hit!(format!("node {} unblocks", card.id)))
                        .child(label)
                }))
                .children(tail)
        } else {
            title
        }
    }
}
