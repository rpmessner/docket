//! A projection of a single observation, not a stored status or a pickup rule.
use crate::{
    Decision, Repository, Status, Ticket, TicketType, pickup::Hold, question::Question, steps,
};
pub mod ledger;
pub mod usage_limit;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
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

/// Limit in seconds after which a build blocked on the gate lock or running a gate
/// command is reported as needing attention (45 minutes).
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
        /// Its place in the machine's line, when the wait history logged one.
        #[serde(skip_serializing_if = "Option::is_none")]
        place: Option<usize>,
    },
    /// Wayfinder work for the owner's map session. `map` is the nearest ancestor
    /// labelled `wayfinder:map`, when there is one.
    Map {
        #[serde(skip_serializing_if = "Option::is_none")]
        map: Option<String>,
    },
    WaitingForUndo,
    Paused,
    BlockedBy {
        ticket: String,
        reason: String,
        /// The foreign lookup failed, so the blocker could not be confirmed closed.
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
    /// Root and explanation for the human report and window's Stalled group.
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
            | Self::Map { .. }
            | Self::WaitingForUndo
            | Self::Paused
            | Self::BlockedBy { .. } => return None,
        };
        Some((id, why))
    }

    /// A running ID can arrive without terminal detail. It covers both the
    /// ticket and work waiting on it, even if the account lacks that turn.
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

const IDLE: &str = "Nothing is working on this";

#[derive(Debug, Default)]
pub struct Evidence<'a> {
    pub terminals: Option<BTreeMap<String, crate::herdr::Build>>,
    pub capacity: Option<crate::capacity::Capacity>,
    pub questions: &'a [Question],
    pub steps: &'a [steps::OwnerStep],
    pub holds: Option<&'a BTreeMap<String, Hold>>,
    pub pulls: BTreeMap<String, u64>,
    /// The pull request read failed, so `pulls` is unknown rather than empty.
    pub pulls_unknown: bool,
    /// Open owner steps and questions in the repos that Backlog blockers live in.
    pub foreign_asks: std::borrow::Cow<'a, [ForeignAsk]>,
}

/// An open owner ask read from the repo of a blocker, not this one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForeignAsk {
    /// The checkout the ask was read from, as a blocker's `repo` names it.
    pub repo: std::path::PathBuf,
    pub id: String,
    pub ticket: Option<String>,
    pub evidence: Vec<String>,
}

/// The repos that hold an unclosed blocker of an approved ticket here.
#[must_use]
pub fn foreign_ask_roots(repo: &Repository) -> BTreeSet<std::path::PathBuf> {
    repo.approved_work()
        .flat_map(|t| t.foreign_blockers.values())
        .filter(|edge| edge.status.is_some_and(|s| s != Status::Closed))
        .filter_map(|edge| edge.repo.clone())
        .collect()
}

/// Read the open asks of every repo that holds a Backlog blocker of an approved
/// ticket here. An unreadable repo adds none, so its blocker stays stalled.
#[must_use]
pub fn foreign_asks(repo: &Repository) -> Vec<ForeignAsk> {
    let mut asks = Vec::new();
    for root in foreign_ask_roots(repo) {
        let Ok(main) = Repository::main_checkout(&root) else {
            continue;
        };
        if let Ok(questions) = crate::question::Questions::open(&root).and_then(|q| q.list()) {
            asks.extend(
                questions
                    .into_iter()
                    .filter(|q| q.header.status == crate::question::State::Open)
                    .map(|q| ForeignAsk {
                        repo: root.clone(),
                        id: q.header.id,
                        ticket: q.header.ticket,
                        evidence: q.evidence,
                    }),
            );
        }
        if let Ok(steps) = steps::Steps::open(&main).and_then(|s| s.list()) {
            asks.extend(
                steps
                    .into_iter()
                    .filter(|s| s.state == steps::State::Open)
                    .map(|s| ForeignAsk {
                        repo: root.clone(),
                        id: s.id,
                        ticket: s.ticket,
                        evidence: s.evidence,
                    }),
            );
        }
    }
    asks
}

impl ForeignAsk {
    /// The ask names the root or one of its ancestor epics.
    fn names(&self, root: &str, edge: &crate::ForeignBlocker) -> bool {
        edge.repo.as_deref() == Some(self.repo.as_path())
            && self.names_any(std::iter::once(root).chain(edge.lineage.iter().map(String::as_str)))
    }

    fn names_any<'i>(&self, mut ids: impl Iterator<Item = &'i str>) -> bool {
        ids.any(|id| self.ticket.as_deref() == Some(id) || self.evidence.iter().any(|e| e == id))
    }
}

