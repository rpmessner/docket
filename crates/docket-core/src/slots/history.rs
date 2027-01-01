//! The machine's wait history: one append-only file of JSON lines in docket's
//! user data folder (spec decisions 15 and 24). Lines are appended, never
//! rewritten. A line that does not parse, such as one cut short by a crash, is
//! skipped on read.
use super::{JobKind, Slot, Why};
pub mod summary;
use docket_platform::FileStamp;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::Duration,
};

/// The history file's name in the data folder.
pub const FILE: &str = "wait-history.jsonl";
/// The machine lock's name beside it.
pub const LOCK: &str = "wait-history.lock";

/// One job event, as a history line logs it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Startable,
    Waiting,
    Granted,
    Started,
    Freed,
    Lapsed,
    Left,
    Seen,
    /// An observation rather than a slot transition. Also carries grant notices
    /// so older readers keep these lines in journal-based grant IDs.
    Collision,
    Redeemed,
    Revoked,
    LaunchFailed,
    /// A stopped build will re-enter the finishing queue once its owner hold ends.
    OwnerPaused,
}

/// A route, coordinator-read, or pre-redemption launcher observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NoticeResult {
    Delivered,
    Refused,
    Failed,
    NotRouted,
    Uncertain,
    Read,
    LaunchAttempted,
    LaunchRefused,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantPolicy {
    /// A legacy finishing grant issued without the retired admission rules.
    LegacyFinish,
}

/// One history line. Each job transition carries the job kind and Go time it
/// ranked with, so a replay does not depend on Go marks deleted at close.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WaitLine {
    pub at: Timestamp,
    pub event: Event,
    /// The project's ticket prefix.
    pub project: String,
    pub ticket: String,
    pub job: JobKind,
    /// On a self-started finishing job, the last report round before it started (0 if none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_before_start: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot: Option<Slot>,
    /// Place in line, 1 first, when the job waits or is granted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<usize>,
    /// What decided a grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<Why>,
    /// The Go clock the job ranked with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub go_at: Option<Timestamp>,
    /// Saved Ready move for revalidating a grant or reconciling a pickup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<Timestamp>,
    /// A start seen with no grant.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ungranted: bool,
    /// The machine's total builds when a grant was made. Added after the first
    /// history lines, so older granted lines lack it and their minutes are
    /// unmeasured in the capacity report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_policy: Option<GrantPolicy>,
    /// The stopped turn on a fix grant, or turn zero on a launch's `started`
    /// line before it reports working. Older versions logged idle on `freed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_turn: Option<crate::herdr::BuildTurn>,
    /// A `started` line for the first working turn of an already logged launch.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub continued: bool,
    /// The three evidence fields below are boxed: they are on few lines, and a
    /// full replay holds every line in memory.
    /// Local collision evidence. Distinct from the persisted admission grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collision: Option<Box<super::collision::CollisionObservation>>,
    /// Last enforced wait reason for pickup. This is not admission evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collision_hold: Option<Box<super::collision::CollisionVerdict>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collision_roster: Option<Box<super::collision::RosterMark>>,
    /// Input pin and identity on an enforced grant or its launch facts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admission: Option<Box<super::admission::AdmissionGrant>>,
    /// Identity on a grant or launch fact without an admission pin, or on a notice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_id: Option<usize>,
    /// A grant-linked observation, not a slot transition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_notice: Option<NoticeResult>,
    /// A launcher's explanation, only on an accepted `launch_failed` line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_failure_reason: Option<String>,
    /// A withdrawn ask uses `freed` so older readers also stop offering it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub withdrawn: bool,
}

impl WaitLine {
    /// A line with only the fields every event carries.
    #[must_use]
    pub fn new(at: Timestamp, event: Event, project: &str, ticket: &str, job: JobKind) -> Self {
        Self {
            at,
            event,
            project: project.to_owned(),
            ticket: ticket.to_owned(),
            job,
            report_before_start: None,
            slot: None,
            place: None,
            why: None,
            go_at: None,
            scheduled_at: None,
            ungranted: false,
            total: None,
            grant_policy: None,
            terminal_turn: None,
            continued: false,
            collision: None,
            collision_hold: None,
            collision_roster: None,
            admission: None,
            grant_id: None,
            grant_notice: None,
            launch_failure_reason: None,
            withdrawn: false,
        }
    }

