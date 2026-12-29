//! Native board and shell.
mod alerts;
mod answered;
mod board;
mod builds;
mod checkins;
mod connection;
mod control;
mod issue_chat;
mod jev;
// HeadlessAppContext has no TestAppContext::debug_bounds. Observe real painted
// bounds without adding a hitbox or a layout child to production windows.
macro_rules! hit {
    ($name:expr) => {
        |element| {
            #[cfg(test)]
            let element = element.child(crate::input_tests::target($name));
            element
        }
    };
}
pub(crate) use hit;
mod backlog;
mod desk;
mod display_state;
mod divider;
mod drawer;
mod editor;
mod epic_park;
mod epic_progress;
mod evidence;
#[cfg(test)]
#[path = "../../test-support/executable.rs"]
mod executable;
mod go;
mod graph;
mod history;
pub mod home;
#[cfg(test)]
mod input_tests;

pub(crate) fn local_evidence_pill(t: theme::Theme) -> gpui::Div {
    t.pill(t.accent)
        .gap_1()
        .map(crate::hit!("On this machine"))
        .child(theme::Icon::Monitor.draw(11., t.accent))
        .child("On this machine")
}
mod first;
mod journal;
mod kit;
mod list;
mod machines;
mod markdown;
mod menu;
mod menu_bar;
mod mermaid;
mod model;
mod navigation;
mod number;
mod open_build;
mod overview;
mod paired;
mod pairing;
mod pause;
mod prose;
mod pulls;
mod questions;
mod results;
mod revision;
mod scope;
mod scroll_cue;
mod selection;
mod server;
mod shot;
mod steps;
mod theme;
mod timeline;
mod triage_page;
mod update;
mod view;
mod viewer;
mod wake;
mod wheel;

use gpui::{App, Bounds, WindowBounds, prelude::*, px, size};
use model::Model;
use navigation::{Effect, Event, State};
use std::{
    collections::BTreeSet,
    env, io,
    io::Write,
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};

struct Shell {
    machines: machines::Machines,
    pairing: pairing::Sheet,
    alerts: alerts::Alerts,
    active: bool,
    model: Option<Model>,
    journal: Option<journal::Journal>,
    scroll: control::Scroll,
    home: home::Home,
    size: gpui::Size<gpui::Pixels>,
    scale: f32,
    appearance: Option<docket_platform::Appearance>,
    handled_release: bool,
    wheel: Option<wheel::Burst>,
    source: &'static str,
    started: Instant,
    // Ticket project in either decision scope.
    repo: usize,
    scope: scope::Scope,
    picker: view::Picker,
    model_defaults: Option<view::model_defaults::Page>,
    /// The open project settings screen, drawn in place of the board.
    settings: Option<view::SettingsScreen>,
    popup: menu::Popup,
    inboxes: std::collections::BTreeMap<PathBuf, questions::Inbox>,
    review: Option<docket_core::onboarding::Request>,
    review_error: Option<String>,
    request_menu: view::requests::RequestMenu,
    history: history::History,
    views: std::collections::BTreeMap<PathBuf, desk::RepoView>,
    last_write: Option<Instant>,
    graph: graph::Viewport,
    board_finished: board::sections::Finished,
    epic_park: epic_park::Panel,
    last_batch: Option<Instant>,
    filters: std::collections::BTreeMap<PathBuf, list::Filters>,
    search: Option<list::Search>,
    list_scroll: gpui::UniformListScrollHandle,
    time_view: timeline::Viewport,
    triage: timeline::Decisions,
    pulls: pulls::Feed,
    selected: Option<String>,
    document: Option<String>,
    drawer: drawer::Sections,
    ticket_rule_editor: Option<drawer::ticket_rules::Editor>,
    mermaid: mermaid::Reader,
    inbox: questions::Inbox,
    results: results::Results,
    steps: steps::Panel,
    go: go::Panel,
    backlog: backlog::Panel,
    first: first::Panel,
    triage_page: triage_page::Panel,
    pause: pause::Panel,
    evidence: evidence::Evidence,
    viewer: Option<viewer::Viewer>,
    screenshot_mode: paired::mode::State,
    screen: State,
    desk: desk::Desk,
    divider: divider::Divider,
    strip: view::Strip,
    selection: selection::Selection,
    desk_focus: Option<gpui::FocusHandle>,
    divider_focus: Option<gpui::FocusHandle>,
    live: Option<BTreeSet<String>>,
    factory_builds: Option<BTreeSet<String>>,
    terminals: std::collections::BTreeMap<String, docket_core::herdr::Build>,
    open_build: open_build::Builds,
    gate_stalled: std::collections::BTreeMap<String, i64>,
    last_status_builds: Option<display_state::LastBuilds>,
    recorded_status_stops: std::collections::BTreeMap<String, docket_core::ticket_state::Build>,
    status_slots: display_state::Slots,
    builds: Option<Vec<String>>,
    slots: Option<SlotReading>,
    allocation: Option<docket_core::slots::reading::Allocation>,
    chats: issue_chat::Chats,
    limits: builds::State,
    limit_error: Option<(Option<String>, String)>,
    limit_edges: builds::Edges,
    limit_focus: Option<gpui::FocusHandle>,
    checkins: checkins::Panel,
    wakes: wake::Ledger,
    connections: connection::Actions,
    installed: Option<Instant>,
    update: update::UpdatePill,
    revision: revision::Mark,
    pending_session: Option<update::RelaunchSession>,
}
impl Shell {
    fn owner_name(&self) -> Option<&str> {
        self.model.as_ref()?.owner_name.as_deref()
    }

