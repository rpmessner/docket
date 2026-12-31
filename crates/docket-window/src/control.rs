use crate::{Effect, Event, Shell, State, graph, model, navigation};
use docket_wire::{Action, Reply, Request};
use docket_wire::{Detail, Transition, WindowState};
use gpui::{Context, Pixels, Point, ScrollHandle};
use std::{io, time::Instant};

#[derive(Default)]
pub(super) struct Scroll {
    pub questions: ScrollHandle,
    pub answer: ScrollHandle,
    pub pulls: ScrollHandle,
    pub pull_card: ScrollHandle,
    pub preview: ScrollHandle,
    pub drawer: ScrollHandle,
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
            questions: copy(&self.questions),
            answer: copy(&self.answer),
            pulls: copy(&self.pulls),
            pull_card: copy(&self.pull_card),
            preview: copy(&self.preview),
            drawer: copy(&self.drawer),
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
        Event::Home => "Home",
        Event::Close => "Close",
        Event::ShowGraph => "Graph",
        Event::ShowQuestions => "Questions",
        Event::ShowSteps => "Your steps",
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
        | Event::Mark
        | Event::OpenDocument
        | Event::Pick
        | Event::Switch
        | Event::Toggle => return None,
    })
}
impl Shell {
    pub(super) fn repo(&self) -> Option<&docket_core::Repository> {
        self.model
            .as_ref()?
            .repos
            .get(self.ticket_index()?)?
            .readable()
    }
    fn screen_name(&self, state: State) -> String {
        if state == State::Questions && self.desk.mail.active {
            "Inbox".into()
        } else if state == State::Questions && self.desk.results {
            "Results".into()
        } else if state == State::Questions && self.desk.answers != crate::answered::State::Waiting
        {
            "Answered".into()
        } else if state == State::Dashboard && self.home_finder() {
            "Home".into()
        } else {
            format!("{state:?}")
        }
    }
    fn decision_screen_name(&self) -> String {
        if !self.desk.layout.reading() {
            self.screen_name(self.desk.decision)
        } else if self.screen.document() {
            "Document".into()
        } else {
            "Ticket".into()
        }
    }
    fn pending_requests(&self) -> Vec<docket_wire::PendingRequest> {
        self.model
            .iter()
            .flat_map(|m| &m.requests)
            .map(|r| docket_wire::PendingRequest {
                path: r.root.clone(),
                prefix: r.prefix.clone(),
                tickets: r.tickets,
                requester: r.requester.clone(),
                state: "Requested".into(),
            })
            .collect()
    }
    fn current_selection(&self, graph_selection: Option<&str>) -> Option<String> {
        if self.current().pulls() {
            self.desk.pull.clone()
        } else if self.current() == self.desk.decision {
            self.desk.question.clone()
        } else if self.screen.graph() {
            graph_selection.map(str::to_owned)
        } else {
            self.selected.clone()
        }
    }
    pub(super) fn stalled(
        &self,
        repo: &docket_core::Repository,
    ) -> Vec<docket_wire::StalledTicket> {
        repo.list(None, None)
            .into_iter()
            .filter(|ticket| ticket.on_board() && self.card_is_stuck(repo, ticket))
            .map(|ticket| docket_wire::StalledTicket {
                id: ticket.id.clone(),
                title: ticket.title.clone(),
                why: self
                    .terminals
                    .get(&ticket.id)
                    .and_then(|build| {
                        build
                            .gate
                            .as_ref()?
                            .stalled(build.terminal.clone(), self.ticket_clock().as_second())
                    })
                    .and_then(|problem| problem.problem(&ticket.id).map(|(_, why)| why))
                    .or_else(|| self.column_display(repo, ticket).reason)
                    .unwrap_or_else(|| "Build needs attention".into()),
                root: ticket.id.clone(),
            })
            .collect()
    }

    fn stalled_by_root(
        &self,
    ) -> std::collections::BTreeMap<std::path::PathBuf, Vec<docket_wire::StalledTicket>> {
        self.model
            .iter()
            .flat_map(|m| m.repos.iter())
            .filter_map(|r| r.readable())
            .map(|repo| (repo.root.clone(), self.stalled(repo)))
            .collect()
    }

