//! Bounded JSON replies from the optional Herdr client.
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub mod agy_coordinator;
mod build_shortcut;
pub mod owner_chat;
pub use build_shortcut::{BuildShortcut, LocalBuild};

#[derive(Deserialize)]
struct Listing {
    terminals: Vec<Summary>,
}
impl Listing {
    fn local_terminals(self) -> impl Iterator<Item = Summary> {
        self.terminals
            .into_iter()
            .filter(|entry| local_address(&entry.address))
    }
}

fn local_address(address: &str) -> bool {
    // Herdr qualifies remote addresses with a machine name and slash.
    !address.contains('/')
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Live,
    Finished,
}
#[derive(Deserialize)]
struct Summary {
    address: String,
    state: State,
}
#[derive(Debug, Deserialize)]
pub(crate) struct Terminal {
    pub(crate) address: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) created_ms: Option<u64>,
    turn: Option<u64>,
    pub(crate) finished_ms: Option<u64>,
    pub(crate) exit_code: Option<i32>,
    state: State,
    pub(crate) labels: Option<Labels>,
    pub(crate) cwd: Option<PathBuf>,
    argv: Option<Vec<String>>,
    #[serde(default)]
    pub(crate) pid: Option<u32>,
    pub(crate) status: Option<Status>,
    pub(crate) foreground: Option<Program>,
    /// Set by the snapshot, never by Herdr: the agent ended and left a bare shell.
    #[serde(skip)]
    agent_dead: bool,
}
#[derive(Debug, Deserialize)]
pub(crate) struct Program {
    pub(crate) name: String,
    pub(crate) cwd: Option<PathBuf>,
    argv: Option<Vec<String>>,
    #[serde(default)]
    pub(crate) pid: Option<u32>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct Status {
    pub(crate) state: String,
    pub(crate) app: Option<String>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct Labels {
    pub(crate) ticket: Option<String>,
    pub(crate) scratch: Option<String>,
    #[serde(rename = "docket.launch", default, deserialize_with = "present_scope")]
    pub(crate) slot_launch: Option<String>,
    pub(crate) role: Option<String>,
    #[serde(rename = "herdr.space")]
    pub(crate) space: Option<String>,
    #[serde(rename = "session-agent")]
    pub(crate) session_agent: Option<String>,
    pub(crate) session: Option<String>,
    #[serde(rename = "session-model")]
    pub(crate) session_model: Option<String>,
    #[serde(default, deserialize_with = "present_scope")]
    pub(crate) scope: Option<String>,
}

// Only absence denotes repo authority. Keep even an explicit null distinct
// without losing the other terminals (and build counts) in this observation.
fn present_scope<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ScopeLabel {
        Text(String),
        Invalid(serde::de::IgnoredAny),
    }
    Ok(Some(match ScopeLabel::deserialize(d)? {
        ScopeLabel::Text(id) => id,
        ScopeLabel::Invalid(_) => String::new(),
    }))
}

impl Terminal {
    pub(crate) fn scope(&self) -> Option<&str> {
        self.labels.as_ref()?.scope.as_deref()
    }
}
/// Higher variants win when several live terminals name the same ticket.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Turn {
    Ended,
    Blocked,
    Error,
    /// The agent is gone and the terminal fell back to a bare shell.
    Dead,
    Building,
}

/// Age before a build terminal with no agent status may read as dead. A
/// launching agent has not reported yet; a reboot restore starts the clock anew.
const DEAD_AFTER_MS: u64 = 5 * 60 * 1000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Build {
    pub terminal: String,
    pub turn: Turn,
    pub gate: Option<crate::stalled::GateActivity>,
    pub usage_limit: Option<crate::stalled::UsageLimit>,
}

/// A finished terminal still named by the current loop, not a lost or missing terminal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedStop {
    Ended,
    Failed,
    Died,
    UsageLimit,
}

impl Terminal {
    pub(crate) fn root_pid(&self) -> Option<u32> {
        self.pid
            .or_else(|| self.foreground.as_ref().and_then(|p| p.pid))
    }

    pub(crate) fn issue_chat(&self) -> bool {
        self.labels.as_ref().and_then(|l| l.role.as_deref()) == Some("issue-chat")
    }

    fn build(&self) -> Option<(&str, Turn)> {
        let labels = self.labels.as_ref()?;
        if !self.live() || labels.scratch.as_deref() == Some("1") || self.issue_chat() {
            return None;
        }
        let label = labels.ticket.as_deref()?;
        ticket_ids(label).next()?;
        let turn = match self.status.as_ref().map(|s| s.state.as_str()) {
            Some("done" | "idle") => Turn::Ended,
            Some("blocked") => Turn::Blocked,
            Some("error") => Turn::Error,
            None if self.agent_dead => Turn::Dead,
            // Working, plain programs and unrecognised future words retain the claim.
            _ => Turn::Building,
        };
        Some((label, turn))
    }

    pub(crate) fn live(&self) -> bool {
        matches!(self.state, State::Live)
    }

    /// Mark a build whose agent ended. The loop record must also still say the
    /// build stage: later stages are the coordinator's, and an ended agent is expected.
    pub(crate) fn mark_dead_agent(
        &mut self,
        now_ms: u64,
        in_build_stage: impl Fn(&Path, &str) -> bool,
    ) {
        self.agent_dead = self.bare_shell(now_ms)
            && self.build().is_some_and(|(label, _)| {
                self.cwd
                    .as_deref()
                    .zip(ticket_ids(label).next())
                    .is_some_and(|(cwd, id)| in_build_stage(cwd, id))
            });
    }

    /// A restored or abandoned build terminal: no agent status, and the one
    /// program in it is the shell it was opened with. A plain program (any
    /// other foreground) and a terminal younger than `DEAD_AFTER_MS` (an agent
    /// that has not reported yet) are not dead. Anything unclear is not dead.
    pub(crate) fn bare_shell(&self, now_ms: u64) -> bool {
        const SHELLS: [&str; 7] = ["sh", "bash", "zsh", "fish", "dash", "ksh", "nu"];
        self.live()
            && self.status.is_none()
            && self
                .created_ms
                .is_some_and(|created| now_ms.saturating_sub(created) >= DEAD_AFTER_MS)
            && self.foreground.as_ref().is_some_and(|program| {
                SHELLS.contains(&program.name.as_str())
                    && program.argv.is_some()
                    && program.argv == self.argv
                    && self.argv.as_ref().is_some_and(|argv| argv.len() == 1)
            })
    }

    pub(crate) fn foreground_agent(&self) -> Result<&str, &'static str> {
        let status = self.status.as_ref().ok_or("no agent in terminal")?;
        let app = status
            .app
            .as_deref()
            .filter(|a| !a.is_empty())
            .ok_or("no agent in terminal")?;
        let program = self.foreground.as_ref().ok_or("no foreground agent")?;
        if program.name != app
            && !matches!(
                (app, program.name.as_str()),
                ("claude-code", "claude") | ("antigravity", "agy")
            )
        {
            return Err("agent no longer in foreground");
        }
        Ok(&status.state)
    }

    /// Match the launcher's `agent_running` and `retire` checks. Do not treat a
    /// busy foreground job (or a missing argv) as a shell ready to replace.
    pub(crate) fn recoverable_shell(&self, role: &str) -> bool {
        self.live()
            && self.labels.as_ref().and_then(|l| l.role.as_deref()) == Some(role)
            && self.foreground_agent().is_err()
            && self.argv.as_ref().is_some_and(|argv| {
                !argv.is_empty()
                    && self.foreground.as_ref().and_then(|p| p.argv.as_ref()) == Some(argv)
            })
    }

    /// A coordinator running a child command still owns its agent. Delivery re-checks its state.
    pub(crate) fn agent_or_child(&self) -> bool {
        self.agent().is_ok()
            || matches!(
                self.foreground_agent(),
                Err("agent no longer in foreground")
            )
    }

    pub(crate) fn agent(&self) -> Result<&str, &'static str> {
        match self.foreground_agent()? {
            state @ ("idle" | "working" | "done" | "error") => Ok(state),
            "blocked" => Err("agent blocked"),
            _ => Err("unknown agent status"),
        }
    }
}

#[derive(Debug, Default)]
pub struct Snapshot {
    pub builds: Vec<String>,
    remote_shortcut_candidates: Vec<String>,
    pub(crate) terminals: BTreeMap<String, Terminal>,
    pub(crate) finished: BTreeMap<String, Terminal>,
    self_builds: BTreeMap<String, String>,
    gate_activities: BTreeMap<String, crate::stalled::GateActivity>,
    usage_limits: BTreeMap<String, crate::stalled::UsageLimit>,
    finished_usage_limits: BTreeMap<String, (String, crate::stalled::UsageLimit)>,
}

