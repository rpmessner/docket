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
#[cfg(test)]
mod tests;

use crate::{Event as Nav, Shell, theme::Theme};
use diagram::{Diagram, HEIGHT, WIDTH};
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
    jump: breadcrumb::Jump,
    pub(crate) map: crate::overview::Overview,
    projects: Option<Vec<crate::board::Project>>,
    #[cfg(test)]
    pub(crate) graph_targets: std::collections::BTreeMap<String, Point<Pixels>>,
    diagrams: Option<std::io::Result<Vec<Diagram>>>,
    playback: motion::Playback,
    pub(super) capture_motion: Option<bool>,
    pub(super) controls: graph_input::Controls,
    anchor: Option<Pos>,
    current: usize,
    parked_epic: Option<String>,
    board_only: bool,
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
            jump: breadcrumb::Jump::default(),
            map: crate::overview::Overview::default(),
            projects: None,
            #[cfg(test)]
            graph_targets: std::collections::BTreeMap::new(),
            diagrams: None,
            playback: motion::Playback::default(),
            capture_motion: None,
            controls: graph_input::NATIVE,
            anchor: None,
            current: 0,
            parked_epic: None,
            board_only: false,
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
        self.map.leave_graph();
        self.selected = None;
        self.invalidate();
    }
    pub(super) fn many_epics(&self) -> bool {
        self.diagrams().len() >= 3
    }
    pub(super) fn resume(&mut self) -> Option<String> {
        if std::mem::take(&mut self.board_only) && !self.on_map() {
            drop(self.map.navigate(crate::overview::Event::Return, None));
        }
        self.parked_epic.take()
    }
    pub(super) fn invalidate(&mut self) {
        self.diagrams = None;
        self.projects = None;
    }
    pub(crate) fn projects(&self) -> &[crate::board::Project] {
        self.projects.as_deref().unwrap_or_default()
    }
    pub(crate) fn prepare_board(&mut self, repo: &Repository, live: Option<&BTreeSet<String>>) {
        if self.projects.is_some() {
            return;
        }
        let projects = crate::board::projects(repo, live);
        if let Some(id) = self.board_epic()
            && !projects
                .iter()
                .any(|p| p.id.as_deref().unwrap_or(crate::board::UNASSIGNED) == id)
        {
            self.parked_epic = None;
            self.board_only = false;
            self.framing = Framing::Opening;
            drop(self.map.navigate(crate::overview::Event::Return, None));
        }
        self.projects = Some(projects);
        if self.board_has_map() {
            self.map.load(self.projects().len());
        }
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
            if graph.epics.len() < 3 && requested.as_deref() == Some(crate::board::UNASSIGNED) {
                drop(self.map.navigate(crate::overview::Event::Return, None));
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
                .map(|epic| Diagram::new(epic, repo, &review, card_live, stages))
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
            | Nav::ShowTimeline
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
            | Nav::ShowTimeline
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
                .child("This repo has no epics. Tickets without a parent are on the Board.");
        };
        let bar = if self.on_map() {
            self.map.map_bar(t, cx)
        } else {
            // Keep the existing batch action first in Graph's tab order.
            self.focus_bar(t, diagram, shell.ticket_width(), cx)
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
            .child(self.batch_bar(t, diagram, cx))
            .map(|el| {
                if self.on_map() {
                    el.child(self.map.tiles(
                        self.diagrams(),
                        crate::overview::TileSource::Local(None),
                        shell.ticket_width(),
                        t,
                        cx,
                        |d| {
                            let links = shell
                                .repo()
                                .and_then(|repo| shell.finished_action(repo, &d.id, t, cx))
                                .or_else(|| self.needs(d, t, cx));
                            (None, links, None)
                        },
                    ))
                } else {
                    el.children(
                        shell
                            .repo()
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
                    .child(legend(t, shell.ticket_width()))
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
            let mut node = camera.card(t, card, (chosen, faded), badge.is_some(), action);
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
        // Combined tiles use summaries, not the hidden project’s animated diagrams.
        let animate = visible && !(self.all_projects() && self.graph.on_map());
        self.graph.animate(animate, self.started, start, cx);
        let board = self.finder_visible()
            && self.finder() == crate::State::Dashboard
            && (self.graph.on_map() || self.graph.board_epic().is_some());
        let has_graph = visible
            && ((self.all_projects() && self.graph.on_map()) || self.graph.diagram().is_some());
        let has_board = board && (self.repo().is_some() || !self.ticket_repos().is_empty());
        if has_graph || has_board {
            // After a tab switch the desk may own the fallback focus. In narrow
            // mode there is no divider to forward Tab into the Graph.
            let desk_focused = self
                .desk_focus
                .as_ref()
                .is_some_and(|h| h.is_focused(window))
                && matches!(
                    self.current(),
                    crate::State::Graph | crate::State::Dashboard
                );
            if board && !self.all_projects() && self.graph.on_map() {
                self.board_finished.prepare(cx);
            }
            let g = &mut self.graph;
            g.prepare_batch(window, desk_focused, cx);
            if g.capture_motion.is_none() {
                if board {
                    g.map.prepare_tiles(
                        g.projects.as_deref().unwrap_or_default(),
                        g.batch.root.as_ref(),
                        window,
                        cx,
                    );
                } else if let Some(Ok(diagrams)) = &g.diagrams {
                    g.map
                        .prepare_tiles(diagrams, g.batch.root.as_ref(), window, cx);
                }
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
fn diagram_display_order() -> impl Iterator<Item = DiagramState> {
    Status::DISPLAY_ORDER.into_iter().map(Work).chain([Backlog])
}

fn diagram_color(t: Theme, state: DiagramState) -> u32 {
    match state {
        Work(state) => t.color(state),
        Backlog => t.muted,
    }
}

fn diagram_mark(state: DiagramState, color: u32, size: f32) -> Div {
    match state {
        Work(state) => Theme::state_mark_colored(state, color, size),
        Backlog => div()
            .flex_none()
            .child(crate::theme::Icon::Layers.draw(size, color)),
    }
}

fn legend(t: Theme, width: u32) -> Div {
    let [_, _, blocked] = t.colors;
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap_4()
        .when(width < 660, Styled::gap_x_2)
        .px_4()
        .py_2()
        .text_xs()
        .text_color(rgb(t.muted));
    for state in diagram_display_order() {
        let label = state.label();
        row = row.child(
            div()
                .flex()
                .gap_1()
                .items_center()
                .child(diagram_mark(state, diagram_color(t, state), 11.))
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
        if card.state == Work(Status::Building) {
            return Some(stages::metadata(card.stage.as_ref(), &card.id, t));
        }
        let unblocks = if compact {
            self.card_unblocks(card, closed)
        } else {
            None
        };
        if !(card.in_review || card.go.is_some() || unblocks.is_some()) {
            return None;
        }
        Some(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_end()
                .gap(unit(6))
                .when(card.in_review, |m| {
                    m.child(
                        div()
                            .map(crate::hit!(format!("node {} in review", card.id)))
                            .child("in review"),
                    )
                })
                .when_some(card.go.as_ref(), |m, label| {
                    m.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(t.muted))
                            .map(crate::hit!(format!("node {} {label}", card.id)))
                            .child(label.clone()),
                    )
                })
                .children(unblocks),
        )
    }

    const PULSE_PAD: u16 = 3;

    fn card_status(self, t: Theme, card: &diagram::Card) -> Option<Div> {
        if card.state == Work(Status::Building) {
            return None;
        }
        (pixels(self.length(WIDTH)) >= px(155.) && card.go.is_none() && !card.in_review).then(
            || {
                let label = card.state.label();
                div()
                    .ml_auto()
                    .flex_none()
                    .text_color(rgb(diagram_color(t, card.state)))
                    .map(crate::hit!(format!("Graph node {} {label}", card.id)))
                    .child(label)
            },
        )
    }

    fn card_mark(self, card: &diagram::Card, color: u32) -> Div {
        let mark_len = if self.below_readable() {
            9
        } else {
            u16::try_from(self.length(12).clamp(10, 16)).unwrap_or(12)
        };
        diagram_mark(card.state, color, f32::from(mark_len))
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
        (chosen, faded): (bool, bool),
        badge: bool,
        action: Option<crate::open_build::Action>,
    ) -> Div {
        use crate::open_build::Action;
        let hide_stale_mark =
            matches!(&action, Some(Action::Ended(_))) && card.state == Work(Status::Building);
        let (head, tail) = match action {
            Some(Action::Open(button)) => (Some(button), None),
            Some(Action::Remote(notice) | Action::Ended(notice)) => (None, Some(notice)),
            None => (None, None),
        };
        let color = if card.finished {
            t.closed
        } else if card.state == Work(Status::Ready) && card.in_review {
            t.accent
        } else {
            diagram_color(t, card.state)
        };
        let closed = matches!(card.state, Work(Status::Closed));
        let (min, max) = self.card_bounds(card.origin);
        let p = min.map(pixels);
        let dimensions = difference(max, min).map(pixels);
        let unit = |n| pixels(self.length(n));
        let compact = dimensions.y < px(27.);
        let mark = self.card_mark(card, color);
        let node = div()
            .absolute()
            .left(p.x)
            .top(p.y)
            .w(dimensions.x)
            .h(dimensions.y)
            .overflow_hidden()
            .cursor_pointer()
            .border_color(rgb(if chosen { t.accent } else { color }))
            .bg(rgb(if chosen { t.border } else { t.surface }))
            .hover(|s| s.bg(rgb(t.border)))
            .when(faded, |s| s.opacity(0.35))
            .map(crate::hit!(card.id.clone()));
        let id = div()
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
            .when(!hide_stale_mark, |d| d.child(mark))
            .child(
                id.text_color(rgb(t.accent))
                    .text_size(unit(11).max(px(10.))),
            )
            .children(self.card_secondary(t, card, closed, compact))
            .when(!hide_stale_mark, |d| d.children(self.card_status(t, card)))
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
            .text_color(rgb(if card.state == Work(Status::Closed) {
                t.muted
            } else {
                t.foreground
            }))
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
