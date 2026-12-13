use crate::{Effect, Event, Shell, State, graph, model, navigation};
use docket_wire::{Action, Reply, Request};
use docket_wire::{Detail, Transition, WindowState};
use gpui::{Context, Pixels, Point, ScrollHandle};
use std::{io, time::Instant};

#[derive(Default)]
pub(super) struct Scroll {
    pub board: ScrollHandle,
    pub questions: ScrollHandle,
    pub preview: ScrollHandle,
    pub timeline: ScrollHandle,
    pub drawer: ScrollHandle,
    pub repos: ScrollHandle,
    pub notices: ScrollHandle,
    pub finished: ScrollHandle,
}
impl Scroll {
    pub(super) fn copy(&self) -> Self {
        fn copy(handle: &ScrollHandle) -> ScrollHandle {
            let new = ScrollHandle::new();
            new.set_offset(handle.offset());
            new
        }
        Self {
            board: copy(&self.board),
            questions: copy(&self.questions),
            preview: copy(&self.preview),
            timeline: copy(&self.timeline),
            drawer: copy(&self.drawer),
            repos: copy(&self.repos),
            notices: copy(&self.notices),
            finished: copy(&self.finished),
        }
    }
}
fn xy(p: Point<Pixels>) -> [f32; 2] {
    [p.x.into(), p.y.into()]
}
pub(super) fn control(event: Event) -> Option<&'static str> {
    Some(match event {
        Event::Home => "Board",
        Event::Close => "Close",
        Event::ShowGraph => "Graph",
        Event::ShowQuestions => "Questions",
        Event::ShowTimeline => "Timeline",
        Event::ShowList => "List",
        Event::ShowPulls => "Pull requests",
        Event::Next => "Next epic",
        Event::Previous => "Previous epic",
        Event::ZoomIn => "Zoom in",
        Event::ZoomOut => "Zoom out",
        Event::Reset => "Reset view",
        Event::Back => "Back",
        Event::Inspect
        | Event::Accept
        | Event::Choose
        | Event::Write
        | Event::AskEvidence
        | Event::Defer
        | Event::Reopen
        | Event::Resend
        | Event::Go
        | Event::Ungo
        | Event::Mark
        | Event::OpenDocument
        | Event::Pick
        | Event::Switch
        | Event::Toggle => return None,
    })
}
impl Shell {
    pub(super) fn repo(&self) -> Option<&docket_core::Repository> {
        self.model.as_ref()?.repos.get(self.repo)?.readable()
    }
    pub(super) fn state(&self) -> WindowState {
        let graph = self.screen.graph();
        let (selection, zoom, pan) = self.graph.state();
        WindowState {
            pid: std::process::id(),
            screen: format!("{:?}", self.current()),
            layout: format!("{:?}", self.desk.layout),
            tickets: format!(
                "{:?}",
                self.desk
                    .parked
                    .as_ref()
                    .filter(|p| !p.0.pulls())
                    .map_or(self.screen, |p| p.0)
            ),
            ticket_selection: if self.screen.pulls() {
                self.desk.parked.as_ref().and_then(|p| {
                    if p.0.graph() {
                        selection.map(str::to_owned)
                    } else {
                        p.1.clone()
                    }
                })
            } else {
                self.ticket_id().map(str::to_owned)
            },
            decisions: format!(
                "{:?}",
                if self.screen.pulls() {
                    self.screen
                } else {
                    self.parked_pull().unwrap_or(self.desk.decision)
                }
            ),
            question: self
                .desk
                .engaged
                .clone()
                .or_else(|| self.desk.question.clone()),
            decision_repo: self
                .desk
                .pinned
                .as_ref()
                .map(|p| p.repo.clone())
                .or_else(|| self.repo().map(|r| model::name(&r.root))),
            viewer: self
                .viewer
                .as_ref()
                .and_then(|v| v.path())
                .map(str::to_owned),
            recorded_open: self.evidence.recorded.clone(),
            repo: self
                .model
                .as_ref()
                .and_then(|m| m.repos.get(self.repo))
                .map(|r| model::name(&r.root)),
            selection: if self.current() == self.desk.decision {
                self.desk.question.clone()
            } else if graph {
                selection.map(str::to_owned)
            } else {
                self.selected.clone()
            },
            question_exits: self.inbox.phases(),
            pulls: self.pulls.numbers(),
            pulls_by_repo: self
                .model
                .iter()
                .flat_map(|m| m.repos.iter().enumerate())
                .filter_map(|(i, r)| self.pull_count(i).map(|n| (r.root.clone(), n)))
                .collect(),
            waiting_by_repo: self
                .model
                .iter()
                .flat_map(|m| m.repos.iter())
                .enumerate()
                .map(|(index, repo)| (repo.root.clone(), self.waiting_count(index)))
                .collect(),
            epic: self.epic(),
            zoom: graph.then_some(zoom),
            pan: graph.then_some(pan),
            scroll: docket_wire::Scroll {
                board: xy(self.scroll.board.offset()),
                questions: xy(self.scroll.questions.offset()),
                timeline: xy(self.scroll.timeline.offset()),
                list: xy(self.list_scroll.0.borrow().base_handle.offset()),
                drawer: xy(self.scroll.drawer.offset()),
                repos: xy(self.scroll.repos.offset()),
                notices: xy(self.scroll.notices.offset()),
                finished: xy(self.scroll.finished.offset()),
            },
            size: [self.size.width.into(), self.size.height.into()],
        }
    }
    fn epic(&self) -> Option<String> {
        if self.screen.graph() {
            self.selected.clone()
        } else {
            self.repo()?.get(self.selected.as_deref()?)?.parent.clone()
        }
    }
    pub(super) fn record(&self, detail: Detail) {
        if let Some(log) = &self.journal {
            log.record(
                self.source,
                self.repo().map(|r| model::name(&r.root)),
                self.epic(),
                detail,
            );
        }
    }
    pub(super) fn slow(&self, kind: &str, start: Instant) {
        let ms = start.elapsed().as_millis();
        if ms > 50 {
            let ms = ms.try_into().unwrap_or(u64::MAX);
            self.record(if kind == "reload" {
                Detail::Reload { ms }
            } else {
                Detail::Frame { ms }
            });
        }
    }
    pub(super) fn click(&self, hit: Option<&str>) {
        self.record(Detail::Click {
            hit: hit.map(str::to_owned),
        });
    }
    pub(super) fn activate(
        &mut self,
        event: Event,
        target: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.pointer_transition(event, target).is_ok() {
            cx.notify();
        }
    }
    pub(super) fn pointer_transition(
        &mut self,
        event: Event,
        target: Option<String>,
    ) -> Result<(), String> {
        self.flush_wheel();
        self.handled_release = true;
        self.source = "click";
        let result = self.transition(event, target);
        self.source = "window";
        result
    }
    pub(super) fn prepare(&mut self) {
        if self.screen.graph()
            && let Some(repo) = self
                .model
                .as_ref()
                .and_then(|m| m.repos.get(self.repo)?.readable())
            && let Some(cancelled) =
                self.graph
                    .prepare(repo, self.live.as_ref(), &mut self.selected)
        {
            self.cancelled(cancelled);
        }
    }
    pub(super) fn transition(
        &mut self,
        event: Event,
        target: Option<String>,
    ) -> Result<(), String> {
        if event == Event::ShowQuestions {
            return self.decision_transition(event, target);
        }
        let from = self.current();
        if self.screen.pulls()
            && matches!(
                event,
                Event::Home | Event::ShowList | Event::ShowTimeline | Event::ShowGraph
            )
        {
            self.restore_parked();
        }
        let target = if event == Event::Switch {
            self.repo().map(|r| model::name(&r.root))
        } else {
            target
        };
        let hit = target.as_deref().or_else(|| control(event));
        if self.source == "click" {
            self.click(hit);
        }
        let result = self.apply_transition(event, target.as_deref());
        self.log_transition(
            from,
            event,
            target.or_else(|| control(event).map(str::to_owned)),
            result.as_ref().err(),
        );
        result
    }
    pub(super) fn apply_transition(
        &mut self,
        event: Event,
        target: Option<&str>,
    ) -> Result<(), String> {
        let from = self.screen;
        let result = navigation::step(from, event).map_err(|e| format!("{e:?}"));
        if let Ok(next) = result {
            if event == Event::ShowPulls && !from.pulls() {
                self.desk.parked = Some((from, self.selected.clone(), self.document.clone()));
            }
            if event != Event::Switch {
                self.layout(if next.to.pulls() {
                    crate::desk::Event::Decisions
                } else {
                    crate::desk::Event::Tickets
                });
            }
            if from.graph() {
                self.graph.dismiss_batch();
            }
            if from.graph() && !matches!(event, Event::Toggle | Event::ZoomIn | Event::ZoomOut) {
                self.cancel_gesture();
            }
            if matches!(event, Event::Switch | Event::ShowGraph) {
                self.graph = graph::Viewport::default();
            }
            if matches!(event, Event::Switch | Event::ShowTimeline) {
                self.time_view = crate::timeline::Viewport::default();
                self.scroll.timeline = ScrollHandle::default();
            }
            self.screen = next.to;
            if self.screen == State::Pulls {
                self.pulls.navigate(event);
            }
            for effect in next.effects {
                match effect {
                    Effect::Clear => {
                        if !from.graph()
                            || !self.screen.graph()
                            || matches!(event, Event::Switch | Event::ShowGraph)
                        {
                            self.selected = None;
                        }
                        self.document = None;
                    }
                    Effect::Select => {
                        if !self.screen.graph() {
                            self.selected = target.map(str::to_owned);
                        }
                        self.document = None;
                    }
                    Effect::ReadDocument => self.document = target.map(str::to_owned),
                    Effect::Return => {
                        self.document = None;
                    }
                    Effect::Preview => self.selected = target.map(str::to_owned),
                    Effect::WriteGo => return self.write_go(target, event == Event::Go),
                    Effect::Respond => (),
                }
            }
            if matches!(event, Event::ShowGraph | Event::ShowQuestions) {
                self.selected = target.map(str::to_owned);
            }
            if event == Event::Switch {
                self.inbox = crate::questions::Inbox::default();
                self.scroll.questions = ScrollHandle::default();
                if let Some((state, _, _)) = self.desk.parked.as_mut() {
                    *state = navigation::step(*state, Event::Switch)
                        .map_err(|e| format!("{e:?}"))?
                        .to;
                    self.desk.parked = Some((*state, None, None));
                }
                if self.desk.pinned.is_none() {
                    self.dismiss_decision();
                }
            }
            if !next.effects.is_empty() && !next.effects.contains(&Effect::Respond) {
                self.evidence.clear();
            }
            if event == Event::Switch && self.desk.pinned.is_none() {
                self.viewer = None;
            }
            self.prepare();
            if self.screen.graph() {
                self.graph.apply(event, target, &mut self.selected);
            }
            if !next.effects.is_empty() && !next.effects.contains(&Effect::Respond) {
                self.scroll.drawer = ScrollHandle::default();
                self.refresh_drawer();
            }
        }
        result.map(|_| ())
    }
    pub(super) fn log_transition(
        &self,
        from: State,
        event: Event,
        target: Option<String>,
        error: Option<&String>,
    ) {
        self.record(Detail::Navigation(Transition {
            state: format!("{from:?}"),
            event: format!("{event:?}"),
            next: format!("{:?}", self.current()),
            refused: error.cloned(),
            // Never echo arbitrary command arguments into the persistent log.
            target: target.filter(|_| error.is_none()),
        }));
        if error.is_none() && matches!(event, Event::ZoomIn | Event::ZoomOut) {
            let (_, percent, pan) = self.graph.state();
            self.record(Detail::Zoom {
                percent,
                pan,
                delta: None,
                position: None,
            });
        }
    }
    fn validate(&self, event: Event, target: Option<&str>) -> Result<(), String> {
        // Let transition record the machine's own refusal before any target guard.
        if navigation::step(self.screen, event).is_err() {
            return Ok(());
        }
        if event == Event::OpenDocument
            && !self
                .drawer
                .documents
                .iter()
                .any(|d| Some(d.as_str()) == target)
        {
            return Err("not a ticket document".into());
        }
        if event == Event::Pick && self.screen.pulls() {
            return target
                .filter(|url| self.has_pull(url))
                .map(|_| ())
                .ok_or_else(|| "not an open pull request".into());
        }
        if event == Event::Pick
            && self.screen.drawer()
            && !self.screen.document()
            && target.is_some_and(|id| self.drawer.links(id))
        {
            return Ok(());
        }
        if self.screen.graph()
            && self.screen.drawer()
            && self.ticket_width() < 860
            && matches!(
                event,
                Event::Next
                    | Event::Previous
                    | Event::Reset
                    | Event::ZoomIn
                    | Event::ZoomOut
                    | Event::Toggle
            )
        {
            return Err("graph is hidden".into());
        }
        if matches!(event, Event::Pick | Event::ShowGraph)
            && let Some(id) = target
        {
            if self.screen.list() && event == Event::Pick {
                if (!self.screen.drawer() || self.ticket_width() >= 860) && self.list_contains(id) {
                    return Ok(());
                }
                return Err("not a list target".into());
            }
            if self.screen.timeline() && event == Event::Pick {
                if (!self.screen.drawer() || self.ticket_width() >= 860)
                    && self.timeline().is_some_and(|chart| chart.contains(id))
                {
                    return Ok(());
                }
                return Err("not a timeline target".into());
            }
            let board = self.screen == State::Dashboard
                || (matches!(self.screen, State::Reading | State::Document)
                    && self.ticket_width() >= 860);
            if !board
                || !self.repo().is_some_and(|r| {
                    docket_core::graph::dashboard(r, self.live.as_ref())
                        .rows
                        .iter()
                        .any(|row| {
                            let mode = self.filters().board;
                            row.cells
                                .iter()
                                .zip(crate::list::COLUMNS)
                                .any(|(cell, state)| {
                                    mode.visible(state)
                                        && if event == Event::ShowGraph {
                                            cell.count > 0 && row.epic_id == Some(id)
                                        } else {
                                            cell.cards.iter().any(|c| c.ticket.id == id)
                                        }
                                })
                        })
                })
            {
                return Err("not a board target".into());
            }
        }
        if !self.graph.available(event, target) {
            return Err("not a graph target".into());
        }
        Ok(())
    }
    fn check_pane(&self, action: &Action) -> Result<(), String> {
        let decision = match action {
            Action::Repo(_)
            | Action::Tickets
            | Action::Decisions
            | Action::Focus
            | Action::ViewerNext
            | Action::ViewerPrevious
            | Action::ViewerClose => return Ok(()),
            Action::Answer(..)
            | Action::Evidence(..)
            | Action::Question(_)
            | Action::Questions
            | Action::Pulls => true,
            Action::Back | Action::Close
                if self.current() == State::Evidence || self.desk.pinned.is_some() =>
            {
                self.desk.layout.decisions()
            }
            Action::Board | Action::Graph(_) | Action::List | Action::Timeline => false,
            Action::Select(_)
            | Action::Go(_)
            | Action::Ungo(_)
            | Action::Document(_)
            | Action::Back
            | Action::Close
            | Action::Next
            | Action::Previous
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::Reset => {
                if !self.tickets_visible() && !self.screen.pulls() {
                    return Err("Open Tickets first.".into());
                }
                false
            }
        };
        if self.viewer.is_some()
            && (self.screen.pulls() || self.desk.image_question.is_some() == decision)
        {
            return Err("Close the image viewer first.".into());
        }
        Ok(())
    }
    fn send(&mut self, action: Action) -> Result<(), String> {
        use crate::viewer::Event as Image;
        self.check_pane(&action)?;
        self.prepare();
        let (event, target) = match action {
            Action::ViewerNext => return self.viewer_event(Image::Next, None),
            Action::ViewerPrevious => return self.viewer_event(Image::Previous, None),
            Action::ViewerClose => return self.viewer_event(Image::Close, None),
            Action::Focus => return self.pane(crate::desk::Event::Focus),
            Action::Tickets => return self.pane(crate::desk::Event::Tickets),
            Action::Decisions => return self.pane(crate::desk::Event::Decisions),
            Action::List => (Event::ShowList, None),
            Action::Back | Action::Close
                if self.desk.layout.decisions() && self.desk.pinned.is_some() =>
            {
                self.dismiss_decision();
                return Ok(());
            }
            Action::Back | Action::Close if self.current() == State::Evidence => {
                return self.decision_transition(
                    if matches!(action, Action::Back) {
                        Event::Back
                    } else {
                        Event::Close
                    },
                    None,
                );
            }
            Action::Board => (Event::Home, None),
            Action::Graph(id) => (Event::ShowGraph, id),
            Action::Questions => (Event::ShowQuestions, None),
            Action::Timeline => (Event::ShowTimeline, None),
            Action::Pulls => (Event::ShowPulls, None),
            Action::Question(id) => {
                return self.question_action(&id, crate::questions::Command::Focus);
            }
            Action::Evidence(id, n) => {
                return self.question_action(&id, crate::questions::Command::Inspect(n));
            }
            Action::Answer(id, response) => {
                return self.question_action(&id, crate::questions::Command::Reply(response));
            }
            Action::Go(id) => (Event::Go, Some(id)),
            Action::Ungo(id) => (Event::Ungo, Some(id)),
            Action::Close => (Event::Close, None),
            Action::Document(name) => (Event::OpenDocument, Some(name)),
            Action::Back => (Event::Back, None),
            Action::Next => (Event::Next, None),
            Action::Previous => (Event::Previous, None),
            Action::ZoomIn => (Event::ZoomIn, None),
            Action::ZoomOut => (Event::ZoomOut, None),
            Action::Reset => (Event::Reset, None),
            Action::Select(id)
                if self.screen.graph()
                    && self.ticket_id() == Some(&id)
                    && self.graph.available(Event::Toggle, Some(&id))
                    && self.ticket_width() >= 860 =>
            {
                (Event::Close, None)
            }
            Action::Select(id)
                if self.screen.graph() && (self.screen.document() || !self.drawer.links(&id)) =>
            {
                (Event::Toggle, Some(id))
            }
            Action::Select(id) => (Event::Pick, Some(id)),
            Action::Repo(name) => {
                let mut hits = self
                    .model
                    .iter()
                    .flat_map(|m| m.repos.iter())
                    .enumerate()
                    .filter(|(_, r)| model::name(&r.root) == name);
                let Some((index, _)) = hits.next().filter(|_| hits.next().is_none()) else {
                    let reason = String::from("unknown or ambiguous repo");
                    self.log_transition(self.screen, Event::Switch, None, Some(&reason));
                    return Err(reason);
                };
                self.change_repo(index);
                (Event::Switch, Some(name))
            }
        };
        if let Err(reason) = self.validate(event, target.as_deref()) {
            self.log_transition(self.screen, event, None, Some(&reason));
            return Err(reason);
        }
        if event == Event::OpenDocument
            && navigation::step(self.screen, event).is_ok()
            && let Some(name) = target.as_deref()
        {
            let result = self.open_listed(name);
            self.evidence.error = result.as_ref().err().cloned();
            return result;
        }
        self.transition(event, target)
    }
    pub(super) fn request(&mut self, request: Request) -> (Reply, Vec<u8>) {
        let result = match request {
            Request::State => Ok((Reply::State(Box::new(self.state())), Vec::new())),
            Request::Send(action) => {
                self.flush_wheel();
                self.source = "send";
                let result = self.send(action);
                self.source = "window";
                result.map(|()| (Reply::State(Box::new(self.state())), Vec::new()))
            }
            Request::Events { since, cursor } => self
                .journal
                .as_ref()
                .ok_or_else(|| io::Error::other("window log unavailable"))
                .and_then(|j| j.events(since, cursor))
                .map(|(next, bytes)| (Reply::Events(next), bytes))
                .map_err(|e| e.to_string()),
            Request::Shot => self.shot().map(|bytes| {
                (
                    Reply::Shot(bytes.len().try_into().unwrap_or(u64::MAX)),
                    bytes,
                )
            }),
        };
        result.unwrap_or_else(|e| (Reply::Error(e), Vec::new()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{journal::Journal, navigation::TABLE};
    #[test]
    fn every_navigation_pair_records_the_real_outcome() {
        let tmp = tempfile::tempdir().expect("log");
        for row in TABLE {
            for &from in row.from {
                let mut shell = Shell::empty(Some(Journal(tmp.path().to_owned())));
                shell.screen = from;
                if from.pulls() {
                    shell.desk.parked = Some((State::Dashboard, None, None));
                }
                let result = shell.transition(row.event, None);
                // Approval also requires a real ticket in the drawer.
                assert_eq!(
                    result.is_ok(),
                    row.result.is_ok() && !matches!(row.event, Event::Go | Event::Ungo)
                );
                let records = shell.records().expect("log");
                let entry = records
                    .iter()
                    .rev()
                    .find_map(|r| {
                        if let Detail::Navigation(t) = &r.detail {
                            Some(t)
                        } else {
                            None
                        }
                    })
                    .expect("transition");
                assert_eq!(entry.state, format!("{from:?}"));
                assert_eq!(entry.event, format!("{:?}", row.event));
                assert_eq!(
                    entry.next,
                    format!("{:?}", row.result.map_or(from, |r| r.to))
                );
                assert_eq!(entry.refused.is_some(), result.is_err());
            }
        }
    }
    #[test]
    fn gpui_distinguishes_empty_space_from_a_tab_click() {
        use gpui::{
            AppContext, HeadlessAppContext, MouseDownEvent, MouseUpEvent, PlatformInput, point, px,
            size,
        };
        let tmp = tempfile::tempdir().expect("state");
        let mut app = HeadlessAppContext::new(gpui_platform::current_platform(true).text_system());
        let shell = app.new(|_| {
            let mut shell = Shell::empty(Some(Journal(tmp.path().to_owned())));
            shell.model = Some(crate::Model::default());
            shell
        });
        let handle = app
            .open_window(size(px(800.), px(600.)), |_, _| shell.clone())
            .expect("headless");
        for label in [None, Some("Board")] {
            app.update_window(handle.into(), |_, window, cx| {
                window.draw(cx).clear(cx);
                let position = label.map_or_else(
                    || point(px(400.), px(300.)),
                    |name| crate::input_tests::bounds(cx, name).center(),
                );
                window.simulate_mouse_move(position, cx);
                window.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                window.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        position,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
            })
            .expect("click");
            app.run_until_parked();
        }
        let records = shell.update(&mut app, |s, _| s.records()).expect("log");
        let clicks: Vec<_> = records
            .into_iter()
            .filter_map(|r| {
                if let Detail::Click { hit } = r.detail {
                    Some(hit)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(clicks, [None, Some("Board".into())]);
    }
    #[test]
    fn scripted_wire_session_can_only_select_rendered_tickets() {
        use std::{fs, io::Write, os::unix::net::UnixStream};
        let tmp = tempfile::tempdir().expect("state");
        let dir = tmp.path().join("tickets");
        fs::create_dir(&dir).expect("tickets");
        let template = include_str!("../../docket-core/tests/fixtures/canonical.ticket");
        for (id, text) in [
            ("test-1", template.replace("type: task", "type: epic")),
            (
                "test-1.1",
                template
                    .replace("test-1", "test-1.1")
                    .replace("parent: null", "parent: test-1"),
            ),
        ] {
            fs::File::create_new(dir.join(format!("{id}.md")))
                .expect("fixture")
                .write_all(text.as_bytes())
                .expect("write");
        }
        let mut shell = Shell::empty(Some(Journal(tmp.path().to_owned())));
        shell.model = Some(crate::Model {
            repos: vec![
                docket_core::Repository::load(tmp.path())
                    .expect("repo")
                    .into(),
            ],
            ..Default::default()
        });
        // Keep the graph visible beside its drawer and the Questions pane.
        shell.size.width = gpui::px(1600.);
        let mut roundtrip = |req: Request| {
            let (a, b) = UnixStream::pair().expect("socket");
            docket_wire::write(&a, &req, &[]).expect("request");
            let (input, _reader) = docket_wire::read(&b).expect("input");
            let (reply, body) = shell.request(input);
            docket_wire::write(&b, &reply, &body).expect("reply");
            docket_wire::read::<Reply>(&a).expect("response").0
        };
        for action in [
            Action::Select("test-1.1".into()),
            Action::Close,
            Action::Graph(Some("test-1".into())),
            Action::Select("test-1.1".into()),
            Action::ZoomIn,
        ] {
            assert!(matches!(roundtrip(Request::Send(action)), Reply::State(_)));
        }
        assert!(matches!(
            roundtrip(Request::Send(Action::Select("not-a-card".into()))),
            Reply::Error(_)
        ));
        assert!(
            matches!(roundtrip(Request::State),Reply::State(s) if s.screen=="GraphReading" && s.selection.as_deref()==Some("test-1.1") && s.epic.as_deref()==Some("test-1") && s.zoom==Some(35))
        );
        let records = shell.records().expect("records");
        assert!(records.iter().any(|r|matches!(&r.detail,Detail::Navigation(t) if t.event=="Toggle" && t.target.as_deref()==Some("test-1.1"))));
        assert!(records.iter().any(|r|matches!(&r.detail,Detail::Navigation(t) if t.refused.is_some() && t.target.is_none())));
    }
    #[test]
    fn session_without_display() {
        let tmp = tempfile::tempdir().expect("log");
        let mut shell = Shell::empty(Some(Journal(tmp.path().to_owned())));
        for action in [Action::Board, Action::Questions] {
            assert!(matches!(
                shell.request(Request::Send(action)).0,
                Reply::State(_)
            ));
        }
        assert!(matches!(
            shell.request(Request::Send(Action::Close)).0,
            Reply::Error(_)
        ));
        assert!(matches!(shell.request(Request::State).0,Reply::State(s) if s.screen=="Questions"));
        shell.click(None);
        let records = shell.records().expect("log");
        assert!(records.iter().any(
            |v| matches!(&v.detail,Detail::Navigation(t) if t.refused.as_deref()==Some("NoTicket"))
        ));
        assert!(
            records
                .iter()
                .any(|v| matches!(v.detail, Detail::Click { hit: None }))
        );
    }
    impl Shell {
        fn records(&mut self) -> io::Result<Vec<docket_wire::Record>> {
            let (_, body) = self.request(Request::Events {
                since: 0,
                cursor: None,
            });
            std::str::from_utf8(&body)
                .map_err(io::Error::other)?
                .lines()
                .map(|s| Ok(serde_json::from_str(s)?))
                .collect()
        }
    }
}
