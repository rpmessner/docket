//! Local owns its existing Shell. A visited identity owns an independent,
//! memory-only read model. No far checkout ever enters a local action handler.
mod action;
mod decisions;
mod focus;
mod link;
#[cfg(test)]
mod tests;
mod transport;
mod view;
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
}
#[derive(Clone, Default, Deserialize, Serialize)]
struct Preferences {
    pins: BTreeSet<String>,
    page: Page,
    back: Vec<Page>,
    forward: Vec<Page>,
}
#[derive(Clone)]
struct Session {
    picture: Option<view::Picture>,
    navigation: BTreeMap<String, action::State>,
    #[cfg(test)]
    focus_calls: Vec<String>,
    #[cfg(test)]
    focus_observed: Option<Overview>,
    #[cfg(test)]
    focus_failure: bool,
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
    ages: BTreeMap<(String, &'static str), SystemTime>,
}

impl Session {
    fn new(prefs: Preferences) -> Self {
        Self {
            picture: None,
            navigation: BTreeMap::new(),
            #[cfg(test)]
            focus_calls: vec![],
            #[cfg(test)]
            focus_observed: None,
            #[cfg(test)]
            focus_failure: false,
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
            ages: BTreeMap::new(),
        }
    }
    fn apply(&mut self, event: Event, mut data: Option<Overview>) -> bool {
        let Ok(change) = link::step(self.state, event) else {
            return false;
        };
        self.state = change.to;
        for effect in change.effects {
            match effect {
                Effect::Invalidate => {
                    self.generation = self.generation.wrapping_add(1);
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
            Err(Problem::Lost) => Event::Lost,
            Err(Problem::Missing | Problem::Old) => Event::Incompatible,
            Err(Problem::Failed(_)) => Event::Failed,
        };
        self.problem = result.as_ref().err().copied();
        if let Ok(snapshot) = result {
            self.apply(event, Some(snapshot));
        } else {
            self.apply(event, None);
        }
    }
    fn install(&mut self, mut data: Overview) {
        let now = SystemTime::now();
        self.navigation
            .retain(|_, phase| *phase == action::State::Sent);
        for project in &mut data.projects {
            let key = &project.key;
            let prev = self
                .data
                .as_ref()
                .and_then(|d| d.projects.iter().find(|p| p.key == *key))
                .map(|p| &p.sections);
            let s = &mut project.sections;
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
pub(super) struct Machines {
    answers: decisions::Answers,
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
    const FILE: &'static str = "machine-views.json";
    pub(super) fn snapshot(&self) -> Self {
        let mut copy = self.clone();
        // The capture renderer owns a different GPUI entity map.
        copy.answers.editors.clear();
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
    fn session_mut(&mut self) -> Option<&mut Session> {
        let key = self.current()?.clone();
        self.sessions.get_mut(&key)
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
    pub(super) fn state(&self, size: [f32; 2]) -> Option<docket_wire::WindowState> {
        let machine = self.selected.clone()?;
        let s = self.session();
        let page = s.map(|s| &s.prefs.page);
        let project = page.and_then(|p| p.project.as_ref());
        let screen = page.map_or_else(|| "Not connected".into(), |p| format!("{:?}", p.tab));
        Some(docket_wire::WindowState {
            machine,
            pid: std::process::id(),
            size,
            screen: screen.clone(),
            decisions: screen,
            layout: match page.map(|p| &p.tab) {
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
    pub(super) fn start_machines(&mut self, initial: Option<String>, cx: &Context<Self>) {
        self.machines.selected = initial;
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
    fn save_machine(&mut self) {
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
        cx.spawn(async move |this, cx| {
            let routes = cx.background_spawn(async { transport::directory() }).await;
            drop(this.update(cx, |s, cx| {
                s.machines.checking = false;
                for (route, generation) in s.machines.observe(routes) {
                    let lookup = s.machines.answers.lookup(&route.key);
                    cx.spawn(async move |this, cx| {
                        let key = route.key.clone();
                        let machine = route.clone();
                        let result = cx
                            .background_spawn(async move { transport::fetch(&route, &lookup) })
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
            }));
        })
        .detach();
    }
}