fn loop_root(root: &Path) -> Option<PathBuf> {
    if root.join(".git").exists() {
        let Ok(main) = crate::Repository::main_checkout(root) else {
            return None;
        };
        Some(main)
    } else {
        let Ok(main) = std::fs::canonicalize(root) else {
            return None;
        };
        Some(main)
    }
}

fn self_build_coordinator(
    terminals: &BTreeMap<String, Terminal>,
    main: &Path,
    id: &str,
) -> Option<String> {
    let Ok(record) = crate::doc::read_loop_in(main, id) else {
        return None;
    };
    let coordinator = record
        .self_build_coordinator()
        .or_else(|| record.takeover_coordinator())?;
    terminals
        .get(coordinator)
        .is_some_and(Terminal::live)
        .then(|| coordinator.to_owned())
}

fn visit_self_builds<'a>(
    terminals: &BTreeMap<String, Terminal>,
    root: &Path,
    in_progress: impl IntoIterator<Item = &'a str>,
    mut record: impl FnMut(&str, String),
) {
    let mut ids = in_progress.into_iter().peekable();
    if ids.peek().is_none() {
        return;
    }
    let Some(main) = loop_root(root) else {
        return;
    };
    for id in ids {
        if let Some(coordinator) = self_build_coordinator(terminals, &main, id) {
            record(id, coordinator);
        }
    }
}

/// A Herdr turn within one lifetime of a terminal address.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct BuildTurn {
    address: String,
    created_ms: u64,
    turn: u64,
}

impl BuildTurn {
    /// Herdr increments `turn` when status leaves working. An advance on the
    /// same terminal, compared to a stopped baseline, proves a turn ran.
    pub(crate) fn advanced_from(&self, before: &Self) -> bool {
        self.address == before.address
            && self.created_ms == before.created_ms
            && self.turn > before.turn
    }
}

/// A uniquely identifiable live build's status and turn evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildObservation {
    pub(crate) identity: BuildTurn,
    status: ObservedStatus,
    slot_launch: Option<usize>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ObservedStatus {
    Unreported,
    Idle,
    Working,
    Other,
}

impl BuildObservation {
    pub(crate) fn proves_launch(&self, id: usize, before: Option<&BuildTurn>) -> bool {
        self.slot_launch == Some(id)
            && before.is_none_or(|before| {
                self.identity.address != before.address
                    || self.identity.advanced_from(before)
                    || (self.identity == *before && self.status == ObservedStatus::Working)
            })
    }

    pub(crate) fn changed_since(&self, before: Option<&BuildTurn>) -> bool {
        before != Some(&self.identity) || self.status == ObservedStatus::Working
    }

    pub(crate) fn initial_idle_turn(&self) -> Option<&BuildTurn> {
        (self.status == ObservedStatus::Idle && self.identity.turn == 0).then_some(&self.identity)
    }

    pub(crate) fn initial_unreported_turn(&self) -> Option<&BuildTurn> {
        (self.status == ObservedStatus::Unreported && self.identity.turn == 0)
            .then_some(&self.identity)
    }

    pub(crate) fn is_working_turn(&self, turn: &BuildTurn) -> bool {
        self.status == ObservedStatus::Working && self.identity == *turn
    }
}

impl Snapshot {
    /// Tickets on live, labelled build terminals in any turn state. Their
    /// turn evidence is available only for a single, identifiable terminal.
    #[must_use]
    pub fn live_build_turns(&self) -> BTreeMap<String, Option<BuildObservation>> {
        let mut builds = BTreeMap::new();
        for (address, terminal) in &self.terminals {
            let Some((label, _)) = terminal.build() else {
                continue;
            };
            let status = match terminal.status.as_ref().map(|s| s.state.as_str()) {
                Some("idle") => ObservedStatus::Idle,
                Some("working") => ObservedStatus::Working,
                Some(_) => ObservedStatus::Other,
                None => ObservedStatus::Unreported,
            };
            let observation = terminal
                .created_ms
                .zip(terminal.turn)
                .map(|(created_ms, turn)| BuildObservation {
                    identity: BuildTurn {
                        address: address.clone(),
                        created_ms,
                        turn,
                    },
                    status,
                    slot_launch: terminal
                        .labels
                        .as_ref()
                        .and_then(|labels| labels.slot_launch.as_ref()?.parse().into_iter().next()),
                });
            for id in ticket_ids(label).collect::<BTreeSet<_>>() {
                builds
                    .entry(id.to_owned())
                    .and_modify(|evidence| *evidence = None)
                    .or_insert_with(|| observation.clone());
            }
        }
        builds
    }

    #[must_use]
    pub fn ticket_terminals(&self) -> BTreeMap<String, Build> {
        let mut result = BTreeMap::<String, Build>::new();
        for (address, terminal) in &self.terminals {
            let Some((label, turn)) = terminal.build() else {
                continue;
            };
            for id in ticket_ids(label) {
                if result.get(id).is_none_or(|old| old.turn < turn) {
                    result.insert(
                        id.to_owned(),
                        Build {
                            terminal: address.clone(),
                            turn,
                            gate: self.gate_activities.get(address).cloned(),
                            usage_limit: (turn != Turn::Building)
                                .then(|| self.usage_limits.get(address).cloned())
                                .flatten(),
                        },
                    );
                }
            }
        }
        for (id, coordinator) in &self.self_builds {
            if !result.contains_key(id)
                && self.terminals.get(coordinator).is_some_and(Terminal::live)
            {
                result.insert(
                    id.clone(),
                    Build {
                        terminal: coordinator.clone(),
                        turn: Turn::Building,
                        gate: self.gate_activities.get(coordinator).cloned(),
                        usage_limit: None,
                    },
                );
            }
        }
        for (id, (terminal, limit)) in &self.finished_usage_limits {
            if !result.contains_key(id) {
                result.insert(
                    id.clone(),
                    Build {
                        terminal: terminal.clone(),
                        turn: Turn::Error,
                        gate: None,
                        usage_limit: Some(limit.clone()),
                    },
                );
            }
        }
        result
    }

    /// Inspect final screens of stopped and finished build terminals for known
    /// usage-limit errors (agy, pi, codex). Unreadable or unknown screens stay unchanged.
    pub fn inspect_usage_limits(&mut self, repo: &crate::Repository) {
        let Ok(hc) = snapshot_client() else {
            return;
        };
        let Ok(deadline) = scan_deadline(Duration::from_secs(3)) else {
            return;
        };
        let approved: BTreeSet<&str> = repo
            .approved_work()
            .filter(|t| {
                t.status() != crate::Status::Closed && t.ticket_type != crate::TicketType::Epic
            })
            .map(|t| t.id.as_str())
            .collect();
        if approved.is_empty() {
            return;
        }
        let live = self.ticket_terminals();
        self.scan_live_usage_limits(&hc, deadline, &approved, &live);
        let main = loop_root(&repo.root);
        for id in approved {
            if live.contains_key(id) || Instant::now() >= deadline {
                continue;
            }
            let Some(ticket) = repo.get(id) else {
                continue;
            };
            let unblocked = ticket
                .blocked_by
                .iter()
                .all(|blocker| repo.blocker_closed(ticket, blocker));
            let has_loop = main
                .as_deref()
                .is_some_and(|root| root.join("builds").join(id).join("loop.md").is_file());
            if ticket.status() != crate::Status::InProgress && !unblocked && !has_loop {
                continue;
            }
            if let Some((addr, app)) = latest_finished_build(&hc, main.as_deref(), id, deadline)
                && let Ok(screen) = read_screen(&hc, &addr, deadline)
                && let Some(limit) = crate::stalled::usage_limit::detect(&screen, app.as_deref())
            {
                self.finished_usage_limits
                    .insert(id.to_owned(), (addr, limit));
            }
        }
    }