/// The open asks already read for this repo, as the same kind of ask.
fn local_asks(repo: &Repository, evidence: &Evidence<'_>) -> Vec<ForeignAsk> {
    let questions = evidence
        .questions
        .iter()
        .filter(|q| q.header.status == crate::question::State::Open)
        .map(|q| ForeignAsk {
            repo: repo.root.clone(),
            id: q.header.id.clone(),
            ticket: q.header.ticket.clone(),
            evidence: q.evidence.clone(),
        });
    let steps = evidence
        .steps
        .iter()
        .filter(|s| s.state == steps::State::Open)
        .map(|s| ForeignAsk {
            repo: repo.root.clone(),
            id: s.id.clone(),
            ticket: s.ticket.clone(),
            evidence: s.evidence.clone(),
        });
    questions.chain(steps).collect()
}

// Only a rescope has no wait target.
const RESCOPE_GRACE: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);

fn expired(hold: &Hold, age: jiff::SignedDuration) -> bool {
    hold.waits_on == "rescope" && age > RESCOPE_GRACE
}

#[derive(Debug, Serialize)]
pub struct StaleHold {
    pub id: String,
    reason: String,
    age_minutes: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    other_open_ask: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pull_request_is_the_ask: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clearable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    condition: Option<crate::pickup::ConditionKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    waits_on: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reset_at: Option<String>,
}

/// Account and date hold diagnostics at the same instant. A duplicate ask
/// needs attention even when the hold itself is still a valid wait.
#[must_use]
pub fn board_account(
    repo: &Repository,
    evidence: &Evidence<'_>,
) -> (BTreeMap<String, Accounted>, Vec<StaleHold>) {
    board_account_at(repo, evidence, jiff::Timestamp::now())
}

/// Account and date hold diagnostics at a caller-supplied Unix timestamp (seconds).
#[must_use]
pub fn board_account_at_secs(
    repo: &Repository,
    evidence: &Evidence<'_>,
    now_secs: i64,
) -> (BTreeMap<String, Accounted>, Vec<StaleHold>) {
    let now = jiff::Timestamp::from_second(now_secs).unwrap_or_else(|_| jiff::Timestamp::now());
    board_account_at(repo, evidence, now)
}

/// Account and date hold diagnostics at a caller-supplied observation time.
#[must_use]
pub fn board_account_at(
    repo: &Repository,
    evidence: &Evidence<'_>,
    now: jiff::Timestamp,
) -> (BTreeMap<String, Accounted>, Vec<StaleHold>) {
    board_account_slotted(repo, evidence, now, &Slotted::new())
}

/// [`board_account_at`] with where jobs stand in the wait history.
#[must_use]
pub fn board_account_slotted(
    repo: &Repository,
    evidence: &Evidence<'_>,
    now: jiff::Timestamp,
    slots: &Slotted,
) -> (BTreeMap<String, Accounted>, Vec<StaleHold>) {
    let states = account_slotted(repo, evidence, now, slots);
    let mut stale = Vec::new();
    let Some(holds) = evidence.holds else {
        return (states, stale);
    };
    let questions = evidence
        .questions
        .iter()
        .filter(|q| q.header.status == crate::question::State::Open)
        .filter_map(|q| Some((q.header.ticket.as_ref()?, &q.header.id)));
    let steps = evidence
        .steps
        .iter()
        .filter(|step| step.state == steps::State::Open)
        .filter_map(|step| Some((step.ticket.as_ref()?, &step.id)));
    let mut duplicates = Repository::duplicate_asks(holds, questions.chain(steps));
    for (id, hold) in holds {
        let Ok(at) = hold.at.parse::<jiff::Timestamp>() else {
            continue;
        };
        let age = now.duration_since(at);
        let other_open_ask = duplicates.remove(id);
        // The owner step outranks a pull in `direct`, so inspect its evidence instead.
        let beside_pull = hold.waits_on == "owner"
            && evidence.pulls.contains_key(id)
            && evidence
                .terminals
                .as_ref()
                .is_some_and(|map| !map.contains_key(id));
        let clearable = hold.is_clearable_at(now);
        if expired(hold, age) || other_open_ask.is_some() || beside_pull || clearable {
            stale.push(StaleHold {
                id: id.clone(),
                reason: hold.reason.clone(),
                age_minutes: age.as_secs().div_euclid(60),
                other_open_ask,
                pull_request_is_the_ask: beside_pull.then_some(true),
                clearable: clearable.then_some(true),
                condition: clearable.then(|| hold.condition()).flatten(),
                waits_on: matches!(hold.kind(), Some(crate::pickup::HoldKind::Until(_)))
                    .then(|| hold.waits_on.clone()),
                reset_at: clearable
                    .then(|| hold.recheck.as_ref().and_then(|r| r.reset_at.clone()))
                    .flatten(),
            });
        }
    }
    (states, stale)
}