    pub(super) fn pickup_by_repo(
        &self,
    ) -> std::collections::BTreeMap<
        std::path::PathBuf,
        std::collections::BTreeMap<String, docket_wire::Pickup>,
    > {
        use docket_core::column::Column;
        self.model
            .iter()
            .flat_map(|m| &m.repos)
            .filter_map(model::Checkout::readable)
            .map(|repo| {
                let rows = repo
                    .list(None, None)
                    .into_iter()
                    .filter(|ticket| {
                        ticket.on_board()
                            && !matches!(ticket.column(), Column::Done | Column::Backlog)
                    })
                    .map(|ticket| {
                        let slot = self.slot_detail(repo, ticket);
                        let pickup = slot.as_ref().map_or_else(
                            || {
                                ticket
                                    .column()
                                    .label()
                                    .to_ascii_lowercase()
                                    .replace(' ', "_")
                            },
                            |slot| slot.state.to_owned(),
                        );
                        let (reason, warning) = slot.map_or_else(
                            || (self.column_display(repo, ticket).reason, None),
                            |slot| {
                                if matches!(
                                    slot.tone,
                                    crate::display_state::SlotTone::Error
                                        | crate::display_state::SlotTone::Warning
                                ) {
                                    (None, Some(slot.text))
                                } else {
                                    (Some(slot.text), None)
                                }
                            },
                        );
                        (
                            ticket.id.clone(),
                            docket_wire::Pickup {
                                pickup,
                                reason,
                                warning,
                                pulls_checked: self.pulls.checked(&repo.root),
                            },
                        )
                    })
                    .collect();
                (repo.root.clone(), rows)
            })
            .collect()
    }

    fn backlog_ids(&self) -> std::collections::BTreeMap<std::path::PathBuf, Vec<String>> {
        self.model
            .iter()
            .flat_map(|m| &m.repos)
            .filter_map(model::Checkout::readable)
            .map(|repo| {
                let cards = repo
                    .list(None, None)
                    .into_iter()
                    .filter(|ticket| {
                        ticket.on_board() && ticket.column() == docket_core::column::Column::Backlog
                    })
                    .map(|ticket| ticket.id.clone())
                    .collect();
                (repo.root.clone(), cards)
            })
            .collect()
    }

