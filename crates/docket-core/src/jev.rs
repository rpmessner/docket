//! Jev scores (docs/specs/build-slots.md, decisions 16, 17 and 25).
//!
//! An opted-in project's open, approved ticket is scored once per ticket text
//! before it starts: the model it needs and its size bucket, as two Choices in
//! one request. Records live beside the Go marks in Git's common directory and
//! outlive them. Ranking reads stored records only; nothing here runs at slot
//! time. The request itself goes through a [`Scorer`]; tests use [`Fake`].
use crate::{
    Decision, Repository, RepositoryError, Status, TicketType,
    repository::{invalid, io},
    slots::Size,
    store_paths, valid_id,
};
use serde::{Deserialize, Serialize};
use std::{
    cell::OnceCell,
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

mod wire;

/// The pinned Jev release (1.16 is `TypeSafe`'s first long-term release). Every
/// record names it; probabilities shift between releases.
pub const MODEL: &str = "jev-1.16.0";
/// `TypeSafe`'s hosted endpoint. The only place ticket text is sent.
pub const URL: &str = "https://api.typesafe.ai/v1/systemone";
/// One request, retries included, ends by then.
pub const DEADLINE: Duration = Duration::from_secs(5);
/// Below this confidence a pick counts as missing: medium, default builder.
pub const THRESHOLD: f64 = 0.55;
/// A pass waits this long for another pass on the same repository to finish.
const LOCK_WAIT: Duration = Duration::from_secs(7);
const LOCK: &str = ".lock";

/// The builder model a ticket needs. Ranking ignores it; the launcher reads it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Model {
    Haiku,
    Sonnet,
    Opus,
}

impl Model {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Haiku => "haiku",
            Self::Sonnet => "sonnet",
            Self::Opus => "opus",
        }
    }

    /// # Errors
    /// Refuses anything but haiku, sonnet or opus.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "haiku" => Ok(Self::Haiku),
            "sonnet" => Ok(Self::Sonnet),
            "opus" => Ok(Self::Opus),
            _ => Err(format!("unknown model {text}; use haiku, sonnet or opus")),
        }
    }
}

/// # Errors
/// Refuses anything but small, medium or large.
pub fn parse_size(text: &str) -> Result<Size, String> {
    match text {
        "small" => Ok(Size::Small),
        "medium" => Ok(Size::Medium),
        "large" => Ok(Size::Large),
        _ => Err(format!("unknown size {text}; use small, medium or large")),
    }
}

/// What Jev answered for one ticket text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    pub jev_model: String,
    pub model_pick: Model,
    pub model_confidence: f64,
    pub size_pick: Size,
    pub size_confidence: f64,
}

/// A stored answer: when, for which ticket text, from which pinned model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scored {
    pub at: String,
    pub jev_model: String,
    /// SHA-256 of the exact text sent: the title, a blank line, the body.
    pub body_hash: String,
    pub model_pick: Model,
    pub model_confidence: f64,
    pub size_pick: Size,
    pub size_confidence: f64,
}

/// A coordinator's correction. It wins over the score and survives rescoring.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Override {
    pub size: Option<Size>,
    pub model: Option<Model>,
    pub reason: String,
    pub by: String,
    pub at: String,
}

impl Override {
    /// # Errors
    /// Refuses an override without a reason, a size or model, or an author.
    pub fn new(
        size: Option<Size>,
        model: Option<Model>,
        reason: &str,
        by: &str,
    ) -> Result<Self, String> {
        if reason.trim().is_empty() {
            return Err("an override needs a reason".into());
        }
        if size.is_none() && model.is_none() {
            return Err("an override needs a size or a model".into());
        }
        if by.trim().is_empty() {
            return Err("an override needs an author".into());
        }
        Ok(Self {
            size,
            model,
            reason: reason.trim().to_owned(),
            by: by.to_owned(),
            at: jiff::Timestamp::now().to_string(),
        })
    }
}

/// One ticket's record beside its Go mark.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JevScore {
    pub score: Option<Scored>,
    pub r#override: Option<Override>,
}

impl JevScore {
    /// The size tier's input: the override, else a confident pick, else medium.
    #[must_use]
    pub fn size(&self) -> Size {
        self.r#override
            .as_ref()
            .and_then(|o| o.size)
            .or_else(|| {
                self.score
                    .as_ref()
                    .filter(|s| s.size_confidence >= THRESHOLD)
                    .map(|s| s.size_pick)
            })
            .unwrap_or_default()
    }