    pub(super) fn slot_id(&self, index: usize) -> Option<usize> {
        if !matches!(self.event, Event::Granted | Event::Redeemed) {
            return None;
        }
        self.admission
            .as_ref()
            .map(|pin| pin.id)
            .or(self.grant_id)
            // Older non-enforced grants had no stored ID.
            .or_else(|| (self.event == Event::Granted).then(|| index.saturating_add(1)))
    }
}

/// Unused grants since each project's last build start.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GrantLapses(BTreeMap<String, ProjectLapses>);

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct ProjectLapses {
    summary: LapseSummary,
    tickets: BTreeMap<String, LapseSummary>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct LapseSummary {
    pub count: usize,
    /// The last recorded refusal for this project or ticket in the same period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_failure_reason: Option<String>,
}

/// Short ticket reason, shared by the CLI and window.
#[must_use]
pub fn lapse_label(count: usize) -> String {
    let unit = if count == 1 { "time" } else { "times" };
    format!("Grant ran out unused · {count} {unit}")
}

impl GrantLapses {
    /// Read the journal in append order. A fresh start clears its whole
    /// project; a continued turn is not a second start.
    #[must_use]
    pub fn read<'a>(lines: impl IntoIterator<Item = &'a WaitLine>) -> Self {
        let mut lapses = Self::default();
        for line in lines {
            match line.event {
                Event::Started if !line.continued => {
                    lapses.0.remove(&line.project);
                }
                Event::Lapsed => {
                    let project = lapses.0.entry(line.project.clone()).or_default();
                    let ticket = project.tickets.entry(line.ticket.clone()).or_default();
                    for summary in [&mut project.summary, ticket] {
                        summary.count = summary.count.saturating_add(1);
                    }
                }
                Event::LaunchFailed if line.launch_failure_reason.is_some() => {
                    let project = lapses.0.entry(line.project.clone()).or_default();
                    let ticket = project.tickets.entry(line.ticket.clone()).or_default();
                    for summary in [&mut project.summary, ticket] {
                        summary
                            .launch_failure_reason
                            .clone_from(&line.launch_failure_reason);
                    }
                }
                Event::Startable
                | Event::Waiting
                | Event::Granted
                | Event::Started
                | Event::Freed
                | Event::OwnerPaused
                | Event::Left
                | Event::Seen
                | Event::Collision
                | Event::Redeemed
                | Event::Revoked
                | Event::LaunchFailed => {}
            }
        }
        lapses
    }

    /// Whether there are no unused grants to show.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.values().all(|project| project.summary.count == 0)
    }

    /// Unused grants for this project since its last start.
    #[must_use]
    pub fn project(&self, prefix: &str) -> Option<&LapseSummary> {
        let summary = &self.0.get(prefix)?.summary;
        (summary.count != 0).then_some(summary)
    }

    /// Unused grants for this ticket since its project's last start.
    #[must_use]
    pub fn ticket(&self, prefix: &str, id: &str) -> Option<&LapseSummary> {
        let summary = self.0.get(prefix)?.tickets.get(id)?;
        (summary.count != 0).then_some(summary)
    }
}

/// The history file and its machine lock, in one folder.
#[derive(Clone, Debug)]
pub struct History {
    dir: PathBuf,
}

/// A history revision that can safely key work derived from a cursor read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision {
    Missing,
    Present(FileStamp),
}

/// A window's derived read cursor for the append-only history. CLI reads use
/// [`History::read_replay`] and its checkpoint. Neither is a source of slot
/// state: the history file is.
#[derive(Debug, Default)]
pub struct Cursor {
    revision: Option<Revision>,
    complete_bytes: u64,
    complete_lines: usize,
    lines: Vec<WaitLine>,
}

