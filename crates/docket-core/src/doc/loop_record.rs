use crate::{
    RepositoryError, codec,
    repository::{invalid, io},
    valid_id,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    io::Read as _,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[cfg(test)]
mod tests;

#[derive(Debug, Serialize)]
struct Entry {
    date: String,
    text: String,
}

#[derive(Debug, Serialize)]
struct Takeover {
    at: String,
    coordinator: String,
}

/// One `- Stage log: {json}` line. Stage lines carry `from`, `to`, `graph`;
/// event lines carry `event` and `stage` instead. Keys this reader does not
/// name stay in `raw`, the line's JSON as written, so the writer can add fields
/// without a change here.
#[derive(Debug, Deserialize, Serialize)]
struct StageEntry {
    at: String,
    kind: String,
    from: Option<String>,
    to: Option<String>,
    graph: Option<String>,
    reason: Option<String>,
    evidence: Option<String>,
    foreman: Option<String>,
    #[serde(skip_serializing)]
    event: Option<String>,
    #[serde(skip_serializing)]
    check: Option<String>,
    #[serde(skip_serializing)]
    head: Option<String>,
    #[serde(skip_serializing)]
    result: Option<String>,
    #[serde(skip_deserializing)]
    raw: String,
}

#[derive(Debug, Serialize)]
struct Unknown {
    line: usize,
    text: String,
}

/// A stage move as recorded, independent of live terminal status.
#[derive(Debug)]
pub struct StageMove<'a> {
    pub destination: &'a str,
    pub origin: Option<&'a str>,
    pub off_graph: bool,
}

/// A snapshot of the loop file, not the live status of a terminal.
#[derive(Debug, Default, Serialize)]
pub struct LoopRecord {
    ticket: String,
    tickets: Vec<String>,
    build_name: Option<String>,
    worktree: Option<String>,
    branch: Option<String>,
    base_sha: Option<String>,
    coordinator: Option<String>,
    author: Option<String>,
    takeover: Option<Takeover>,
    model: Option<String>,
    brief: Option<String>,
    report: Option<String>,
    fix_rounds: Option<u64>,
    #[serde(skip)]
    stage_log_before_round: usize,
    #[serde(skip)]
    saved_at: Option<jiff::Timestamp>,
    round: Option<u64>,
    round_head: Option<String>,
    previous_terminal: Option<String>,
    launch: Option<String>,
    terminal: Option<String>,
    #[serde(skip)]
    abandonment_terminal: Option<String>,
    retiring_design_tip: Option<String>,
    design: Vec<String>,
    startup: Vec<String>,
    held: Vec<String>,
    check_launch: Vec<String>,
    state: Option<&'static str>,
    entries: Vec<Entry>,
    stage_log: Vec<StageEntry>,
    unknown: Vec<Unknown>,
}

/// Append a `Taken over` line to a build loop in the main checkout. Refuses a
/// missing, invalid or already taken-over loop, so the newest record decides.
/// # Errors
/// Returns a path-specific error when the loop cannot take the line.
pub fn take_over(main: &Path, ticket: &str, coordinator: &str) -> Result<(), RepositoryError> {
    let at = jiff::Timestamp::now();
    let record = read_loop_in(main, ticket)?;
    let path = main.join("builds").join(ticket).join("loop.md");
    if record.takeover_coordinator().is_some() {
        return Err(invalid(&path, "loop is already taken over"));
    }
    if !terminal_address(coordinator) {
        return Err(invalid(&path, "invalid coordinator terminal"));
    }
    let mut text = fs::read_to_string(&path).map_err(|e| io(&path, e))?;
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let line = format!("- Taken over: {at} by coordinator {coordinator}\n");
    text.push_str(&line);
    let mut temp =
        tempfile::NamedTempFile::new_in(path.parent().unwrap_or(main)).map_err(|e| io(&path, e))?;
    std::io::Write::write_all(&mut temp, text.as_bytes()).map_err(|e| io(&path, e))?;
    temp.as_file().sync_all().map_err(|e| io(&path, e))?;
    temp.persist(&path).map_err(|e| io(&path, e.error))?;
    Ok(())
}