    /// Read each stopped live terminal at most once, with a single three-second
    /// budget for the entire observation. Does not scan finished terminal history.
    pub fn inspect_live_usage_limits<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) {
        let ids: BTreeSet<&str> = ids.into_iter().collect();
        if ids.is_empty() {
            return;
        }
        let (Ok(hc), Ok(deadline)) = (snapshot_client(), scan_deadline(Duration::from_secs(3)))
        else {
            return;
        };
        self.scan_live_usage_limits(&hc, deadline, &ids, &self.ticket_terminals());
    }

    fn scan_live_usage_limits(
        &mut self,
        hc: &Client,
        deadline: Instant,
        ids: &BTreeSet<&str>,
        live: &BTreeMap<String, Build>,
    ) {
        let mut checked = BTreeSet::new();
        for (id, build) in live {
            if Instant::now() >= deadline {
                break;
            }
            if !ids.contains(id.as_str())
                || build.turn == Turn::Building
                || !checked.insert(&build.terminal)
            {
                continue;
            }
            let app = self
                .terminals
                .get(&build.terminal)
                .and_then(|t| t.status.as_ref()?.app.as_deref());
            if let Ok(screen) = read_screen(hc, &build.terminal, deadline)
                && let Some(limit) = crate::stalled::usage_limit::detect(&screen, app)
            {
                self.usage_limits.insert(build.terminal.clone(), limit);
            }
        }
    }

    /// Inspect finished terminals named by current build records within one
    /// observation budget. A missing terminal, exit code or matching label is
    /// not evidence of a failed build. No Herdr commands mutate terminal state.
    #[must_use]
    pub fn recorded_stops<'a>(
        &self,
        candidates: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> BTreeMap<String, RecordedStop> {
        let (Ok(hc), Ok(deadline)) = (snapshot_client(), scan_deadline(Duration::from_secs(3)))
        else {
            return BTreeMap::new();
        };
        let live = self.ticket_terminals();
        let mut stops = BTreeMap::new();
        for (id, address) in candidates {
            if Instant::now() >= deadline {
                break;
            }
            if live.contains_key(id) || !local_address(address) || !address.starts_with('t') {
                continue;
            }
            let Ok(terminal) =
                snapshot_query::<Terminal>(&hc, &["get", address, "--json"], deadline)
            else {
                continue;
            };
            let Some(labels) = &terminal.labels else {
                continue;
            };
            if terminal.live()
                || terminal.address.as_deref() != Some(address)
                || terminal.issue_chat()
                || labels.scratch.as_deref() == Some("1")
                || !labels
                    .ticket
                    .as_deref()
                    .is_some_and(|label| ticket_ids(label).any(|item| item == id))
            {
                continue;
            }
            let stop = match terminal.exit_code {
                Some(0) => RecordedStop::Ended,
                Some(code) => {
                    let app = terminal.status.as_ref().and_then(|s| s.app.as_deref());
                    let limit = read_screen(&hc, address, deadline).is_ok_and(|text| {
                        crate::stalled::usage_limit::detect(&text, app).is_some()
                    });
                    if limit {
                        RecordedStop::UsageLimit
                    } else if !(0..128).contains(&code) {
                        RecordedStop::Died
                    } else {
                        RecordedStop::Failed
                    }
                }
                None => continue,
            };
            stops.insert(id.to_owned(), stop);
        }
        stops
    }

    /// True when `address` is a live terminal labelled as a coordinator.
    #[must_use]
    pub fn is_live_coordinator(&self, address: &str) -> bool {
        self.terminals.get(address).is_some_and(|terminal| {
            terminal.live()
                && terminal
                    .labels
                    .as_ref()
                    .is_some_and(|l| l.role.as_deref() == Some("coordinator"))
        })
    }

    /// Role to record when a live owner or coordinator ends a disconnected run.
    #[must_use]
    pub fn foreman_end_role(&self, address: &str) -> Option<&str> {
        let terminal = self
            .terminals
            .get(address)
            .filter(|terminal| terminal.live())?;
        let labels = terminal.labels.as_ref()?;
        if labels.ticket.is_some() || labels.scratch.is_some() {
            return None;
        }
        match labels.role.as_deref()? {
            role @ ("owner-chat" | "coordinator" | "global-coordinator") => Some(role),
            _ => None,
        }
    }

    /// Display name of a live terminal, never a routing address.
    #[must_use]
    pub fn terminal_name(&self, address: &str) -> Option<&str> {
        self.terminals
            .get(address)?
            .name
            .as_deref()
            .filter(|s| !s.is_empty())
    }

    /// Account coordinator-authored self-builds for `repo` into this snapshot.
    pub fn observe_repo(&mut self, repo: &crate::Repository) {
        let claimed = repo.list(Some("in_progress"), None);
        self.observe_claimed(&repo.root, claimed.iter().map(|t| t.id.as_str()));
    }

    /// Account coordinator-authored self-builds for pre-filtered `in_progress` IDs.
    pub fn observe_claimed<'a>(
        &mut self,
        root: &Path,
        in_progress: impl IntoIterator<Item = &'a str>,
    ) {
        let terminals = &self.terminals;
        let self_builds = &mut self.self_builds;
        visit_self_builds(terminals, root, in_progress, |id, coordinator| {
            self_builds.insert(id.to_owned(), coordinator);
        });
    }

    /// Live build terminals for `repo`: `ticket=` terminals plus live coordinator self-builds.
    #[must_use]
    pub fn terminals_for(&self, repo: &crate::Repository) -> BTreeMap<String, Build> {
        let mut result = self.ticket_terminals();
        let claimed = repo.list(Some("in_progress"), None);
        let pending: Vec<_> = claimed
            .iter()
            .map(|t| t.id.as_str())
            .filter(|id| !result.contains_key(*id))
            .collect();
        visit_self_builds(&self.terminals, &repo.root, pending, |id, coordinator| {
            let gate = self.gate_activities.get(&coordinator).cloned();
            result.insert(
                id.to_owned(),
                Build {
                    terminal: coordinator,
                    turn: Turn::Building,
                    gate,
                    usage_limit: None,
                },
            );
        });
        result
    }

    /// Primary tickets of unretired builds, including builds waiting in live terminals.
    /// A multi-ticket launch has one loop and therefore one entry on the flow map.
    #[must_use]
    pub fn live_build_ids(&self) -> BTreeSet<String> {
        self.terminals
            .values()
            .filter_map(|terminal| ticket_ids(terminal.build()?.0).next().map(str::to_owned))
            .chain(
                self.self_builds
                    .iter()
                    .filter(|(_, address)| self.terminals.get(*address).is_some_and(Terminal::live))
                    .map(|(id, _)| id.clone()),
            )
            .collect()
    }

    fn building_ids_with(&self, terminals: BTreeMap<String, Build>) -> BTreeSet<String> {
        let mut ids = building_ids(&self.builds);
        for (id, build) in terminals {
            if build.turn == Turn::Building {
                ids.insert(id);
            }
        }
        ids
    }

    /// Live building ticket IDs in this snapshot, including observed self-builds.
    #[must_use]
    pub fn building_ids(&self) -> BTreeSet<String> {
        self.building_ids_with(self.ticket_terminals())
    }

    /// Live building ticket IDs for `repo`: running `ticket=` builds plus live coordinator self-builds.
    #[must_use]
    pub fn building_ids_for(&self, repo: &crate::Repository) -> BTreeSet<String> {
        self.building_ids_with(self.terminals_for(repo))
    }
}

/// A successful empty result differs from an unavailable or incomplete snapshot.
///
/// # Errors
/// Returns an error on missing, failed, malformed or slow `hc` replies.
/// Pass `None` to `build` in that case to fall back to ticket status.
pub fn live_tickets() -> io::Result<BTreeSet<String>> {
    live_builds().map(|labels| building_ids(&labels))
}

/// Live building ticket IDs for `repo`, including live coordinator self-builds.
///
/// # Errors
/// Returns an error on missing, failed, malformed or slow `hc` replies.
pub fn live_tickets_for(repo: &crate::Repository) -> io::Result<BTreeSet<String>> {
    snapshot().map(|s| s.building_ids_for(repo))
}

/// IDs in launch order. The first valid ID represents the terminal in summaries.
pub fn ticket_ids(label: &str) -> impl Iterator<Item = &str> {
    label
        .split(',')
        .map(str::trim)
        .filter(|id| crate::valid_id(id))
}

/// Membership for ticket lookups, not a count of running terminals.
#[must_use]
pub fn building_ids(labels: &[String]) -> BTreeSet<String> {
    labels
        .iter()
        .flat_map(|label| ticket_ids(label))
        .map(str::to_owned)
        .collect()
}

/// One ticket label per running build, including repeated IDs.
/// # Errors
/// Returns an error rather than a partial count if any query fails.
pub fn live_builds() -> io::Result<Vec<String>> {
    snapshot().map(|s| s.builds)
}

/// History is optional and never participates in routing or build counts. Read live
/// terminals last so a replacement during the history scan wins.
/// # Errors
/// Returns the live snapshot error if Herdr is unavailable.
pub fn window_snapshot() -> io::Result<Snapshot> {
    window_observer()()
}