impl Cursor {
    /// Return the same sequence as a fresh read, decoding only appended bytes
    /// for a growing file. Re-read a trailing unterminated line in case a
    /// writer was still appending it at the unlocked observation.
    /// # Errors
    /// Fails when the history exists but cannot be read.
    pub fn read(&mut self, history: &History) -> io::Result<&[WaitLine]> {
        let mut file = match fs::File::open(history.path()) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                *self = Self {
                    revision: Some(Revision::Missing),
                    ..Self::default()
                };
                return Ok(&self.lines);
            }
            result => result?,
        };
        let meta = file.metadata()?;
        let revision = FileStamp::of(&meta).map(Revision::Present);
        if revision.is_some() && self.revision == revision {
            return Ok(&self.lines);
        }
        let grew = matches!((revision, self.revision),
            (Some(Revision::Present(stamped)), Some(Revision::Present(old))) if stamped.grew_since(old));
        let (offset, keep) = if grew {
            (self.complete_bytes, self.complete_lines)
        } else {
            (0, 0)
        };
        if offset != 0 {
            file.seek(SeekFrom::Start(offset))?;
        }
        let length = meta
            .len()
            .checked_sub(offset)
            .ok_or_else(|| io::Error::other("invalid history length"))?;
        let mut text = String::new();
        if u64::try_from(file.take(length).read_to_string(&mut text)?) != Ok(length) {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "history changed during read",
            ));
        }
        let end = text.rfind('\n').map_or(0, |i| i.saturating_add(1));
        let (complete, tail) = text.split_at(end);
        let tail_bytes = u64::try_from(tail.len()).map_err(io::Error::other)?;
        self.lines.truncate(keep);
        self.lines
            .extend(complete.lines().flat_map(serde_json::from_str::<WaitLine>));
        self.complete_lines = self.lines.len();
        self.complete_bytes = meta.len().saturating_sub(tail_bytes);
        self.lines
            .extend(tail.lines().flat_map(serde_json::from_str::<WaitLine>));
        self.revision = revision;
        Ok(&self.lines)
    }

    /// Read and identify the observed revision, if the host provides an identity.
    /// # Errors
    /// Fails on the same reads as [`Self::read`].
    pub fn read_versioned(
        &mut self,
        history: &History,
    ) -> io::Result<(Option<Revision>, &[WaitLine])> {
        self.read(history)?;
        Ok((self.revision, &self.lines))
    }
}

/// Held while a reader reads, ranks and appends. Dropping it releases the lock.
#[derive(Debug)]
pub struct MachineLock {
    _file: fs::File,
}

