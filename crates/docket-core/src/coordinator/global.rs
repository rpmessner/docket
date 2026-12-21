//! A single window-wide observation, independent of the selected repo.
use super::{Config, link::Ended};
use crate::herdr::{Snapshot, Terminal};
use serde::Serialize;
use std::io;

docket_fsm::machine! {
    states { Offline, Present, Missing, Several, Ended, Stopped, Starting, Focusing, Resuming, ResumeFailed }
    events { Unavailable, Found, Empty, Conflict, Hangup, BareShell, Failed, Start, Resume, Fresh, Focus }
    effects { Launch, LaunchFresh, FocusTerminal }
    refusals { NotMissing, NotPresent, NotEnded, NotStopped, Busy }
    transitions {
        Offline | Present | Missing | Several | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Unavailable => Offline;
        Offline | Present | Missing | Several | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Found => Present;
        Offline | Present | Missing | Several | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Empty => Missing;
        Offline | Present | Missing | Several | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Conflict => Several;
        Offline | Present | Missing | Several | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + Hangup => Ended;
        Offline | Present | Missing | Several | Ended | Stopped | Starting | Focusing | Resuming | ResumeFailed + BareShell => Stopped;
        Stopped + Failed => ResumeFailed;
        Missing + Start => Starting / [Launch];
        Present + Focus => Focusing / [FocusTerminal];
        Ended + Resume => Starting / [Launch];
        Stopped | ResumeFailed + Resume => Resuming / [Launch];
        Ended + Fresh => Starting / [LaunchFresh];
    }
    refuse {
        Offline | Present | Missing | Several | Ended | Starting | Focusing | Resuming | ResumeFailed + Failed => NotStopped;
        Offline | Present | Several | Ended | Stopped | ResumeFailed + Start => NotMissing;
        Offline | Missing | Several | Ended | Stopped | ResumeFailed + Focus => NotPresent;
        Offline | Present | Missing | Several + Resume => NotEnded;
        Offline | Present | Missing | Several | Stopped | ResumeFailed + Fresh => NotEnded;
        Starting | Focusing | Resuming + Start => Busy;
        Starting | Focusing | Resuming + Focus => Busy;
        Starting | Focusing | Resuming + Resume => Busy;
        Starting | Focusing | Resuming + Fresh => Busy;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum Global {
    #[default]
    Offline,
    Missing,
    Global {
        address: String,
    },
    GlobalConfig {
        address: String,
    },
    Conflict {
        fix: String,
    },
    Ended {
        ended: Ended,
    },
}

impl Global {
    #[must_use]
    pub fn address(&self) -> Option<&str> {
        match self {
            Self::Global { address } | Self::GlobalConfig { address } => Some(address),
            Self::Offline | Self::Missing | Self::Conflict { .. } | Self::Ended { .. } => None,
        }
    }
    #[must_use]
    pub fn state(&self) -> State {
        let event = match self {
            Self::Offline => Event::Unavailable,
            Self::Missing => Event::Empty,
            Self::Global { .. } | Self::GlobalConfig { .. } => Event::Found,
            Self::Conflict { .. } => Event::Conflict,
            Self::Ended { .. } => Event::Hangup,
        };
        step(State::Offline, event).map_or(State::Offline, |s| s.to)
    }
}

/// Window launch observation. Keep Resume separate from the serialized
/// authority report: an idle shell still cannot receive notices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlobalLink {
    pub route: Global,
    pub stopped: Option<String>,
}

impl From<Global> for GlobalLink {
    fn from(route: Global) -> Self {
        Self {
            route,
            stopped: None,
        }
    }
}

impl GlobalLink {
    #[must_use]
    pub fn state(&self) -> State {
        if self.stopped.is_some() {
            step(State::Offline, Event::BareShell).map_or(State::Offline, |s| s.to)
        } else {
            self.route.state()
        }
    }
}

#[derive(PartialEq, Eq)]
pub(super) enum Role {
    Repo,
    Global,
    Neither,
    Conflict,
}

pub(super) fn role(t: &Terminal) -> Role {
    let Some(label) = t.labels.as_ref().and_then(|l| l.role.as_deref()) else {
        return Role::Neither;
    };
    let mut roles = label.split(',').map(str::trim);
    match (
        roles.clone().any(|r| r == "coordinator"),
        roles.any(|r| r == "global-coordinator"),
    ) {
        (true, true) => Role::Conflict,
        (true, false) => Role::Repo,
        (false, true) => Role::Global,
        (false, false) => Role::Neither,
    }
}

impl Config {
    #[must_use]
    pub fn global(&self, live: &io::Result<Snapshot>) -> Global {
        self.global_link(live).route
    }

    #[must_use]
    pub fn global_link(&self, live: &io::Result<Snapshot>) -> GlobalLink {
        let Ok(snapshot) = live else {
            return Global::Offline.into();
        };
        let labels: Vec<_> = snapshot
            .terminals
            .iter()
            .filter(|(_, t)| matches!(role(t), Role::Global | Role::Conflict))
            .collect();
        let legacy = labels.is_empty();
        let candidate = match labels.as_slice() {
            [] => self
                .coordinator
                .as_ref()
                .and_then(|a| snapshot.terminals.get_key_value(a))
                .filter(|(_, t)| !super::link::owner_chat(t) && !t.issue_chat()),
            [one] => Some(*one),
            _ => {
                return Global::Conflict {
                    fix: format!(
                        "Remove extra role=global-coordinator labels from {}. Keep one.",
                        labels
                            .iter()
                            .map(|(a, _)| a.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                }
                .into();
            }
        };
        if let Some((address, t)) = candidate {
            if role(t) == Role::Conflict {
                return Global::Conflict {
                    fix: format!(
                        "{address} has both roles. Remove role=coordinator or role=global-coordinator."
                    ),
                }.into();
            }
            if role(t) == Role::Repo || self.coordinators.values().any(|a| a == address) {
                return Global::Conflict {
                    fix: format!(
                        "{address} has both roles. Remove its {} setting.",
                        if role(t) == Role::Repo {
                            "coordinator"
                        } else {
                            "[coordinators]"
                        }
                    ),
                }
                .into();
            }
            if t.scope().is_some() {
                return Global::Conflict {
                    fix: format!("{address} has a scope. Remove it from the global coordinator."),
                }
                .into();
            }
            if !legacy
                && self
                    .repos
                    .iter()
                    .chain(&self.watch)
                    .any(|p| super::link::belongs(t, &docket_platform::expand_home(p.clone())))
            {
                return Global::Conflict {
                    fix: format!(
                        "{address} is inside a repo. Remove role=global-coordinator and start it outside the repo."
                    ),
                }.into();
            }
            if t.agent().is_ok() {
                return if legacy {
                    Global::GlobalConfig {
                        address: address.clone(),
                    }
                } else {
                    Global::Global {
                        address: address.clone(),
                    }
                }
                .into();
            }
            if !legacy {
                return GlobalLink {
                    route: Global::Conflict {
                        fix: format!(
                            "{address} cannot receive notices. Restore it or remove role=global-coordinator."
                        ),
                    },
                    stopped: t
                        .recoverable_shell("global-coordinator")
                        .then(|| address.clone()),
                };
            }
        }
        Self::global_history(snapshot).into()
    }

    fn global_history(snapshot: &Snapshot) -> Global {
        if let Some((address, t)) = snapshot
            .finished
            .iter()
            .filter(|(_, t)| role(t) == Role::Global && t.scope().is_none())
            .max_by_key(|(_, t)| t.finished_ms)
            && let (Some(exit @ (129 | 143)), Some(when)) = (t.exit_code, t.finished_ms)
        {
            return Global::Ended {
                ended: Ended {
                    address: address.clone(),
                    exit,
                    when,
                },
            };
        }
        Global::Missing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actions_are_role_local() {
        for row in TABLE {
            for &from in row.from {
                let expected = match row.event {
                    Event::Start => from == State::Missing,
                    Event::Focus => from == State::Present,
                    Event::Resume => {
                        matches!(from, State::Ended | State::Stopped | State::ResumeFailed)
                    }
                    Event::Fresh => from == State::Ended,
                    Event::Failed => from == State::Stopped,
                    Event::BareShell
                    | Event::Found
                    | Event::Hangup
                    | Event::Unavailable
                    | Event::Conflict
                    | Event::Empty => true,
                };
                assert_eq!(step(from, row.event).is_ok(), expected);
            }
        }
    }
}