/// Read optional coordinator history now, then defer the live read until the
/// caller holds the slot lock. Optional history should not extend that lock.
pub fn window_observer() -> impl FnOnce() -> io::Result<Snapshot> {
    let prepared = snapshot_client().map(|hc| {
        let history = coordinator_history(&hc);
        (hc, history)
    });
    move || {
        let (hc, history) = prepared?;
        let mut live = live_snapshot(&hc)?;
        // Never surface an older hang-up from a partial scan.
        if let Ok(finished) = history {
            live.finished = finished;
        }
        Ok(live)
    }
}

/// Remote Start and Resume must distinguish empty history from an incomplete read.
/// # Errors
/// Fails closed if either coordinator history or live roles cannot be read.
pub fn coordinator_snapshot() -> io::Result<Snapshot> {
    let hc = snapshot_client()?;
    let finished = coordinator_history(&hc)?;
    let mut live = live_snapshot(&hc)?;
    live.finished = finished;
    Ok(live)
}

fn scan_deadline(normal: Duration) -> io::Result<Instant> {
    // Direct recorders test window behavior, not process startup speed under load.
    let budget = if matches!(FIXTURE.get(), Some(Some(_))) {
        Duration::from_secs(30)
    } else {
        normal
    };
    Instant::now()
        .checked_add(budget)
        .ok_or_else(|| io::ErrorKind::TimedOut.into())
}

fn read_screen(hc: &Client, address: &str, deadline: Instant) -> io::Result<String> {
    #[derive(Deserialize)]
    struct Screen {
        text: String,
    }
    if address.is_empty() || address.starts_with('-') || !local_address(address) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let screen: Screen =
        snapshot_query(hc, &["read", "--lines", "0", "--json", address], deadline)?;
    Ok(screen.text)
}

fn latest_finished_build(
    hc: &Client,
    main: Option<&Path>,
    id: &str,
    deadline: Instant,
) -> Option<(String, Option<String>)> {
    let mut candidates = BTreeSet::new();
    if let Some(root) = main
        && let Ok(record) = crate::doc::read_loop_in(root, id)
        && let Some(addr) = record.terminal()
        && local_address(addr)
        && !addr.is_empty()
        && !addr.starts_with('-')
    {
        candidates.insert(addr.to_owned());
    }
    let label = format!("ticket={id}");
    if let Ok(listing) =
        snapshot_query::<Listing>(hc, &["ls", "--all", "--label", &label, "--json"], deadline)
    {
        for entry in listing.local_terminals() {
            if matches!(entry.state, State::Finished) {
                candidates.insert(entry.address);
            }
        }
    }
    let mut best: Option<(u64, String, Option<String>)> = None;
    for addr in candidates {
        let Ok(terminal) = snapshot_query::<Terminal>(hc, &["get", &addr, "--json"], deadline)
        else {
            continue;
        };
        if terminal.live() || terminal.address.as_deref() != Some(addr.as_str()) {
            continue;
        }
        let Some(labels) = terminal.labels.as_ref() else {
            continue;
        };
        if labels.scratch.as_deref() == Some("1") || terminal.issue_chat() {
            continue;
        }
        let matches_ticket = labels
            .ticket
            .as_deref()
            .is_some_and(|raw| ticket_ids(raw).any(|item| item == id));
        if !matches_ticket {
            continue;
        }
        let stamp = terminal.finished_ms.or(terminal.created_ms).unwrap_or(0);
        let app = terminal.status.as_ref().and_then(|s| s.app.clone());
        if best.as_ref().is_none_or(|(old, _, _)| stamp >= *old) {
            best = Some((stamp, addr, app));
        }
    }
    best.map(|(_, addr, app)| (addr, app))
}

fn coordinator_history(hc: &Client) -> io::Result<BTreeMap<String, Terminal>> {
    // History must never spend the live listing's budget.
    let deadline = scan_deadline(Duration::from_secs(2))?;
    let mut finished = BTreeMap::new();
    for label in ["role=coordinator", "role=global-coordinator"] {
        let listing: Listing =
            snapshot_query(hc, &["ls", "--all", "--label", label, "--json"], deadline)?;
        for entry in listing.local_terminals() {
            if matches!(entry.state, State::Finished) {
                let t: Terminal = snapshot_query(hc, &["get", &entry.address, "--json"], deadline)?;
                if !t.live() && t.address.as_ref() == Some(&entry.address) {
                    finished.insert(entry.address, t);
                }
            }
        }
    }
    Ok(finished)
}

/// Local addresses from build loops include terminals no longer in the live snapshot.
/// # Errors
/// A failed history read must not look like an empty list of stopped builds.
pub fn stopped_addresses() -> io::Result<BTreeSet<String>> {
    #[derive(Deserialize)]
    struct History {
        terminals: Vec<Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        address: String,
        state: State,
        status: Option<String>,
    }
    let hc = snapshot_client()?;
    let deadline = scan_deadline(Duration::from_secs(2))?;
    let history: History = snapshot_query(&hc, &["ls", "--all", "--json"], deadline)?;
    Ok(history
        .terminals
        .into_iter()
        .filter(|row| local_address(&row.address))
        .filter(|row| {
            matches!(row.state, State::Finished)
                || matches!(
                    row.status.as_deref(),
                    Some("done" | "idle" | "blocked" | "error")
                )
        })
        .map(|row| row.address)
        .collect())
}

// A single healthy macOS call can take 240 ms. Give each read room to finish,
// retry one timeout, and cap each scan independently of the number of terminals.
fn snapshot_query<T: DeserializeOwned>(hc: &Client, args: &[&str], end: Instant) -> io::Result<T> {
    // Direct recorders test window behavior, not process startup speed. Keep
    // the scan deadline, but leave per-call retries to real clients.
    if matches!(FIXTURE.get(), Some(Some(_))) {
        return run(hc.command()?.args(args), end, None);
    }
    let read = |millis| {
        let deadline = Instant::now()
            .checked_add(Duration::from_millis(millis))
            .ok_or(io::ErrorKind::TimedOut)?;
        run(hc.command()?.args(args), end.min(deadline), None)
    };
    match read(500) {
        Err(err) if err.kind() == io::ErrorKind::TimedOut => read(750),
        result => result,
    }
}

fn snapshot_client() -> io::Result<Client> {
    resolve_client(
        Instant::now()
            .checked_add(Duration::from_secs(1))
            .ok_or(io::ErrorKind::TimedOut)?,
    )
}

/// Read local build labels and coordinator candidates under one deadline.
/// # Errors
/// Reject incomplete listings rather than guessing which agent is unique.
pub fn snapshot() -> io::Result<Snapshot> {
    live_snapshot(&snapshot_client()?)
}

