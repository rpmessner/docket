//! Terminal observations used by the saved-board diagnostics.
use crate::{question::Question, steps};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub mod usage_limit;
pub use usage_limit::UsageLimit;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GateStallKind {
    BlockedOnLock,
    RunningGate,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct GateHolder {
    pub pid: u32,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateActivity {
    pub kind: GateStallKind,
    pub started_at_secs: i64,
    pub holder: GateHolder,
}

/// A gate still running or blocked after 45 minutes needs attention.
pub const GATE_STALL_LIMIT_SECS: i64 = 45 * 60;

impl GateActivity {
    #[must_use]
    pub fn from_platform(activity: docket_platform::gate_locks::GateActivity) -> Self {
        let kind = match activity.kind {
            docket_platform::gate_locks::GateKind::BlockedOnLock => GateStallKind::BlockedOnLock,
            docket_platform::gate_locks::GateKind::RunningGate => GateStallKind::RunningGate,
        };
        let worktree = activity
            .holder
            .worktree
            .map(|path| path.display().to_string());
        Self {
            kind,
            started_at_secs: activity.started_at_secs,
            holder: GateHolder {
                pid: activity.holder.pid,
                command: activity.holder.command,
                worktree,
            },
        }
    }

    #[must_use]
    pub fn stalled_minutes(&self, now_secs: i64) -> Option<i64> {
        let elapsed = now_secs.saturating_sub(self.started_at_secs);
        (elapsed > GATE_STALL_LIMIT_SECS).then(|| elapsed.div_euclid(60))
    }

    #[must_use]
    pub fn stalled_minutes_now(&self) -> Option<i64> {
        self.stalled_minutes(jiff::Timestamp::now().as_second())
    }

    #[must_use]
    pub fn stalled(&self, terminal: String, now_secs: i64) -> Option<Accounted> {
        let elapsed_minutes = self.stalled_minutes(now_secs)?;
        Some(Accounted::GateStalled {
            terminal,
            stall: self.kind,
            elapsed_minutes,
            holder: self.holder.clone(),
        })
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Accounted {
    Building {
        terminal: String,
    },
    TurnEnded {
        terminal: String,
    },
    BuildBlocked {
        terminal: String,
    },
    BuildError {
        terminal: String,
    },
    AgentDead {
        terminal: String,
    },
    UsageLimit {
        terminal: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        harness: Option<String>,
        detail: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reset_at: Option<String>,
    },
    GateStalled {
        terminal: String,
        stall: GateStallKind,
        elapsed_minutes: i64,
        holder: GateHolder,
    },
    Asked {
        id: String,
    },
    Held {
        reason: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        clearable: Option<bool>,
    },
    InReview {
        pull: u64,
    },
    WaitingForSlot {
        why: crate::capacity::SlotWait,
        #[serde(skip_serializing_if = "Option::is_none")]
        place: Option<usize>,
    },
    BlockedBy {
        ticket: String,
        reason: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
    Stalled {
        root: String,
        why: String,
    },
}

fn format_elapsed(minutes: i64) -> String {
    let mins = minutes.max(0);
    let hours = mins.div_euclid(60);
    let rem = mins.rem_euclid(60);
    if hours == 0 {
        format!("{mins}m")
    } else if rem == 0 {
        format!("{hours}h")
    } else {
        format!("{hours}h {rem}m")
    }
}

fn format_holder(holder: &GateHolder) -> String {
    let mut out = if holder.pid > 0 {
        format!("pid {}", holder.pid)
    } else {
        "unknown pid".into()
    };
    if !holder.command.is_empty() {
        out.push_str(" (");
        out.push_str(&holder.command);
        out.push(')');
    }
    if let Some(worktree) = &holder.worktree {
        out.push_str(" in ");
        out.push_str(worktree);
    }
    out
}

impl Accounted {
    /// Root and explanation for the human report and window's Stalled summary.
    #[must_use]
    pub fn problem<'a>(&'a self, id: &'a str) -> Option<(&'a str, String)> {
        let why = match self {
            Self::Stalled { root, why } => return Some((root, why.clone())),
            Self::TurnEnded { terminal } => format!("{terminal} finished its turn, not closed out"),
            Self::BuildBlocked { terminal } => format!("build blocked in {terminal}"),
            Self::BuildError { terminal } => format!("build error in {terminal}"),
            Self::AgentDead { terminal } => {
                format!("agent in {terminal} died; the terminal is a bare shell")
            }
            Self::UsageLimit {
                terminal,
                harness,
                detail,
                ..
            } => match harness {
                Some(name) => format!("{terminal} ({name}) stopped on usage limit: {detail}"),
                None => format!("{terminal} stopped on usage limit: {detail}"),
            },
            Self::GateStalled {
                terminal,
                stall,
                elapsed_minutes,
                holder,
            } => {
                let dur = format_elapsed(*elapsed_minutes);
                let who = format_holder(holder);
                match stall {
                    GateStallKind::BlockedOnLock => {
                        format!("{terminal} blocked on gate lock for {dur}; held by {who}")
                    }
                    GateStallKind::RunningGate => {
                        format!("{terminal} gate command running for {dur}; {who}")
                    }
                }
            }
            Self::Building { .. }
            | Self::Asked { .. }
            | Self::Held { .. }
            | Self::InReview { .. }
            | Self::WaitingForSlot { .. }
            | Self::BlockedBy { .. } => return None,
        };
        Some((id, why))
    }

    /// A live ID can arrive without terminal detail. A stale gate still counts.
    #[must_use]
    pub fn problem_with_live<'a>(
        &'a self,
        id: &'a str,
        live: Option<&BTreeSet<String>>,
    ) -> Option<(&'a str, String)> {
        if matches!(self, Self::GateStalled { .. }) {
            return self.problem(id);
        }
        self.problem(id)
            .filter(|(root, _)| !live.is_some_and(|ids| ids.contains(id) || ids.contains(*root)))
    }
}

#[derive(Debug, Default)]
pub struct Evidence<'a> {
    pub terminals: Option<BTreeMap<String, crate::herdr::Build>>,
    pub questions: &'a [Question],
    pub steps: &'a [steps::OwnerStep],
    pub pulls: BTreeMap<String, u64>,
}

pub type Slotted = BTreeMap<String, crate::slots::reading::Standing>;

impl Evidence<'_> {
    /// Classify the observed terminal without inferring a ticket state.
    #[must_use]
    pub fn build_observation(&self, id: &str, now: jiff::Timestamp) -> Option<Accounted> {
        use crate::herdr::Turn;
        self.terminals.as_ref()?.get(id).map(|b| {
            let terminal = b.terminal.clone();
            match b.turn {
                Turn::Building => b
                    .gate
                    .as_ref()
                    .and_then(|gate| gate.stalled(terminal.clone(), now.as_second()))
                    .unwrap_or(Accounted::Building { terminal }),
                Turn::Ended | Turn::Blocked | Turn::Error | Turn::Dead
                    if let Some(limit) = &b.usage_limit =>
                {
                    Accounted::UsageLimit {
                        terminal,
                        harness: limit.harness.clone(),
                        detail: limit.detail.clone(),
                        reset_at: limit.reset_at.clone(),
                    }
                }
                Turn::Ended => Accounted::TurnEnded { terminal },
                Turn::Blocked => Accounted::BuildBlocked { terminal },
                Turn::Error => Accounted::BuildError { terminal },
                Turn::Dead => Accounted::AgentDead { terminal },
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Evidence;
    use crate::herdr::Snapshot;
    use serde::Deserialize;

    #[test]
    fn terminal_priority_is_per_ticket_not_listing_order() {
        #[derive(Deserialize)]
        struct Row {
            kind: String,
            terminal: String,
        }
        let mut snapshot = Snapshot::default();
        for (address, word, ids) in [
            ("t1", "idle", "test-1,test-2,test-3,test-4"),
            ("t2", "blocked", "test-2,test-3,test-4"),
            ("t3", "error", "test-3,test-4"),
            ("t4", "working", "test-4"),
            ("t5", "done", "test-4"),
        ] {
            let reply = format!(
                r#"{{"state":"live","labels":{{"ticket":"{ids}"}},"status":{{"state":"{word}"}}}}"#
            );
            snapshot
                .terminals
                .insert(address.into(), serde_json::from_str(&reply).unwrap());
        }
        let evidence = Evidence {
            terminals: Some(snapshot.ticket_terminals()),
            ..Evidence::default()
        };
        for (id, terminal, kind) in [
            ("test-1", "t1", "turn_ended"),
            ("test-2", "t2", "build_blocked"),
            ("test-3", "t3", "build_error"),
            ("test-4", "t4", "building"),
        ] {
            let result = evidence
                .build_observation(id, jiff::Timestamp::UNIX_EPOCH)
                .unwrap();
            let row: Row = serde_json::from_slice(&serde_json::to_vec(&result).unwrap()).unwrap();
            assert_eq!(row.kind, kind);
            assert_eq!(row.terminal, terminal);
            assert_eq!(result.problem(id).is_some(), kind != "building");
        }
    }
}