impl Evidence<'_> {
    /// Classify the observed terminal without inferring a ticket state.
    #[must_use]
    pub fn build_observation(&self, id: &str, now: jiff::Timestamp) -> Option<Accounted> {
        use crate::herdr::Turn;
        self.terminals
            .as_ref()
            .and_then(|map| map.get(id))
            .map(|b| {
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

    fn direct(&self, id: &str, now: jiff::Timestamp) -> Option<Accounted> {
        let build = self.build_observation(id, now);
        if matches!(
            build,
            Some(Accounted::Building { .. } | Accounted::GateStalled { .. })
        ) {
            return build;
        }
        if let Some(question) = crate::pickup::open_question(self.questions, id) {
            return Some(Accounted::Asked {
                id: question.header.id.clone(),
            });
        }
        if let Some(step) = self
            .steps
            .iter()
            .find(|s| s.ticket.as_deref() == Some(id) && s.state == steps::State::Open)
        {
            return Some(Accounted::Asked {
                id: step.id.clone(),
            });
        }
        if let Some(hold) = self.holds.and_then(|holds| holds.get(id)) {
            if crate::pickup::ask_id(&hold.waits_on) {
                return Some(Accounted::Asked {
                    id: hold.waits_on.clone(),
                });
            }
            if let Ok(at) = hold.at.parse::<jiff::Timestamp>()
                && expired(hold, now.duration_since(at))
            {
                return Some(Accounted::Stalled {
                    root: id.into(),
                    why: format!("held over an hour without a wait target: {}", hold.reason),
                });
            }
            return Some(Accounted::Held {
                reason: hold.reason.clone(),
                clearable: hold.is_clearable_at(now).then_some(true),
            });
        }
        self.pulls
            .get(id)
            .map(|&pull| Accounted::InReview { pull })
            .or(build)
    }
}

fn unreadable_blocker(ticket: &Ticket) -> Option<Accounted> {
    ticket.blocked_by.iter().find_map(|id| {
        let error = ticket.foreign_blockers.get(id)?.error.as_ref()?;
        Some(Accounted::BlockedBy {
            ticket: id.clone(),
            reason: format!("could not read blocker {id}"),
            error: Some(error.clone()),
        })
    })
}

fn waiting(
    repo: &Repository,
    ticket: &Ticket,
    known: &BTreeMap<String, Accounted>,
    terminals_unknown: bool,
    foreign_asks: &[ForeignAsk],
    local_asks: &[ForeignAsk],
) -> Accounted {
    use Accounted::{Asked, BlockedBy, Building, Held, InReview, Stalled};
    let mut first = None;
    for id in &ticket.blocked_by {
        if repo.blocker_closed(ticket, id) {
            continue;
        }
        let stalled = |why| Stalled {
            root: id.clone(),
            why,
        };
        let reason = match known.get(id) {
            Some(
                Stalled { .. }
                | Accounted::TurnEnded { .. }
                | Accounted::BuildBlocked { .. }
                | Accounted::BuildError { .. }
                | Accounted::AgentDead { .. }
                | Accounted::UsageLimit { .. }
                | Accounted::GateStalled { .. },
            ) => {
                // Epics are removed from the report, so their problems cannot stand alone.
                if repo
                    .get(id)
                    .is_some_and(|t| t.ticket_type == TicketType::Epic)
                {
                    return stalled(format!("blocked by {id}, which is stalled"));
                }
                format!("waiting on {id}, which is stalled")
            }
            Some(Building { terminal }) => format!("building in {terminal}"),
            Some(Asked { id }) => format!("waiting for {id}"),
            Some(Held { reason, .. }) => format!("held: {reason}"),
            Some(InReview { pull }) => format!("pull request #{pull}"),
            Some(Accounted::WaitingForSlot { .. }) => "waiting for a slot".into(),
            Some(Accounted::Map { .. }) => "waiting for map work".into(),
            Some(Accounted::WaitingForUndo) => "waiting for Undo".into(),
            Some(Accounted::Paused) => "paused by the owner".into(),
            Some(BlockedBy { ticket, .. }) => format!("blocked by {ticket}"),
            None => match repo
                .get(id)
                .map(Ticket::decision)
                .or_else(|| ticket.foreign_blockers.get(id)?.decision.as_ref())
            {
                Some(Decision::Backlog { .. }) => {
                    let ask = if let Some(edge) = ticket.foreign_blockers.get(id) {
                        foreign_asks.iter().find(|a| a.names(id, edge))
                    } else {
                        let lineage = repo.lineage(id);
                        local_asks.iter().find(|a| {
                            a.names_any(
                                std::iter::once(id.as_str())
                                    .chain(lineage.iter().map(String::as_str)),
                            )
                        })
                    };
                    match ask {
                        Some(ask) => format!("waiting for {}", ask.id),
                        None => return stalled(format!("blocked by {id}, which is in Backlog")),
                    }
                }
                Some(Decision::Undecided) => {
                    return stalled(format!("blocked by {id}, which has no Go"));
                }
                Some(Decision::Go(_)) if ticket.foreign_blockers.contains_key(id) => {
                    format!("waiting on {}", ticket.blocker_label(id))
                }
                Some(Decision::Go(_)) => return stalled(format!("dependency cycle through {id}")),
                None => {
                    return stalled(format!(
                        "blocked by {}, whose progress is unknown",
                        ticket.blocker_label(id)
                    ));
                }
            },
        };
        first.get_or_insert_with(|| BlockedBy {
            ticket: id.clone(),
            reason,
            error: None,
        });
    }
    // Local cycles fail loading; cross-repository cycles are diagnostics on the snapshot.
    if first.is_some()
        && let Some((_, why)) = repo
            .dependency_errors
            .iter()
            .find(|(id, _)| id == &ticket.id)
    {
        return Stalled {
            root: ticket.id.clone(),
            why: why.clone(),
        };
    }
    first.unwrap_or_else(|| Stalled {
        root: ticket.id.clone(),
        why: if terminals_unknown {
            "build status unknown; no other progress observed".into()
        } else {
            IDLE.into()
        },
    })
}

/// Resolve each blocker once, before its dependants. Direct evidence wins over
/// dependencies. Report a stalled Go blocker once, not again for every dependant.
#[must_use]
pub fn account(repo: &Repository, evidence: &Evidence<'_>) -> BTreeMap<String, Accounted> {
    account_at(repo, evidence, jiff::Timestamp::now())
}

/// Use a single observation time for all tickets and their blockers.
#[must_use]
pub fn account_at(
    repo: &Repository,
    evidence: &Evidence<'_>,
    now: jiff::Timestamp,
) -> BTreeMap<String, Accounted> {
    account_slotted(repo, evidence, now, &Slotted::new())
}

/// Where jobs stand in the machine's wait history, by ticket.
pub type Slotted = BTreeMap<String, crate::slots::reading::Standing>;

/// A job waiting in the wait history waits for a slot, prepared or not,
/// unless a build works, the owner is asked or a hold speaks for it. A
/// stopped terminal or an open pull waits for its asked finishing job.
/// It keeps the per-repo pass's reason, `known`, when it has one.
fn in_line(
    slots: &Slotted,
    ticket: &Ticket,
    direct: Option<&Accounted>,
    known: Option<crate::capacity::SlotWait>,
) -> Option<Accounted> {
    use crate::slots::reading::Standing;
    let Some(Standing::Waiting { job, place }) = slots.get(&ticket.id) else {
        return None;
    };
    let waits = match direct {
        None
        | Some(
            Accounted::TurnEnded { .. }
            | Accounted::BuildBlocked { .. }
            | Accounted::BuildError { .. }
            | Accounted::AgentDead { .. }
            | Accounted::UsageLimit { .. },
        ) => true,
        Some(Accounted::InReview { .. }) => job.finishing(),
        Some(_) => false,
    };
    (waits && !crate::pickup::map_work(ticket)).then_some(Accounted::WaitingForSlot {
        why: known.unwrap_or(crate::capacity::SlotWait::InLine),
        place: *place,
    })
}

fn while_paused(direct: Option<Accounted>) -> Accounted {
    direct
        .filter(|state| {
            matches!(
                state,
                Accounted::Building { .. }
                    | Accounted::InReview { .. }
                    | Accounted::TurnEnded { .. }
                    | Accounted::BuildBlocked { .. }
                    | Accounted::BuildError { .. }
                    | Accounted::AgentDead { .. }
                    | Accounted::UsageLimit { .. }
                    | Accounted::GateStalled { .. }
            )
        })
        .unwrap_or(Accounted::Paused)
}

/// [`account_at`] with where jobs stand in the wait history.
#[must_use]
pub fn account_slotted(
    repo: &Repository,
    evidence: &Evidence<'_>,
    now: jiff::Timestamp,
    slots: &Slotted,
) -> BTreeMap<String, Accounted> {
    // The Undo interval accounts for otherwise idle work before slot ranking.
    let direct = |ticket: &Ticket| {
        if repo.unreadable_hold(&ticket.id) {
            return Some(Accounted::Held {
                reason: crate::pickup::HOLD_UNREADABLE.into(),
                clearable: None,
            });
        }
        evidence.direct(&ticket.id, now).or_else(|| {
            use crate::pickup::Pickup;
            (Pickup::Unclaimed.at(ticket, now) == Pickup::WaitingForUndo)
                .then_some(Accounted::WaitingForUndo)
        })
    };
    let waits = evidence.capacity.as_ref().map(|capacity| {
        capacity.slot_waits(repo, |ticket| {
            direct(ticket).is_none()
                && !crate::pickup::map_work(ticket)
                && matches!(
                    crate::question::design_wait(ticket, evidence.questions),
                    Ok(None)
                )
        })
    });
    // Evidence that settles a ticket before its blockers are read: direct, then slot, then map.
    let early = |ticket: &Ticket| {
        let found = direct(ticket);
        if repo.pause_for(&ticket.id).is_some() {
            return Some(while_paused(found));
        }
        let known = waits.as_ref().and_then(|w| w.get(&ticket.id).copied());
        in_line(slots, ticket, found.as_ref(), known)
            .or(found)
            .or_else(|| {
                waits
                    .as_ref()?
                    .get(&ticket.id)
                    .map(|&why| Accounted::WaitingForSlot { why, place: None })
            })
            .or_else(|| {
                crate::pickup::map_work(ticket).then(|| Accounted::Map {
                    map: crate::pickup::map_epic(repo, ticket).map(str::to_owned),
                })
            })
    };
    let local_asks = local_asks(repo, evidence);
    let mut known: BTreeMap<_, _> = repo
        .paused_ids()
        .into_iter()
        .filter_map(|id| {
            let account = early(repo.get(&id)?)?;
            Some((id, account))
        })
        .collect();
    let mut visiting = BTreeSet::new();
    let mut stack: Vec<_> = repo.approved_work().map(|t| (t, false)).collect();
    while let Some((ticket, returning)) = stack.pop() {
        let id = &ticket.id;
        if known.contains_key(id)
            || ticket.status() == Status::Closed
            || !matches!(ticket.decision(), Decision::Go(_))
        {
            continue;
        }
        if returning {
            known.insert(
                id.clone(),
                unreadable_blocker(ticket).unwrap_or_else(|| {
                    waiting(
                        repo,
                        ticket,
                        &known,
                        evidence.terminals.is_none(),
                        &evidence.foreign_asks,
                        &local_asks,
                    )
                }),
            );
        } else if let Some(value) = early(ticket) {
            known.insert(id.clone(), value);
        } else if visiting.insert(id) {
            stack.push((ticket, true));
            stack.extend(
                ticket
                    .blocked_by
                    .iter()
                    .filter_map(|b| repo.get(b))
                    .map(|b| (b, false)),
            );
        }
    }
    known.retain(|id, _| {
        repo.get(id)
            .is_some_and(|t| t.ticket_type != TicketType::Epic)
            || repo.pause_for(id).is_some()
    });
    known
}

#[cfg(test)]
mod tests {
    use super::Evidence;
    use crate::{herdr::Snapshot, pickup::Pickup};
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
        let builds = snapshot.ticket_terminals();
        let evidence = Evidence {
            terminals: Some(builds.clone()),
            ..Evidence::default()
        };
        for (id, terminal, kind) in [
            ("test-1", "t1", "turn_ended"),
            ("test-2", "t2", "build_blocked"),
            ("test-3", "t3", "build_error"),
            ("test-4", "t4", "building"),
        ] {
            let result = evidence.direct(id, jiff::Timestamp::UNIX_EPOCH).unwrap();
            let row: Row = serde_json::from_slice(&serde_json::to_vec(&result).unwrap()).unwrap();
            assert_eq!(row.kind, kind);
            assert_eq!(row.terminal, terminal);
            assert_eq!(result.problem(id).is_some(), kind != "building");
            assert_eq!(Pickup::from(builds[id].turn).key(), kind);
        }
    }
}