/// Read the main checkout's build loop without modifying it.
/// # Errors
/// Returns a path-specific error for missing, unreadable or malformed records.
pub fn read_loop(cwd: &Path, ticket: &str) -> Result<LoopRecord, RepositoryError> {
    let path = super::build_path(cwd, "loop", ticket, false)?;
    read_loop_at(&path, ticket)
}

/// Read a ticket's build loop from an already resolved main checkout.
/// # Errors
/// Returns a path-specific error for missing, unreadable or malformed records.
pub fn read_loop_in(main: &Path, ticket: &str) -> Result<LoopRecord, RepositoryError> {
    if !valid_id(ticket) {
        return Err(invalid(main, "invalid ticket id"));
    }
    read_loop_at(&main.join("builds").join(ticket).join("loop.md"), ticket)
}

fn read_loop_at(path: &Path, ticket: &str) -> Result<LoopRecord, RepositoryError> {
    if !path.symlink_metadata().map_err(|e| io(path, e))?.is_file()
        || path.canonicalize().map_err(|e| io(path, e))? != path
    {
        return Err(invalid(
            path,
            "expected a regular loop file without symlinks",
        ));
    }
    let mut file = fs::File::open(path).map_err(|e| io(path, e))?;
    let saved_at = match file.metadata().and_then(|meta| meta.modified()) {
        Ok(time) => timestamp(time),
        Err(_) => None,
    };
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(|e| io(path, e))?;
    let mut record = parse(ticket, &text).map_err(|reason| invalid(path, reason))?;
    record.saved_at = saved_at;
    record.expand_paths(docket_platform::expand_home);
    Ok(record)
}

fn parse(ticket: &str, text: &str) -> Result<LoopRecord, String> {
    let mut lines = text.lines().enumerate();
    let title = lines
        .next()
        .and_then(|(_, line)| line.strip_prefix("# Loop: "))
        .ok_or("missing # Loop: header")?;
    let mut record = LoopRecord {
        ticket: ticket.into(),
        ..LoopRecord::default()
    };
    // Historical free-form journals have no single set of launcher fields.
    let first = lines
        .clone()
        .map(|(_, line)| line)
        .find(|line| !line.trim().is_empty())
        .ok_or("empty loop")?;
    let legacy = first.starts_with("- Build: ");
    let journal = if let Some(date) = title.strip_prefix("swarm ") {
        codec::date(date.into(), "swarm date").map_err(|e| e.to_string())?;
        record.state = Some("coordinator");
        true
    } else if title == ticket {
        legacy
            && first.contains(", worktree ")
            && text
                .lines()
                .any(|line| line.starts_with("- Brief/report: "))
    } else if title == format!("{ticket} (factory blueprint pilot)") {
        true
    } else {
        return Err(format!("expected # Loop: {ticket}"));
    };
    for (index, line) in lines {
        if line.trim().is_empty() {
            continue;
        }
        let number = index.saturating_add(1);
        // A bad stage line stays visible under `unknown` with its number; it does
        // not fail the record, which coordinator routing reads as "no build".
        if let Some(json) = line.strip_prefix("- Stage log:") {
            match stage_entry(json.trim()) {
                Ok(entry) => record.stage_log.push(entry),
                Err(_) => record.unknown.push(Unknown {
                    line: number,
                    text: line.into(),
                }),
            }
            continue;
        }
        if !record
            .consume(line, journal, legacy)
            .map_err(|e| format!("line {number}: {e}"))?
        {
            record.unknown.push(Unknown {
                line: number,
                text: line.into(),
            });
        }
    }
    if !journal {
        record.validate(legacy)?;
        record.abandonment_terminal = abandonment_terminal(text).map(str::to_owned);
    }
    Ok(record)
}

fn timestamp(time: SystemTime) -> Option<jiff::Timestamp> {
    let Ok(at) = jiff::Timestamp::try_from(time) else {
        return None;
    };
    Some(at)
}