    /// The builder model: the override, else a confident pick, else `None`
    /// for the default builder.
    #[must_use]
    pub fn model(&self) -> Option<Model> {
        self.r#override.as_ref().and_then(|o| o.model).or_else(|| {
            self.score
                .as_ref()
                .filter(|s| s.model_confidence >= THRESHOLD)
                .map(|s| s.model_pick)
        })
    }
}

/// The size a ticket ranks with; no record means medium.
#[must_use]
pub fn size(record: Option<&JevScore>) -> Size {
    record.map_or_else(Size::default, JevScore::size)
}

/// Scores one ticket text. The only seam between docket and Jev.
pub trait Scorer {
    /// # Errors
    /// Any failure means no score.
    fn score(&mut self, state: &str) -> Result<Answer, String>;
}

/// The test scorer: counts requests and answers or fails as told.
#[derive(Debug)]
pub struct Fake {
    answer: Option<Answer>,
    calls: usize,
}

impl Fake {
    #[must_use]
    pub const fn answering(answer: Answer) -> Self {
        Self {
            answer: Some(answer),
            calls: 0,
        }
    }

    /// Jev down or past the deadline.
    #[must_use]
    pub const fn failing() -> Self {
        Self {
            answer: None,
            calls: 0,
        }
    }

    #[must_use]
    pub const fn calls(&self) -> usize {
        self.calls
    }
}

impl Scorer for Fake {
    fn score(&mut self, _state: &str) -> Result<Answer, String> {
        self.calls = self.calls.saturating_add(1);
        self.answer.clone().ok_or_else(|| "Jev unavailable".into())
    }
}

/// The API key. Never printed, logged or written to disk by docket.
#[derive(Clone)]
enum Key {
    Local(String),
    Op(docket_platform::op::Credential),
}

impl Key {
    fn as_str(&self) -> &str {
        match self {
            Self::Local(key) => key,
            Self::Op(credential) => credential.as_str(),
        }
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(..)")
    }
}

/// The hosted scorer: one HTTPS request with both questions.
#[derive(Debug)]
pub struct Jev {
    key: Key,
    /// Time spent reading the key just now; the request gets the rest of
    /// the deadline.
    spent: Duration,
}

impl Scorer for Jev {
    fn score(&mut self, state: &str) -> Result<Answer, String> {
        let body = wire::request(state).map_err(|e| e.to_string())?;
        let deadline = DEADLINE.saturating_sub(self.spent);
        let request_budget = match &self.key {
            Key::Local(_) => deadline,
            Key::Op(credential) => credential.request_budget(deadline),
        };
        let started = Instant::now();
        let reply =
            docket_platform::https::post_json(URL, self.key.as_str(), &body, request_budget)
                .map_err(|e| {
                    if let Key::Op(credential) = &self.key
                        && docket_platform::https::rejected_key(&e)
                    {
                        credential.reject(deadline.saturating_sub(started.elapsed()));
                    }
                    e.to_string()
                })?;
        wire::answer(&reply)
    }
}

/// The machine's `[jev]` settings in docket's config file. Only these decide
/// whether ticket text leaves the machine.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Ticket prefixes allowed to send ticket text, one entry per project.
    pub projects: BTreeSet<String>,
    /// A file holding only the `TypeSafe` key, kept outside every repository.
    pub key_file: Option<PathBuf>,
    /// A 1Password secret reference (`op://vault/item/field`) holding the key.
    /// Only the reference is stored here, never the key.
    pub key_ref: Option<String>,
    #[serde(skip)]
    key: Option<Key>,
    /// This action's one 1Password read, failed or not, so a locked app is asked once per action.
    #[serde(skip)]
    op_read: OnceCell<Option<(Key, Duration)>>,
}

#[derive(Default, Deserialize)]
struct File {
    #[serde(default)]
    jev: Settings,
}