    fn new(
        path: PathBuf,
        read_slots: Option<SlotReader>,
        read_home: Option<home::Reader>,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> Self {
        if env::var("DOCKET_REDUCED_MOTION").as_deref() == Ok("1") {
            cx.set_reduce_motion(true);
        }
        let started = Instant::now();
        cx.on_release(|shell, _| shell.flush_wheel()).detach();
        cx.spawn(async move |this, cx| {
            loop {
                let reload = Instant::now();
                let config = path.clone();
                // Disk-triggered wakes and readiness share the same listing.
                let (mut model, builds) = cx
                    .background_spawn(async move {
                        let mut model = Model::read(&config);
                        let builds = open_build::Observation::read(
                            model.refresh_routes(),
                            &model.status_terminals(),
                        );
                        (model, builds)
                    })
                    .await;
                let watch = model.watch.as_ref().map(std::sync::Arc::clone);
                let feed = std::mem::take(&mut model.feed);
                let stage_feed = model.stage_feed.take_reader();
                match this.update(cx, |shell, cx| {
                    shell.set_build_observation(builds);
                    let installed = shell.install(model, reload, cx);
                    shell.slow("reload", reload);
                    installed
                }) {
                    Err(_) => break,
                    Ok(false) => continue,
                    Ok(true) => (),
                }
                let Some(watch) = watch else {
                    break;
                };
                // Dropping these tasks cancels the old feeds on a full reload.
                let Ok((_questions, _stages)) = this.update(cx, |_, cx| {
                    (
                        Self::watch_questions(feed, cx),
                        Self::watch_stages(stage_feed, cx),
                    )
                }) else {
                    break;
                };
                if let Err(error) = Self::wait_for_refresh(&this, &watch, cx).await {
                    drop(this.update(cx, |shell, cx| {
                        if let Some(model) = &mut shell.model {
                            model
                                .notices
                                .push(format!("File watching stopped: {error}."));
                            cx.notify();
                        }
                    }));
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;
            }
        })
        .detach();
        Self::poll_pulls(cx);
        docket_platform::THEME_SOURCE.observe(window);
        cx.observe_window_activation(window, |shell, window, cx| {
            shell.active = window.is_window_active();
            if shell.active {
                shell.activate_pulls(cx);
                shell.refresh_update_status(cx);
                shell.refresh_revision_mark(cx);
            } else {
                shell.cancel_divider();
                shell.popup.dismiss();
                cx.notify();
            }
        })
        .detach();
        // A coordinator can appear while the window is on another workspace.
        Self::poll(read_slots, cx).detach();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(201))
                .await;
            this.update(cx, |shell, cx| {
                if shell.model.is_none() {
                    cx.notify();
                }
            })
        })
        .detach_and_log_err(cx);
        if let Err(e) = server::listen(window, cx) {
            drop(writeln!(io::stderr(), "docket window socket: {e}"));
        }
        let mut shell = Self::desktop_shell(started, window.is_window_active());
        if let Some(reader) = read_home {
            shell.home.enable();
            Self::poll_home(reader, cx);
        }
        shell
    }

    fn desktop_shell(started: Instant, active: bool) -> Self {
        let journal = match journal::Journal::open() {
            Ok(j) => Some(j),
            Err(e) => {
                drop(writeln!(io::stderr(), "docket interaction log: {e}"));
                None
            }
        };
        Self {
            started,
            alerts: alerts::Alerts::desktop(),
            active,
            chats: issue_chat::Chats::startup(&docket_platform::expand_home("~".into())),
            ..Self::empty(journal)
        }
    }
    fn empty(journal: Option<journal::Journal>) -> Self {
        #[cfg(test)]
        input_tests::isolate_herdr();
        let picker = view::Picker::load(journal.as_ref());
        let divider = divider::Divider::load(journal.as_ref());
        let screenshot_mode = paired::mode::load(journal.as_ref());
        let pending_session = update::RelaunchSession::take(journal.as_ref());
        Self {
            machines: machines::Machines::default(),
            pairing: pairing::Sheet::default(),
            model: None,
            scope: scope::Scope::Project,
            inboxes: std::collections::BTreeMap::default(),
            picker,
            model_defaults: None,
            settings: None,
            popup: menu::Popup::default(),
            divider,
            screenshot_mode,
            selection: selection::Selection::default(),
            desk_focus: None,
            divider_focus: None,
            journal,
            scroll: control::Scroll::default(),
            home: home::Home::default(),
            size: gpui::Size::default(),
            scale: 1.,
            appearance: None,
            handled_release: false,
            wheel: None,
            source: "window",
            started: Instant::now(),
            alerts: alerts::Alerts::new(|_| Ok(())),
            active: false,
            repo: 0,
            review: None,
            review_error: None,
            request_menu: view::requests::RequestMenu::default(),
            history: history::History::default(),
            views: std::collections::BTreeMap::default(),
            last_write: None,
            graph: graph::Viewport::default(),
            board_finished: board::sections::Finished::default(),
            epic_park: epic_park::Panel::default(),
            last_batch: None,
            filters: std::collections::BTreeMap::default(),
            search: None,
            list_scroll: gpui::UniformListScrollHandle::default(),
            time_view: timeline::Viewport::default(),
            triage: timeline::Decisions::default(),
            pulls: pulls::Feed::default(),
            selected: None,
            document: None,
            drawer: drawer::Sections::default(),
            ticket_rule_editor: None,
            mermaid: mermaid::Reader::default(),
            inbox: questions::Inbox::default(),
            results: results::Results::default(),
            steps: steps::Panel::default(),
            go: go::Panel::default(),
            backlog: backlog::Panel::default(),
            first: first::Panel::default(),
            triage_page: triage_page::Panel::default(),
            pause: pause::Panel::default(),
            evidence: evidence::Evidence::default(),
            viewer: None,
            screen: State::Dashboard,
            desk: desk::Desk::default(),
            strip: view::Strip::default(),
            live: None,
            factory_builds: None,
            terminals: std::collections::BTreeMap::new(),
            gate_stalled: std::collections::BTreeMap::new(),
            last_status_builds: None,
            recorded_status_stops: std::collections::BTreeMap::new(),
            status_slots: display_state::Slots::default(),
            builds: None,
            open_build: open_build::Builds::default(),
            slots: None,
            allocation: None,
            chats: issue_chat::Chats::for_empty_shell(),
            limits: builds::State::Closed,
            limit_error: None,
            limit_edges: builds::Edges::default(),
            limit_focus: None,
            checkins: checkins::Panel::default(),
            wakes: wake::Ledger::default(),
            connections: connection::Actions::default(),
            installed: None,
            pending_session,
            update: update::UpdatePill::default(),
            revision: revision::Mark::default(),
        }
    }
    fn install(&mut self, mut model: Model, started: Instant, cx: &mut Context<Self>) -> bool {
        // A read already in flight at publication can still contain the open
        // question. Retry before installing, even if the receipt has expired.
        if self.last_write.is_some_and(|write| write > started)
            || self.triage.last_write.is_some_and(|write| write > started)
            || self.last_batch.is_some_and(|write| write > started)
        {
            return false;
        }
        self.flush_wheel();
        if self
            .review
            .as_ref()
            .is_some_and(|shown| !model.requests.contains(shown))
        {
            self.review = None;
            self.review_error = None;
        }
        let old = self.model.as_ref().and_then(|m| m.repos.get(self.repo));
        let current = old.and_then(|r| {
            model
                .repos
                .iter()
                .position(|new| new.root == r.root && new.watched() == r.watched())
        });
        self.update_health(&mut model, cx);
        let startup = self.model.is_none();
        self.installed = Some(Instant::now());
        let work_root = self.ledger_work_root().map(std::path::Path::to_owned);
        self.go.reload(|| {
            if let Some(root) = &work_root {
                model
                    .repos
                    .iter()
                    .find(|repo| &repo.root == root)?
                    .readable()
            } else {
                model.repos.get(current?)?.readable()
            }
        });
        for (root, view) in &mut self.views {
            view.go
                .reload(|| model.repos.iter().find(|r| &r.root == root)?.readable());
        }
        self.pulls.configure(&model);
        if current.is_none() {
            self.save_view();
        }
        self.connections.observe(&model.routes);
        self.chats.configure(&model, cx);
        self.epic_park.prepare(&model, cx);
        self.model = Some(model);
        self.triage_page.in_turn.remeasure();
        self.refresh_scope();
        self.start_pulls(cx);
        self.refresh_ready(startup, cx);
        self.repo = current.unwrap_or_default();
        if current.is_none() {
            drop(self.transition(Event::Switch, None));
        }
        if startup {
            self.restore_relaunch_session(cx);
            self.refresh_update_status(cx);
            self.refresh_revision_mark(cx);
        }
        self.check_alerts(cx);
        self.graph.invalidate();
        self.refresh_drawer();
        self.refresh_evidence();
        cx.notify();
        true
    }
    // A lone Go mark may be the last file event. At the normal live poll
    // cadence, force a full snapshot only for pending notices.
    async fn wait_for_refresh(
        this: &gpui::WeakEntity<Self>,
        watch: &docket_platform::Watch,
        cx: &mut gpui::AsyncApp,
    ) -> io::Result<()> {
        use gpui::FutureExt as _;
        loop {
            if let Ok(result) = watch
                .changed()
                .with_timeout(Duration::from_secs(15), cx.background_executor())
                .await
            {
                return result;
            }
            // An ignored or external checkout can vanish or recover without
            // generating a file event in the ticket project.
            let Ok(Some(links)) = this.update(cx, |shell, _| {
                if shell.pending_ready() {
                    return None;
                }
                Some(shell.model.as_ref()?.links.clone())
            }) else {
                return Ok(());
            };
            if !links.is_empty()
                && cx
                    .background_spawn(async move {
                        links.iter().any(|(root, old)| {
                            docket_core::Repository::code_link(root).as_ref() != Some(old)
                        })
                    })
                    .await
            {
                return Ok(());
            }
        }
    }

    fn watch_questions(mut feed: model::QuestionFeed, cx: &Context<Self>) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            while let Some(watch) = &feed.watch {
                if let Err(error) = watch.changed().await {
                    drop(this.update(cx, |shell, cx| {
                        if let Some(model) = &mut shell.model {
                            model
                                .notices
                                .push(format!("Question watching stopped: {error}."));
                            cx.notify();
                        }
                    }));
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;
                loop {
                    let started = Instant::now();
                    let (next, snapshot) = cx
                        .background_spawn(async move {
                            let snapshot = feed.read();
                            (feed, snapshot)
                        })
                        .await;
                    feed = next;
                    match this.update(cx, |shell, cx| {
                        // Retry if a local publication raced the snapshot.
                        if shell.last_write.is_some_and(|write| write > started) {
                            return false;
                        }
                        if let Some(model) = &mut shell.model {
                            model.set_questions(snapshot);
                            shell.wake_ready(cx);
                            shell.check_alerts(cx);
                            shell.graph.invalidate();
                            shell.refresh_drawer();
                            shell.refresh_evidence();
                            cx.notify();
                        }
                        true
                    }) {
                        Ok(false) => (),
                        Ok(true) => break,
                        Err(_) => return,
                    }
                }
            }
        })
    }
    fn watch_stages(feed: model::StageFeed, cx: &Context<Self>) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            let mut feed = feed;
            while let Some(watch) = &feed.watch {
                if let Err(error) = watch.changed().await {
                    drop(this.update(cx, |shell, cx| {
                        if let Some(model) = &mut shell.model {
                            model
                                .notices
                                .push(format!("Build file watching stopped: {error}."));
                            cx.notify();
                        }
                    }));
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;
                let (next, (stages, status_records)) = cx
                    .background_spawn(async move {
                        let stages = feed.read();
                        (feed, stages)
                    })
                    .await;
                feed = next;
                if this
                    .update(cx, |shell, cx| {
                        let mut changed = false;
                        if let Some(model) = &mut shell.model
                            && (model.stages != stages || model.status_records != status_records)
                        {
                            model.stages = stages;
                            model.status_records = status_records;
                            shell.graph.invalidate();
                            changed = true;
                        }
                        // The active drawer adds its document and evidence directories
                        // to this feed, so those edits need not reload tickets either.
                        if shell.screen.drawer() {
                            shell.refresh_drawer();
                            changed = true;
                        }
                        if shell.evidence.is_open()
                            || shell.desk.preview.is_open()
                            || shell.desk.step_preview.name().is_some()
                        {
                            shell.refresh_evidence();
                            changed = true;
                        }
                        if changed {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
    }

    fn set_build_observation(&mut self, observed: open_build::Observation) -> bool {
        let shortcuts_changed = self.set_build_shortcuts(observed.shortcuts);
        let stops_changed = self.recorded_status_stops != observed.stops;
        self.recorded_status_stops = observed.stops;
        self.set_builds(observed.local) || shortcuts_changed || stops_changed
    }

    fn set_build_shortcuts(&mut self, shortcuts: open_build::Shortcuts) -> bool {
        let changed = self.open_build.observe(shortcuts);
        if changed {
            self.graph.invalidate();
        }
        changed
    }

    fn set_builds(&mut self, snapshot: io::Result<docket_core::herdr::Snapshot>) -> bool {
        let chat_changed = self.chats.observe(snapshot.iter().next());
        let factory_builds = snapshot
            .iter()
            .next()
            .map(docket_core::herdr::Snapshot::live_build_ids);
        let (terminals, live, labels) = match snapshot {
            Ok(observed) => (
                observed.ticket_terminals(),
                Some(observed.building_ids()),
                Some(observed.builds),
            ),
            Err(_) => (std::collections::BTreeMap::new(), None, None),
        };
        let gate_stalled: std::collections::BTreeMap<String, i64> = terminals
            .iter()
            .filter_map(|(id, build)| {
                let minutes = build.gate.as_ref()?.stalled_minutes_now()?;
                Some((id.clone(), minutes))
            })
            .collect();
        let builds_changed = self.live != live || self.builds != labels;
        let gate_changed = self.gate_stalled != gate_stalled;
        let changed = chat_changed
            || self.terminals != terminals
            || builds_changed
            || gate_changed
            || self.factory_builds != factory_builds;
        self.factory_builds = factory_builds;
        self.terminals = terminals;
        self.gate_stalled = gate_stalled;
        self.live = live;
        self.builds = labels;
        self.remember_status_builds();
        if builds_changed {
            self.graph.invalidate();
        }
        changed
    }
    fn poll(mut read_slots: Option<SlotReader>, cx: &Context<Self>) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(3)).await;
                let started = Instant::now();
                let (config, ids, (claimed, terminals), update_root, slot_input) = match this
                    .update(cx, |shell, _| {
                        let root = shell.update_root();
                        shell.model.as_ref().map(|m| {
                            (
                                m.routing.clone(),
                                m.initiative_ids.clone(),
                                (m.claimed.clone(), m.status_terminals()),
                                root,
                                read_slots.as_ref().and_then(|_| shell.slot_input()),
                            )
                        })
                    }) {
                    Ok(Some(config)) => config,
                    Ok(None) => continue,
                    Err(_) => break,
                };
                let (
                    global,
                    routes,
                    initiatives,
                    scopes,
                    watched_contacts,
                    builds,
                    observed_update,
                    (slots, status_slots),
                    next_reader,
                ) = cx
                    .background_spawn(async move {
                        let (mut snapshot, slots) =
                            SlotReading::observe(read_slots.as_mut().zip(slot_input));
                        let slots = (display_state::Slots::read(&slots.0), slots);
                        claimed.observe_window(&mut snapshot);
                        let observed_update = update_root
                            .as_deref()
                            .map(|root| update::read_observed(root, docket_wire::SOURCE_SHA));
                        (
                            config.global_link(&snapshot),
                            config.links(&snapshot),
                            ids.observe(&config, &snapshot),
                            config.notice_scopes(&snapshot),
                            config.watched_contacts(&snapshot),
                            open_build::Observation::read(snapshot, &terminals),
                            observed_update,
                            (slots.1, slots.0),
                            read_slots,
                        )
                    })
                    .await;
                read_slots = next_reader;
                if this
                    .update(cx, |shell, cx| {
                        let update_changed = observed_update.is_some_and(|observed| {
                            let now = shell.update.now();
                            let busy = shell.update_write_in_flight();
                            shell.update.apply(observed, now, busy)
                        });
                        if shell.installed.is_some_and(|t| t > started) {
                            if update_changed {
                                cx.notify();
                            }
                            return;
                        }
                        let cleared = shell.connections.observe(&routes);
                        let changed = shell.apply_ticket_observations(builds, slots, status_slots);
                        if let Some(model) = &mut shell.model
                            && (changed
                                || update_changed
                                || model.global != global
                                || model.routes != routes
                                || model.initiatives != initiatives
                                || model.scopes != scopes
                                || model.watched_contacts != watched_contacts)
                        {
                            model.global = global;
                            model.routes = routes;
                            model.initiatives = initiatives;
                            model.scopes = scopes;
                            model.watched_contacts = watched_contacts;
                            shell.wake_ready(cx);
                            shell.check_ended(cx);
                            cx.notify();
                        } else if cleared
                            || update_changed
                            || !shell.wakes.is_empty()
                            || shell.needs_time_refresh()
                        {
                            // Warnings and relative times can change without a route change.
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
    }
    fn apply_ticket_observations(
        &mut self,
        builds: open_build::Observation,
        slots: (SlotReading, Option<docket_core::slots::reading::Allocation>),
        status_slots: display_state::Slots,
    ) -> bool {
        let status_changed = self.status_slots != status_slots;
        self.status_slots = status_slots;
        let slots_changed = self.set_slots(slots);
        self.set_build_observation(builds) || slots_changed || status_changed
    }
    fn needs_time_refresh(&self) -> bool {
        (self.live.is_some() && self.repo().is_some())
            || self.model.as_ref().is_some_and(|m| {
                m.checkins
                    .registry
                    .as_ref()
                    .is_ok_and(|r| !r.machines.is_empty())
                    || m.routes
                        .values()
                        .chain(m.initiatives.values().flat_map(|links| links.values()))
                        .any(|l| l.ended.is_some())
            })
    }
    fn navigate(&mut self, event: Event, cx: &mut Context<Self>) {
        self.activate(event, None, cx);
    }
}

pub use go::slots::{SlotInput, SlotObservation, SlotReader, SlotReading};

/// Launch the native user interface without requiring a repository in the current directory.
/// # Errors
/// Returns setup and window creation failures.
pub fn run() -> io::Result<()> {
    run_on(None)
}

/// Open the window with an optional initial Herdr alias.
/// # Errors
/// Returns setup and window creation failures.
pub fn run_on(initial: Option<String>) -> io::Result<()> {
    launch(initial, None, None)
}

/// Open the window with the shared capacity reader used by the CLI.
/// # Errors
/// Returns setup and window creation failures.
pub fn run_with_slots(initial: Option<String>, read_slots: SlotReader) -> io::Result<()> {
    launch(initial, Some(read_slots), None)
}

/// Open the window with the shared capacity and Home readers used by the CLI.
/// # Errors
/// Returns setup and window creation failures.
pub fn run_with_readers(
    initial: Option<String>,
    read_slots: SlotReader,
    read_home: home::Reader,
) -> io::Result<()> {
    launch(initial, Some(read_slots), Some(read_home))
}

fn launch(
    initial: Option<String>,
    read_slots: Option<SlotReader>,
    read_home: Option<home::Reader>,
) -> io::Result<()> {
    let path = docket_platform::window_config()?;
    jev::enable();
    let (result, failure) = mpsc::channel();
    docket_platform::application().run(move |cx: &mut App| {
        docket_platform::prepare_notifications(cx);
        // Pin this window's install generation before any reinstall can change it.
        revision::window_generation();
        let bounds = Bounds::centered(None, size(px(1200.), px(800.)), cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        Shell::bind_shortcuts(cx);
        if docket_platform::NATIVE_MENU_BAR
            && let Err(err) = menu_bar::install(cx)
        {
            drop(writeln!(
                io::stderr(),
                "docket: could not install menu bar: {err}"
            ));
        }
        let options = docket_platform::window_options(WindowBounds::Windowed(bounds));
        let opening = cx.open_window(options, move |window, cx| {
            cx.new(|cx| {
                if let Some(set_badge) = docket_platform::DOCK_BADGE {
                    Shell::observe_dock_badge(cx, set_badge);
                }
                let ranked = read_slots.is_some();
                let mut shell = Shell::new(path, read_slots, read_home, window, cx);
                if let Ok(peer) = pairing::live::Live::start(shell.machines.signed_gate(), cx) {
                    shell.pairing.peer = peer;
                }
                shell.slots = ranked.then_some(SlotReading::Loading);
                let restored_machine = initial.or_else(|| {
                    shell
                        .pending_session
                        .as_ref()
                        .and_then(|s| s.machine.clone())
                });
                shell.start_machines(restored_machine, cx);
                shell
            })
        });
        cx.spawn(async move |cx| {
            if let Err(e) = opening.await {
                if docket_platform::QUIT_TERMINATES_PROCESS {
                    drop(writeln!(
                        io::stderr(),
                        "docket: could not open window: {e:#}"
                    ));
                }
                drop(result.send(io::Error::other(e.to_string())));
                cx.update(|cx| cx.quit());
            } else {
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    });
    failure.try_recv().map_or(Ok(()), Err)
}
