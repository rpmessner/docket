//! Local owns its existing Shell. A visited identity owns an independent,
//! memory-only read model. No far checkout ever enters a local action handler.
mod action;
mod add;
mod decisions;
mod focus;
mod home;
mod issue_chat;
mod link;
mod outcomes;
mod revision;
mod signed_approval;
#[cfg(test)]
mod tests;
mod transport;
mod triage;
mod view;
mod visual;
pub(crate) use visual::{Gallery, Source};
mod work;
use crate::Shell;
use docket_core::remote::{Overview, Project, Section};
use gpui::{ScrollHandle, prelude::*};
use link::{Effect, Event, State};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    time::{Duration, Instant, SystemTime},
};
use transport::{Identity, Machine, Problem};
pub(crate) use work::Work;

#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq, Debug)]
enum Tab {
    #[default]
    Questions,
    Steps,
    Go,
    Pulls,
}
#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
struct Page {
    project: Option<String>,
    tab: Tab,
    #[serde(default, skip_serializing_if = "TicketPlace::empty")]
    tickets: TicketPlace,
}

impl Page {
    fn in_project(&self, project: Option<String>) -> Self {
        let mut next = self.clone();
        if next.project != project {
            next.project = project;
            next.tickets.selection = None;
        }
        next
    }
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
struct TicketPlace {
    view: Option<Finder>,
    #[serde(default)]
    decisions: bool,
    // Like Local, keep typed queries in memory and out of the journal.
    #[serde(skip)]
    search: String,
    selection: Option<Selection>,
}

impl TicketPlace {
    fn active(&self) -> Option<Finder> {
        self.view.filter(|_| !self.decisions)
    }