impl Settings {
    /// Read `[jev]` from the config file; a missing file opts nothing in.
    /// # Errors
    /// Unreadable or malformed settings.
    pub fn read(path: &Path) -> std::io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text).map_err(std::io::Error::other),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    /// Parse settings and, when any project opted in, read the key file.
    /// The 1Password reference is read on first use, see [`Settings::has_key`].
    /// # Errors
    /// Malformed TOML, unknown `[jev]` keys, both key sources set, or a
    /// `key_ref` that is not an `op://` reference.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut settings = toml::from_str::<File>(text).map_err(|e| e.to_string())?.jev;
        if settings.key_ref.is_some() && settings.key_file.is_some() {
            return Err("[jev] set key_ref or key_file, not both".into());
        }
        if let Some(reference) = &settings.key_ref
            && !reference.starts_with("op://")
        {
            return Err("[jev] key_ref must be an op:// secret reference".into());
        }
        // A key_ref is read lazily, only for an opted-in repository.
        if !settings.projects.is_empty()
            && let Some(path) = &settings.key_file
        {
            settings.key = key_file(path);
        }
        Ok(settings)
    }

    /// Use `key` instead of the key file.
    #[must_use]
    pub fn with_key(mut self, key: &str) -> Self {
        self.key = Some(Key::Local(key.to_owned()));
        self
    }

    /// Whether a key is available. Reads the 1Password reference when no key
    /// file was given, so call it only for an opted-in repository.
    #[must_use]
    pub fn has_key(&self) -> bool {
        self.key().is_some()
    }

    /// The key and the time this call spent reading it.
    fn key(&self) -> Option<(Key, Duration)> {
        if self.projects.is_empty() {
            return None;
        }
        match (&self.key, &self.key_ref) {
            (Some(key), _) => Some((key.clone(), Duration::ZERO)),
            (None, Some(reference)) => self.op_read.get_or_init(|| op_key(reference)).clone(),
            (None, None) => None,
        }
    }

    /// The hosted scorer, when a key was found.
    #[must_use]
    pub fn jev(&self) -> Option<Jev> {
        self.key().map(|(key, spent)| Jev { key, spent })
    }

    /// Whether the repository's ticket prefix opted in.
    #[must_use]
    pub fn opted_in(&self, root: &Path) -> bool {
        let Ok(main) = Repository::main_checkout(root) else {
            return false;
        };
        Repository::load(&main)
            .is_ok_and(|repo| repo.prefix().is_some_and(|p| self.projects.contains(p)))
    }

    fn sends(&self, prefix: Option<&str>) -> bool {
        prefix.is_some_and(|p| self.projects.contains(p)) && self.has_key()
    }
}

/// A missing or unreadable key file is no key: nothing is sent.
fn key_file(path: &Path) -> Option<Key> {
    let path = docket_platform::expand_home(path.to_path_buf());
    match fs::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => Some(Key::Local(text.trim().to_owned())),
        Ok(_) | Err(_) => None,
    }
}

/// The key from 1Password and the time this call took, including cache access.
fn op_key(reference: &str) -> Option<(Key, Duration)> {
    let started = Instant::now();
    let key = docket_platform::op::jev_key(reference, &hash(reference), DEADLINE)?;
    Some((Key::Op(key), started.elapsed()))
}

fn dir(root: &Path) -> Result<PathBuf, RepositoryError> {
    Ok(Repository::common_dir(root)?
        .join(store_paths::ROOT)
        .join(store_paths::JEV))
}

/// The exact text sent for a ticket.
fn state(ticket: &crate::Ticket) -> String {
    format!("{}\n\n{}", ticket.title, ticket.body)
}

fn hash(text: &str) -> String {
    crate::pull::signed::crypto::sha256_hex(text.as_bytes())
}

/// Every stored record in the repository's common store, kept after close.
/// # Errors
/// Unreadable or malformed records.
pub fn load(root: &Path) -> Result<BTreeMap<String, JevScore>, RepositoryError> {
    let dir = dir(root)?;
    let mut records = BTreeMap::new();
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(records),
        Err(e) => return Err(io(&dir, e)),
    };
    for entry in entries {
        let path = entry.map_err(|e| io(&dir, e))?.path();
        let Some(id) = path.file_name().and_then(|s| s.to_str()) else {
            return Err(invalid(&path, "invalid score filename"));
        };
        if id.starts_with('.') {
            continue;
        }
        if !valid_id(id) {
            return Err(invalid(&path, "invalid score ticket id"));
        }
        let text = crate::repository::read_record(&path)?;
        let record = serde_json::from_str(&text).map_err(|e| invalid(&path, e.to_string()))?;
        records.insert(id.to_owned(), record);
    }
    Ok(records)
}

