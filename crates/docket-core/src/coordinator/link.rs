//! Each complete observation replaces the previous one. Only Empty authorizes a launch.
use super::{Config, Route};
use crate::herdr::{self, Snapshot, Terminal};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

docket_fsm::machine! {
    states { Offline, Connected, Global, Choose, Trouble, None, Starting, Focusing }
    events { Unavailable, Found, Fallback, Candidates, DeliveryProblem, Empty, Start, Focus, Select }
    effects { Launch, FocusTerminal, Label }
    refusals { NotEmpty, NotConnected, NotChoosing, Busy }
    transitions {
        Offline | Connected | Global | Choose | Trouble | None | Starting | Focusing + Unavailable => Offline;
        Offline | Connected | Global | Choose | Trouble | None | Starting | Focusing + Found => Connected;
        Offline | Connected | Global | Choose | Trouble | None | Starting | Focusing + Fallback => Global;
        Offline | Connected | Global | Choose | Trouble | None | Starting | Focusing + Candidates => Choose;
        Offline | Connected | Global | Choose | Trouble | None | Starting | Focusing + DeliveryProblem => Trouble;
        Offline | Connected | Global | Choose | Trouble | None | Starting | Focusing + Empty => None;
        None | Global + Start => Starting / [Launch];
        Connected | Global + Focus => Focusing / [FocusTerminal];
        Choose + Select => Choose / [Label];
    }
    refuse {
        Offline | Connected | Choose | Trouble + Start => NotEmpty;
        Offline | Choose | Trouble | None + Focus => NotConnected;
        Offline | Connected | Global | Trouble | None + Select => NotChoosing;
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
pub struct Link {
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
    pub fn can_focus(self) -> bool {
        step(self, Event::Focus).is_ok_and(|s| s.effects.contains(&Effect::FocusTerminal))
    }
}

impl Link {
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
                let launches =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::Launch));
                assert_eq!(
                    launches,
                    matches!(from, State::None | State::Global) && row.event == Event::Start
                );
                let focuses =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::FocusTerminal));
                assert_eq!(
                    focuses,
                    matches!(from, State::Connected | State::Global) && row.event == Event::Focus
                );
            }
        }
    }
}