    fn empty(&self) -> bool {
        self == &Self::default()
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
enum Finder {
    #[serde(alias = "Board", alias = "board")]
    Home,
    List,
    Graph,
    #[serde(alias = "Timeline")]
    Triage,
    Backlog,
}

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
struct Selection {
    project: String,
    ticket: String,
    document: Option<(String, String)>,
}
#[derive(Clone, Default, Deserialize, Serialize)]
struct Preferences {
    pins: BTreeSet<String>,
    page: Page,
    back: Vec<Page>,
    forward: Vec<Page>,
}
impl Preferences {
    fn toggle_pin(&mut self, key: &str) {
        if !self.pins.remove(key) {
            self.pins.insert(key.into());
        }
    }

    fn visit(&mut self, page: Page) -> bool {
        if self.page == page {
            return false;
        }
        self.forward.clear();
        self.back.push(std::mem::replace(&mut self.page, page));
        if self.back.len() > 100 {
            self.back.remove(0);
        }
        true
    }

    fn go(&mut self, back: bool) -> bool {
        let (from, to) = if back {
            (&mut self.back, &mut self.forward)
        } else {
            (&mut self.forward, &mut self.back)
        };
        let Some(page) = from.pop() else {
            return false;
        };
        to.push(std::mem::replace(&mut self.page, page));
        true
    }
}

#[derive(Clone)]
struct Session {
    limits: crate::builds::State,
    preview: crate::go::Preview,
    proposal: Option<String>,
    linked: Option<String>,
    expanded: BTreeSet<String>,
    tools: work::Tools,
    wakes: crate::wake::far::Track,
    outcomes: outcomes::Track,
    filtering: bool,
    document: Option<view::Document>,
    layout: crate::desk::State,
    filters: crate::list::Filters,
    decision_scroll: ScrollHandle,
    reader_scroll: ScrollHandle,
    galleries: Vec<Gallery>,
    viewing: Option<Source>,
    navigation: BTreeMap<String, action::State>,
    #[cfg(test)]
    focus_calls: Vec<String>,
    #[cfg(test)]
    focus_observed: Option<Overview>,
    #[cfg(test)]
    focus_failure: bool,
    #[cfg(test)]
    strip_clock: Option<SystemTime>,
    prefs: Preferences,
    scroll: ScrollHandle,
    state: State,
    problem: Option<Problem>,
    lost: Option<SystemTime>,
    generation: u64,
    busy: bool,
    next: Instant,
    received: Option<SystemTime>,
    data: Option<Overview>,
    allocation: Option<docket_core::slots::reading::Allocation>,
    home: home::Reader,
    triage: triage::Reader,
    ages: BTreeMap<(String, &'static str), SystemTime>,
    revision: revision::Track,
}

impl Session {
    fn new(prefs: Preferences) -> Self {
        Self {
            limits: crate::builds::State::Closed,
            preview: crate::go::Preview::Off,
            proposal: None,
            linked: None,
            expanded: BTreeSet::new(),
            tools: work::Tools::default(),
            wakes: crate::wake::far::Track::default(),
            outcomes: outcomes::Track::default(),
            filtering: false,
            document: None,
            layout: crate::desk::State::NarrowTickets,
            filters: crate::list::Filters::default(),
            decision_scroll: ScrollHandle::default(),
            reader_scroll: ScrollHandle::default(),
            galleries: Vec::new(),
            viewing: None,
            navigation: BTreeMap::new(),
            #[cfg(test)]
            focus_calls: vec![],
            #[cfg(test)]
            focus_observed: None,
            #[cfg(test)]
            focus_failure: false,
            #[cfg(test)]
            strip_clock: None,
            prefs,
            scroll: ScrollHandle::default(),
            state: State::Offline,
            problem: None,
            lost: None,
            generation: 0,
            busy: false,
            next: Instant::now(),
            received: None,
            data: None,
            allocation: None,
            home: home::Reader::default(),
            triage: triage::Reader::default(),
            ages: BTreeMap::new(),
            revision: revision::Track::default(),
        }
    }
    fn apply(&mut self, event: Event, mut data: Option<Overview>) -> bool {
        let Ok(change) = link::step(self.state, event) else {
            return false;
        };
        self.state = change.to;
        match event {
            Event::Lost | Event::Unconfirmed | Event::Failed => self.revision.lost(),
            Event::Incompatible => self.revision.observe(None, SystemTime::now()),
            Event::Received | Event::Refresh | Event::Wake => {}
        }
        for effect in change.effects {
            match effect {
                Effect::Invalidate => {
                    self.outcomes = outcomes::Track::default();
                    self.invalidate_document();
                    self.invalidate_home();
                    self.generation = self.generation.wrapping_add(1);
                    self.triage.next = None;
                    self.lost.get_or_insert_with(SystemTime::now);
                    self.next = Instant::now();
                }
                Effect::Recheck => self.next = Instant::now(),
                Effect::Schedule => {
                    let now = Instant::now();
                    self.next = now.checked_add(Duration::from_secs(10)).unwrap_or(now);
                }
                Effect::Install => {
                    if let Some(snapshot) = data.take() {
                        self.install(snapshot);
                    }
                }
                Effect::Fetch => {
                    self.busy = true;
                    self.lost = None;
                    self.problem = None;
                    return true;
                }
            }
        }
        false
    }
    fn finish(&mut self, generation: u64, result: Result<Overview, Problem>) {
        self.busy = false;
        if generation != self.generation {
            return;
        }
        let event = match &result {
            Ok(_) => Event::Received,
            Err(Problem::Lost) => Event::Unconfirmed,
            Err(Problem::Missing | Problem::Old) => Event::Incompatible,
            Err(Problem::Failed(_)) => Event::Failed,
        };
        self.problem = result.as_ref().err().copied();
        if let Ok(snapshot) = result {
            self.apply(event, Some(snapshot));
            if self.needs_tickets() {
                self.next = Instant::now();
            }
        } else {
            self.apply(event, None);
        }
    }
    fn pane(&mut self, event: crate::desk::Event) {
        if let Ok(next) = crate::desk::step(self.layout, event) {
            self.layout = next.to;
        }
    }
    fn showing_tickets(&self) -> bool {
        !self.layout.narrow() || self.prefs.page.tickets.active().is_some()
    }
    fn reading_triage(&self) -> bool {
        self.prefs.page.tickets.active() == Some(Finder::Triage)
    }
    fn needs_tickets(&self) -> bool {
        self.showing_tickets()
            && self.data.as_ref().is_some_and(|data| {
                data.ticket_version == Some(1)
                    && data.projects.iter().any(|p| {
                        p.kind == docket_core::remote::Kind::Repos && p.sections.tickets.is_none()
                    })
            })
    }

    fn install(&mut self, mut data: Overview) {
        if data.home_version != Some(1)
            || self.data.as_ref().is_none_or(|old| old.store != data.store)
        {
            self.home = home::Reader::default();
        }
        if data.allocation_version != Some(1)
            || self.data.as_ref().is_none_or(|old| old.store != data.store)
        {
            self.allocation = None;
        }
        if self
            .data
            .as_ref()
            .is_none_or(|old| old.store != data.store || old.triage_version != data.triage_version)
        {
            self.triage = triage::Reader::default();
        }
        let now = SystemTime::now();
        if let Some(key) = &self.prefs.page.project {
            let version = |d: &Overview| {
                d.projects
                    .iter()
                    .find(|p| &p.key == key)?
                    .sections
                    .approvals
                    .as_ref()
                    .map(|a| a.version.clone())
            };
            if self
                .data
                .as_ref()
                .is_none_or(|old| old.store != data.store || version(old) != version(&data))
            {
                self.preview = crate::go::Preview::Off;
            }
        }
        self.navigation
            .retain(|_, phase| *phase == action::State::Sent);
        for project in &mut data.projects {
            let key = &project.key;
            let prev = self
                .data
                .as_ref()
                .filter(|d| d.store == data.store)
                .and_then(|d| {
                    d.projects
                        .iter()
                        .find(|p| p.key == *key && p.kind == project.kind)
                })
                .map(|p| &p.sections);
            let s = &mut project.sections;
            if let Some(tickets) = &mut s.tickets
                && retain(tickets, prev.and_then(|p| p.tickets.as_ref()))
            {
                self.ages.insert((key.clone(), "Tickets"), now);
            }
            if s.steps.error.is_some()
                && let Some(old) = prev
            {
                s.step_versions.clone_from(&old.step_versions);
            }
            for (source, ok) in [
                (
                    "Questions",
                    retain(&mut s.questions, prev.map(|p| &p.questions)),
                ),
                ("Work approvals", retain(&mut s.go, prev.map(|p| &p.go))),
                (
                    "Pull requests",
                    retain(&mut s.pulls, prev.map(|p| &p.pulls)),
                ),
                ("Your steps", retain(&mut s.steps, prev.map(|p| &p.steps))),
            ] {
                if ok {
                    self.ages.insert((key.clone(), source), now);
                }
            }
        }
        self.received = Some(now);
        self.revision.observe(data.revision.as_ref(), now);
        self.data = Some(data);
    }
    fn projects(&self) -> Vec<&Project> {
        let mut list: Vec<_> = self.data.iter().flat_map(|d| &d.projects).collect();
        list.sort_by_cached_key(|p| (!self.prefs.pins.contains(&p.key), p.name.to_lowercase()));
        list
    }
}
fn retain<T: Clone>(new: &mut Section<T>, prev: Option<&Section<T>>) -> bool {
    if new.error.is_none() {
        return true;
    }
    if let Some(old) = prev {
        new.rows.clone_from(&old.rows);
    }
    false
}

#[derive(Clone, Default)]
enum WindowSurface {
    #[default]
    Local,
    #[cfg(test)]
    Legacy,
}

#[derive(Clone, Default)]
pub(super) struct Machines {
    #[cfg(test)]
    pub(crate) image_fixture: BTreeMap<String, Vec<u8>>,
    surface: WindowSurface,
    signed_approvals: signed_approval::SignedApprovals,
    answers: decisions::Answers,
    chats: BTreeMap<issue_chat::Key, crate::issue_chat::Request>,
    add: add::Form,
    available: bool,
    directory_epoch: u64,
    pub(super) selected: Option<String>,
    routes: Vec<Machine>,
    sessions: BTreeMap<Identity, Session>,
    saved: Vec<(Identity, Preferences)>,
    checking: bool,
    unknown_since: Option<SystemTime>,
    menu: bool,
    filter: String,
    first: Vec<String>,
    cursor: usize,
}

impl Machines {
    /// Keep the retired chrome available to the far-view fixtures until its code is removed.
    pub(crate) fn legacy_ui(&self) -> bool {
        !matches!(self.surface, WindowSurface::Local)
    }

    #[cfg(test)]
    pub(crate) fn use_legacy_ui(&mut self, legacy: bool) {
        self.surface = if legacy {
            WindowSurface::Legacy
        } else {
            WindowSurface::Local
        };
    }

    /// Whether the Rule 1 gate is verified; pairing never opens while it is closed.
    pub(crate) fn signed_gate_enabled(&self) -> bool {
        self.signed_gate().is_enabled()
    }

    pub(crate) fn signed_gate(&self) -> &docket_core::pull::signed::DeploymentGate {
        &self.signed_approvals.gate
    }

    pub(crate) fn pairing_route(&self, alias: &str) -> Option<crate::pairing::live::Route> {
        let route = self
            .routes
            .iter()
            .find(|m| m.name == alias && m.state == "connected")?;
        let data = self.sessions.get(&route.key)?.data.as_ref()?;
        let mut projects = BTreeMap::new();
        for project in data
            .projects
            .iter()
            .filter(|p| p.kind == docket_core::remote::Kind::Repos)
        {
            if projects
                .insert(project.name.clone(), project.key.clone())
                .is_some()
            {
                return None;
            }
        }
        Some(crate::pairing::live::Route {
            projects,
            store: data.store.clone(),
            courier: std::sync::Arc::new(transport::PairRoute(route.clone())),
        })
    }

    pub(super) fn send_back_candidates(&self, url: &str) -> BTreeSet<String> {
        use docket_core::remote::{Kind, Presence, terminal_id};
        let mut candidates = BTreeSet::new();
        for machine in self.routes.iter().filter(|m| m.state == "connected") {
            let Some(overview) = self
                .sessions
                .get(&machine.key)
                .filter(|s| s.state == State::Connected)
                .and_then(|s| s.data.as_ref())
            else {
                continue;
            };
            for project in &overview.projects {
                let pulls = &project.sections.pulls;
                if project.kind == Kind::Repos
                    && pulls.error.is_none()
                    && pulls.rows.iter().flatten().any(|pull| pull.url == url)
                    && let Some(coordinator) = &project.coordinator
                    && let Presence::Live { address } = &coordinator.presence
                    && terminal_id(address)
                {
                    candidates.insert(format!("{}/{address}", machine.name));
                }
            }
        }
        candidates
    }

    /// Repository project names on the far machine being viewed, for the pairing sheet.
    pub(crate) fn far_tracked_projects(&self) -> Vec<String> {
        self.session()
            .and_then(|s| s.data.as_ref())
            .map_or_else(Vec::new, |o| {
                o.projects
                    .iter()
                    .filter(|p| p.kind == docket_core::remote::Kind::Repos)
                    .map(|p| p.name.clone())
                    .collect()
            })
    }

    const FILE: &'static str = "machine-views.json";
    pub(super) fn snapshot(&self) -> Self {
        let mut copy = self.clone();
        // The capture renderer owns a different GPUI entity map.
        copy.answers.editors.clear();
        for session in copy.sessions.values_mut() {
            for gallery in &mut session.galleries {
                gallery.visible = crate::pulls::images::Visibility::default();
            }
            session.tools.detach();
        }
        copy.add.controls = None;
        copy
    }
    fn current(&self) -> Option<&Identity> {
        let selected = self.selected.as_ref()?;
        self.routes
            .iter()
            .find(|m| &m.name == selected)
            .map(|m| &m.key)
    }
    fn session(&self) -> Option<&Session> {
        self.sessions.get(self.current()?)
    }
    pub(super) fn selection_scroll(&self, pane: crate::selection::Pane) -> Option<&ScrollHandle> {
        use crate::selection::Pane;
        let session = self.session()?;
        match pane {
            Pane::Reader => Some(&session.reader_scroll),
            Pane::FarTickets | Pane::Backlog | Pane::List => Some(&session.scroll),
            Pane::Questions | Pane::Pulls | Pane::Go | Pane::Steps => {
                Some(&session.decision_scroll)
            }
            Pane::Title
            | Pane::Answers
            | Pane::Status
            | Pane::Notices
            | Pane::PullCard
            | Pane::Preview => None,
        }
    }
    fn session_mut(&mut self) -> Option<&mut Session> {
        let key = self.current()?.clone();
        self.sessions.get_mut(&key)
    }
    pub(crate) fn edit_ticket_filters(&mut self, edit: impl FnOnce(&mut crate::list::Filters)) {
        if let Some(s) = self.session_mut() {
            edit(&mut s.filters);
            s.scroll = ScrollHandle::default();
        }
    }
    fn observe_signed_approvals(&mut self, key: &Identity, name: &str, data: &Overview) {
        for receipt in &data.receipts {
            self.signed_approvals
                .reconcile_receipt(key, &data.store, receipt);
        }
        self.signed_approvals.observe(key, name, true, data);
    }
    fn visit(&mut self) {
        if let Some(key) = self.current().cloned() {
            let s = self.sessions.entry(key.clone()).or_insert_with(|| {
                Session::new(
                    self.saved
                        .iter()
                        .find(|(k, _)| *k == key)
                        .map_or_else(Preferences::default, |(_, p)| p.clone()),
                )
            });
            if !s.busy {
                s.next = Instant::now();
            }
        }
    }
    fn observe(&mut self, list: Option<Vec<Machine>>) -> Vec<(Machine, u64)> {
        self.available = list.is_some();
        let previous = self.current().cloned();
        let mut jobs = vec![];
        if let Some(routes) = list {
            if let Some(route) = routes.iter().find(|m| Some(&m.key) == previous.as_ref()) {
                self.selected = Some(route.name.clone());
            }
            self.routes = routes;
        } else {
            for route in &mut self.routes {
                route.state = "Herdr unavailable".into();
            }
        }
        if self.current().is_none() && self.selected.is_some() {
            self.unknown_since.get_or_insert_with(SystemTime::now);
        } else {
            self.unknown_since = None;
        }
        if self.current() != previous.as_ref() {
            self.menu = false;
            self.filter.clear();
            self.first.clear();
            self.cursor = 0;
        }
        if self.current() != previous.as_ref() || self.session().is_none() {
            self.visit();
        }
        for (key, session) in &mut self.sessions {
            let route = self.routes.iter().find(|m| m.key == *key);
            if let Some(m) = route.filter(|m| m.state == "connected") {
                if !session.busy && Instant::now() >= session.next {
                    if session.next.elapsed() > Duration::from_secs(2) {
                        session.apply(Event::Wake, None);
                    }
                    if session.apply(Event::Refresh, None) {
                        jobs.push((m.clone(), session.generation));
                    }
                }
            } else {
                if let Some(at) = route
                    .and_then(|m| m.since_ms)
                    .and_then(|ms| SystemTime::UNIX_EPOCH.checked_add(Duration::from_millis(ms)))
                {
                    session.lost = Some(at);
                }
                session.apply(Event::Lost, None);
                self.signed_approvals.on_disconnect(key);
                for d in self
                    .answers
                    .rows
                    .iter_mut()
                    .filter(|d| d.target.machine == *key && d.pending())
                {
                    d.disconnect();
                }
            }
        }
        jobs
    }
    pub(crate) fn has_pending_write(&self) -> bool {
        self.answers.rows.iter().any(decisions::Decision::pending)
            || self.signed_approvals.has_pending()
    }
    pub(super) fn state(&self, size: [f32; 2]) -> Option<docket_wire::WindowState> {
        let machine = self.selected.clone()?;
        let s = self.session();
        let page = s.map(|s| &s.prefs.page);
        let project = page.and_then(|p| p.project.as_ref());
        let screen = page.map_or_else(|| "Not connected".into(), |p| format!("{:?}", p.tab));
        let finder = page.and_then(|p| p.tickets.active());
        Some(docket_wire::WindowState {
            machine,
            source_sha: docket_wire::SOURCE_SHA.map(str::to_owned),
            generation: crate::revision::window_generation(),
            pid: std::process::id(),
            size,
            screen: finder.map_or_else(|| screen.clone(), |view| format!("{view:?}")),
            decisions: screen,
            layout: match page.filter(|_| finder.is_none()).map(|p| &p.tab) {
                Some(Tab::Questions) => "Questions",
                Some(Tab::Steps) => "Your steps",
                _ => "Read only",
            }
            .into(),
            all_projects: project.is_none(),
            repo: s
                .and_then(|s| s.projects().into_iter().find(|p| Some(&p.key) == project))
                .map(|p| p.name.clone()),
            ..Default::default()
        })
    }
}

impl Shell {
    pub(super) fn start_machines(&mut self, cx: &Context<Self>) {
        if let Some(j) = &self.journal {
            self.machines.answers.open(&j.0);
        }
        if let Some(j) = &self.journal
            && let Ok(file) = docket_platform::journal_options()
                .read(true)
                .open(j.0.join(Machines::FILE))
            && let Ok(saved) = serde_json::from_reader(file.take(1024 * 1024))
        {
            self.machines.saved = saved;
        }
        self.discover(cx);
        Self::poll_far_allocation(cx);
        Self::poll_far_home(cx);
        Self::poll_far_triage(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |s, cx| s.discover(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }
    pub(crate) fn save_machine(&mut self) {
        let Some(key) = self.machines.current().cloned() else {
            return;
        };
        let Some(prefs) = self.machines.session().map(|s| s.prefs.clone()) else {
            return;
        };
        self.machines.saved.retain(|(id, _)| *id != key);
        self.machines.saved.push((key, prefs));
        if let Some(j) = &self.journal {
            let result = docket_platform::journal_options()
                .write(true)
                .create(true)
                .truncate(true)
                .open(j.0.join(Machines::FILE))
                .and_then(|file| {
                    serde_json::to_writer(file, &self.machines.saved).map_err(std::io::Error::other)
                });
            if let Err(error) = result {
                use std::io::Write;
                drop(writeln!(
                    std::io::stderr(),
                    "Cannot save machine views: {error}"
                ));
            }
        }
    }
    fn discover(&mut self, cx: &Context<Self>) {
        if self.machines.checking || cfg!(test) {
            return;
        }
        self.machines.checking = true;
        let epoch = self.machines.directory_epoch;
        cx.spawn(async move |this, cx| {
            let routes = cx.background_spawn(async { transport::directory() }).await;
            drop(this.update(cx, |s, cx| {
                s.machines.checking = false;
                if epoch == s.machines.directory_epoch {
                    s.install_directory(routes, cx);
                }
            }));
        })
        .detach();
    }

    fn poll_far_allocation(cx: &Context<Self>) {
        // A ranked read may write grants and wait on the forge. Keep it out of
        // the ordinary overview (and off the far navigation's refresh path).
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let Ok(query) = this.update(cx, |s, _| {
                    let session = s.machines.session()?;
                    let split = s.split_visible();
                    if session.home_visible(split) && !split {
                        return None;
                    }
                    s.machines.far_approvals()?.capacity.as_ref()?.limit?;
                    let identity = s.machines.current()?;
                    let data = session.data.as_ref()?;
                    let route = s
                        .machines
                        .routes
                        .iter()
                        .find(|m| &m.key == identity && m.state == "connected")?;
                    (session.state == State::Connected && data.allocation_version == Some(1))
                        .then(|| (route.clone(), data.store.clone()))
                }) else {
                    break;
                };
                let Some((route, store)) = query else {
                    continue;
                };
                let key = route.key.clone();
                let received = store.clone();
                let allocation = cx
                    .background_spawn(async move { transport::allocation(&route, &received) })
                    .await;
                if this
                    .update(cx, |s, cx| {
                        if let Some(session) = s.machines.sessions.get_mut(&key)
                            && session.data.as_ref().is_some_and(|d| {
                                d.store == store && d.allocation_version == Some(1)
                            })
                            && session.allocation != allocation
                        {
                            session.allocation = allocation;
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(9)).await;
            }
        })
        .detach();
    }

    fn notify_far(machine: Machine, req: docket_core::remote::Request, cx: &Context<Self>) {
        if cfg!(test) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let key = machine.key.clone();
            let id = req.id.clone();
            let store = req.store.clone();
            let result = cx
                .background_spawn(async move {
                    transport::send(&machine, docket_core::herdr::Far::Notify(&req))
                })
                .await;
            if let Some(receipt) = result
                && receipt.v == 1
                && receipt.id == id
                && receipt.store == store
            {
                drop(this.update(cx, |shell, _| {
                    if let Some(session) = shell.machines.sessions.get_mut(&key) {
                        session.wakes.finish(&receipt);
                        session.outcomes.finish(&receipt);
                    }
                }));
            }
        })
        .detach();
    }
    fn install_directory(&mut self, routes: Option<Vec<Machine>>, cx: &mut Context<Self>) {
        for (route, generation) in self.machines.observe(routes) {
            let mut lookup = self.machines.answers.lookup(&route.key);
            if let Some(session) = self.machines.sessions.get(&route.key) {
                lookup.extend(session.wakes.lookup());
                lookup.extend(session.outcomes.lookup());
            }
            let tickets = self
                .machines
                .sessions
                .get(&route.key)
                .is_some_and(|session| {
                    session.showing_tickets()
                        && session
                            .data
                            .as_ref()
                            .is_some_and(|d| d.ticket_version == Some(1))
                });
            cx.spawn(async move |this, cx| {
                let key = route.key.clone();
                let machine = route.clone();
                let result = cx
                    .background_spawn(async move {
                        if tickets {
                            transport::tickets(&route, &lookup)
                        } else {
                            transport::fetch(&route, &lookup)
                        }
                    })
                    .await;
                drop(this.update(cx, |s, cx| {
                    if let Some(session) = s.machines.sessions.get_mut(&key) {
                        session.finish(generation, result);
                        if generation == session.generation {
                            if session.state == State::Connected
                                && let Some(data) = &session.data
                                && s.model
                                    .as_ref()
                                    .is_none_or(|m| m.notifications != Some(false))
                            {
                                s.alerts.far_ended(
                                    &machine.name,
                                    &format!("{}:{:?}", key.id, key.session),
                                    data,
                                    cx,
                                );
                            }
                            if session.state == State::Connected
                                && let Some(data) = &session.data
                            {
                                let alerts = s
                                    .model
                                    .as_ref()
                                    .is_none_or(|m| m.notifications != Some(false));
                                for req in session.outcomes.observe(data, |row| {
                                    if alerts {
                                        s.alerts.far_outcome(&machine.name, row, cx);
                                    }
                                }) {
                                    Self::notify_far(machine.clone(), req, cx);
                                }
                                for req in session.wakes.observe(data) {
                                    if alerts
                                        && data
                                            .projects
                                            .iter()
                                            .find(|p| p.key == req.project)
                                            .and_then(|p| p.sections.approvals.as_ref())
                                            .is_some_and(|a| a.notifications == Some(true))
                                    {
                                        s.alerts.far_ready(&machine.name, &req, cx);
                                    }
                                    Self::notify_far(machine.clone(), req, cx);
                                }
                                let data_clone = data.clone();
                                s.machines.observe_signed_approvals(
                                    &key,
                                    &machine.name,
                                    &data_clone,
                                );
                            }
                            if s.machines.current() == Some(&key) {
                                s.load_document(cx);
                            }
                            for req in s.machines.reconcile(&key) {
                                Self::dispatch_far(machine.clone(), req, true, cx);
                            }
                        }
                    }
                    cx.notify();
                }));
            })
            .detach();
        }
        cx.notify();
    }
}
