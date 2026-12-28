//! Settings transport and its local checkpoint. Git holds only validated project snapshots.
//! Local versions (including unanswered choices) are durable before a push; the prepared
//! commit's ancestry tells the next attempt whether an interrupted push actually reached Git.
use super::{Document, Error, FORMAT, Reading, Store, VersionFile, read_json, write_json};
use git::{Failure, Git};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

mod git;
mod local;
mod machine;
mod merge;

use machine::{Effect, Event, State, step};
pub use merge::Disagreement;
use merge::Disputes;

#[derive(Clone, Copy, Debug)]
pub enum Choice {
    First,
    Second,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum SyncStatus {
    LocalOnly,
    NoRepository,
    Pending,
    Offline,
    SyncFailed,
    Synced,
    Disagree {
        version: u32,
        settings: Vec<Disagreement>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    remote: String,
    machine: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Checkpoint {
    base: Option<String>,
    prepared: Option<String>,
    #[serde(default)]
    disputes: Disputes,
    #[serde(default)]
    origins: std::collections::BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Point {
    version: u32,
    checkpoint: Checkpoint,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    format: u32,
    document: Document,
    machine: String,
    #[serde(default)]
    disputes: Disputes,
    #[serde(default)]
    origins: std::collections::BTreeMap<String, String>,
}

impl Snapshot {
    fn of(mut document: Document, machine: &str, checkpoint: &Checkpoint) -> Self {
        // These paths come from the machine's type when it moves, not from shared edits.
        document.protected_paths = None;
        Self {
            format: FORMAT,
            document,
            machine: machine.to_owned(),
            disputes: checkpoint.disputes.clone(),
            origins: checkpoint.origins.clone(),
        }
    }

    fn same_settings(&self, other: &Self) -> bool {
        self.document == other.document && self.disputes == other.disputes
    }
}

impl SyncStatus {
    const fn state(&self) -> State {
        match self {
            Self::LocalOnly => State::LocalOnly,
            Self::NoRepository => State::NoRepository,
            Self::Pending => State::Pending,
            Self::Offline => State::Offline,
            Self::SyncFailed => State::Failed,
            Self::Synced => State::Synced,
            Self::Disagree { .. } => State::Disagree,
        }
    }

    fn observe(&self, event: Event, version: u32, checkpoint: &Checkpoint) -> Self {
        match step(self.state(), event).map(|next| next.to) {
            Ok(State::LocalOnly) => Self::LocalOnly,
            Ok(State::NoRepository) => Self::NoRepository,
            Ok(State::Pending) => Self::Pending,
            Ok(State::Offline) => Self::Offline,
            Ok(State::Synced) => Self::Synced,
            Ok(State::Disagree) => Self::Disagree {
                version,
                settings: checkpoint
                    .disputes
                    .iter()
                    .filter_map(|(key, dispute)| Disagreement::of(key, dispute))
                    .collect(),
            },
            Ok(State::Failed) | Err(_) => Self::SyncFailed,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    version: u32,
    status: SyncStatus,
}

impl Store {
    /// Turn on transport only for an unambiguous entry in the shared project registry.
    #[must_use]
    pub fn for_checkout(mut self, main: &Path, registry: &Path) -> Self {
        self.shared = crate::config::shared_settings_project(main, registry, &self.project);
        self
    }

    /// Record the owner-supplied private repository and a display label for this machine.
    /// # Errors
    /// Refuses URL helpers, credentials in the URL, and changing the identity of an existing cache.
    pub fn configure_sync(&self, remote: &str, machine: &str) -> Result<(), Error> {
        let absolute = Path::new(remote).is_absolute();
        let url = remote.strip_prefix("https://").is_some_and(|rest| {
            rest.split('/')
                .next()
                .is_some_and(|host| !host.is_empty() && !host.contains('@'))
        }) || remote.strip_prefix("ssh://").is_some_and(|rest| {
            rest.split('/')
                .next()
                .is_some_and(|host| !host.is_empty() && !host.contains(':'))
        });
        if !(url || absolute) || remote.chars().any(char::is_control) {
            return Err(Error::Invalid("Use the URL of your private Git repository (ssh:// or https://, without credentials).".into()));
        }
        if !machine_ok(machine) {
            return Err(Error::Invalid(
                "Use a machine label of 1–32 letters, numbers, spaces, underscores or hyphens."
                    .into(),
            ));
        }
        let _lock = self.lock_sync_home()?;
        if let Some(old) = self.sync_config()? {
            return if old.remote == remote && old.machine == machine {
                Ok(())
            } else {
                Err(Error::Invalid(
                    "This machine already has a settings repository and label.".into(),
                ))
            };
        }
        write_json(
            &self.sync_home.join("connection.json"),
            &Config {
                remote: remote.into(),
                machine: machine.into(),
            },
            false,
        )?;
        Ok(())
    }

    fn sync_config(&self) -> io::Result<Option<Config>> {
        read_json(&self.sync_home.join("connection.json"))
    }

    pub(super) fn sync_lock(&self) -> io::Result<Option<fs::File>> {
        if !self.shared {
            return Ok(None);
        }
        self.lock_sync_home().map(Some)
    }

    fn lock_sync_home(&self) -> io::Result<fs::File> {
        docket_platform::checkout::create_private_dir_all(&self.sync_home)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.sync_home.join("lock"))?;
        lock.lock()?;
        Ok(lock)
    }

    pub(super) fn checkpoint(&self, file: &VersionFile) -> io::Result<Checkpoint> {
        Ok(self
            .checkpoint_sidecar(file.number)?
            .unwrap_or_else(|| file.sync.clone().unwrap_or_default()))
    }

    fn checkpoint_sidecar(&self, version: u32) -> io::Result<Option<Checkpoint>> {
        let point = read_json::<Point>(&self.dir.join("sync-point.json"))?;
        Ok(point
            .filter(|point| point.version == version)
            .map(|point| point.checkpoint))
    }

    pub(super) fn checkpoint_for_save(
        &self,
        file: &VersionFile,
        document: &Document,
    ) -> Result<Checkpoint, Error> {
        let mut checkpoint = self.checkpoint(file)?;
        let changed = merge::changed_keys(&file.document, document)
            .map_err(|_error| Error::Invalid("Cannot compare these settings.".into()))?;
        for key in changed {
            if checkpoint.disputes.contains_key(key) {
                return Err(Error::Invalid(
                    "Answer the disagreement before saving a change to that setting.".into(),
                ));
            }
            checkpoint.origins.remove(key);
        }
        Ok(checkpoint)
    }

    fn latest_checkpoint(&self) -> Result<(u32, Checkpoint), Error> {
        let Some(version) = self.numbers()?.last().copied() else {
            return Ok((0, Checkpoint::default()));
        };
        let file = self.version_file(version).map_err(Error::Unreadable)?;
        Ok((version, self.checkpoint(&file)?))
    }

    /// Read the status without contacting the network.
    #[must_use]
    pub fn sync_status(&self) -> SyncStatus {
        let seed = SyncStatus::Pending;
        if !self.shared {
            return seed.observe(Event::LocalProject, 0, &Checkpoint::default());
        }
        let (Ok((version, checkpoint)), config) = (self.latest_checkpoint(), self.sync_config())
        else {
            return seed.observe(Event::Broken, 0, &Checkpoint::default());
        };
        let event = if matches!(config, Ok(None)) {
            Event::NoConnection
        } else if config.is_err() {
            Event::Broken
        } else if !checkpoint.disputes.is_empty() {
            Event::Conflict
        } else {
            return self.observed_status();
        };
        seed.observe(event, version, &checkpoint)
    }

    fn observed_status(&self) -> SyncStatus {
        if !self.shared {
            return SyncStatus::LocalOnly;
        }
        match self.sync_config() {
            Ok(None) => return SyncStatus::NoRepository,
            Err(_) => return SyncStatus::SyncFailed,
            Ok(Some(_)) => {}
        }
        let Ok((version, checkpoint)) = self.latest_checkpoint() else {
            return SyncStatus::SyncFailed;
        };
        let seed = SyncStatus::Pending;
        match read_json::<Observation>(&self.dir.join("sync-status.json")) {
            Ok(Some(observation)) if observation.version == version => observation.status,
            Ok(_) => seed.observe(Event::Unpublished, version, &checkpoint),
            Err(_) => seed.observe(Event::Broken, version, &checkpoint),
        }
    }

    /// Owner-initiated sync: try to publish local saves and receive settings from other machines.
    #[must_use]
    pub fn sync(&self, now: Timestamp) -> SyncStatus {
        self.exchange(now, true)
    }

    /// Fetch once, without publishing anything, before evaluating settings for a merge.
    /// If Git cannot be reached or the settings are unreadable, use the last validated local
    /// version, with its age. No validated copy means everything needs Approve.
    #[must_use]
    pub fn refresh_for_merge(&self, now: Timestamp) -> Reading {
        self.merge_reading(now, &self.exchange(now, false))
    }

    /// Reuse the last fetch when explaining a verdict that already tried it.
    #[must_use]
    pub fn cached_merge_reading(&self, now: Timestamp) -> Reading {
        self.merge_reading(now, &self.observed_status())
    }

    fn merge_reading(&self, now: Timestamp, status: &SyncStatus) -> Reading {
        let reading = match status {
            SyncStatus::Offline | SyncStatus::SyncFailed => Reading::Unreadable {
                reason: "Settings could not be fetched.".to_owned(),
                last_good: self.last_good(now),
            },
            SyncStatus::LocalOnly
            | SyncStatus::NoRepository
            | SyncStatus::Pending
            | SyncStatus::Synced
            | SyncStatus::Disagree { .. } => self.read(now),
        };
        self.apply_machine_exceptions(reading)
    }

    /// Fetch without publishing, e.g. when opening the settings screen.
    #[must_use]
    pub fn refresh_sync(&self, now: Timestamp) -> SyncStatus {
        self.exchange(now, false)
    }

    /// Answer exactly the question shown for this version, then publish the owner's choice.
    /// # Errors
    /// A stale question, invalid setting, or a failed local write.
    pub fn resolve_sync(
        &self,
        version: u32,
        key: &str,
        choice: Choice,
        now: Timestamp,
    ) -> Result<SyncStatus, Error> {
        {
            let _lock = self.sync_lock()?;
            let status = self.sync_status();
            let stale = || {
                Error::Invalid(
                    "That settings question changed. Read sync status and choose again.".into(),
                )
            };
            let next = step(status.state(), Event::Choose).map_err(|_why| stale())?;
            if !next.effects.contains(&Effect::RecordChoice) {
                return Err(stale());
            }
            let SyncStatus::Disagree {
                version: current, ..
            } = status
            else {
                return Err(stale());
            };
            if version != current {
                return Err(stale());
            }
            let file = self.version_file(version).map_err(Error::Unreadable)?;
            let mut checkpoint = self.checkpoint(&file)?;
            let config = self.sync_config()?.ok_or_else(stale)?;
            let protected_paths = file.document.protected_paths.clone();
            let mut snapshot = Snapshot::of(file.document, &config.machine, &checkpoint);
            merge::answer(&mut snapshot, key, choice).map_err(|_why| stale())?;
            snapshot.document.protected_paths = protected_paths;
            checkpoint.disputes = snapshot.disputes;
            checkpoint.origins = snapshot.origins;
            self.write_version(VersionFile {
                format: FORMAT,
                number: version.checked_add(1).ok_or_else(stale)?,
                at: now.to_string(),
                by: config.machine,
                why: Some(format!("Answered a settings disagreement: {key}")),
                restores: None,
                document: snapshot.document,
                sync: Some(checkpoint),
            })?;
        }
        Ok(self.exchange(now, true))
    }

    fn exchange(&self, now: Timestamp, publish: bool) -> SyncStatus {
        let start = self.sync_status();
        if !step(start.state(), Event::Retry)
            .is_ok_and(|next| next.effects.contains(&Effect::Exchange))
        {
            return start;
        }
        let Ok(_lock) = self.sync_lock() else {
            return SyncStatus::SyncFailed;
        };
        let config = match self.sync_config() {
            Ok(Some(config)) => config,
            Ok(None) => return SyncStatus::NoRepository,
            Err(_) => return SyncStatus::SyncFailed,
        };
        let event = match self.exchange_locked(now, &config, publish) {
            Ok(event) => event,
            Err(Failure::Offline) => Event::Unreachable,
            Err(Failure::Other) => Event::Broken,
        };
        let Ok((version, checkpoint)) = self.latest_checkpoint() else {
            return SyncStatus::SyncFailed;
        };
        let status = start.observe(event, version, &checkpoint);
        if write_json(
            &self.dir.join("sync-status.json"),
            &Observation {
                version,
                status: status.clone(),
            },
            true,
        )
        .is_err()
        {
            return SyncStatus::SyncFailed;
        }
        status
    }

    fn exchange_locked(
        &self,
        now: Timestamp,
        config: &Config,
        publish: bool,
    ) -> Result<Event, Failure> {
        let Reading::Readable { version, document } = self.read(now) else {
            return Err(Failure::Other);
        };
        let checkpoint = if version == 0 {
            Checkpoint::default()
        } else {
            self.checkpoint(&self.version_file(version).map_err(|_why| Failure::Other)?)?
        };
        let git = Git::open(&self.sync_home, &self.project)?;
        let remote = git.fetch(&config.remote)?;
        let base = common_base(&git, &checkpoint, remote.as_deref())?;
        let incoming = remote
            .as_deref()
            .map(|commit| self.snapshot(&git, commit))
            .transpose()?;
        let base = base.map(|commit| self.snapshot(&git, commit)).transpose()?;
        let protected_paths = document.protected_paths.clone();
        let local = Snapshot::of(document, &config.machine, &checkpoint);
        let starting = Snapshot::of(
            Document::starting(&self.project, crate::rules::Template::Production),
            &config.machine,
            &Checkpoint::default(),
        );
        let result = match &incoming {
            Some(incoming)
                if version == 0 || base.as_ref().is_some_and(|base| base.same_settings(&local)) =>
            {
                incoming.clone()
            }
            Some(incoming) if incoming.same_settings(&local) => local.clone(),
            Some(incoming) => merge::combine(base.as_ref().unwrap_or(&starting), &local, incoming)?,
            None => local.clone(),
        };
        let needs_push = (version > 0 || incoming.is_some())
            && incoming
                .as_ref()
                .is_none_or(|incoming| !incoming.same_settings(&result));
        let prepared = if publish && needs_push {
            Some(git.commit(
                remote.as_deref(),
                &serde_json::to_vec(&result).map_err(|_error| Failure::Other)?,
            )?)
        } else {
            None
        };
        let checkpoint = Checkpoint {
            base: remote,
            prepared,
            disputes: result.disputes,
            origins: result.origins,
        };
        if result.document != local.document || checkpoint.disputes != local.disputes {
            let mut document = result.document;
            document.protected_paths = protected_paths;
            self.write_received(version, now, result.machine, document, checkpoint.clone())?;
        } else if version != 0 {
            write_json(
                &self.dir.join("sync-point.json"),
                &Point {
                    version,
                    checkpoint: checkpoint.clone(),
                },
                true,
            )?;
        }
        if let Some(commit) = &checkpoint.prepared {
            git.push(&config.remote, commit, checkpoint.base.as_deref())?;
            let confirmed = Checkpoint {
                base: Some(commit.clone()),
                prepared: None,
                ..checkpoint.clone()
            };
            let version = self.numbers()?.last().copied().ok_or(Failure::Other)?;
            write_json(
                &self.dir.join("sync-point.json"),
                &Point {
                    version,
                    checkpoint: confirmed,
                },
                true,
            )?;
        } else if needs_push {
            return Ok(if checkpoint.disputes.is_empty() {
                Event::Unpublished
            } else {
                Event::Conflict
            });
        }
        Ok(if checkpoint.disputes.is_empty() {
            Event::UpToDate
        } else {
            Event::Conflict
        })
    }

    fn write_received(
        &self,
        version: u32,
        now: Timestamp,
        machine: String,
        document: Document,
        checkpoint: Checkpoint,
    ) -> Result<(), Failure> {
        self.write_version(VersionFile {
            format: FORMAT,
            number: version.checked_add(1).ok_or(Failure::Other)?,
            at: now.to_string(),
            by: machine,
            why: Some("Received from settings sync".into()),
            restores: None,
            document,
            sync: Some(checkpoint),
        })?;
        Ok(())
    }

    fn snapshot(&self, git: &Git, commit: &str) -> Result<Snapshot, Failure> {
        let mut snapshot: Snapshot =
            serde_json::from_slice(&git.snapshot(commit)?).map_err(|_error| Failure::Other)?;
        snapshot.document.protected_paths = None;
        if snapshot.format != FORMAT || !machine_ok(&snapshot.machine) {
            return Err(Failure::Other);
        }
        self.document_of(0, &snapshot.document)
            .map_err(|_why| Failure::Other)?;
        merge::check(&snapshot)?;
        Ok(snapshot)
    }
}

fn common_base<'a>(
    git: &Git,
    checkpoint: &'a Checkpoint,
    remote: Option<&str>,
) -> Result<Option<&'a str>, Failure> {
    if let (Some(tip), Some(prepared)) = (remote, &checkpoint.prepared) {
        let prepared = git::oid(prepared.as_bytes())?;
        if git.contains(tip, &prepared)? {
            return Ok(checkpoint.prepared.as_deref());
        }
    }
    if let Some(base) = &checkpoint.base {
        let id = git::oid(base.as_bytes())?;
        if !remote
            .map(|tip| git.contains(tip, &id))
            .transpose()?
            .unwrap_or(false)
        {
            return Err(Failure::Other);
        }
    }
    Ok(checkpoint.base.as_deref())
}

fn machine_ok(machine: &str) -> bool {
    !machine.trim().is_empty()
        && machine.len() <= 32
        && machine
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b' ' | b'_' | b'-'))
}

#[cfg(test)]
mod tests;