pub(crate) fn send_back_snapshot() -> io::Result<Snapshot> {
    let hc = snapshot_client()?;
    live_snapshot(&hc).or_else(|error| {
        // A terminal can disappear between ls and get. Start over once so
        // a notice still requires a complete observation, not a partial roster.
        if error
            .get_ref()
            .and_then(|cause| cause.downcast_ref::<Refused>())
            .is_some_and(|Refused(reason)| {
                matches!(*reason, "terminal not found" | "terminal finished")
            })
        {
            live_snapshot(&hc)
        } else {
            Err(error)
        }
    })
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Only the build stage belongs to the agent. An unreadable record says nothing.
fn in_build_stage(cwd: &Path, id: &str) -> bool {
    match crate::doc::read_loop(cwd, id) {
        Ok(record) => record
            .current_stage()
            .is_some_and(|(stage, _)| stage == "build"),
        Err(_) => false,
    }
}

fn live_snapshot(hc: &Client) -> io::Result<Snapshot> {
    let deadline = scan_deadline(Duration::from_secs(5))?;
    let listing: Listing = snapshot_query(hc, &["ls", "--json"], deadline)?;
    let mut result = Snapshot {
        remote_shortcut_candidates: listing
            .terminals
            .iter()
            .filter(|entry| !local_address(&entry.address) && matches!(entry.state, State::Live))
            .map(|entry| entry.address.clone())
            .collect(),
        ..Snapshot::default()
    };
    // `ls` omits labels. Query per live terminal, not per ticket; recheck
    // state because a build may have finished since listing.
    for entry in listing.local_terminals() {
        if matches!(entry.state, State::Live) {
            let mut terminal: Terminal =
                snapshot_query(hc, &["get", &entry.address, "--json"], deadline)?;
            if terminal.live() {
                terminal.mark_dead_agent(now_ms(), in_build_stage);
                terminal.labels.as_ref().ok_or(io::ErrorKind::InvalidData)?;
                if let Some((label, Turn::Building)) = terminal.build() {
                    result.builds.push(label.to_owned());
                }
                if terminal
                    .address
                    .as_ref()
                    .is_some_and(|a| a != &entry.address)
                {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                result.terminals.insert(entry.address, terminal);
            }
        }
    }
    let pid_targets: Vec<(String, u32)> = result
        .terminals
        .iter()
        .filter(|(_, terminal)| {
            let labels = terminal.labels.as_ref();
            let scratch = labels.is_some_and(|l| l.scratch.as_deref() == Some("1"));
            !scratch
                && !terminal.issue_chat()
                && (terminal.build().is_some()
                    || labels.is_some_and(|l| l.role.as_deref() == Some("coordinator")))
        })
        .filter_map(|(address, terminal)| Some((address.clone(), terminal.root_pid()?)))
        .collect();
    if !pid_targets.is_empty() {
        let root_pids: Vec<u32> = pid_targets.iter().map(|(_, pid)| *pid).collect();
        let observed = docket_platform::gate_locks::inspect(&root_pids);
        for (address, pid) in pid_targets {
            if let Some(activity) = observed.get(&pid).cloned() {
                result.gate_activities.insert(
                    address,
                    crate::stalled::GateActivity::from_platform(activity),
                );
            }
        }
    }
    Ok(result)
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .ok_or_else(|| io::ErrorKind::TimedOut.into())
}

// Integration tests link a non-cfg(test) copy of core. Pin the client once for
// the entire process, including GPUI's background workers. Never fall back to PATH.
static FIXTURE: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();

/// Restrict this process to one recording client, or disable Herdr entirely.
/// # Errors
/// A process cannot change its client after isolation.
#[doc(hidden)]
pub fn isolate_client(client: Option<&Path>) -> io::Result<()> {
    if let Err(requested) = FIXTURE.set(client.map(Path::to_owned))
        && FIXTURE.get() != Some(&requested)
    {
        return Err(io::Error::other("Herdr fixture changed"));
    }
    Ok(())
}

/// A missing executable is not evidence about the state of the Herdr core.
#[must_use]
pub fn missing_client(snapshot: &io::Result<Snapshot>) -> Option<&'static str> {
    snapshot
        .as_ref()
        .err()
        .filter(|error| error.kind() == io::ErrorKind::NotFound)
        .map(|_| "Herdr's hc not found at ~/.local/bin/hc or on PATH")
}

#[derive(Debug)]
enum Client {
    Fixture { script: PathBuf, root: PathBuf },
    Platform(docket_platform::herdr::Client),
}

impl Client {
    fn command(&self) -> io::Result<Command> {
        match self {
            Self::Fixture { script, root } => {
                Ok(docket_platform::herdr::recording_command(script, root))
            }
            Self::Platform(client) => client.command(),
        }
    }

    fn startable_command(&self) -> Command {
        match self {
            Self::Fixture { script, root } => {
                docket_platform::herdr::recording_command(script, root)
            }
            Self::Platform(client) => client.startable_command(),
        }
    }
}

fn client(deadline: Instant) -> io::Result<Command> {
    resolve_client(deadline)?.command()
}

fn resolve_client(deadline: Instant) -> io::Result<Client> {
    remaining(deadline)?;
    if test_client_only() {
        return recording_client();
    }
    docket_platform::herdr::Client::resolve().map(Client::Platform)
}

fn test_client_only() -> bool {
    cfg!(any(test, feature = "herdr-test")) || FIXTURE.get().is_some()
}

fn recording_client() -> io::Result<Client> {
    if let Some(recording) = FIXTURE.get() {
        let path = recording.as_ref().ok_or(io::ErrorKind::PermissionDenied)?;
        check_recording_script(path)?;
        let script = path.canonicalize()?;
        let root = script
            .parent()
            .ok_or(io::ErrorKind::InvalidInput)?
            .to_owned();
        return Ok(Client::Fixture { script, root });
    }
    // CLI integration tests launch a separate binary. Only admit scripts in
    // its explicitly selected fixture root, never a live hc from PATH or HOME.
    let root = std::env::var_os("DOCKET_HERDR_FIXTURE_ROOT")
        .filter(|root| Path::new(root).is_absolute())
        .ok_or(io::ErrorKind::PermissionDenied)?;
    let root = Path::new(&root).canonicalize()?;
    let search = docket_platform::herdr::client_path()?.unwrap_or_default();
    for dir in std::env::split_paths(&search) {
        if let Ok(dir) = dir.canonicalize()
            && dir.starts_with(&root)
            && let Ok(script) = dir.join("hc").canonicalize()
            && script.starts_with(&root)
            && check_recording_script(&script).is_ok()
        {
            return Ok(Client::Fixture { script, root });
        }
    }
    Err(io::ErrorKind::NotFound.into())
}

fn check_recording_script(path: &Path) -> io::Result<()> {
    if !path.is_absolute() || !path.symlink_metadata()?.is_file() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let mut header = [0; 2];
    std::fs::File::open(path)?.read_exact(&mut header)?;
    if &header != b"#!" {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

// Notice delivery may treat an I/O refusal as best effort. An unconfigured
// test must fail before that recovery path (including the recipient lookup).
pub(crate) fn require_notice_fixture() {
    assert!(
        !test_client_only() || recording_client().is_ok(),
        "test notice requires a recording hc"
    );
}

/// Run one `hc` command with a caller-supplied deadline.
/// # Errors
/// Returns an error on failed execution, timeout, oversized or invalid JSON.
/// # Panics
/// In a test, a send without a recording client is a test setup error.
pub fn query<T: DeserializeOwned>(args: &[&str], deadline: Instant) -> io::Result<T> {
    query_with_caller(args, deadline, Caller::Inherit)
}

pub(crate) fn valid_machine_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.contains(|c: char| c.is_whitespace() || c.is_control())
}

pub(crate) fn knows_machine(name: &str) -> io::Result<bool> {
    #[derive(serde::Deserialize)]
    struct Machine {
        name: String,
        id: String,
    }
    #[derive(serde::Deserialize)]
    struct Directory {
        machines: Vec<Machine>,
    }
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(2))
        .ok_or(io::ErrorKind::TimedOut)?;
    let directory: Directory = query(&["machine", "ls", "--json"], deadline)?;
    let mut matches = directory.machines.iter().filter(|m| m.name == name);
    Ok(matches.next().is_some_and(|m| !m.id.is_empty()) && matches.next().is_none())
}

#[derive(Clone, Copy)]
pub(crate) enum Caller {
    Inherit,
    Omit,
}

pub(crate) fn query_with_caller<T: DeserializeOwned>(
    args: &[&str],
    deadline: Instant,
    caller: Caller,
) -> io::Result<T> {
    if args.first() == Some(&"send") {
        require_notice_fixture();
    }
    let mut command = client(deadline)?;
    if matches!(caller, Caller::Omit) {
        // hc uses this variable to wrap a send in <hc from="…">.
        command.env_remove("HC_TERMINAL_ID");
    }
    run(command.args(args), deadline, None)
}

#[derive(Clone, Copy, Debug)]
pub enum Far<'a> {
    Snapshot(&'a [String]),
    Tickets(&'a [String]),
    Home(&'a crate::remote::HomeRequest),
    Triage,
    Allocation,
    Document(&'a crate::remote::DocumentRequest),
    Image(&'a crate::remote::ImageRequest),
    Act(&'a crate::remote::Request),
    Notify(&'a crate::remote::Request),
    Retire(&'a crate::remote::Key),
    Pair(&'a [u8]),
}

/// Only these commands can cross the machine boundary.
/// # Errors
/// Refuses invalid names, failed commands, oversize replies and timeouts.
pub fn far<T: DeserializeOwned>(name: &str, deadline: Instant, op: Far<'_>) -> io::Result<T> {
    far_command(&mut client(deadline)?, name, deadline, op)
}

fn far_command<T: DeserializeOwned>(
    command: &mut Command,
    name: &str,
    deadline: Instant,
    op: Far<'_>,
) -> io::Result<T> {
    if name.is_empty() || name.starts_with('-') || name.chars().any(char::is_whitespace) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let (args, bytes): (&[&str], _) = match op {
        Far::Snapshot(ids) => (
            &["snapshot"],
            serde_json::to_vec(&crate::remote::Lookup {
                v: 1,
                read: "overview",
                lookup: ids,
            })?,
        ),
        Far::Tickets(ids) => (
            &["snapshot"],
            serde_json::to_vec(&crate::remote::Lookup {
                v: 1,
                read: "tickets",
                lookup: ids,
            })?,
        ),
        Far::Home(request) => (&["snapshot"], serde_json::to_vec(request)?),
        Far::Triage => (&["snapshot"], br#"{"v":1,"read":"triage"}"#.to_vec()),
        Far::Allocation => (
            &["snapshot"],
            serde_json::to_vec(&crate::remote::Lookup {
                v: 1,
                read: "allocation",
                lookup: &[],
            })?,
        ),
        Far::Document(request) => (&["snapshot"], serde_json::to_vec(request)?),
        Far::Image(request) => (&["snapshot"], serde_json::to_vec(request)?),
        Far::Act(request) => (&["act", "--owner"], serde_json::to_vec(request)?),
        Far::Notify(request) => (&["notify"], serde_json::to_vec(request)?),
        Far::Retire(key) => (&["retire"], serde_json::to_vec(key)?),
        Far::Pair(bytes) => {
            let _request: crate::pull::signed::exchange_wire::Request =
                crate::pull::signed::exchange_wire::decode(bytes)?;
            (&["pair"], bytes.to_vec())
        }
    };
    run(
        command
            .args([
                "exec",
                "--on",
                name,
                "--json",
                "--timeout",
                "15",
                "-i",
                "--",
                "docket",
                "remote",
            ])
            .args(args)
            .arg("--json"),
        deadline,
        Some(&bytes),
    )
}

/// The only write docket makes to Herdr: register an SSH route, without login or install.
/// The caller must re-read the directory even on error: registration is not connectivity.
/// # Errors
/// Invalid input, missing client, timeout, or refusal (with Herdr's message if supplied).
pub fn add_machine(name: &str, target: &str) -> io::Result<()> {
    // Allow DNS, SSH negotiation and a slow remote startup, not an unbounded prompt.
    let end = Instant::now()
        .checked_add(Duration::from_secs(20))
        .ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))?;
    // A deliberate registration can wake a core, unlike background reads.
    add_with(resolve_client(end)?.startable_command(), name, target, end)
}

fn add_with(mut command: Command, name: &str, target: &str, deadline: Instant) -> io::Result<()> {
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        || [name, target].iter().any(|s| {
            s.is_empty()
                || s.starts_with('-')
                || s.chars().any(|c| c.is_control() || c.is_whitespace())
        })
        || target
            .split_once('@')
            .is_some_and(|(user, _)| user.contains(':'))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Check the name and SSH address.",
        ));
    }
    remaining(deadline)?;
    let mut child = command
        .args(["machine", "add", "--json", "--name", name, target])
        .env("SSH_ASKPASS_REQUIRE", "never")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    let result = add_reply(&mut child, deadline);
    reap_failed(&mut child, result)
}

fn add_reply(child: &mut Child, deadline: Instant) -> io::Result<()> {
    #[derive(Deserialize)]
    struct Failure {
        error: Detail,
    }
    #[derive(Deserialize)]
    struct Detail {
        message: String,
    }
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| io::Error::other("missing hc stderr"))?;
    let bytes = drain(stderr, deadline, 65_536)?;
    let status = wait_status(child, deadline)?;
    if let Ok(reply) = serde_json::from_slice::<Failure>(&bytes)
        && !reply.error.message.trim().is_empty()
    {
        return Err(io::Error::other(reply.error.message));
    }
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("Couldn’t connect. Check the address."))
    }
}

fn run<T: DeserializeOwned>(
    command: &mut Command,
    deadline: Instant,
    input: Option<&[u8]>,
) -> io::Result<T> {
    use std::io::Write;
    remaining(deadline)?;
    let mut child = command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = match (input, child.stdin.take()) {
        (Some(data), Some(mut pipe)) => {
            // An answer can exceed the pipe buffer. A stalled client must not
            // keep the card in Sent past the same deadline as the reply.
            let bytes = data.to_owned();
            let (tx, rx) = mpsc::channel();
            thread::Builder::new()
                .spawn(move || {
                    drop(tx.send(pipe.write_all(&bytes)));
                })
                .and_then(|_writer| {
                    rx.recv_timeout(remaining(deadline)?)
                        .map_err(|error| match error {
                            mpsc::RecvTimeoutError::Timeout => {
                                io::Error::from(io::ErrorKind::TimedOut)
                            }
                            mpsc::RecvTimeoutError::Disconnected => io::Error::other(error),
                        })??;
                    read_reply(&mut child, deadline, 12_000_000)
                })
        }
        (None, _) => read_reply(&mut child, deadline, 1_048_576),
        (Some(_), None) => Err(io::Error::other("missing hc stdin")),
    };
    reap_failed(&mut child, result)
}

fn reap_failed<T>(child: &mut Child, result: io::Result<T>) -> io::Result<T> {
    if result.is_err() {
        // Always reap the client, including after a timeout or reader failure.
        if child.try_wait()?.is_none() {
            child.kill()?;
            child.wait()?;
        }
    }
    result
}

/// A documented refusal before input, unlike an arbitrary nonzero client exit.
#[derive(Debug)]
pub(crate) struct Refused(&'static str);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Refused {}

fn read_reply<T: DeserializeOwned>(
    child: &mut Child,
    deadline: Instant,
    limit: u64,
) -> io::Result<T> {
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("missing hc stdout"))?;
    let bytes = drain(stdout, deadline, limit)?;
    let status = wait_status(child, deadline)?;
    if !status.success() {
        return Err(io::Error::other(Refused(match status.code() {
            Some(3) => "terminal not found",
            Some(9) => "terminal blocked",
            Some(10) => "terminal status changed",
            Some(11) => "terminal finished",
            _ => return Err(io::Error::other("hc failed")),
        })));
    }
    serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn drain(pipe: impl Read + Send + 'static, deadline: Instant, limit: u64) -> io::Result<Vec<u8>> {
    // Drain concurrently: waiting for exit first can deadlock on a full pipe.
    // A descendant holding the pipe open must not defeat the deadline either.
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new().spawn(move || {
        let mut bytes = Vec::new();
        let read = pipe.take(limit).read_to_end(&mut bytes).map(|_| bytes);
        drop(sender.send(read));
    })?;
    let bytes = receiver
        .recv_timeout(remaining(deadline)?)
        .map_err(|error| match error {
            mpsc::RecvTimeoutError::Timeout => io::Error::from(io::ErrorKind::TimedOut),
            mpsc::RecvTimeoutError::Disconnected => io::Error::other(error),
        })??;
    if u64::try_from(bytes.len()).is_ok_and(|size| size >= limit) {
        return Err(io::Error::other("hc output too large"));
    }
    Ok(bytes)
}

fn wait_status(child: &mut Child, deadline: Instant) -> io::Result<std::process::ExitStatus> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        thread::sleep(remaining(deadline)?.min(Duration::from_millis(1)));
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, Duration, Far, Instant, far_command};
    #[test]
    fn machine_add_is_noninteractive_and_reports_refusals() {
        let end = Instant::now().checked_add(Duration::from_secs(3)).unwrap();
        let mut fake = Command::new("sh");
        fake.args([
            "-c",
            r#"
[ "$*" = "machine add --json --name studio studio.invalid" ] || exit 2
[ ! -t 0 ] && [ ! -t 1 ] && [ ! -t 2 ] || exit 3
if read -r line; then exit 4; fi
echo '{"error":{"message":"Name already taken"}}' >&2
exit 1"#,
            "fake",
        ]);
        assert_eq!(
            super::add_with(fake, "studio", "studio.invalid", end)
                .unwrap_err()
                .to_string(),
            "Name already taken"
        );
        let mut slow = Command::new("sh");
        slow.args(["-c", "exec sleep 5", "fake"]);
        let end = Instant::now()
            .checked_add(Duration::from_millis(100))
            .unwrap();
        assert_eq!(
            super::add_with(slow, "studio", "studio.invalid", end)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::TimedOut
        );
    }

    #[test]
    fn machine_add_rejects_flags_and_credentials_before_spawn() {
        let end = Instant::now().checked_add(Duration::from_secs(2)).unwrap();
        for (name, target) in [
            ("studio", "--install"),
            ("--via", "studio.invalid"),
            ("studio", "demo:password@studio.invalid"),
        ] {
            let error =
                super::add_with(Command::new("missing-fake-hc"), name, target, end).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        }
        let mut success = Command::new("sh");
        success.args(["-c", "printf 'not a directory'", "fake"]);
        super::add_with(success, "studio", "studio.invalid", end).unwrap();
    }

    #[test]
    fn far_client_enumerates_only_allowed_verbs() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let hc = dir.path().join("hc");
        std::fs::File::create_new(&hc)
            .unwrap()
            .write_all(
                br#"set -eu
[ "$*" = "exec --on work_mac --json --timeout 15 -i -- docket remote $VERB --json" ]
request=$(head -c 4096)
[ -n "$request" ]
printf true
"#,
            )
            .unwrap();
        let request = crate::remote::Request {
            v: 1,
            store: "s".into(),
            id: "a".into(),
            project: "p".into(),
            target: "q".into(),
            version: "v".into(),
            op: "answer".into(),
            args: crate::remote::Args::Write {
                write: "not argv".into(),
            },
        };
        let key = request.key();
        let end = Instant::now().checked_add(Duration::from_secs(3)).unwrap();
        let image = crate::remote::ImageRequest {
            v: 1,
            read: "detail".into(),
            store: "s".into(),
            project: "p".into(),
            target: "pull".into(),
            version: "v".into(),
            image: "not argv".into(),
        };
        let document = crate::remote::DocumentRequest {
            v: 1,
            read: "detail".into(),
            store: "s".into(),
            project: "p".into(),
            target: "app-1".into(),
            version: "v".into(),
            document: "not argv".into(),
        };
        for op in [
            Far::Snapshot(&[]),
            Far::Tickets(&[]),
            Far::Triage,
            Far::Allocation,
            Far::Document(&document),
            Far::Image(&image),
            Far::Act(&request),
            Far::Notify(&request),
            Far::Retire(&key),
            Far::Pair(br#"{"v":1,"store":"s","op":"hello","body":{}}"#),
        ] {
            let verb = match op {
                Far::Snapshot(_)
                | Far::Image(_)
                | Far::Tickets(_)
                | Far::Home(_)
                | Far::Triage
                | Far::Allocation
                | Far::Document(_) => "snapshot",
                Far::Act(_) => "act --owner",
                Far::Notify(_) => "notify",
                Far::Retire(_) => "retire",
                Far::Pair(_) => "pair",
            };
            let mut fake = Command::new("sh");
            fake.arg(&hc).env("VERB", verb);
            assert!(far_command::<bool>(&mut fake, "work_mac", end, op).unwrap());
        }
        assert!(
            far_command::<bool>(&mut Command::new("sh"), "--owner", end, Far::Snapshot(&[]))
                .is_err()
        );
    }

    #[test]
    fn coordinator_self_build_counts_as_building_while_coordinator_is_live() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("tickets")).unwrap();
        std::fs::File::create(root.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = \"ex\"\n")
            .unwrap();
        std::fs::File::create(root.join("tickets/ex-1.md"))
            .unwrap()
            .write_all(
                b"---\nid: ex-1\ntitle: Self build\ntype: task\nstatus: in_progress\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-17\nclosed: null\nclose_reason: null\n---\n\nBody.\n",
            )
            .unwrap();
        let loop_dir = root.join("builds/ex-1");
        std::fs::create_dir_all(&loop_dir).unwrap();
        std::fs::File::create(loop_dir.join("loop.md"))
            .unwrap()
            .write_all(
                b"# Loop: ex-1\n\n- Build name: ex-self\n- Tickets: ex-1\n- Worktree: /work/ex-self\n- Branch: feat/ex-1\n- Base SHA: 866e108aaea2865ea736562e48ab9b2b19b5f1df\n- Coordinator: t2j6\n- Author: coordinator\n",
            )
            .unwrap();
        let repo = crate::Repository::load(root).unwrap();
        let ticket = repo.get("ex-1").unwrap();

        let mut live_snap = super::Snapshot::default();
        live_snap.terminals.insert(
            "t2j6".into(),
            serde_json::from_str(
                r#"{"address":"t2j6","state":"live","labels":{"role":"coordinator"},"status":{"state":"idle","app":"claude-code"}}"#,
            )
            .unwrap(),
        );
        assert_eq!(
            live_snap.terminals_for(&repo).get("ex-1"),
            Some(&super::Build {
                terminal: "t2j6".into(),
                turn: super::Turn::Building,
                gate: None,
                usage_limit: None,
            })
        );
        let live_ids = live_snap.building_ids_for(&repo);
        assert!(live_ids.contains("ex-1"));
        assert!(!crate::graph::stale_claim(ticket, Some(&live_ids)));

        let gone_snap = super::Snapshot::default();
        assert_eq!(gone_snap.terminals_for(&repo).get("ex-1"), None);
        let gone_ids = gone_snap.building_ids_for(&repo);
        assert!(!gone_ids.contains("ex-1"));
        assert!(crate::graph::stale_claim(ticket, Some(&gone_ids)));

        // Finished coordinator terminal does not count as live.
        let mut finished_snap = super::Snapshot::default();
        finished_snap.terminals.insert(
            "t2j6".into(),
            serde_json::from_str(r#"{"address":"t2j6","state":"finished","labels":{}}"#).unwrap(),
        );
        assert_eq!(finished_snap.terminals_for(&repo).get("ex-1"), None);
        assert!(crate::graph::stale_claim(
            ticket,
            Some(&finished_snap.building_ids_for(&repo))
        ));

        // observe_repo produces the same result via ticket_terminals() and building_ids().
        let mut observed = super::Snapshot::default();
        observed.terminals.insert(
            "t2j6".into(),
            serde_json::from_str(
                r#"{"address":"t2j6","state":"live","labels":{"role":"coordinator"}}"#,
            )
            .unwrap(),
        );
        observed.observe_repo(&repo);
        assert_eq!(
            observed.ticket_terminals().get("ex-1"),
            Some(&super::Build {
                terminal: "t2j6".into(),
                turn: super::Turn::Building,
                gate: None,
                usage_limit: None,
            })
        );
        assert!(observed.building_ids().contains("ex-1"));
    }

    const LATE: u64 = 42 + super::DEAD_AFTER_MS;

    fn terminal(argv: &str, foreground: &str, status: &str, created: u64) -> super::Terminal {
        let reply = format!(
            r#"{{"state":"live","labels":{{"ticket":"ex-1"}},"created_ms":{created},"turn":0,
"cwd":"/w","argv":["{argv}"],"foreground":{{"name":"{foreground}","argv":["{argv}"]}}{status}}}"#
        );
        serde_json::from_str(&reply).unwrap()
    }

    #[test]
    fn antigravity_is_reachable_for_question_delivery_only_with_its_agent_in_foreground() {
        let status = r#", "status":{"app":"antigravity","state":"done"}"#;
        assert_eq!(terminal("agy", "agy", status, 42).agent(), Ok("done"));
        assert_eq!(
            terminal("agy", "bash", status, 42).agent(),
            Err("agent no longer in foreground")
        );
    }

    fn turn_of(mut terminal: super::Terminal, now: u64, stage_is_build: bool) -> super::Turn {
        terminal.mark_dead_agent(now, |_, _| stage_is_build);
        terminal.build().unwrap().1
    }

    #[test]
    fn restored_bare_shell_in_build_stage_reads_as_dead() {
        let shell = terminal("/usr/bin/zsh", "zsh", "", 42);
        assert_eq!(turn_of(shell, LATE, true), super::Turn::Dead);
    }

    #[test]
    fn dead_build_stops_counting_and_is_listed_with_its_reason() {
        let mut snap = super::Snapshot::default();
        let mut shell = terminal("/usr/bin/zsh", "zsh", "", 42);
        shell.mark_dead_agent(LATE, |_, _| true);
        snap.terminals.insert("t1".into(), shell);
        assert!(snap.building_ids().is_empty());
        assert!(snap.live_build_ids().contains("ex-1"));
        let build = &snap.ticket_terminals()["ex-1"];
        assert_eq!(build.turn, super::Turn::Dead);
        let accounted = crate::stalled::Accounted::AgentDead {
            terminal: build.terminal.clone(),
        };
        assert_eq!(
            accounted.problem("ex-1").unwrap().1,
            "agent in t1 died; the terminal is a bare shell"
        );
    }

    #[test]
    fn plain_program_without_status_still_reads_as_building() {
        let program = terminal("/usr/bin/make", "make", "", 42);
        assert_eq!(turn_of(program, LATE, true), super::Turn::Building);
    }

    #[test]
    fn just_started_build_without_status_is_not_dead() {
        let shell = terminal("/usr/bin/zsh", "zsh", "", 42);
        assert_eq!(turn_of(shell, 42 + 1000, true), super::Turn::Building);
    }

    #[test]
    fn unclear_cases_keep_the_building_reading() {
        let reporting = terminal("zsh", "zsh", r#","status":{"state":"working"}"#, 42);
        assert_eq!(turn_of(reporting, LATE, true), super::Turn::Building);
        // The coordinator owns later stages: an ended agent is expected there.
        let publishing = terminal("zsh", "zsh", "", 42);
        assert_eq!(turn_of(publishing, LATE, false), super::Turn::Building);
        // A shell running a child is busy, not bare.
        let mut busy = terminal("zsh", "make", "", 42);
        busy.argv = Some(vec!["zsh".into()]);
        assert_eq!(turn_of(busy, LATE, true), super::Turn::Building);
    }

    #[test]
    fn only_turn_zero_without_status_is_initial_unreported_evidence() {
        for (turn, status, expected) in [
            (0, "", true),
            (1, "", false),
            (0, r#", "status":{"state":"idle"}"#, false),
            (0, r#", "status":{"state":"working"}"#, false),
            (0, r#", "status":{"state":"unknown"}"#, false),
        ] {
            let mut snap = super::Snapshot::default();
            let reply = format!(
                r#"{{"state":"live","labels":{{"ticket":"ex-1"}},"created_ms":42,"turn":{turn}{status}}}"#
            );
            snap.terminals
                .insert("t1".into(), serde_json::from_str(&reply).unwrap());
            let builds = snap.live_build_turns();
            let evidence = builds["ex-1"].as_ref().unwrap();
            assert_eq!(
                evidence.initial_unreported_turn().is_some(),
                expected,
                "{reply}"
            );
        }
    }

    #[test]
    fn factory_inventory_keeps_one_primary_per_live_build_including_waits() {
        let mut snap = super::Snapshot::default();
        for (address, terminal) in [
            (
                "t1",
                r#"{"state":"live","labels":{"ticket":"ex-1,ex-2"},"status":{"state":"done"}}"#,
            ),
            (
                "t2",
                r#"{"state":"live","labels":{"ticket":"ex-1"},"status":{"state":"working"}}"#,
            ),
            (
                "t3",
                r#"{"state":"live","labels":{"ticket":"other-1"},"status":{"state":"blocked"}}"#,
            ),
            (
                "t4",
                r#"{"state":"live","labels":{"ticket":"ex-3","scratch":"1"}}"#,
            ),
            ("t5", r#"{"state":"finished","labels":{"ticket":"ex-4"}}"#),
            (
                "t6",
                r#"{"state":"live","labels":{"ticket":"ex-5","role":"issue-chat"}}"#,
            ),
            ("t7", r#"{"state":"live","labels":{"role":"coordinator"}}"#),
        ] {
            snap.terminals
                .insert(address.into(), serde_json::from_str(terminal).unwrap());
        }
        snap.self_builds.insert("ex-6".into(), "t7".into());
        assert_eq!(
            snap.live_build_ids(),
            ["ex-1".into(), "other-1".into(), "ex-6".into()].into()
        );
    }

    #[test]
    fn self_build_rule_excludes_non_claimed_ordinary_and_explicit_terminal_builds() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("tickets")).unwrap();
        std::fs::File::create(root.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = \"ex\"\n")
            .unwrap();
        for (id, status) in [
            ("ex-1", "open"),
            ("ex-2", "in_progress"),
            ("ex-3", "in_progress"),
        ] {
            std::fs::File::create(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(
                    format!("---\nid: {id}\ntitle: Test\ntype: task\nstatus: {status}\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-17\nclosed: null\nclose_reason: null\n---\n\nBody.\n").as_bytes(),
                )
                .unwrap();
        }
        // ex-1: open ticket with Author: coordinator -> must NOT count as building.
        std::fs::create_dir_all(root.join("builds/ex-1")).unwrap();
        std::fs::File::create(root.join("builds/ex-1/loop.md"))
            .unwrap()
            .write_all(b"# Loop: ex-1\n\n- Build name: b1\n- Tickets: ex-1\n- Worktree: /w\n- Branch: feat/1\n- Base SHA: 866e108\n- Coordinator: t2j6\n- Author: coordinator\n")
            .unwrap();
        // ex-2: ordinary worker loop (no Author: coordinator) -> must NOT count via coordinator.
        std::fs::create_dir_all(root.join("builds/ex-2")).unwrap();
        std::fs::File::create(root.join("builds/ex-2/loop.md"))
            .unwrap()
            .write_all(b"# Loop: ex-2\n\n- Build name: b2\n- Tickets: ex-2\n- Worktree: /w\n- Branch: feat/2\n- Base SHA: 866e108\n- Coordinator: t2j6\n- Model: m\n- Brief: /b\n- Report: /r\n- Fix rounds: 0\n- Terminal: t9\n")
            .unwrap();
        // ex-3: coordinator-authored loop + explicit ticket= terminal t5 -> explicit terminal wins.
        std::fs::create_dir_all(root.join("builds/ex-3")).unwrap();
        std::fs::File::create(root.join("builds/ex-3/loop.md"))
            .unwrap()
            .write_all(b"# Loop: ex-3\n\n- Build name: b3\n- Tickets: ex-3\n- Worktree: /w\n- Branch: feat/3\n- Base SHA: 866e108\n- Coordinator: t2j6\n- Author: coordinator\n")
            .unwrap();

        let repo = crate::Repository::load(root).unwrap();
        let mut snap = super::Snapshot::default();
        snap.terminals.insert(
            "t2j6".into(),
            serde_json::from_str(
                r#"{"address":"t2j6","state":"live","labels":{"role":"coordinator"}}"#,
            )
            .unwrap(),
        );
        snap.terminals.insert(
            "t5".into(),
            serde_json::from_str(
                r#"{"address":"t5","state":"live","labels":{"ticket":"ex-3"},"status":{"state":"working"}}"#,
            )
            .unwrap(),
        );
        snap.builds.push("ex-3".into());

        let terminals = snap.terminals_for(&repo);
        assert_eq!(terminals.get("ex-1"), None);
        assert_eq!(terminals.get("ex-2"), None);
        assert_eq!(
            terminals.get("ex-3"),
            Some(&super::Build {
                terminal: "t5".into(),
                turn: super::Turn::Building,
                gate: None,
                usage_limit: None,
            })
        );
        let live = snap.building_ids_for(&repo);
        assert!(!live.contains("ex-1"));
        assert!(!live.contains("ex-2"));
        assert!(live.contains("ex-3"));
    }

    #[test]
    fn self_build_resolves_loop_doc_in_main_checkout_from_worktree() {
        use std::io::Write;
        let base = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let main = base.path().join("main");
        let worktree = base.path().join("wt");
        std::fs::create_dir(&main).unwrap();
        let git = |cwd: &super::Path, args: &[&str]| {
            let out = Command::new("git")
                .current_dir(cwd)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
        };
        git(&main, &["init", "-q"]);
        git(&main, &["config", "user.email", "test@example.com"]);
        git(&main, &["config", "user.name", "Test"]);
        std::fs::create_dir_all(main.join("tickets")).unwrap();
        std::fs::File::create(main.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = \"ex\"\n")
            .unwrap();
        std::fs::File::create(main.join("tickets/ex-1.md"))
            .unwrap()
            .write_all(b"---\nid: ex-1\ntitle: Self build\ntype: task\nstatus: in_progress\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-17\nclosed: null\nclose_reason: null\n---\n\nBody.\n")
            .unwrap();
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "init"]);
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "wt",
                worktree.to_str().unwrap(),
            ],
        );
        // Loop doc lives in main checkout, not the linked worktree.
        std::fs::create_dir_all(main.join("builds/ex-1")).unwrap();
        std::fs::File::create(main.join("builds/ex-1/loop.md"))
            .unwrap()
            .write_all(b"# Loop: ex-1\n\n- Build name: wt\n- Tickets: ex-1\n- Worktree: /w\n- Branch: wt\n- Base SHA: 866e108\n- Coordinator: t2j6\n- Author: coordinator\n")
            .unwrap();

        let repo = crate::Repository::load(&worktree).unwrap();
        let mut snap = super::Snapshot::default();
        snap.terminals.insert(
            "t2j6".into(),
            serde_json::from_str(r#"{"address":"t2j6","state":"live","labels":{}}"#).unwrap(),
        );
        assert_eq!(
            snap.terminals_for(&repo).get("ex-1"),
            Some(&super::Build {
                terminal: "t2j6".into(),
                turn: super::Turn::Building,
                gate: None,
                usage_limit: None,
            })
        );
    }
}