fn takeover(value: &str) -> Result<Takeover, String> {
    let (at, coordinator) = value
        .split_once(" by coordinator ")
        .ok_or("expected Taken over: <time> by coordinator <terminal>")?;
    at.parse::<jiff::Timestamp>()
        .map_err(|e| format!("invalid Taken over time: {e}"))?;
    if !terminal_address(coordinator) {
        return Err(format!("invalid terminal address: {coordinator}"));
    }
    Ok(Takeover {
        at: at.into(),
        coordinator: coordinator.into(),
    })
}

fn stage_entry(json: &str) -> Result<StageEntry, String> {
    let mut entry: StageEntry =
        serde_json::from_str(json).map_err(|e| format!("invalid Stage log: {e}"))?;
    entry
        .at
        .parse::<jiff::Timestamp>()
        .map_err(|e| format!("invalid Stage log time: {e}"))?;
    entry.raw = json.into();
    Ok(entry)
}

fn terminal_address(token: &str) -> bool {
    token.strip_prefix('t').is_some_and(|id| {
        !id.is_empty()
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

fn abandonment_terminal(text: &str) -> Option<&str> {
    // Dispatch appends a new terminal after a restart and leaves the old one
    // in the loop. A new round preserves old restart notes before Round HEAD.
    for line in text.lines().rev() {
        if line.starts_with("- Restart: ") || line.starts_with("- Round HEAD: ") {
            break;
        }
        if let Some(raw) = line
            .strip_prefix("- Terminal: ")
            .or_else(|| line.strip_prefix("- Restart terminal: "))
        {
            return raw
                .split_whitespace()
                .next()
                .filter(|s| terminal_address(s));
        }
    }
    None
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildIdentity {
    pub(crate) brief: String,
    pub(crate) terminal: String,
}

impl LoopRecord {
    pub(crate) fn abandonment_build(&self, main: &Path, ticket: &str) -> Option<BuildIdentity> {
        let brief = self.brief.as_deref()?;
        let path = Path::new(brief);
        if self.abandoned()
            || path.parent()? != main.join("builds").join(ticket)
            || super::parse_name(path.file_name()?.to_str()?)?.0 != "brief"
        {
            return None;
        }
        Some(BuildIdentity {
            brief: brief.into(),
            terminal: self.abandonment_terminal.as_deref()?.into(),
        })
    }

    fn expand_paths(&mut self, expand_home: impl Fn(PathBuf) -> PathBuf) {
        for value in [&mut self.worktree, &mut self.brief, &mut self.report]
            .into_iter()
            .flatten()
            .filter(|value| value.as_str() == "~" || value.starts_with("~/"))
        {
            let expanded = expand_home(PathBuf::from(value.as_str()));
            if expanded.is_absolute()
                && let Ok(expanded) = expanded.into_os_string().into_string()
            {
                *value = expanded;
            }
        }
    }

    /// Retired without a pull request: an abandonment has nothing left to stop.
    #[must_use]
    pub fn abandoned(&self) -> bool {
        self.stage_log
            .iter()
            .rev()
            .find(|entry| entry.to.is_some())
            .is_some_and(|entry| {
                // Dispatch's unchanged retire writes this after removing the worktree and branch.
                entry.to.as_deref() == Some("end")
                    && entry.reason.as_deref() == Some("retired without a pull request")
                    && entry
                        .evidence
                        .as_deref()
                        .is_some_and(|evidence| evidence.starts_with("retire --"))
            })
    }

    /// The checked-out work named by the launcher, excluding detached journals.
    pub(crate) fn build_checkout(&self) -> Option<(&Path, &str, &str)> {
        Some((
            Path::new(self.worktree.as_deref()?),
            self.branch.as_deref()?,
            self.base_sha.as_deref()?,
        ))
    }

    /// Dispatch records design retirement intent before it removes the checkout.
    /// Neither marker proves the build is gone; the collision reader checks that separately.
    pub(crate) fn retiring(&self) -> bool {
        self.retiring_design_tip
            .as_deref()
            .is_some_and(crate::pull::valid_head)
            || self.retired()
    }

    /// The last stage move is dispatch's retire (kept or abandoned): that build is over,
    /// and only a later stage move starts another.
    #[must_use]
    pub fn retired(&self) -> bool {
        self.stage_log
            .iter()
            .rfind(|entry| entry.kind == "stage")
            .is_some_and(|entry| {
                entry.to.as_deref() == Some("end")
                    && entry
                        .evidence
                        .as_deref()
                        .and_then(|evidence| evidence.split_ascii_whitespace().next())
                        == Some("retire")
            })
    }

    /// Dispatch's most recent first-build preparation, not a round or repin.
    pub(crate) fn prepared_at(&self) -> Option<jiff::Timestamp> {
        let entry = self.stage_log.iter().rfind(|entry| {
            entry.kind == "stage"
                && entry.from.as_deref() == Some("select")
                && entry.to.as_deref() == Some("prepare")
                && entry.graph.as_deref() == Some("allowed")
        })?;
        entry.at.parse().into_iter().next()
    }

    /// The destination and off-graph flag of the last stage move. Events do not move a build.
    #[must_use]
    pub fn current_stage(&self) -> Option<(&str, bool)> {
        let stage = self.last_stage_move()?;
        Some((stage.destination, stage.off_graph))
    }

    /// The last stage move in file order, ignoring events.
    #[must_use]
    pub fn last_stage_move(&self) -> Option<StageMove<'_>> {
        let entry = self.stage_log.iter().rfind(|entry| entry.kind == "stage")?;
        Some(StageMove {
            destination: entry.to.as_deref()?,
            origin: entry.from.as_deref(),
            off_graph: entry.graph.as_deref() == Some("off-graph"),
        })
    }

    pub(crate) fn launcher(&self, ticket: &str, terminal: &str, cwd: &Path) -> Option<&str> {
        (self.terminal.as_deref() == Some(terminal)
            && self.worktree.as_deref().map(Path::new) == Some(cwd)
            && self.tickets.iter().any(|id| id == ticket))
        .then_some(self.coordinator.as_deref())?
    }

    pub(crate) fn terminal(&self) -> Option<&str> {
        self.terminal.as_deref()
    }

    /// The ticket IDs recorded as part of this build, primary first.
    #[must_use]
    pub fn tickets(&self) -> &[String] {
        &self.tickets
    }

    /// The terminal recorded since the most recent round or restart.
    #[must_use]
    pub fn current_build_terminal(&self) -> Option<&str> {
        self.abandonment_terminal.as_deref()
    }

    #[must_use]
    pub const fn round(&self) -> Option<u64> {
        self.round
    }

    fn stage_time(entries: &[StageEntry]) -> Option<jiff::Timestamp> {
        let line = entries
            .iter()
            .rfind(|line| line.kind == "stage" && line.to.is_some())?;
        let Ok(at) = line.at.parse() else {
            return None;
        };
        Some(at)
    }

    /// The latest recorded stage entry, even if it is from a preceding round.
    #[must_use]
    pub fn stage_at(&self) -> Option<jiff::Timestamp> {
        Self::stage_time(&self.stage_log)
    }

    /// Dispatch appends the new fix counter after the preceding round's log.
    /// Only subsequent stage entries can date a stage in that fix round.
    #[must_use]
    pub fn stage_in_round_at(&self) -> Option<jiff::Timestamp> {
        if self.round.is_some_and(|round| round > 1) {
            Self::stage_time(self.stage_log.get(self.stage_log_before_round..)?)
        } else {
            self.stage_at()
        }
    }

    /// The loop snapshot's saved time, usable only after observing a round change.
    #[must_use]
    pub const fn saved_at(&self) -> Option<jiff::Timestamp> {
        self.saved_at
    }

    /// Dispatch writes a new numbered brief when starting a fix round.
    #[must_use]
    pub fn round_brief_at(&self, main: &Path) -> Option<jiff::Timestamp> {
        if self.round.is_none_or(|round| round <= 1) {
            return None;
        }
        let path = Path::new(self.brief.as_deref()?);
        let (kind, round) = super::parse_name(path.file_name()?.to_str()?)?;
        (kind == "brief" && round > 1).then_some(())?;
        timestamp(self.document_stamp(main, path)?)
    }

    fn document_stamp(&self, main: &Path, path: &Path) -> Option<SystemTime> {
        if path.parent()? != main.join("builds").join(&self.ticket) {
            return None;
        }
        let Ok(canonical) = path.canonicalize() else {
            return None;
        };
        if canonical != path {
            return None;
        }
        let Ok(meta) = path.metadata() else {
            return None;
        };
        if !meta.is_file() {
            return None;
        }
        let Ok(modified) = meta.modified() else {
            return None;
        };
        Some(modified)
    }

    /// The newest gate start that has no subsequent pass or fail for its head.
    #[must_use]
    pub fn pending_gate_at(&self) -> Option<jiff::Timestamp> {
        if self.retired() {
            return None;
        }
        let mut finished = BTreeSet::new();
        for line in self.stage_log.iter().rev() {
            let Some(head) = line
                .head
                .as_deref()
                .filter(|head| crate::pull::valid_head(head))
            else {
                continue;
            };
            if line.check.as_deref() != Some("gate") {
                continue;
            }
            match line.kind.as_str() {
                "check" if matches!(line.result.as_deref(), Some("pass" | "fail")) => {
                    finished.insert(head);
                }
                "event"
                    if line.event.as_deref() == Some("check-start") && !finished.contains(head) =>
                {
                    return line.at.parse().into_iter().next();
                }
                _ => {}
            }
        }
        None
    }

    /// The latest saved timestamp, including events that do not move the stage.
    #[must_use]
    pub fn last_activity_at(&self) -> Option<jiff::Timestamp> {
        self.stage_log
            .iter()
            .map(|line| line.at.as_str())
            .chain(self.takeover.iter().map(|line| line.at.as_str()))
            .filter_map(|at| at.parse().into_iter().next())
            .max()
    }

    /// Dispatch records the claim as its entry into `select`.
    #[must_use]
    pub fn claimed_at(&self) -> Option<jiff::Timestamp> {
        self.stage_log
            .iter()
            .rfind(|line| line.kind == "stage" && line.to.as_deref() == Some("select"))?
            .at
            .parse()
            .into_iter()
            .next()
    }

    /// Filing time of a current numbered report in this ticket's build directory.
    /// Dispatch already compares the saved brief and report file stamps to
    /// distinguish a report from a previous launch using the same folder.
    #[must_use]
    pub fn report_at(&self, main: &Path) -> Option<jiff::Timestamp> {
        let stamp = |value: Option<&str>, kind: &str| {
            let path = Path::new(value?);
            let (record_kind, _) = super::parse_name(path.file_name()?.to_str()?)?;
            (record_kind == kind).then_some(())?;
            self.document_stamp(main, path)
        };
        let report = stamp(self.report.as_deref(), "report")?;
        let brief = stamp(self.brief.as_deref(), "brief")?;
        (report > brief)
            .then(|| jiff::Timestamp::try_from(report).into_iter().next())
            .flatten()
    }

    pub(crate) fn self_build_coordinator(&self) -> Option<&str> {
        (self.author.as_deref() == Some("coordinator")).then_some(self.coordinator.as_deref())?
    }

    /// The coordinator that took over this ticket after its build, if recorded.
    pub(crate) fn takeover_coordinator(&self) -> Option<&str> {
        self.takeover.as_ref().map(|t| t.coordinator.as_str())
    }

    fn consume(&mut self, line: &str, journal: bool, legacy: bool) -> Result<bool, String> {
        let Some(body) = line.strip_prefix("- ") else {
            return Ok(false);
        };
        let (first, rest) = body.split_once(' ').unwrap_or((body, ""));
        if first
            .split_once('-')
            .is_some_and(|(year, _)| year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()))
        {
            let date = codec::date(first.into(), "entry date").map_err(|e| e.to_string())?;
            if rest.trim().is_empty() {
                return Err("missing entry text".into());
            }
            self.entries.push(Entry {
                date,
                text: rest.into(),
            });
            return Ok(true);
        }
        if journal {
            return Ok(false);
        }
        let Some((key, raw)) = body.split_once(':') else {
            return Ok(false);
        };
        let value = raw.trim();
        if key == "Taken over" {
            if self.takeover.is_some() {
                return Err("duplicate Taken over".into());
            }
            self.takeover = Some(takeover(value)?);
            return Ok(true);
        }
        let slot = match key {
            "Build name" | "Build" => &mut self.build_name,
            "Worktree" => &mut self.worktree,
            "Branch" => &mut self.branch,
            "Base SHA" | "Base" => &mut self.base_sha,
            "Coordinator" => &mut self.coordinator,
            "Author" => &mut self.author,
            "Model" => &mut self.model,
            "Brief" => &mut self.brief,
            "Report" => &mut self.report,
            "Round HEAD" => &mut self.round_head,
            "Previous terminal" => &mut self.previous_terminal,
            "Launch" => &mut self.launch,
            "Terminal" => &mut self.terminal,
            "Retiring design tip" => &mut self.retiring_design_tip,
            "Tickets" | "Ticket" => {
                if !self.tickets.is_empty() || value.is_empty() {
                    return Err("duplicate or empty Tickets".into());
                }
                self.tickets = value
                    .split_whitespace()
                    .map(|id| if legacy { id.trim_end_matches(',') } else { id })
                    .map(String::from)
                    .collect();
                return Ok(true);
            }
            "Fix rounds" => {
                if self.fix_rounds.is_some() {
                    return Err("duplicate Fix rounds".into());
                }
                let count = if legacy && value.ends_with(')') {
                    value.split_once(" (").map_or(value, |(n, _)| n)
                } else {
                    value
                };
                let fixes = count
                    .parse::<u64>()
                    .map_err(|e| format!("invalid Fix rounds: {e}"))?;
                self.fix_rounds = Some(fixes);
                self.stage_log_before_round = self.stage_log.len();
                self.round = Some(fixes.checked_add(1).ok_or("round overflow")?);
                return Ok(true);
            }
            "Design" => {
                self.design.push(value.into());
                return Ok(true);
            }
            "Startup" => {
                self.startup.push(value.into());
                return Ok(true);
            }
            "Held" => {
                self.held.push(value.into());
                return Ok(true);
            }
            "Check launch" => {
                self.check_launch.push(value.into());
                return Ok(true);
            }
            _ => return Ok(false),
        };
        if slot.is_some() || value.is_empty() {
            return Err(format!("duplicate or empty {key}"));
        }
        *slot = Some(value.into());
        Ok(true)
    }

    fn validate(&mut self, legacy: bool) -> Result<(), String> {
        for (key, field) in [
            ("Build name", &self.build_name),
            ("Worktree", &self.worktree),
            ("Branch", &self.branch),
            ("Base SHA", &self.base_sha),
            ("Coordinator", &self.coordinator),
        ] {
            if field.is_none() {
                return Err(format!("missing {key}"));
            }
        }
        if legacy && self.tickets.is_empty() {
            self.tickets.push(self.ticket.clone());
        }
        if self.tickets.first() != Some(&self.ticket) || !self.tickets.iter().all(|id| valid_id(id))
        {
            return Err(format!("expected Tickets starting with {}", self.ticket));
        }
        for address in [
            &mut self.terminal,
            &mut self.previous_terminal,
            &mut self.coordinator,
        ]
        .into_iter()
        .flatten()
        {
            let token = address
                .split_whitespace()
                .next()
                .ok_or("missing terminal address")?;
            if !token.strip_prefix('t').is_some_and(|id| {
                !id.is_empty()
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            }) {
                return Err(format!("invalid terminal address: {token}"));
            }
            *address = token.into();
        }
        let launched = self.launch.is_some() || self.terminal.is_some();
        if let Some(author) = &self.author {
            if author != "coordinator" || launched {
                return Err("expected coordinator author without a launch or terminal".into());
            }
            self.state = Some("coordinator");
        } else {
            if self.model.is_none()
                || self.brief.is_none()
                || self.report.is_none()
                || self.fix_rounds.is_none()
            {
                return Err("missing Model, Brief, Report or Fix rounds".into());
            }
            self.state = Some(match (self.round_head.is_some(), launched) {
                (false, false) => "prepared",
                (false, true) => "launched",
                (true, false) => "round prepared",
                (true, true) => "round launched",
            });
        }
        Ok(())
    }
}