fn locked<T>(
    root: &Path,
    action: impl FnOnce(&Path) -> Result<T, RepositoryError>,
) -> Result<T, RepositoryError> {
    let dir = dir(root)?;
    fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
    let path = dir.join(LOCK);
    let lock = docket_platform::open_private_lock(&path).map_err(|e| io(&path, e))?;
    crate::capacity::lock_within(&lock, LOCK_WAIT).map_err(|e| io(&path, e))?;
    action(&dir)
}

fn save(dir: &Path, id: &str, record: &JevScore) -> Result<(), RepositoryError> {
    let path = dir.join(id);
    let text = serde_json::to_string(record).map_err(|e| invalid(&path, e.to_string()))?;
    docket_platform::write_private_atomic(dir, &path, text.as_bytes()).map_err(|e| io(&path, e))
}

/// Tickets due a score: open (not started), approved, not epics, in the main
/// checkout, whose text has no score yet.
fn due(repo: &Repository, records: &BTreeMap<String, JevScore>) -> Vec<(String, String)> {
    repo.list(Some(Status::Open.as_str()), None)
        .into_iter()
        .filter(|t| t.ticket_type != TicketType::Epic && matches!(t.decision(), Decision::Go(_)))
        .filter_map(|ticket| {
            let text = state(ticket);
            let scored = records
                .get(&ticket.id)
                .and_then(|r| r.score.as_ref())
                .is_some_and(|s| s.body_hash == hash(&text));
            (!scored).then(|| (ticket.id.clone(), text))
        })
        .collect()
}

/// Score every due ticket of an opted-in project, one request each, stopping
/// at the first failure. Returns the scored IDs. A project not opted in, or a
/// machine without a key, sends nothing.
/// # Errors
/// Unreadable repositories or records, a busy lock, or failed writes. A
/// failed request is not an error: the ticket keeps no score.
pub fn refresh(
    root: &Path,
    settings: &Settings,
    scorer: &mut dyn Scorer,
) -> Result<Vec<String>, RepositoryError> {
    let main = Repository::main_checkout(root)?;
    let repo = Repository::load(&main)?;
    if !settings.sends(repo.prefix()) {
        return Ok(Vec::new());
    }
    locked(&main, |dir| {
        let repo = Repository::load(&main)?;
        let mut records = load(&main)?;
        let mut done = Vec::new();
        for (id, text) in due(&repo, &records) {
            let Ok(answer) = scorer.score(&text) else {
                break;
            };
            let record = records.entry(id.clone()).or_default();
            record.score = Some(Scored {
                at: jiff::Timestamp::now().to_string(),
                jev_model: answer.jev_model,
                body_hash: hash(&text),
                model_pick: answer.model_pick,
                model_confidence: answer.model_confidence,
                size_pick: answer.size_pick,
                size_confidence: answer.size_confidence,
            });
            save(dir, &id, record)?;
            done.push(id);
        }
        Ok(done)
    })
}

/// Set or clear a ticket's override, keeping its score.
/// # Errors
/// Unknown tickets, unreadable records, a busy lock or failed writes.
pub fn set_override(
    root: &Path,
    id: &str,
    value: Option<Override>,
) -> Result<JevScore, RepositoryError> {
    if Repository::load(root)?.get(id).is_none() {
        return Err(invalid(root, format!("{id}: ticket not found")));
    }
    locked(root, |dir| {
        let mut record = load(root)?.remove(id).unwrap_or_default();
        record.r#override = value;
        if record == JevScore::default() {
            let path = dir.join(id);
            match fs::remove_file(&path) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(io(&path, e)),
                Ok(()) | Err(_) => {}
            }
        } else {
            save(dir, id, &record)?;
        }
        Ok(record)
    })
}

/// After a Go or a ticket edit: score what is due with this machine's
/// settings and the hosted scorer. Best effort; Go never waits on its result.
pub fn after_write(root: &Path) {
    let Ok(settings) = docket_platform::window_config().and_then(|config| Settings::read(&config))
    else {
        return;
    };
    // Ask for the key only once this repository is known to be opted in.
    if !settings.opted_in(root) {
        return;
    }
    if let Some(mut jev) = settings.jev() {
        drop(refresh(root, &settings, &mut jev));
    }
}
