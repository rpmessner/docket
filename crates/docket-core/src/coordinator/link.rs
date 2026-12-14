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
    states { Offline, Connected, Global, Choose, Trouble, None, Ended, EndedGlobal, Starting, Focusing }
    events { Unavailable, Found, Fallback, Candidates, DeliveryProblem, Empty, Hangup, HangupGlobal, Start, Resume, Fresh, Focus, Select }
    effects { Launch, LaunchFresh, FocusTerminal, Label, ClearFocusError }
    refusals { NotEmpty, NotEnded, NotConnected, NotChoosing, Busy }
    transitions {
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + Unavailable => Offline;
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + Found => Connected / [ClearFocusError];
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + Fallback => Global / [ClearFocusError];
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + Candidates => Choose / [ClearFocusError];
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + DeliveryProblem => Trouble;
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + Empty => None / [ClearFocusError];
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + Hangup => Ended / [ClearFocusError];
        Offline | Connected | Global | Choose | Trouble | None | Ended | EndedGlobal | Starting | Focusing + HangupGlobal => EndedGlobal / [ClearFocusError];
        None | Global + Start => Starting / [Launch];
        Ended | EndedGlobal + Resume => Starting / [Launch];
        Ended | EndedGlobal + Fresh => Starting / [LaunchFresh];
        Connected | Global | EndedGlobal + Focus => Focusing / [FocusTerminal];
        Choose + Select => Choose / [Label];
    }
    refuse {
        Offline | Connected | Choose | Trouble | Ended | EndedGlobal + Start => NotEmpty;
        Offline | Connected | Choose | Trouble | None | Global + Resume => NotEnded;
        Offline | Connected | Choose | Trouble | None | Global + Fresh => NotEnded;
        Offline | Choose | Trouble | None | Ended + Focus => NotConnected;
        Offline | Connected | Global | Trouble | None | Ended | EndedGlobal + Select => NotChoosing;
        Starting | Focusing + Resume => Busy;
        Starting | Focusing + Fresh => Busy;
        Starting | Focusing + Start => Busy;
        Starting | Focusing + Focus => Busy;
        Starting | Focusing + Select => Busy;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub address: String,
    pub name: String,
    pub program: String,
    pub created_ms: Option<u64>,
    pub labelled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    pub address: String,
    pub exit: i32,
    pub when: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub ended: Option<Ended>,
    pub main: PathBuf,
    pub route: Route,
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
}

pub(super) fn labelled(t: &Terminal) -> bool {
    t.labels.as_ref().and_then(|l| l.role.as_deref()) == Some("coordinator")
}

pub(super) fn belongs(t: &Terminal, main: &Path) -> bool {
    let current = t.foreground.as_ref().and_then(|p| p.cwd.as_ref());
    let matches = |p: &PathBuf| {
        p.is_absolute() && (p == main || p.canonicalize().is_ok_and(|dir| dir == main))
    };
    // The launcher binds the label to launch cwd. Don't lose it during a foreground command.
    current.or(t.cwd.as_ref()).is_some_and(matches)
        || (labelled(t) && t.cwd.as_ref().is_some_and(matches))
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
        let scope = self.scope(root)?;
        let route = self.resolve_at(&scope, snapshot);
        let main = scope.main;
        let mut link = Link {
            main: main.as_deref().unwrap_or(root).to_owned(),
            route,
            sessions: Vec::new(),
            name: None,
            stale: Vec::new(),
            observation: Event::Unavailable,
            ended: None,
        };
        let Ok(snapshot) = snapshot else {
            return Some(link);
        };
        let terminals = &snapshot.terminals;
        for (address, t) in terminals {
            if main.as_ref().is_some_and(|m| {
                belongs(t, m)
                    || t.cwd
                        .as_ref()
                        .is_some_and(|p| p.canonicalize().is_ok_and(|dir| dir == *m))
            }) && let Some(s) = session(address, t)
            {
                link.sessions.push(s);
            }
        }
        for hint in [scope.hint, self.coordinator.as_ref()]
            .into_iter()
            .flatten()
        {
            if terminals.get(hint).is_none_or(|t| t.agent().is_err()) && !link.stale.contains(hint)
            {
                link.stale.push(hint.clone());
            }
        }
        let verified = main.is_some()
            && !terminals.values().any(|t| {
                !t.cwd
                    .iter()
                    .chain(t.foreground.iter().filter_map(|p| p.cwd.as_ref()))
                    .any(|p| p.is_absolute())
                    && session("", t).is_some()
            });
        link.observation = if let Some(address) = link.route.address() {
            link.name = terminals.get(address).and_then(|t| t.name.clone());
            if matches!(link.route, Route::Global { .. }) && verified && link.sessions.is_empty() {
                Event::Fallback
            } else {
                Event::Found
            }
        } else if !link.sessions.is_empty() {
            if matches!(link.route, Route::Unreachable { .. }) {
                link.route = Route::Unreachable {
                    reason: "Choose a coordinator in Go",
                };
            }
            Event::Candidates
        } else if !verified {
            link.route = Route::Unreachable {
                reason: "Cannot verify Herdr sessions",
            };
            Event::Unavailable
        } else {
            Event::Empty
        };
        if matches!(link.observation, Event::Empty | Event::Fallback)
            && let Some((address, terminal)) = snapshot
                .finished
                .iter()
                .filter(|(_, t)| labelled(t) && belongs(t, &link.main))
                .max_by_key(|(_, t)| t.finished_ms)
            && let (Some(exit @ (129 | 143)), Some(when)) =
                (terminal.exit_code, terminal.finished_ms)
        {
            link.ended = Some(Ended {
                address: address.clone(),
                exit,
                when,
            });
            link.observation = if link.observation == Event::Fallback {
                Event::HangupGlobal
            } else {
                Event::Hangup
            };
        }
        Some(link)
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
                            | Event::HangupGlobal
                    )
                );
                let launches =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::Launch));
                assert_eq!(
                    launches,
                    (matches!(from, State::None | State::Global) && row.event == Event::Start)
                        || (matches!(from, State::Ended | State::EndedGlobal)
                            && row.event == Event::Resume)
                );
                assert_eq!(
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::LaunchFresh)),
                    matches!(from, State::Ended | State::EndedGlobal) && row.event == Event::Fresh
                );
                let focuses =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::FocusTerminal));
                assert_eq!(
                    focuses,
                    matches!(from, State::Connected | State::Global | State::EndedGlobal)
                        && row.event == Event::Focus
                );
            }
        }
    }
}
