//! Desktop enrolled machine check-in reconciliation and private registry storage.
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt, fs, io, path::Path};

pub const POLL_INTERVAL_SECS: i64 = 300;
pub const STALE_AFTER_SECS: i64 = 900;
pub const REGISTRY_FILE: &str = "checkins.json";
pub const RECEIPT_FILE: &str = "install-receipt.json";
const LOCK_FILE: &str = "checkins.lock";
const MAX_SEEN_ATTEMPTS: usize = 64;
const MAX_ALIAS_LEN: usize = 64;
const MAX_ATTEMPT_LEN: usize = 64;

docket_fsm::machine! {
    states { NoneEnrolled, Updating, Failed, Current, Stale }
    events {
        ReportCurrent,
        ReportBuilding,
        ReportReady,
        ReportFailed,
        DelayedFailure,
        CheckinTimeout,
        DuplicateAttempt,
        StaleGeneration
    }
    effects {
        RecordSuccess,
        RecordUpdating,
        RecordFailure,
        RecordLateFailureNote,
        RecordSeen,
        MarkStale,
        Ignore
    }
    refusals { Unexpected }
    transitions {
        NoneEnrolled + ReportCurrent => Current / [RecordSuccess];
        NoneEnrolled + ReportBuilding => Updating / [RecordUpdating];
        NoneEnrolled + ReportReady => Updating / [RecordUpdating];
        NoneEnrolled + ReportFailed => Failed / [RecordFailure];

        Updating + ReportCurrent => Current / [RecordSuccess];
        Updating + ReportBuilding => Updating / [RecordUpdating];
        Updating + ReportReady => Updating / [RecordUpdating];
        Updating + ReportFailed => Failed / [RecordFailure];
        Updating + DelayedFailure => Updating / [RecordLateFailureNote];
        Updating + CheckinTimeout => Stale / [MarkStale];
        Updating + DuplicateAttempt => Updating / [Ignore];
        Updating + StaleGeneration => Updating / [RecordSeen];

        Failed + ReportCurrent => Current / [RecordSuccess];
        Failed + ReportBuilding => Updating / [RecordUpdating];
        Failed + ReportReady => Updating / [RecordUpdating];
        Failed + ReportFailed => Failed / [RecordFailure];
        Failed + DelayedFailure => Failed / [RecordLateFailureNote];
        Failed + CheckinTimeout => Stale / [MarkStale];
        Failed + DuplicateAttempt => Failed / [Ignore];
        Failed + StaleGeneration => Failed / [RecordSeen];

        Current + ReportCurrent => Current / [RecordSuccess];
        Current + ReportBuilding => Updating / [RecordUpdating];
        Current + ReportReady => Updating / [RecordUpdating];
        Current + ReportFailed => Failed / [RecordFailure];
        Current + DelayedFailure => Current / [RecordLateFailureNote];
        Current + CheckinTimeout => Stale / [MarkStale];
        Current + DuplicateAttempt => Current / [Ignore];
        Current + StaleGeneration => Current / [RecordSeen];

        Stale + ReportCurrent => Current / [RecordSuccess];
        Stale + ReportBuilding => Updating / [RecordUpdating];
        Stale + ReportReady => Updating / [RecordUpdating];
        Stale + ReportFailed => Failed / [RecordFailure];
        Stale + DelayedFailure => Stale / [RecordLateFailureNote];
        Stale + CheckinTimeout => Stale / [MarkStale];
        Stale + DuplicateAttempt => Stale / [Ignore];
        Stale + StaleGeneration => Stale / [RecordSeen];
    }
    refuse {
        NoneEnrolled + DelayedFailure => Unexpected;
        NoneEnrolled + CheckinTimeout => Unexpected;
        NoneEnrolled + DuplicateAttempt => Unexpected;
        NoneEnrolled + StaleGeneration => Unexpected;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Current,
    Building,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Check,
    Build,
    Verify,
    Activate,
    Relaunch,
    Rollback,
    WaitingFork,
    WaitingHook,
    Incompatible,
}

impl ErrorCode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Build => "build",
            Self::Verify => "verify",
            Self::Activate => "activate",
            Self::Relaunch => "relaunch",
            Self::Rollback => "rollback",
            Self::WaitingFork => "waiting_fork",
            Self::WaitingHook => "waiting_hook",
            Self::Incompatible => "incompatible",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectiveStatus {
    Current,
    Building,
    Ready,
    Failed,
    Stale,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Accepted,
    Duplicate,
    DelayedFailureIgnored,
    StaleGenerationIgnored,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationError(pub &'static str);

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckinReport {
    pub version: u8,
    pub alias: String,
    pub enrollment_id: String,
    pub attempt_id: String,
    pub generation: u64,
    pub target_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running_sha: Option<String>,
    pub observed_at: String,
    pub window_open: bool,
    pub stage: Stage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttemptKey {
    pub enrollment_id: String,
    pub attempt_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LateFailure {
    pub generation: u64,
    pub error_code: ErrorCode,
    pub observed_at: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MachineCheckin {
    pub alias: String,
    pub enrollment_id: String,
    pub attempt_id: String,
    pub generation: u64,
    pub target_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running_sha: Option<String>,
    pub observed_at: String,
    pub window_open: bool,
    pub stage: Stage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_success_generation: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ignored_late_failure: Option<LateFailure>,
    #[serde(default)]
    pub seen_attempts: Vec<AttemptKey>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    pub version: u8,
    pub machines: BTreeMap<String, MachineCheckin>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            version: 1,
            machines: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstallReceipt {
    pub version: u8,
    pub generation: u64,
    pub source_sha: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MachineView {
    pub alias: String,
    pub status: EffectiveStatus,
    pub stage: Stage,
    pub generation: u64,
    pub target_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running_sha: Option<String>,
    pub observed_at: String,
    pub age: String,
    pub window_open: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub late_failure_note: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop: Option<InstallReceipt>,
    pub machines: Vec<MachineView>,
}

fn valid_sha(sha: &str) -> bool {
    sha.len() == 40
        && sha != "0000000000000000000000000000000000000000"
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn valid_enrollment_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn valid_token(value: &str, max_len: usize) -> bool {
    !value.is_empty()
        && value.len() <= max_len
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn valid_alias(alias: &str) -> bool {
    valid_token(alias, MAX_ALIAS_LEN) && !alias.starts_with('-') && !alias.starts_with('.')
}

fn valid_timestamp(ts: &str) -> bool {
    ts.parse::<Timestamp>().is_ok()
}

fn validate_report(report: &CheckinReport) -> Result<(), ValidationError> {
    if report.version != 1 {
        return Err(ValidationError("unsupported check-in schema version"));
    }
    if !valid_alias(&report.alias) {
        return Err(ValidationError("invalid machine alias"));
    }
    if !valid_enrollment_id(&report.enrollment_id) {
        return Err(ValidationError("invalid enrollment_id"));
    }
    if !valid_token(&report.attempt_id, MAX_ATTEMPT_LEN) {
        return Err(ValidationError("invalid attempt_id"));
    }
    if report.generation == 0 {
        return Err(ValidationError("generation must be positive"));
    }
    if !valid_sha(&report.target_sha) || !report.running_sha.as_deref().is_none_or(valid_sha) {
        return Err(ValidationError("invalid source SHA"));
    }
    if !valid_timestamp(&report.observed_at) {
        return Err(ValidationError("invalid observed_at timestamp"));
    }
    match (report.stage, report.error_code) {
        (Stage::Failed, None) => Err(ValidationError("failed stage requires error_code")),
        (Stage::Current | Stage::Building | Stage::Ready, Some(_)) => {
            Err(ValidationError("error_code is only valid for failed stage"))
        }
        (Stage::Failed, Some(_)) | (Stage::Current | Stage::Building | Stage::Ready, None) => {
            Ok(())
        }
    }
}

fn validate_machine(key: &str, entry: &MachineCheckin) -> Result<(), ValidationError> {
    if key != entry.alias || !valid_alias(&entry.alias) {
        return Err(ValidationError("invalid machine entry alias"));
    }
    if !valid_enrollment_id(&entry.enrollment_id) {
        return Err(ValidationError("invalid machine enrollment_id"));
    }
    if !valid_token(&entry.attempt_id, MAX_ATTEMPT_LEN) {
        return Err(ValidationError("invalid machine attempt_id"));
    }
    if entry.generation == 0 {
        return Err(ValidationError("invalid machine generation"));
    }
    if !valid_sha(&entry.target_sha) || !entry.running_sha.as_deref().is_none_or(valid_sha) {
        return Err(ValidationError("invalid machine SHA"));
    }
    if !valid_timestamp(&entry.observed_at) {
        return Err(ValidationError("invalid machine observed_at"));
    }
    match (entry.stage, entry.error_code) {
        (Stage::Failed, None) => return Err(ValidationError("failed machine missing error_code")),
        (Stage::Current | Stage::Building | Stage::Ready, Some(_)) => {
            return Err(ValidationError("non-failed machine has error_code"));
        }
        (Stage::Failed, Some(_)) | (Stage::Current | Stage::Building | Stage::Ready, None) => {}
    }
    if let Some(late) = &entry.ignored_late_failure
        && (late.generation == 0 || !valid_timestamp(&late.observed_at))
    {
        return Err(ValidationError("invalid ignored_late_failure"));
    }
    if entry.seen_attempts.len() > MAX_SEEN_ATTEMPTS {
        return Err(ValidationError("seen_attempts exceeds bound"));
    }
    for attempt in &entry.seen_attempts {
        if !valid_enrollment_id(&attempt.enrollment_id)
            || !valid_token(&attempt.attempt_id, MAX_ATTEMPT_LEN)
        {
            return Err(ValidationError("invalid seen attempt entry"));
        }
    }
    Ok(())
}

#[must_use]
pub fn short_sha(sha: &str) -> String {
    sha.chars().take(7).collect()
}

#[must_use]
pub fn format_age(observed_at: &str, now: Timestamp) -> String {
    let Ok(observed) = observed_at.parse::<Timestamp>() else {
        return "unknown".into();
    };
    let elapsed = now.as_second().saturating_sub(observed.as_second());
    if elapsed < 60 {
        return "<1m ago".into();
    }
    let minutes = elapsed / 60;
    if minutes < 60 {
        return format!("{minutes}m ago");
    }
    let hours = minutes / 60;
    if hours < 24 {
        let rem = minutes % 60;
        return if rem == 0 {
            format!("{hours}h ago")
        } else {
            format!("{hours}h {rem}m ago")
        };
    }
    let days = hours / 24;
    format!("{days}d ago")
}

impl InstallReceipt {
    /// # Errors
    /// Returns an error if the receipt is unreadable, symlinked, or malformed.
    pub fn read(path: &Path) -> io::Result<Option<Self>> {
        match path.symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
            Ok(meta) if !meta.is_file() => {
                return Err(io::Error::other("expected a regular install receipt"));
            }
            Ok(_) => {}
        }
        let bytes = fs::read(path)?;
        let receipt: Self = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
        if receipt.version != 1 || receipt.generation == 0 || !valid_sha(&receipt.source_sha) {
            return Err(io::Error::other("invalid or unsupported install receipt"));
        }
        Ok(Some(receipt))
    }

    #[must_use]
    pub fn short_sha(&self) -> String {
        short_sha(&self.source_sha)
    }
}

impl MachineCheckin {
    #[must_use]
    pub const fn state(&self) -> State {
        match self.stage {
            Stage::Current => State::Current,
            Stage::Building | Stage::Ready => State::Updating,
            Stage::Failed => State::Failed,
        }
    }

    #[must_use]
    pub fn is_stale(&self, now: Timestamp) -> bool {
        let Ok(observed) = self.observed_at.parse::<Timestamp>() else {
            return true;
        };
        now.as_second().saturating_sub(observed.as_second()) > STALE_AFTER_SECS
    }

    #[must_use]
    pub fn effective_status(&self, now: Timestamp) -> EffectiveStatus {
        if self.is_stale(now)
            && step(self.state(), Event::CheckinTimeout)
                .is_ok_and(|next| next.effects.contains(&Effect::MarkStale))
        {
            return EffectiveStatus::Stale;
        }
        match self.stage {
            Stage::Current => EffectiveStatus::Current,
            Stage::Building => EffectiveStatus::Building,
            Stage::Ready => EffectiveStatus::Ready,
            Stage::Failed => EffectiveStatus::Failed,
        }
    }

    #[must_use]
    pub fn detail_message(&self, now: Timestamp) -> Option<String> {
        match self.effective_status(now) {
            EffectiveStatus::Current => None,
            EffectiveStatus::Building => Some(format!(
                "Building {} in background.",
                short_sha(&self.target_sha)
            )),
            EffectiveStatus::Ready => Some(format!(
                "Update verified. Waiting for relaunch click on {}.",
                self.alias
            )),
            EffectiveStatus::Stale => {
                Some("Missed check-in (expected every 5m). Marked stale, not current.".into())
            }
            EffectiveStatus::Failed => {
                let running = match &self.running_sha {
                    Some(sha) => format!("Still on {}", short_sha(sha)),
                    None => "Running revision unknown".to_owned(),
                };
                let code = self.error_code.unwrap_or(ErrorCode::Check);
                Some(match code {
                    ErrorCode::WaitingFork => format!("Waiting for fork. {running}."),
                    ErrorCode::WaitingHook => {
                        format!("Waiting for hook update. {running}.")
                    }
                    ErrorCode::Incompatible => {
                        format!("Incompatible updater. {running}.")
                    }
                    ErrorCode::Check
                    | ErrorCode::Build
                    | ErrorCode::Verify
                    | ErrorCode::Activate
                    | ErrorCode::Relaunch
                    | ErrorCode::Rollback => {
                        format!("Update failed: {}. {running}. Retrying.", code.label())
                    }
                })
            }
        }
    }

    #[must_use]
    pub fn late_failure_note(&self, now: Timestamp) -> Option<String> {
        let late = self.ignored_late_failure.as_ref()?;
        if self.effective_status(now) != EffectiveStatus::Current {
            return None;
        }
        let age = format_age(&late.observed_at, now);
        Some(format!(
            "Ignored late gen {} {} failure ({age}); gen {} is current.",
            late.generation,
            late.error_code.label(),
            self.generation
        ))
    }

    fn record_attempt(&mut self, key: AttemptKey) {
        if !self.seen_attempts.contains(&key) {
            if self.seen_attempts.len() >= MAX_SEEN_ATTEMPTS {
                let excess = self
                    .seen_attempts
                    .len()
                    .saturating_sub(MAX_SEEN_ATTEMPTS.saturating_sub(1));
                self.seen_attempts.drain(..excess);
            }
            self.seen_attempts.push(key);
        }
    }
}

fn classify_event(existing: Option<&MachineCheckin>, report: &CheckinReport) -> (Event, Outcome) {
    let key = AttemptKey {
        enrollment_id: report.enrollment_id.clone(),
        attempt_id: report.attempt_id.clone(),
    };
    if let Some(prev) = existing {
        if prev.seen_attempts.contains(&key) {
            return (Event::DuplicateAttempt, Outcome::Duplicate);
        }
        if let Some(success_gen) = prev.accepted_success_generation {
            if report.stage == Stage::Failed && report.generation <= success_gen {
                return (Event::DelayedFailure, Outcome::DelayedFailureIgnored);
            }
            if matches!(report.stage, Stage::Building | Stage::Ready)
                && report.generation <= success_gen
            {
                return (Event::StaleGeneration, Outcome::StaleGenerationIgnored);
            }
            if report.stage == Stage::Current && report.generation < success_gen {
                return (Event::StaleGeneration, Outcome::StaleGenerationIgnored);
            }
        } else if report.generation < prev.generation {
            return (Event::StaleGeneration, Outcome::StaleGenerationIgnored);
        }
    }
    let event = match report.stage {
        Stage::Current => Event::ReportCurrent,
        Stage::Building => Event::ReportBuilding,
        Stage::Ready => Event::ReportReady,
        Stage::Failed => Event::ReportFailed,
    };
    (event, Outcome::Accepted)
}

fn build_record(
    report: CheckinReport,
    mut seen_attempts: Vec<AttemptKey>,
    accepted_success_generation: Option<u64>,
    ignored_late_failure: Option<LateFailure>,
) -> MachineCheckin {
    let key = AttemptKey {
        enrollment_id: report.enrollment_id.clone(),
        attempt_id: report.attempt_id.clone(),
    };
    let mut record = MachineCheckin {
        alias: report.alias,
        enrollment_id: report.enrollment_id,
        attempt_id: report.attempt_id,
        generation: report.generation,
        target_sha: report.target_sha,
        running_sha: report.running_sha,
        observed_at: report.observed_at,
        window_open: report.window_open,
        stage: report.stage,
        error_code: report.error_code,
        accepted_success_generation,
        ignored_late_failure,
        seen_attempts: std::mem::take(&mut seen_attempts),
    };
    record.record_attempt(key);
    record
}

impl Registry {
    /// # Errors
    /// Rejects malformed check-in payloads or unsupported schema versions.
    pub fn apply(
        &mut self,
        report: &CheckinReport,
    ) -> Result<(Outcome, MachineCheckin), ValidationError> {
        validate_report(report)?;
        let alias = report.alias.clone();
        let existing = self.machines.get(&alias);
        let from = existing.map_or(State::NoneEnrolled, MachineCheckin::state);
        let (event, outcome) = classify_event(existing, report);
        let next = step(from, event)
            .map_err(|_refusal| ValidationError("illegal check-in state transition"))?;
        let attempt = AttemptKey {
            enrollment_id: report.enrollment_id.clone(),
            attempt_id: report.attempt_id.clone(),
        };
        let mut updated = existing.cloned();
        for &effect in next.effects {
            match effect {
                Effect::RecordSuccess => {
                    let prev_success = updated.as_ref().and_then(|e| e.accepted_success_generation);
                    let high_water =
                        Some(prev_success.map_or(report.generation, |g| g.max(report.generation)));
                    let keep_note = updated.as_ref().and_then(|e| {
                        (e.generation == report.generation)
                            .then(|| e.ignored_late_failure.clone())
                            .flatten()
                    });
                    let seen = updated
                        .as_ref()
                        .map_or_else(Vec::new, |e| e.seen_attempts.clone());
                    updated = Some(build_record(report.clone(), seen, high_water, keep_note));
                }
                Effect::RecordUpdating | Effect::RecordFailure => {
                    let prev_success = updated.as_ref().and_then(|e| e.accepted_success_generation);
                    let seen = updated
                        .as_ref()
                        .map_or_else(Vec::new, |e| e.seen_attempts.clone());
                    updated = Some(build_record(report.clone(), seen, prev_success, None));
                }
                Effect::RecordLateFailureNote => {
                    if let Some(entry) = updated.as_mut() {
                        entry.record_attempt(attempt.clone());
                        if let Some(code) = report.error_code {
                            entry.ignored_late_failure = Some(LateFailure {
                                generation: report.generation,
                                error_code: code,
                                observed_at: report.observed_at.clone(),
                            });
                        }
                    }
                }
                Effect::RecordSeen => {
                    if let Some(entry) = updated.as_mut() {
                        entry.record_attempt(attempt.clone());
                    }
                }
                Effect::Ignore | Effect::MarkStale => {}
            }
        }
        let saved = updated.ok_or(ValidationError("missing check-in entry after transition"))?;
        self.machines.insert(alias, saved.clone());
        Ok((outcome, saved))
    }

    /// # Errors
    /// Fails when the check-in registry is a symlink, malformed, or unreadable.
    pub fn read(path: &Path) -> io::Result<Self> {
        match path.symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
            Ok(meta) if !meta.is_file() => {
                return Err(io::Error::other("expected a regular check-ins registry"));
            }
            Ok(_) => {}
        }
        let bytes = fs::read(path)?;
        let registry: Self = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
        if registry.version != 1 {
            return Err(io::Error::other("unsupported check-ins registry version"));
        }
        for (key, entry) in &registry.machines {
            validate_machine(key, entry).map_err(|e| io::Error::other(e.to_string()))?;
        }
        Ok(registry)
    }

    /// # Errors
    /// Fails on invalid reports or atomic persistence errors.
    pub fn record_in(dir: &Path, report: &CheckinReport) -> io::Result<(Outcome, MachineCheckin)> {
        validate_report(report)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
        fs::create_dir_all(dir)?;
        let lock = docket_platform::open_private_lock(&dir.join(LOCK_FILE))?;
        lock.lock()?;
        let path = dir.join(REGISTRY_FILE);
        let mut registry = Self::read(&path)?;
        let result = registry
            .apply(report)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
        let bytes = serde_json::to_vec(&registry).map_err(io::Error::other)?;
        docket_platform::write_private_atomic(dir, &path, &bytes)?;
        Ok(result)
    }

    /// Remove one machine that no longer checks in, under the same lock and
    /// atomic write as [`Self::record_in`]. Names match exactly, case included.
    ///
    /// # Errors
    /// `NotFound` for an unknown name, `InvalidInput` for a malformed name or a
    /// machine that checked in within the stale limit, or any read/write failure.
    pub fn forget_in(dir: &Path, alias: &str, now: Timestamp) -> io::Result<MachineCheckin> {
        if !valid_alias(alias) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid machine alias",
            ));
        }
        fs::create_dir_all(dir)?;
        let lock = docket_platform::open_private_lock(&dir.join(LOCK_FILE))?;
        lock.lock()?;
        let path = dir.join(REGISTRY_FILE);
        let mut registry = Self::read(&path)?;
        let Some(entry) = registry.machines.get(alias) else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("no enrolled machine named {alias}"),
            ));
        };
        if !entry.is_stale(now) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{alias} checked in {}, within the {}m stale limit; it is still checking in",
                    format_age(&entry.observed_at, now),
                    STALE_AFTER_SECS / 60
                ),
            ));
        }
        let removed = registry.machines.remove(alias).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "machine vanished under lock")
        })?;
        let bytes = serde_json::to_vec(&registry).map_err(io::Error::other)?;
        docket_platform::write_private_atomic(dir, &path, &bytes)?;
        Ok(removed)
    }

    #[must_use]
    pub fn snapshot_at(&self, now: Timestamp, desktop: Option<InstallReceipt>) -> Snapshot {
        let machines = self
            .machines
            .values()
            .map(|entry| MachineView {
                alias: entry.alias.clone(),
                status: entry.effective_status(now),
                stage: entry.stage,
                generation: entry.generation,
                target_sha: entry.target_sha.clone(),
                running_sha: entry.running_sha.clone(),
                observed_at: entry.observed_at.clone(),
                age: format_age(&entry.observed_at, now),
                window_open: entry.window_open,
                error_code: entry.error_code,
                detail: entry.detail_message(now),
                late_failure_note: entry.late_failure_note(now),
            })
            .collect();
        Snapshot {
            version: 1,
            desktop,
            machines,
        }
    }

    #[must_use]
    pub fn snapshot_now(&self, desktop: Option<InstallReceipt>) -> Snapshot {
        self.snapshot_at(Timestamp::now(), desktop)
    }
}
