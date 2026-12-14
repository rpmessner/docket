use super::{
    Identity, Machine, Machines, Session, Shell, State as Link,
    action::{self, Effect, Event, State},
    transport,
};
use crate::{editor::Editor, theme::Theme};
use docket_core::remote::Args;
use docket_core::{
    herdr::Far,
    remote::{self, Card, Config, Outcome, Receipt, Request},
};
use docket_wire::Response;
use gpui::{Entity, prelude::*};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io,
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Target {
    pub machine: Identity,
    pub project: String,
    pub id: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Decision {
    pub target: Target,
    pub store: String,
    pub reviewed: Card,
    #[serde(with = "action::Phase")]
    pub phase: State,
    pub text: String,
    pub marked: BTreeSet<usize>,
    pub request: Option<Request>,
    pub result: Option<Outcome>,
}
impl Decision {
    fn draft(target: Target, store: String, reviewed: Card) -> Self {
        Self {
            target,
            store,
            reviewed,
            phase: State::Draft,
            text: String::new(),
            marked: BTreeSet::new(),
            request: None,
            result: None,
        }
    }
    pub(super) fn disconnect(&mut self) {
        self.transition(Event::Lost);
    }
    pub(super) fn pending(&self) -> bool {
        matches!(
            self.phase,
            State::Sent | State::Unknown | State::Retryable | State::Retiring
        )
    }
    fn transition(&mut self, event: Event) -> Option<Effect> {
        let Ok(change) = action::step(self.phase, event) else {
            return None;
        };
        self.phase = change.to;
        let mut next = None;
        for effect in change.effects {
            match effect {
                Effect::Clear => {
                    self.request = None;
                    self.text.clear();
                    self.marked.clear();
                }
                Effect::Save | Effect::Send | Effect::Retire => next = Some(*effect),
            }
        }
        next
    }
    fn matching(&self, r: &Receipt) -> bool {
        r.v == 1 && r.store == self.store && self.request.as_ref().is_some_and(|req| req.id == r.id)
    }
    fn resolve(&mut self, receipt: Option<&Receipt>, absence: Option<Event>) -> Option<Effect> {
        if !self.pending() {
            return None;
        }
        let mut reply = receipt.filter(|r| self.matching(r));
        if let Some(Receipt {
            outcome: Outcome::Duplicate { original },
            ..
        }) = reply
        {
            reply = (self.matching(original) && original.outcome != Outcome::Absent)
                .then_some(original.as_ref());
        }
        let event = match reply.map(|r| &r.outcome) {
            Some(Outcome::Confirmed { at, version, .. })
                if !version.is_empty() && at.parse::<jiff::Timestamp>().is_ok() =>
            {
                Event::Found
            }
            Some(Outcome::Changed { reason }) if !reason.trim().is_empty() => Event::Stale,
            Some(Outcome::Refused { reason }) if !reason.trim().is_empty() => Event::Denied,
            Some(Outcome::Absent) => absence.unwrap_or(Event::Lost),
            _ => Event::Lost,
        };
        if matches!(event, Event::Found | Event::Stale | Event::Denied) {
            self.result = reply.map(|r| r.outcome.clone());
        }
        self.transition(event)
    }
    fn reconcile(&mut self, s: &Session) -> Option<Effect> {
        if s.state == Link::Offline && self.pending() {
            return self.transition(Event::Lost);
        }
        let data = s
            .data
            .as_ref()
            .filter(|d| s.state == Link::Connected && d.store == self.store)?;
        let comparison = s.matches_version(&self.target, &self.reviewed.version);
        if self.phase == State::Draft && comparison == Some(false) {
            return self.transition(Event::Stale);
        }
        if !matches!(self.phase, State::Unknown | State::Retryable) {
            return None;
        }
        let mut matches = data.receipts.iter().filter(|r| self.matching(r));
        let reply = matches.next();
        let unique = matches.next().is_none();
        self.resolve(
            if unique { reply } else { None },
            comparison.map(|same| if same { Event::Absent } else { Event::Missing }),
        )
    }
    fn respond(&mut self, response: Response) -> Option<Effect> {
        let (op, args) = match response {
            Response::Mark(n) => {
                if !self.marked.remove(&n) {
                    self.marked.insert(n);
                }
                return self.transition(Event::Edit);
            }
            Response::Accept => ("answer", Args::Accept { accept: true }),
            Response::Write(text) => {
                self.text = text;
                (
                    "answer",
                    Args::Write {
                        write: self.text.clone(),
                    },
                )
            }
            Response::Pick(items) => ("answer", Args::Pick { pick: items }),
            Response::RequestEvidence => ("need_evidence", Args::Empty {}),
            Response::SetAside => ("set_aside", Args::Empty {}),
            Response::Reopen => ("reopen", Args::Empty {}),
            Response::Resend => ("resend_notice", Args::Empty {}),
        };
        let Ok(id) = remote::random_id() else {
            return None;
        };
        self.request = Some(Request {
            v: 1,
            store: self.store.clone(),
            id,
            project: self.target.project.clone(),
            target: self.target.id.clone(),
            version: self.reviewed.version.clone(),
            op: op.into(),
            args,
        });
        self.transition(Event::Submit)
    }
}
impl Session {
    // None means incomplete; only a successful read can establish absence.
    fn matches_version(&self, key: &Target, version: &str) -> Option<bool> {
        let data = self.data.as_ref().filter(|d| d.config == Config::Ok)?;
        let Some(p) = data.projects.iter().find(|p| p.key == key.project) else {
            return Some(false);
        };
        let section = &p.sections.questions;
        if section.error.is_some() {
            return None;
        }
        Some(
            section
                .rows
                .as_ref()?
                .iter()
                .any(|q| q.question.header.id == key.id && q.version == version),
        )
    }
    pub(super) fn fresh(&self, key: &Target, version: &str) -> bool {
        self.state == Link::Connected
            && Instant::now() < self.next
            && self.matches_version(key, version) == Some(true)
    }
}
#[derive(Clone, Default)]
pub(super) struct Answers {
    pub rows: Vec<Decision>,
    pub editors: BTreeMap<Target, (String, Entity<Editor>)>,
    path: Option<PathBuf>,
    pub warning: bool,
}
impl Answers {
    pub(super) fn open(&mut self, dir: &Path) {
        let path = dir.join("far-answers.json");
        match File::open(&path)
            .and_then(|file| serde_json::from_reader(file).map_err(io::Error::other))
        {
            Ok(rows) => self.rows = rows,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {
                self.warning = true;
                return;
            }
        }
        self.path = Some(path);
        for d in &mut self.rows {
            if d.pending() {
                d.transition(Event::Lost);
            }
        }
    }
    pub(super) fn find(&self, key: &Target) -> Option<&Decision> {
        self.rows.iter().find(|d| d.target == *key)
    }
    pub(super) fn lookup(&self, key: &Identity) -> Vec<String> {
        self.rows
            .iter()
            .filter(|d| d.target.machine == *key && d.pending())
            .filter_map(|d| d.request.as_ref().map(|r| r.id.clone()))
            .collect()
    }
    fn save(&mut self) -> bool {
        self.warning = self
            .path
            .as_ref()
            .is_none_or(|path| remote::save_private(path, &self.rows).is_err());
        !self.warning
    }
    fn replace(&mut self, d: Decision) {
        self.rows.retain(|old| old.target != d.target);
        self.rows.push(d);
    }
}
impl Machines {
    pub(super) fn reconcile(&mut self, key: &Identity) -> Vec<Request> {
        let Some(s) = self.sessions.get(key) else {
            return vec![];
        };
        let mut retire = vec![];
        let mut previous = Vec::new();
        for d in self
            .answers
            .rows
            .iter_mut()
            .filter(|d| d.target.machine == *key)
        {
            if !matches!(d.phase, State::Draft | State::Unknown | State::Retryable) {
                continue;
            }
            let before = d.clone();
            let next = d.reconcile(s);
            if before.phase != d.phase {
                previous.push(before);
                self.answers.editors.remove(&d.target);
            }
            if next == Some(Effect::Retire)
                && let Some(req) = &d.request
            {
                retire.push(req.clone());
            }
        }
        if !previous.is_empty() && !self.answers.save() {
            for mut d in previous {
                if d.pending() {
                    d.disconnect();
                    self.answers.replace(d);
                }
            }
            retire.clear();
        }
        retire
    }
}

#[derive(Clone)]
pub(super) enum Click {
    Reply(Response),
    Retry,
    Review,
}
impl Shell {
    pub(super) fn far_editors(&mut self, t: Theme, cx: &mut Context<Self>) {
        let m = &mut self.machines;
        let Some(key) = m.current().cloned() else {
            return;
        };
        let Some(data) = m.sessions.get(&key).and_then(|s| s.data.as_ref()) else {
            return;
        };
        for p in &data.projects {
            for q in p
                .sections
                .questions
                .rows
                .iter()
                .flatten()
                .filter(|q| crate::questions::waiting(&q.question))
            {
                let target = Target {
                    machine: key.clone(),
                    project: p.key.clone(),
                    id: q.question.header.id.clone(),
                };
                if m.answers
                    .editors
                    .get(&target)
                    .is_some_and(|(v, _)| v == &q.version)
                {
                    continue;
                }
                let draft = Decision::draft(target.clone(), data.store.clone(), q.clone());
                let text = m
                    .answers
                    .find(&target)
                    .map_or_else(String::new, |d| d.text.clone());
                let editor = cx.new(|cx| Editor::draft(t, text, cx));
                cx.observe(&editor, move |shell, editor, cx| {
                    let a = &mut shell.machines.answers;
                    let mut d = a
                        .find(&draft.target)
                        .cloned()
                        .unwrap_or_else(|| draft.clone());
                    if d.phase == State::Confirmed {
                        d = draft.clone();
                    }
                    if d.phase != State::Draft
                        || d.reviewed.version != draft.reviewed.version
                        || d.text == editor.read(cx).text
                    {
                        return;
                    }
                    d.text.clone_from(&editor.read(cx).text);
                    if d.transition(Event::Edit) == Some(Effect::Save) {
                        a.replace(d);
                        a.save();
                        cx.notify();
                    }
                })
                .detach();
                m.answers
                    .editors
                    .insert(target, (q.version.clone(), editor));
            }
        }
    }
    pub(super) fn far_click(
        &mut self,
        key: &Target,
        q: &Card,
        click: Click,
        cx: &mut Context<Self>,
    ) {
        let m = &mut self.machines;
        let Some(s) = m
            .session()
            .filter(|s| m.current() == Some(&key.machine) && s.fresh(key, &q.version))
        else {
            return;
        };
        let Some(data) = &s.data else {
            return;
        };
        let Some(route) = m
            .routes
            .iter()
            .find(|r| r.key == key.machine && r.state == "connected")
            .cloned()
        else {
            return;
        };
        let fresh = || Decision::draft(key.clone(), data.store.clone(), q.clone());
        let mut d = m.answers.find(key).cloned().unwrap_or_else(fresh);
        if d.store != data.store {
            return;
        }
        let previous = d.clone();
        let effect = match click {
            Click::Review => {
                let effect = d.transition(Event::Review);
                d.reviewed = q.clone();
                d.result = None;
                d.request = None;
                d.marked.clear();
                effect
            }
            Click::Retry if d.reviewed.version == q.version => d.transition(Event::Retry),
            Click::Reply(response) => {
                if d.phase == State::Confirmed {
                    d = fresh();
                }
                if d.phase != State::Draft || d.reviewed.version != q.version {
                    return;
                }
                d.respond(response)
            }
            Click::Retry => None,
        };
        let Some(effect) = effect else {
            return;
        };
        let request = d.request.clone();
        m.answers.replace(d);
        if m.answers.save() {
            if effect == Effect::Send
                && let Some(req) = request
            {
                Self::dispatch_far(route, req, false, cx);
            }
        } else if effect == Effect::Send {
            m.answers.replace(previous);
        }
        cx.notify();
    }
    pub(super) fn dispatch_far(route: Machine, req: Request, retire: bool, cx: &Context<Self>) {
        if cfg!(test) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let key = route.key.clone();
            let id = req.id.clone();
            let result = cx
                .background_spawn(async move {
                    if retire {
                        transport::send(&route, Far::Retire(&req.key()))
                    } else {
                        transport::send(&route, Far::Act(&req))
                    }
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                let m = &mut shell.machines;
                if let Some(d) = m.answers.rows.iter_mut().find(|d| {
                    d.target.machine == key && d.request.as_ref().is_some_and(|r| r.id == id)
                }) {
                    let mut before = d.clone();
                    d.resolve(result.as_ref(), None);
                    m.answers.editors.remove(&d.target);
                    if !m.answers.save() && before.pending() {
                        before.disconnect();
                        m.answers.replace(before);
                    }
                }
                if let Some(s) = m.sessions.get_mut(&key) {
                    s.generation = s.generation.wrapping_add(1);
                    s.next = Instant::now();
                    if s.state == Link::Refreshing {
                        s.apply(super::Event::Failed, None);
                        s.next = Instant::now();
                    }
                }
                shell.discover(cx);
                cx.notify();
            }));
        })
        .detach();
    }
}