    pub(super) fn state(&self) -> WindowState {
        let graph = self.screen.graph();
        let overview = graph;
        let (selection, zoom, pan) = self.graph.state();
        let repos = || self.model.iter().flat_map(|m| m.repos.iter().enumerate());
        let backlog = self.backlog_ids();
        let stalled = self.stalled_by_root();
        WindowState {
            machine: "Local".into(),
            stalled_by_repo: stalled.iter().map(|(r, v)| (r.clone(), v.len())).collect(),
            stalled,
            requests: self.pending_requests(),
            backlog_by_repo: backlog.iter().map(|(r, v)| (r.clone(), v.len())).collect(),
            backlog,
            pid: std::process::id(),
            source_sha: docket_wire::SOURCE_SHA.map(str::to_owned),
            generation: crate::revision::window_generation(),
            history_length: self.history.len(),
            history_position: self.history.position,
            screen: self.screen_name(self.current()),
            layout: format!("{:?}", self.desk.layout),
            all_projects: self.all_projects(),
            split_basis_points: self.divider.share,
            tickets: self.screen_name(self.finder()),
            ticket_selection: self.ticket_id().map(str::to_owned),
            decisions: self.decision_screen_name(),
            close_to: self.reader_return(),
            question: self
                .desk
                .engaged
                .clone()
                .or_else(|| self.desk.question.clone()),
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
            selection: self.current_selection(selection),
            question_exits: self.inbox.phases(),
            coordinators: self
                .model
                .iter()
                .flat_map(|m| &m.routes)
                .map(|(root, route)| (root.clone(), route.route.to_string()))
                .collect(),
            coordinator_warnings: self
                .model
                .iter()
                .flat_map(|m| m.routes.keys())
                .filter_map(|root| self.coordinator_warning(root).map(|w| (root.clone(), w)))
                .collect(),
            undelivered_answers: self
                .model
                .iter()
                .flat_map(|m| m.routes.keys())
                .filter_map(|root| {
                    let count = self.failed_answers(root);
                    (count > 0).then(|| (root.clone(), count))
                })
                .collect(),
            pulls: self.pulls.numbers(),
            pulls_by_repo: repos()
                .filter_map(|(i, r)| self.pull_count(i).map(|n| (r.root.clone(), n)))
                .collect(),
            pickup_by_repo: self.pickup_by_repo(),
            go_by_repo: std::collections::BTreeMap::new(),
            waiting_by_repo: repos()
                .map(|(index, repo)| (repo.root.clone(), self.waiting_count(index)))
                .collect(),
            epic: self.epic(),
            graph_mode: overview.then(|| if self.graph.on_map() { "map" } else { "focus" }.into()),
            graph_filter: overview.then(|| self.graph.map.filter().to_ascii_lowercase()),
            map_scroll: overview.then(|| self.graph.map.offset()),
            graph_blockers: if graph {
                self.graph.graph_blockers()
            } else {
                std::collections::BTreeMap::new()
            },
            graph_highlight: overview.then(|| self.graph.highlighted_epic()).flatten(),
            zoom: (graph && !self.graph.on_map()).then_some(zoom),
            pan: (graph && !self.graph.on_map()).then_some(pan),
            scroll: self.scroll_state(),
            size: [self.size.width.into(), self.size.height.into()],
        }
    }
    fn scroll_state(&self) -> docket_wire::Scroll {
        docket_wire::Scroll {
            // Old control clients still expect this retired field.
            board: [0., 0.],
            questions: xy(self.scroll.questions.offset()),
            list: xy(self.list_scroll.0.borrow().base_handle.offset()),
            drawer: xy(self.scroll.drawer.offset()),
            // Wire compatibility: the old horizontal request strip is gone.
            repos: [0., 0.],
            notices: xy(self.scroll.notices.offset()),
            finished: xy(self.scroll.finished.offset()),
        }
    }
    fn epic(&self) -> Option<String> {
        if self.screen.graph() {
            if self.graph.on_map() {
                return None;
            }
            self.selected.clone()
        } else if self.home_finder()
            && let Some((_, epic)) = self.home_epic()
        {
            Some(epic.id.clone())
        } else {
            self.repo()?.get(self.selected.as_deref()?)?.parent.clone()
        }
    }
    pub(super) fn record(&self, detail: Detail) {
        if let Some(log) = &self.journal {
            log.record(
                self.source,
                self.checkout_root().map(model::name),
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
        let Some(model) = &self.model else { return };
        let Some(repo) = self
            .ticket_index()
            .and_then(|index| model.repos.get(index)?.readable())
        else {
            return;
        };
        let epic = self
            .home_epic()
            .filter(|(project, _)| project.root == repo.root)
            .map(|(_, epic)| epic.id.clone());
        let card_live = self.open_build.card_live(self.live.as_ref());
        self.graph.saved_columns = self.saved_columns_view();
        if self.screen.graph()
            && let Some(cancelled) = self.graph.prepare(
                repo,
                card_live.as_deref(),
                &mut self.selected,
                model.stages.get(&repo.root),
                epic.as_deref(),
            )
        {
            self.cancelled(cancelled);
        }
    }
    pub(super) fn transition(
        &mut self,
        event: Event,
        target: Option<String>,
    ) -> Result<(), String> {
        if matches!(
            event,
            Event::ShowQuestions | Event::ShowSteps | Event::ShowPulls
        ) {
            return self.decision_transition(event, target);
        }
        let target = if event == Event::ShowGraph
            && let Some((repo, epic)) = self.home_epic()
        {
            if target.as_ref().is_some_and(|id| id != &epic.id) {
                return Err("Clear the epic filter first.".into());
            }
            if self.screen == State::Graph && self.selected.as_deref() == Some(&epic.id) {
                None // Re-clicking the current tab keeps the camera and selection.
            } else {
                let (root, id) = (repo.root.clone(), epic.id.clone());
                self.target_project(&root).then_some(id)
            }
        } else {
            target
        };
        if event == Event::Pick
            && let Some(id) = target.as_deref()
            && self.drawer.links(id)
        {
            self.follow_blocker(id)?;
        }
        let from = self.current();
        if self.watched() && event != Event::Switch {
            return Err("Watched for pull requests only.".into());
        }
        let target = if event == Event::Switch {
            self.checkout_root().map(model::name)
        } else {
            target
        };
        let hit = target.as_deref().or_else(|| control(event));
        if self.source == "click" {
            self.click(hit);
        }
        if matches!(
            event,
            Event::Home
                | Event::ShowGraph
                | Event::ShowList
                | Event::Pick
                | Event::Toggle
                | Event::Next
                | Event::Previous
                | Event::OpenDocument
                | Event::Back
                | Event::Close
                | Event::Reset
        ) {
            self.begin_visit();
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
    fn route_graph(&mut self, event: Event, target: Option<&str>, to: State) {
        if event == Event::Switch {
            self.clear_epics();
            self.graph = graph::Viewport::default();
        } else if event == Event::ShowGraph && target.is_some() {
            self.graph.invalidate();
        } else if event == Event::ShowGraph
            && self.screen.graph()
            && !self.graph.many_epics()
            && self.graph.on_map()
        {
            self.graph = graph::Viewport::at_map();
        } else if self.screen.graph() && !to.graph() {
            self.graph.park(self.selected.take());
        }
    }

    pub(super) fn apply_transition(
        &mut self,
        event: Event,
        target: Option<&str>,
    ) -> Result<(), String> {
        let from = self.screen;
        let result = navigation::step(from, event).map_err(|e| format!("{e:?}"));
        if let Ok(next) = result {
            if event == Event::ShowGraph
                && target.is_none()
                && from == State::Graph
                && !self.graph.on_map()
            {
                // A tab re-click is not a new visit: leave the camera, gesture and reader selection alone.
                if self.graph.many_epics() {
                    self.graph.map.graph_tab();
                }
                return Ok(());
            }
            self.route_reader(event, next.to);
            if from.graph() && !matches!(event, Event::Toggle | Event::ZoomIn | Event::ZoomOut) {
                self.cancel_gesture();
            }
            self.route_graph(event, target, next.to);
            self.screen = next.to;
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
                    Effect::Respond => (),
                }
            }
            if event == Event::ShowGraph {
                self.selected = target.map(str::to_owned).or_else(|| {
                    if from.graph() {
                        self.graph.current_epic()
                    } else {
                        self.graph.resume()
                    }
                });
            }
            if event == Event::Switch {
                self.restore_view()?;
            }
            if !next.effects.is_empty() && !next.effects.contains(&Effect::Respond) {
                self.evidence.clear();
            }
            self.prepare();
            if event == Event::ShowGraph && self.all_projects() && target.is_none() {
                drop(
                    self.graph
                        .map
                        .navigate(crate::overview::Event::ShowMap, None),
                );
            } else if event == Event::ShowGraph && (target.is_some() || self.graph.many_epics()) {
                self.graph.map.graph_tab();
            }
            if self.screen.graph() {
                let graph_event = if next.effects.contains(&Effect::Return) {
                    Event::Back
                } else {
                    event
                };
                self.graph.apply(graph_event, target, &mut self.selected);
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
        if event == Event::Pick
            && self.screen.drawer()
            && !self.screen.document()
            && target.is_some_and(|id| self.drawer.links(id))
        {
            return Ok(());
        }
        if self.screen.graph()
            && self.screen.drawer()
            && !self.finder_visible()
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
                if self.finder_visible() && self.list_contains(id) {
                    return Ok(());
                }
                return Err("not a list target".into());
            }
            if !self.finder_visible()
                || !self
                    .repo()
                    .and_then(|repo| repo.get(id))
                    .is_some_and(|ticket| {
                        if event == Event::ShowGraph {
                            ticket.ticket_type == docket_core::TicketType::Epic
                        } else {
                            self.home_finder() && !ticket.is_backlogged()
                        }
                    })
            {
                return Err("not a ticket target".into());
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
            | Action::AllProjects
            | Action::Tickets
            | Action::Decisions
            | Action::Focus
            | Action::Split(_)
            | Action::ViewerNext
            | Action::ViewerPrevious
            | Action::ViewerClose => return Ok(()),
            Action::Select(url) if self.selectable_pull(url) => true,
            Action::Answer(..)
            | Action::Evidence(..)
            | Action::Question(_)
            | Action::Questions
            | Action::Pulls => true,
            Action::Back | Action::Close
                if matches!(self.current(), State::Evidence | State::PullReading) =>
            {
                self.desk.layout.decisions()
            }
            Action::Board | Action::Home | Action::Graph(_) | Action::List => false,
            Action::EpicMap(_)
            | Action::FocusEpic(_)
            | Action::FollowBlocker { .. }
            | Action::GraphBack
            | Action::Select(_)
            | Action::Document(_)
            | Action::Back
            | Action::Close
            | Action::Next
            | Action::Previous
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::Reset => {
                if !self.tickets_visible() {
                    return Err("Open Tickets first.".into());
                }
                false
            }
        };
        if self.viewer.is_some() && self.decision_image() == decision {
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
            Action::Split(percent) => return self.set_split(percent),
            Action::Tickets => return self.pane(crate::desk::Event::Tickets),
            Action::Decisions => return self.pane(crate::desk::Event::Decisions),
            Action::EpicMap(filter) => return self.epic_map(filter.as_deref(), None),
            Action::FocusEpic(id) => return self.epic_map(None, Some(&id)),
            Action::FollowBlocker { epic, ticket } => {
                return self.follow_graph_blocker(&epic, &ticket);
            }
            Action::GraphBack => return self.graph_back(),
            Action::List => (Event::ShowList, None),
            Action::Select(url) if self.selectable_pull(&url) => {
                return self.decision_transition(Event::Pick, Some(url));
            }
            Action::Back if self.current() == State::Evidence => {
                return self.decision_transition(Event::Back, None);
            }
            Action::Back | Action::Close
                if matches!(self.current(), State::PullReading | State::Evidence) =>
            {
                return self.decision_transition(Event::Close, None);
            }
            Action::Board | Action::Home => return self.select_home(),
            Action::Graph(id) => (Event::ShowGraph, id),
            Action::Questions => (Event::ShowQuestions, None),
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
                    && self.finder_visible() =>
            {
                (Event::Close, None)
            }
            Action::Select(id)
                if self.screen.graph() && (self.screen.document() || !self.drawer.links(&id)) =>
            {
                (Event::Toggle, Some(id))
            }
            Action::Select(id) => (Event::Pick, Some(id)),
            Action::AllProjects => return self.show_all(),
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
            Request::PullFinished(url) => {
                self.pulls.finished(&url);
                Ok((Reply::State(Box::new(self.state())), Vec::new()))
            }
            Request::Send(action) => {
                self.flush_wheel();
                self.source = "send";
                let result = self.send(action);
                self.finish_visit();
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
                let result = shell.transition(row.event, None);
                // Approval also requires a real ticket in the drawer.
                assert_eq!(result.is_ok(), row.result.is_ok());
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
        let mut app = HeadlessAppContext::new(docket_platform::headless_text_system());
        let shell = app.new(|_| {
            let mut shell = Shell::empty(Some(Journal(tmp.path().to_owned())));
            shell.model = Some(crate::Model::default());
            shell
        });
        let handle = app
            .open_window(size(px(800.), px(600.)), |_, _| shell.clone())
            .expect("headless");
        for label in [None, Some("List")] {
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
        assert_eq!(clicks, [None, Some("List".into())]);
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
            let (a, b) = (a.into(), b.into());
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
        ] {
            assert!(matches!(roundtrip(Request::Send(action)), Reply::State(_)));
        }
        let Reply::State(before) = roundtrip(Request::State) else {
            panic!("expected focused Graph state");
        };
        let zoomed = before.zoom.expect("opening zoom").saturating_add(10);
        assert!(matches!(
            roundtrip(Request::Send(Action::ZoomIn)),
            Reply::State(_)
        ));
        assert!(matches!(
            roundtrip(Request::Send(Action::Select("not-a-card".into()))),
            Reply::Error(_)
        ));
        assert!(
            matches!(roundtrip(Request::State),Reply::State(s) if s.screen=="GraphReading" && s.selection.as_deref()==Some("test-1.1") && s.epic.as_deref()==Some("test-1") && s.zoom==Some(zoomed))
        );
        assert!(
            matches!(roundtrip(Request::Send(Action::EpicMap(Some("active".into())))), Reply::State(s) if s.screen == "Graph" && s.epic.is_none() && s.graph_mode.as_deref() == Some("map"))
        );
        for action in [
            Action::Select("test-1.1".into()),
            Action::ZoomIn,
            Action::FocusEpic("missing".into()),
            Action::EpicMap(Some("invalid".into())),
        ] {
            assert!(matches!(roundtrip(Request::Send(action)), Reply::Error(_)));
        }
        assert!(
            matches!(roundtrip(Request::Send(Action::FocusEpic("test-1".into()))), Reply::State(s) if s.epic.as_deref()==Some("test-1") && s.graph_filter.as_deref()==Some("active"))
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
