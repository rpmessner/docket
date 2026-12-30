//! Each complete observation replaces the previous one. Only verified absence permits launch.
use super::{Config, Route};
use crate::herdr::{self, Snapshot, Terminal};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

docket_fsm::machine! {
    states { Offline, Own, Covered, Choose, Trouble, Uncovered, Ended, Stopped, Starting, Focusing, Resuming, ResumeFailed }
    events { Unavailable, Found, Fallback, Candidates, DeliveryProblem, Empty, Hangup, BareShell, Failed, Start, Resume, Fresh, Focus, Select }
    effects { Launch, LaunchFresh, FocusTerminal, Label, ClearFocusError }
    refusals { NotEmpty, NotEnded, NotConnected, NotChoosing, NotStopped, Busy }
    transitions {
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Unavailable => Offline;
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Found => Own / [ClearFocusError];
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Fallback => Covered / [ClearFocusError];
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Candidates => Choose / [ClearFocusError];
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + DeliveryProblem => Trouble;
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Empty => Uncovered / [ClearFocusError];
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Hangup => Ended / [ClearFocusError];
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + BareShell => Stopped / [ClearFocusError];
        Stopped + Failed => ResumeFailed;
        Uncovered | Covered + Start => Starting / [Launch];
        Ended + Resume => Starting / [Launch];
        Stopped | ResumeFailed + Resume => Resuming / [Launch];
        Ended + Fresh => Starting / [LaunchFresh];
        Own + Focus => Focusing / [FocusTerminal];
        Choose | Covered | Uncovered | Ended + Select => Choose / [Label];
    }
    refuse {
        Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Starting | Focusing | Resuming | ResumeFailed + Failed => NotStopped;
        Offline | Own | Choose | Trouble | Ended | Stopped | ResumeFailed + Start => NotEmpty;
        Offline | Own | Choose | Trouble | Uncovered | Covered + Resume => NotEnded;
        Offline | Own | Choose | Trouble | Uncovered | Covered | Stopped | ResumeFailed + Fresh => NotEnded;
        Offline | Choose | Trouble | Uncovered | Covered | Ended | Stopped | ResumeFailed + Focus => NotConnected;
        Offline | Own | Trouble | Stopped | ResumeFailed + Select => NotChoosing;
        Starting | Focusing | Resuming + Resume => Busy;
        Starting | Focusing | Resuming + Fresh => Busy;
        Starting | Focusing | Resuming + Start => Busy;
        Starting | Focusing | Resuming + Focus => Busy;
        Starting | Focusing | Resuming + Select => Busy;
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Session {
    pub address: String,
    pub name: String,
    pub program: String,
    pub created_ms: Option<u64>,
    pub labelled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ended {
    pub address: String,
    pub exit: i32,
    pub when: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub ended: Option<Ended>,
    /// A unique, replaceable shell for the window's Resume action; never a notice destination.
    pub stopped: Option<String>,
    /// The selected live, stopped, or most recent ended project coordinator was launched by Docket in agy.
    pub agy: bool,
    pub main: PathBuf,
    pub route: Route,
    /// Navigation only; never a notice destination or coordinator candidate.
    pub chat: Option<String>,
    pub sessions: Vec<Session>,
    pub name: Option<String>,
    pub stale: Vec<String>,
    observation: Event,
}

impl State {
    #[must_use]
    pub fn can_start(self) -> bool {
        step(self, Event::Start).is_ok_and(|s| s.effects.contains(&Effect::Launch))
    }

    #[must_use]
    pub fn can_resume(self) -> bool {
        step(self, Event::Resume).is_ok()
    }

    #[must_use]
    pub fn can_focus(self) -> bool {
        step(self, Event::Focus).is_ok_and(|s| s.effects.contains(&Effect::FocusTerminal))
    }
}

impl Link {
    #[must_use]
    pub fn clears_focus_error(&self) -> bool {
        step(State::Offline, self.observation)
            .is_ok_and(|s| s.effects.contains(&Effect::ClearFocusError))
    }

    #[must_use]
    pub fn state(&self, failed: bool) -> State {
        let event = if failed && matches!(self.observation, Event::Found | Event::Fallback) {
            Event::DeliveryProblem
        } else {
            self.observation
        };
        step(State::Offline, event).map_or(State::Offline, |s| s.to)
    }

    #[must_use]
    pub fn window_state(&self, failed: bool) -> State {
        if self.stopped.is_some() {
            step(State::Offline, Event::BareShell).map_or(State::Offline, |s| s.to)
        } else {
            self.state(failed)
        }
    }

    fn observe_session_history(&mut self, snapshot: &Snapshot, initiative: Option<&str>) {
        if matches!(self.observation, Event::Empty | Event::Fallback)
            && let Some((address, terminal)) = snapshot
                .finished
                .iter()
                .filter(|(_, t)| t.scope() == initiative && labelled(t) && belongs(t, &self.main))
                .max_by_key(|(_, t)| t.finished_ms)
            && let (Some(exit), Some(when)) = (terminal.exit_code, terminal.finished_ms)
            // agy handles Herdr's hang-up and may exit successfully after saving its conversation.
            && (matches!(exit, 129 | 143) || (exit == 0 && herdr::agy_coordinator::owns(terminal, &self.main)))
        {
            self.ended = Some(Ended {
                address: address.clone(),
                exit,
                when,
            });
            self.observation = Event::Hangup;
        }
        if initiative.is_none() {
            self.agy = self
                .route
                .own_address()
                .or(self.stopped.as_deref())
                .and_then(|address| snapshot.terminals.get(address))
                .or_else(|| snapshot.finished.get(&self.ended.as_ref()?.address))
                .is_some_and(|t| herdr::agy_coordinator::owns(t, &self.main));
        }
    }

    fn stopped_terminal(&self, snapshot: &Snapshot) -> Option<String> {
        // These are the two routes produced for a single unreachable repo label.
        if !matches!(self.observation, Event::Candidates | Event::Fallback)
            || !matches!(
                self.route,
                Route::Unreachable { .. }
                    | Route::Covered {
                        warning: Some(_),
                        ..
                    }
            )
        {
            return None;
        }
        let candidate = self.sessions.iter().find(|s| s.labelled)?;
        let terminal = snapshot.terminals.get(&candidate.address)?;
        let cwd = terminal.cwd.as_ref()?;
        (terminal.recoverable_shell("coordinator")
            && cwd.is_absolute()
            && (*cwd == self.main || cwd.canonicalize().is_ok_and(|p| p == self.main)))
        .then(|| candidate.address.clone())
    }
}

pub(super) fn labelled(t: &Terminal) -> bool {
    super::role(t) == super::Role::Repo
}

pub(super) fn belongs(t: &Terminal, main: &Path) -> bool {
    let current = t.foreground.as_ref().and_then(|p| p.cwd.as_ref());
    let matches = |p: &PathBuf| {
        p.is_absolute() && (p == main || p.canonicalize().is_ok_and(|dir| dir.starts_with(main)))
    };
    // The launcher binds the label to launch cwd. Don't lose it during a foreground command.
    current.or(t.cwd.as_ref()).is_some_and(matches)
        || (super::role(t) != super::Role::Neither && t.cwd.as_ref().is_some_and(matches))
}

pub(super) fn owner_chat(t: &Terminal) -> bool {
    t.labels.as_ref().and_then(|l| l.role.as_deref()) == Some("owner-chat")
}

fn chat_address(snapshot: &Snapshot, main: &Path) -> Option<String> {
    let mut chats = snapshot.terminals.iter().filter(|(_, t)| {
        owner_chat(t)
            && t.scope().is_none()
            && t.live()
            && t.labels
                .as_ref()
                .is_some_and(|l| l.ticket.is_none() && l.scratch.is_none())
            && t.cwd.as_ref().is_some_and(|p| {
                p.is_absolute() && (p == main || p.canonicalize().is_ok_and(|dir| dir == main))
            })
    });
    let (address, _) = chats.next()?;
    chats.next().is_none().then(|| address.clone())
}

fn session(address: &str, t: &Terminal) -> Option<Session> {
    let program = t.foreground.as_ref().map_or("unknown", |p| p.name.as_str());
    if !labelled(t)
        && t.status.is_none()
        && !matches!(
            program,
            "claude" | "claude-code" | "pi" | "codex" | "gemini" | "opencode"
        )
    {
        return None;
    }
    Some(Session {
        address: address.into(),
        name: t.name.clone().unwrap_or_else(|| address.into()),
        program: program.into(),
        created_ms: t.created_ms,
        labelled: labelled(t),
    })
}

fn initiative_route(routes: Option<&BTreeMap<String, Route>>, id: &str) -> Route {
    match routes {
        Some(routes) => routes.get(id).cloned().unwrap_or(Route::Unreachable {
            reason: "No coordinator is running",
        }),
        None => Route::Unreachable {
            reason: "Cannot verify Herdr sessions",
        },
    }
}

impl Config {
    #[must_use]
    pub fn links(&self, snapshot: &io::Result<Snapshot>) -> BTreeMap<PathBuf, Link> {
        self.repos
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
            .filter_map(|root| self.link(&root, snapshot).map(|link| (root, link)))
            .collect()
    }

    #[must_use]
    pub fn link(&self, root: &Path, snapshot: &io::Result<Snapshot>) -> Option<Link> {
        self.link_for(root, None, snapshot)
    }

    /// Observe the window's initiatives without running Git once per epic.
    #[must_use]
    pub fn initiative_links(
        &self,
        root: &Path,
        ids: Vec<String>,
        snapshot: &io::Result<Snapshot>,
    ) -> BTreeMap<String, Link> {
        let Some(scope) = self.scope(root) else {
            return BTreeMap::new();
        };
        if scope
            .main
            .as_ref()
            .is_some_and(|main| self.parked.contains(main))
        {
            return BTreeMap::new();
        }
        let routes = self.scope_routes(&scope, snapshot);
        ids.into_iter()
            .filter(|id| crate::valid_id(id))
            .map(|id| {
                let route = initiative_route(routes.as_ref(), &id);
                let link = self.observe_link(root, &scope, Some(&id), snapshot, route);
                (id, link)
            })
            .collect()
    }

    fn scope_routes(
        &self,
        scope: &super::Scope<'_>,
        snapshot: &io::Result<Snapshot>,
    ) -> Option<BTreeMap<String, Route>> {
        let Ok(live) = snapshot else { return None };
        Some(self.initiatives(scope.main.as_deref()?, live))
    }

    /// Focus and recovery must match the same identity as live lookup.
    #[must_use]
    pub fn link_for(
        &self,
        root: &Path,
        initiative: Option<&str>,
        snapshot: &io::Result<Snapshot>,
    ) -> Option<Link> {
        let scope = self.scope(root)?;
        let route = self.route_for(&scope, initiative, snapshot)?;
        Some(self.observe_link(root, &scope, initiative, snapshot, route))
    }

    fn route_for(
        &self,
        scope: &super::Scope<'_>,
        initiative: Option<&str>,
        snapshot: &io::Result<Snapshot>,
    ) -> Option<Route> {
        if scope
            .main
            .as_ref()
            .is_some_and(|main| self.parked.contains(main))
        {
            return None;
        }
        Some(if let Some(id) = initiative {
            if !crate::valid_id(id) {
                return None;
            }
            initiative_route(self.scope_routes(scope, snapshot).as_ref(), id)
        } else {
            self.resolve_at(scope, snapshot)
        })
    }

    fn observe_link(
        &self,
        root: &Path,
        scope: &super::Scope<'_>,
        initiative: Option<&str>,
        snapshot: &io::Result<Snapshot>,
        route: Route,
    ) -> Link {
        let main = &scope.main;
        let mut link = Link {
            main: main.as_deref().unwrap_or(root).to_owned(),
            route,
            chat: None,
            sessions: Vec::new(),
            name: None,
            stale: Vec::new(),
            observation: Event::Unavailable,
            ended: None,
            stopped: None,
            agy: false,
        };
        let Ok(snapshot) = snapshot else {
            return link;
        };
        let terminals = &snapshot.terminals;
        if initiative.is_none() {
            link.chat = main.as_deref().and_then(|m| chat_address(snapshot, m));
        }
        for (address, t) in terminals {
            if t.scope() == initiative
                && !owner_chat(t)
                && !t.issue_chat()
                && main.as_ref().is_some_and(|m| {
                    belongs(t, m)
                        || t.cwd
                            .as_ref()
                            .is_some_and(|p| p.canonicalize().is_ok_and(|dir| dir == *m))
                })
                && !matches!(super::role(t), super::Role::Global | super::Role::Conflict)
                && self.coordinator.as_ref() != Some(address)
                && let Some(s) = session(address, t)
            {
                link.sessions.push(s);
            }
        }
        for hint in [scope.hint, self.coordinator.as_ref()]
            .into_iter()
            .filter(|_| initiative.is_none())
            .flatten()
        {
            if terminals.get(hint).is_none_or(|t| t.agent().is_err()) && !link.stale.contains(hint)
            {
                link.stale.push(hint.clone());
            }
        }
        let verified = main.is_some()
            && !terminals.iter().any(|(address, t)| {
                t.scope() == initiative
                    && labelled(t)
                    && self.coordinator.as_ref() != Some(address)
                    && !t
                        .cwd
                        .iter()
                        .chain(t.foreground.iter().filter_map(|p| p.cwd.as_ref()))
                        .any(|p| p.is_absolute())
            });
        link.observation = if let Some(address) = link.route.address() {
            link.name = terminals.get(address).and_then(|t| t.name.clone());
            if matches!(link.route, Route::Covered { .. }) {
                if verified {
                    Event::Fallback
                } else {
                    Event::Unavailable
                }
            } else {
                Event::Found
            }
        } else if matches!(link.route, Route::Conflict { .. }) {
            Event::DeliveryProblem
        } else if link.sessions.iter().any(|s| s.labelled) {
            Event::Candidates
        } else if !verified {
            link.route = Route::Unreachable {
                reason: "Cannot verify Herdr sessions",
            };
            Event::Unavailable
        } else {
            Event::Empty
        };
        if verified && initiative.is_none() {
            link.stopped = link.stopped_terminal(snapshot);
        }
        link.observe_session_history(snapshot, initiative);
        link
    }

    /// # Errors
    /// Refuse stale choices and stop on the first failed label update.
    pub fn choose(&self, root: &Path, selected: &Session) -> io::Result<()> {
        let link = self
            .link(root, &herdr::snapshot())
            .ok_or_else(|| io::Error::other("Repo is no longer configured"))?;
        if !step(link.state(false), Event::Select).is_ok_and(|s| s.effects.contains(&Effect::Label))
            || !link.sessions.contains(selected)
        {
            return Err(io::Error::other("Sessions changed. Check the list again."));
        }
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(2))
            .ok_or(io::ErrorKind::TimedOut)?;
        // Add first so partial failure is ambiguous, never an invitation to start another agent.
        let set = |s: &Session, role: &str| -> io::Result<()> {
            let updated: Terminal = herdr::query(&["label", &s.address, role, "--json"], deadline)?;
            if updated.address.as_deref() != Some(&s.address)
                || !updated.live()
                || updated.scope().is_some()
                || labelled(&updated) != (role == "role=coordinator")
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
            Ok(())
        };
        set(selected, "role=coordinator")?;
        for other in link
            .sessions
            .iter()
            .filter(|s| s.labelled && *s != selected)
        {
            set(other, "role=")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_verified_absence_allows_start() {
        for row in TABLE {
            for &from in row.from {
                assert_eq!(
                    step(from, row.event)
                        .is_ok_and(|s| s.effects.contains(&Effect::ClearFocusError)),
                    matches!(
                        row.event,
                        Event::Found
                            | Event::Fallback
                            | Event::Empty
                            | Event::Candidates
                            | Event::Hangup
                            | Event::BareShell
                    )
                );
                let launches =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::Launch));
                assert_eq!(
                    launches,
                    (matches!(from, State::Uncovered | State::Covered)
                        && row.event == Event::Start)
                        || (matches!(from, State::Ended | State::Stopped | State::ResumeFailed)
                            && row.event == Event::Resume)
                );
                assert_eq!(
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::LaunchFresh)),
                    from == State::Ended && row.event == Event::Fresh
                );
                let focuses =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::FocusTerminal));
                assert_eq!(focuses, from == State::Own && row.event == Event::Focus);
            }
        }
    }
}