impl History {
    /// The history in `dir`, normally `docket_platform::data_dir()`.
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_owned(),
        }
    }

    #[must_use]
    pub fn path(&self) -> PathBuf {
        self.dir.join(FILE)
    }

    /// Take the machine lock, waiting up to `wait` for another reader.
    /// # Errors
    /// Fails when the folder cannot be made, the lock cannot be opened, or
    /// another reader holds it past `wait`.
    pub fn lock(&self, wait: Duration) -> io::Result<MachineLock> {
        fs::create_dir_all(&self.dir)?;
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.dir.join(LOCK))?;
        crate::capacity::lock_within(&file, wait).map_err(|error| {
            if error
                .get_ref()
                .and_then(|inner| inner.downcast_ref::<fs::TryLockError>())
                .is_some()
            {
                io::Error::other("another docket process held the slot lock too long")
            } else {
                error
            }
        })?;
        Ok(MachineLock { _file: file })
    }

    /// Every line that parses, in file order. A missing file is an empty history.
    /// # Errors
    /// Fails when the file exists but cannot be read.
    pub fn read(&self) -> io::Result<Vec<WaitLine>> {
        let text = match fs::read_to_string(self.path()) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            result => result?,
        };
        Ok(text
            .lines()
            .flat_map(serde_json::from_str::<WaitLine>)
            .collect())
    }

    /// What a replay needs of [`Self::read`]: the same lines in the same
    /// order, with collision payloads no replay can read cut down, parsing only
    /// what was appended since the last read (see [`summary`]). Use this for
    /// ranking and reporting; use [`Self::read`] when the exact lines matter.
    /// # Errors
    /// Fails when the file exists but cannot be read.
    pub fn read_replay(&self) -> io::Result<Vec<WaitLine>> {
        summary::read(&self.dir, &self.path(), summary::REWRITE_AFTER)
    }

    /// The same replay read without creating or updating the derived checkpoint.
    /// # Errors
    /// Fails when the history exists but cannot be read.
    pub fn read_replay_passive(&self) -> io::Result<Vec<WaitLine>> {
        summary::read_passive(&self.dir, &self.path())
    }

    /// Record one observation on a journaled grant, even if no longer live.
    /// Returns `None` for an unknown grant without appending or ranking.
    /// # Errors
    /// Fails if the machine lock, journal read or append fails.
    pub fn record_grant_notice(
        &self,
        grant_id: usize,
        result: NoticeResult,
        wait: Duration,
    ) -> io::Result<Option<Timestamp>> {
        let _lock = self.lock(wait)?;
        let known = self
            .read_replay_passive()?
            .iter()
            .enumerate()
            .any(|(index, line)| {
                line.event == Event::Granted && line.slot_id(index) == Some(grant_id)
            });
        if !known {
            return Ok(None);
        }
        let at = Timestamp::now();
        // Like a roster observation, leave the ticket blank: an older reader
        // counts the line but must not clear a ticket's collision hold.
        let mut line = WaitLine::new(at, Event::Collision, "", "", JobKind::New);
        line.grant_id = Some(grant_id);
        line.grant_notice = Some(result);
        self.append(&[line])?;
        Ok(Some(at))
    }

    /// Append `lines` in one write. A previous write cut short keeps its own
    /// line: a missing final newline is written first.
    /// # Errors
    /// Fails when the file cannot be opened, written or synced.
    pub fn append(&self, lines: &[WaitLine]) -> io::Result<()> {
        if lines.is_empty() {
            return Ok(());
        }
        fs::create_dir_all(&self.dir)?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(self.path())?;
        let mut text = String::new();
        if !ends_in_newline(&mut file)? {
            text.push('\n');
        }
        for line in lines {
            text.push_str(&serde_json::to_string(line).map_err(io::Error::other)?);
            text.push('\n');
        }
        file.write_all(text.as_bytes())?;
        file.sync_data()
    }

    /// Append a successful rank's evidence while still holding the machine
    /// lock. If a row or day exceeds its budget, leave a gap rather than a
    /// partial snapshot. This best-effort stream is never read to grant slots.
    /// # Errors
    /// Fails if the evidence file cannot be created or appended.
    pub fn append_capacity(
        &self,
        _lock: &MachineLock,
        snapshot: &super::snapshot::Snapshot,
    ) -> io::Result<()> {
        super::capacity_journal::append(&self.dir, snapshot)
    }
}

/// True for an empty file or one whose last byte is a newline.
fn ends_in_newline(file: &mut fs::File) -> io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(true);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0_u8; 1];
    file.read_exact(&mut last)?;
    Ok(last == *b"\n")
}

#[cfg(test)]
mod lapse_tests {
    use super::*;

    #[test]
    fn grants_that_lapsed_since_each_projects_last_start() {
        let line = |event, project, ticket| {
            WaitLine::new(Timestamp::UNIX_EPOCH, event, project, ticket, JobKind::New)
        };
        let lines = [
            line(Event::Lapsed, "harbor", "harbor-1"),
            line(Event::Lapsed, "quay", "quay-1"),
            line(Event::Started, "harbor", "harbor-2"),
            line(Event::Granted, "kiln", "kiln-1"),
            line(Event::Lapsed, "harbor", "harbor-1"),
            line(Event::Seen, "harbor", "harbor-1"),
            line(Event::Lapsed, "harbor", "harbor-1"),
            line(Event::Started, "kiln", "kiln-1"),
            line(Event::Lapsed, "harbor", "harbor-3"),
            line(Event::OwnerPaused, "harbor", "harbor-2"),
            WaitLine {
                continued: true,
                ..line(Event::Started, "harbor", "harbor-2")
            },
        ];
        let lapses = GrantLapses::read(&lines);
        assert_eq!(lapses.project("harbor").expect("Harbor stall").count, 3);
        assert_eq!(
            lapses
                .ticket("harbor", "harbor-1")
                .expect("two lapses")
                .count,
            2
        );
        assert_eq!(
            lapses
                .ticket("harbor", "harbor-3")
                .expect("one lapse")
                .count,
            1
        );
        assert_eq!(lapses.project("quay").expect("Quay stall").count, 1);
        assert_eq!(lapses.project("kiln"), None);
    }
}
