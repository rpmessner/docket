//! Where one project's settings live on this machine, and the only code that touches them.
//!
//! Every path is under `$XDG_DATA_HOME/docket` or `$XDG_CONFIG_HOME/docket`, so the agent guard
//! protects them even when `docket guard paths` cannot be asked (see `guarded_paths`).
//!
//! ```text
//! <data>/settings/projects/<project>/
//!     versions/<n>.json   every save, append-only: who, when, why, and the whole document
//!     last-good.json      the newest copy known to be readable, with when it was made
//!     draft.json          unsaved edits (the target document and the version they started from)
//!     preview.json        the last preview: the exact document a save will write
//!     machine-exceptions*.json  this machine's exceptions and their preview, never synced
//!     sync-{point,status}.json   local checkpoint and last transport observation
//! <data>/settings/sync/   private repository connection, lock and bare Git cache
//! <data>/rule-copies/<project>/<ticket>.json   a build's rules, saved once at its start
//! <data>/releases/                              reserved: release records (a later part)
//! <config>/settings-local/                      reserved guarded location
//! ```
use super::{
    flow::{self, Effect, Event, Refused, State},
    format::{CustomStep, Document, Edit, FORMAT, LATEST_TEMPLATE, Unusable, Values, words},
    preview::{self, Preview},
    rebase::{self, Conflict, Keep},
};
use crate::rules::Template;
use jiff::Timestamp;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fmt, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub mod migration;
pub mod sync;
mod ticket_rules;

pub use ticket_rules::{RuleChange, RulePreview, TicketRules};

pub(super) const SETTINGS: &str = "settings";
const RULE_COPIES: &str = "rule-copies";
const RELEASES: &str = "releases";
const LOCAL: &str = "settings-local";

/// Said on previews for projects that still use a type.
pub const NOT_FOLLOWED: &str =
    "This project still uses its type, so saving these settings does not change how it works.";

/// Every settings path, absolute: the settings store, rule copies, release records and this
/// machine's exceptions. Everything at or under each is protected from agents.
/// # Errors
/// Fails when no data or config folder is available.
pub fn guarded_paths() -> io::Result<Vec<PathBuf>> {
    let data = docket_platform::data_dir()?;
    let mut config = docket_platform::window_config()?;
    config.pop();
    let mut paths = vec![
        data.join(SETTINGS),
        data.join(RULE_COPIES),
        data.join(RELEASES),
        config.join(LOCAL),
    ];
    paths.sort_unstable();
    Ok(paths)
}

#[derive(Debug)]
pub enum Error {
    /// The state table refuses this command now.
    Refused(Refused),
    /// The stored settings cannot be read.
    Unreadable(String),
    /// A name, edit or version that cannot be used.
    Invalid(String),
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(why) => out.write_str(why.words()),
            Self::Unreadable(why) => write!(out, "These settings can't be read: {why}"),
            Self::Invalid(why) => out.write_str(why),
            Self::Io(error) => write!(out, "Couldn't save: {error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A name that is safe as a file name: no separators, no leading dot.
fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VersionFile {
    format: u32,
    number: u32,
    at: String,
    by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    restores: Option<u32>,
    document: Document,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sync: Option<sync::Checkpoint>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LastGoodFile {
    format: u32,
    number: u32,
    at: String,
    document: Document,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftFile {
    format: u32,
    base_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base_document: Option<Document>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    template_update: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    restores: Option<u32>,
    document: Document,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreviewFile {
    format: u32,
    base_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    restores: Option<u32>,
    /// The document a save writes.
    document: Document,
    preview: Preview,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    against: Option<Document>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    draft: Option<DraftFile>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    choices: BTreeMap<String, Keep>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    stale: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    conflicts: Vec<Conflict>,
}

impl PreviewFile {
    fn matches(&self, version: u32, document: &Document, draft: &DraftFile) -> bool {
        self.base_version == version
            && self.against.as_ref() == Some(document)
            && self.draft.as_ref() == Some(draft)
    }
}

/// One saved version, as history lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub version: u32,
    pub at: String,
    pub by: String,
    pub why: Option<String>,
    /// The earlier version this one put back.
    pub restores: Option<u32>,
}

/// A readable version and whether restoring it would change the current document.
#[derive(Clone, Debug)]
pub struct HistoryRow {
    pub entry: Entry,
    pub same_as_current: bool,
}

/// Browsable history. A damaged version is reported, not treated as empty history.
#[derive(Clone, Debug)]
pub struct History {
    pub rows: Vec<HistoryRow>,
    pub unavailable: Vec<String>,
}

/// The newest copy known to be readable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastGood {
    pub version: u32,
    pub made_at: String,
    pub age_seconds: i64,
    #[serde(skip)]
    pub document: Document,
}

/// What a read of the stored settings found.
#[derive(Clone, Debug)]
pub enum Reading {
    Readable {
        /// `0` while nothing has been saved: the starting document stands in.
        version: u32,
        document: Document,
    },
    Unreadable {
        reason: String,
        last_good: Option<LastGood>,
    },
}

/// The settings a reader of the rules should use, and where they came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effective {
    Current(Values),
    /// The stored settings can't be read: the last good copy, and its age in seconds.
    LastGood {
        values: Values,
        age_seconds: i64,
    },
}

impl Effective {
    #[must_use]
    pub fn values(&self) -> &Values {
        match self {
            Self::Current(values) | Self::LastGood { values, .. } => values,
        }
    }
}

impl Reading {
    /// `None` means no readable settings and no last good copy: everything needs Approve.
    #[must_use]
    pub fn effective(&self) -> Option<Effective> {
        match self {
            Self::Readable { document, .. } => match document.values() {
                Ok(values) => Some(Effective::Current(values)),
                Err(_unusable) => None,
            },
            Self::Unreadable { last_good, .. } => {
                let good = last_good.as_ref()?;
                match good.document.values() {
                    Ok(values) => Some(Effective::LastGood {
                        values,
                        age_seconds: good.age_seconds,
                    }),
                    Err(_unusable) => None,
                }
            }
        }
    }
}

/// What is happening to the owner's edits, in the spec's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Viewing,
    Unsaved,
    Preview,
    CantRead,
}

impl From<State> for Phase {
    fn from(state: State) -> Self {
        match state {
            State::Viewing => Self::Viewing,
            State::Unsaved => Self::Unsaved,
            State::Preview => Self::Preview,
            State::CantRead => Self::CantRead,
        }
    }
}

/// Builds and pull requests a change reaches. `running_builds` lists builds with a rule copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effects {
    pub enforced: bool,
    pub note: String,
    pub running_builds: Vec<String>,
    pub open_pull_requests: Vec<String>,
}

/// Moving to a newer version of the same template, keeping explicit owner values.
#[derive(Clone, Debug, Serialize)]
pub struct TemplateUpdate {
    pub template: Template,
    pub from: u32,
    pub to: u32,
    pub kept: BTreeMap<String, String>,
}

impl TemplateUpdate {
    fn from_preview(file: &PreviewFile) -> Option<Self> {
        let draft = file.draft.as_ref().filter(|d| d.template_update)?;
        let stored = file.against.as_ref()?;
        let target = &file.document;
        if stored.template != target.template
            || target.template_version <= stored.template_version
            || draft.document.template_version != target.template_version
        {
            return None;
        }
        let c = &target.changed;
        let pairs = [
            ("go", c.go.map(|v| words::go(v).into())),
            ("design_pick", c.design_pick.map(|v| words::pick(v).into())),
            ("design", c.design.map(|v| words::when(v).into())),
            ("review", c.review.map(|v| words::when(v).into())),
            (
                "visual_skips_review",
                c.visual_skips_review.map(|v| v.to_string()),
            ),
            ("try_it", c.try_it.map(|v| words::when(v).into())),
            ("approve", c.approve.map(|v| words::when(v).into())),
            ("checklist", c.checklist.as_ref().map(rebase::checklist)),
        ];
        Some(Self {
            template: target.template,
            from: stored.template_version,
            to: target.template_version,
            kept: pairs
                .into_iter()
                .filter_map(|(key, v)| Some((key.into(), v?)))
                .collect(),
        })
    }
}

/// A preview and what it was computed from.
#[derive(Clone, Debug, Serialize)]
pub struct Shown {
    pub project: String,
    /// The stored version the preview was computed against.
    pub base_version: u32,
    pub restores: Option<u32>,
    #[serde(flatten)]
    pub preview: Preview,
    pub effects: Effects,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stale: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<Conflict>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_update: Option<TemplateUpdate>,
    #[serde(skip)]
    file: Box<PreviewFile>,
}

#[derive(Clone, Debug)]
pub enum Saved {
    Written {
        version: u32,
    },
    /// The stored settings changed since the preview. Nothing was written; here is a new one.
    Changed(Box<Shown>),
}

/// A rule copy: the rules a build started under (decision 38).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleCopy {
    pub format: u32,
    pub ticket: String,
    pub project: String,
    /// The saved version it was copied from; `0` when the project had saved nothing.
    pub settings_version: u32,
    pub saved_at: String,
    /// `saved`, `starting_template` or `last_good` (the stored settings could not be read).
    pub source: String,
    pub values: Values,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_steps: Vec<CustomStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_step: Option<CustomStep>,
}

#[derive(Clone, Debug)]
pub enum Copied {
    Saved(RuleCopy),
    /// The build already has a copy, which is never replaced.
    Existing(RuleCopy),
    /// Nothing readable and no last good copy: the build has no copy, so every merge needs
    /// the owner's Approve.
    None(String),
}

/// One project's settings on this machine.
#[derive(Debug)]
pub struct Store {
    project: String,
    dir: PathBuf,
    copies: PathBuf,
    sync_home: PathBuf,
    shared: bool,
}

fn read_json<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn write_json(path: &Path, value: &impl Serialize, replace: bool) -> io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("a settings file needs a folder"))?;
    fs::create_dir_all(dir)?;
    let mut file = NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut file, value).map_err(io::Error::other)?;
    file.write_all(b"\n")?;
    file.as_file().sync_all()?;
    if replace {
        file.persist(path).map_err(|e| e.error)?;
    } else {
        file.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(())
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

impl Store {
    /// The store for `project` under this machine's data folder.
    /// # Errors
    /// Fails for a project name that is not a safe file name, or with no data folder.
    pub fn open(project: &str) -> Result<Self, Error> {
        Self::at(&docket_platform::data_dir()?, project)
    }

    /// The store for `project` under `data` (the folder `data_dir` names).
    /// # Errors
    /// Fails for a project name that is not a safe file name.
    pub fn at(data: &Path, project: &str) -> Result<Self, Error> {
        if !name_ok(project) {
            return Err(Error::Invalid(format!(
                "{project:?} is not a usable project name"
            )));
        }
        Ok(Self {
            project: project.to_owned(),
            dir: data.join(SETTINGS).join("projects").join(project),
            copies: data.join(RULE_COPIES).join(project),
            sync_home: data.join(SETTINGS).join("sync"),
            shared: false,
        })
    }

    /// Where a build records that settings started a ticket alone, under the guarded settings folder.
    /// One file per ticket id; the type is fixed from then on (docket-n0r.4).
    #[must_use]
    pub fn started_alone_dir(&self) -> PathBuf {
        // Under `data/settings`, a path the guard lists, so an agent cannot forge a marker.
        self.dir
            .parent()
            .and_then(Path::parent)
            .unwrap_or(&self.dir)
            .join("started-alone")
            .join(&self.project)
    }

    #[must_use]
    pub fn project(&self) -> &str {
        &self.project
    }

    fn versions(&self) -> PathBuf {
        self.dir.join("versions")
    }

    fn version_path(&self, number: u32) -> PathBuf {
        self.versions().join(format!("{number}.json"))
    }

    fn numbers(&self) -> io::Result<Vec<u32>> {
        let mut numbers = Vec::new();
        let files = match fs::read_dir(self.versions()) {
            Ok(files) => files,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(numbers),
            Err(e) => return Err(e),
        };
        for file in files {
            let path = file?.path();
            let stem = path.file_stem().and_then(|s| s.to_str());
            if let Some(Ok(number)) = stem.map(str::parse::<u32>)
                && path.extension().is_some_and(|e| e == "json")
            {
                numbers.push(number);
            }
        }
        numbers.sort_unstable();
        Ok(numbers)
    }

    fn version_file(&self, number: u32) -> Result<VersionFile, String> {
        let file: VersionFile = read_json(&self.version_path(number))
            .map_err(|e| format!("version {number}: {e}"))?
            .ok_or_else(|| format!("version {number} is missing"))?;
        if file.format != FORMAT {
            return Err(format!(
                "version {number}: {}",
                Unusable::Format(file.format)
            ));
        }
        if file.number != number {
            return Err(format!(
                "version {number} carries the number {}",
                file.number
            ));
        }
        Ok(file)
    }

    fn document_of(&self, number: u32, document: &Document) -> Result<Document, String> {
        let document = document
            .clone()
            .check()
            .map_err(|e| format!("version {number}: {e}"))?;
        if document.project == self.project {
            Ok(document)
        } else {
            Err(format!("version {number} belongs to another project"))
        }
    }

    fn last_good(&self, now: Timestamp) -> Option<LastGood> {
        let Ok(Some(file)) = read_json::<LastGoodFile>(&self.dir.join("last-good.json")) else {
            return None;
        };
        if file.format != FORMAT {
            return None;
        }
        let (Ok(document), Ok(at)) = (
            self.document_of(file.number, &file.document),
            file.at.parse::<Timestamp>(),
        ) else {
            return None;
        };
        Some(LastGood {
            version: file.number,
            age_seconds: now.as_second().saturating_sub(at.as_second()).max(0),
            made_at: file.at,
            document,
        })
    }

    /// Reads the stored settings. A project that has saved nothing reads as its starting
    /// document at version 0.
    #[must_use]
    pub fn read(&self, now: Timestamp) -> Reading {
        let unreadable = |reason: String| Reading::Unreadable {
            reason,
            last_good: self.last_good(now),
        };
        let numbers = match self.numbers() {
            Ok(numbers) => numbers,
            Err(e) => return unreadable(e.to_string()),
        };
        if let Some(good) = self.last_good(now)
            && numbers.last().is_none_or(|&latest| latest < good.version)
        {
            return Reading::Unreadable {
                reason: format!("version {} is missing", good.version),
                last_good: Some(good),
            };
        }
        let Some(&newest) = numbers.last() else {
            return Reading::Readable {
                version: 0,
                document: Document::starting(&self.project, Template::Production),
            };
        };
        match self
            .version_file(newest)
            .and_then(|file| self.document_of(newest, &file.document))
        {
            Ok(document) => Reading::Readable {
                version: newest,
                document,
            },
            Err(reason) => unreadable(reason),
        }
    }

    /// Saved rules, with the stricter values for any overlapping edits until a choice is saved.
    /// If current settings are unreadable, only the last good copy is trusted.
    #[must_use]
    pub fn effective(&self, now: Timestamp) -> Option<Effective> {
        self.effective_source(now).map(|(_, effective)| effective)
    }

    /// Read the document's metadata and its effective rules from the same settings read.
    pub(crate) fn effective_source(&self, now: Timestamp) -> Option<(Document, Effective)> {
        self.effective_reading(self.read_for_rules(now))
    }

    pub(crate) fn effective_reading(&self, reading: Reading) -> Option<(Document, Effective)> {
        match reading {
            Reading::Readable { version, document } => {
                let Ok(values) = self.current_values(version, &document) else {
                    return None;
                };
                Some((document, Effective::Current(values)))
            }
            Reading::Unreadable { last_good, .. } => {
                let good = last_good?;
                let Ok(values) = good.document.values() else {
                    return None;
                };
                Some((
                    good.document,
                    Effective::LastGood {
                        values,
                        age_seconds: good.age_seconds,
                    },
                ))
            }
        }
    }

    fn current_values(&self, version: u32, rules: &Document) -> Result<Values, Error> {
        let values = rules
            .values()
            .map_err(|error| Error::Unreadable(error.to_string()))?;
        let Some(draft) = self.draft() else {
            return Ok(values);
        };
        let base = self.draft_base(&draft)?;
        // A machine exception is not a newer saved edit. Detect overlap against the
        // saved document for this immutable version, not the overlaid rules.
        let stored = if version == 0 {
            Document::starting(&self.project, Template::Production)
        } else {
            let file = self.version_file(version).map_err(Error::Unreadable)?;
            self.document_of(version, &file.document)
                .map_err(Error::Unreadable)?
        };
        if version == draft.base_version && stored == base {
            return Ok(values);
        }
        let plan = rebase::rebase_with_rules(
            &base,
            &draft.document,
            &stored,
            draft.restores.is_some(),
            &BTreeMap::new(),
            &values,
        )
        .map_err(|error| Error::Unreadable(error.to_string()))?;
        Ok(plan.meanwhile)
    }

    fn draft(&self) -> Option<DraftFile> {
        match read_json::<DraftFile>(&self.dir.join("draft.json")) {
            Ok(Some(draft)) if draft.format == FORMAT => Some(draft),
            _ => None,
        }
    }

    fn stored_preview(&self) -> Option<PreviewFile> {
        match read_json::<PreviewFile>(&self.dir.join("preview.json")) {
            Ok(Some(preview)) if preview.format == FORMAT => Some(preview),
            _ => None,
        }
    }

    /// What is happening to the owner's edits.
    #[must_use]
    pub fn phase(&self, now: Timestamp) -> Phase {
        self.state(&self.read(now)).into()
    }

    fn state(&self, reading: &Reading) -> State {
        if matches!(reading, Reading::Unreadable { .. }) {
            State::CantRead
        } else if self.draft().is_some() && self.stored_preview().is_some() {
            State::Preview
        } else if self.draft().is_some() {
            State::Unsaved
        } else {
            State::Viewing
        }
    }

    /// The unsaved edits, if any.
    #[must_use]
    pub fn unsaved(&self) -> Option<Document> {
        self.draft().map(|draft| draft.document)
    }

    fn run(&self, reading: &Reading, event: Event) -> Result<&'static [Effect], Error> {
        flow::step(self.state(reading), event)
            .map(|step| step.effects)
            .map_err(|why| match (why, reading) {
                (Refused::CantRead, Reading::Unreadable { reason, .. }) => {
                    Error::Unreadable(reason.clone())
                }
                (why, _) => Error::Refused(why),
            })
    }

    fn lock(&self) -> io::Result<fs::File> {
        fs::create_dir_all(&self.dir)?;
        let file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.dir.join("edit.lock"))?;
        file.lock()?;
        Ok(file)
    }

    fn drop_edits(&self, effects: &[Effect]) -> io::Result<()> {
        if effects.contains(&Effect::DropDraft) {
            remove(&self.dir.join("draft.json"))?;
        }
        if effects.contains(&Effect::DropPreview) {
            remove(&self.dir.join("preview.json"))?;
        }
        Ok(())
    }

    /// Applies `edits` to the unsaved edits, or to the stored settings when there are none.
    /// Edits that bring the settings back to what is stored leave nothing unsaved.
    /// # Errors
    /// Refused while settings can't be read; invalid edits; a failed write.
    pub fn change(&self, edits: &[Edit], now: Timestamp) -> Result<Phase, Error> {
        let _lock = self.lock()?;
        let reading = self.read(now);
        let effects = self.run(&reading, Event::Change)?;
        let Reading::Readable { version, document } = &reading else {
            return Err(Error::Refused(Refused::CantRead));
        };
        let draft = self.draft();
        let mut target = draft
            .as_ref()
            .map_or_else(|| document.clone(), |d| d.document.clone());
        let base = draft.as_ref().map_or(*version, |d| d.base_version);
        let restores = draft.as_ref().and_then(|d| d.restores);
        for edit in edits {
            edit.apply(&mut target)
                .map_err(|e| Error::Invalid(e.to_string()))?;
        }
        target.values().map_err(|e| Error::Invalid(e.to_string()))?;
        if &target == document {
            if draft.is_none() {
                return Ok(Phase::Viewing);
            }
            if edits
                .iter()
                .any(|edit| matches!(edit, Edit::CustomSteps { .. } | Edit::ReplaceInstall { .. }))
            {
                self.drop_edits(self.run(&reading, Event::Discard)?)?;
                return Ok(Phase::Viewing);
            }
        }
        // A restore keeps saying so only while its document is untouched.
        write_json(
            &self.dir.join("draft.json"),
            &DraftFile {
                format: FORMAT,
                base_version: base,
                base_document: draft
                    .as_ref()
                    .map_or_else(|| Some(document.clone()), |d| d.base_document.clone()),
                template_update: edits.is_empty() && draft.is_some_and(|d| d.template_update),
                restores: restores.filter(|_| edits.is_empty()),
                document: target,
            },
            true,
        )?;
        remove(&self.dir.join("preview.json"))?;
        debug_assert!(effects.contains(&Effect::WriteDraft));
        Ok(Phase::Unsaved)
    }

    /// Drops the unsaved edits and any preview.
    /// # Errors
    /// A failed removal.
    pub fn discard(&self, now: Timestamp) -> Result<Phase, Error> {
        let _lock = self.lock()?;
        let reading = self.read(now);
        let effects = self.run(&reading, Event::Discard)?;
        self.drop_edits(effects)?;
        Ok(self.phase(now))
    }

    fn effects(&self) -> Effects {
        let mut running_builds: Vec<String> = fs::read_dir(&self.copies)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                (path.extension().is_some_and(|e| e == "json"))
                    .then(|| path.file_stem()?.to_str().map(str::to_owned))
                    .flatten()
            })
            .collect();
        running_builds.sort_unstable();
        let enforced = self.follows();
        let note = if enforced {
            "At merge, open pull requests use the stricter of their build’s starting rules and the project’s settings."
        } else {
            NOT_FOLLOWED
        };
        Effects {
            enforced,
            note: note.to_owned(),
            running_builds,
            open_pull_requests: Vec::new(),
        }
    }

    fn shown(&self, file: &PreviewFile) -> Shown {
        Shown {
            project: self.project.clone(),
            base_version: file.base_version,
            restores: file.restores,
            preview: file.preview.clone(),
            effects: self.effects(),
            stale: file.stale,
            conflicts: file.conflicts.clone(),
            template_update: TemplateUpdate::from_preview(file),
            file: Box::new(file.clone()),
        }
    }

    fn draft_base(&self, draft: &DraftFile) -> Result<Document, Error> {
        if let Some(base) = &draft.base_document {
            return self
                .document_of(draft.base_version, base)
                .map_err(Error::Unreadable);
        }
        if draft.base_version == 0 {
            return Ok(Document::starting(&self.project, Template::Production));
        }
        self.version_file(draft.base_version)
            .and_then(|file| self.document_of(draft.base_version, &file.document))
            .map_err(Error::Unreadable)
    }

    fn write_preview(
        &self,
        version: u32,
        stored: &Document,
        draft: &DraftFile,
        choices: BTreeMap<String, Keep>,
    ) -> Result<Shown, Error> {
        let base = self.draft_base(draft)?;
        let stale = version != draft.base_version || *stored != base;
        let (target, conflicts) = if stale {
            let plan = rebase::rebase(
                &base,
                &draft.document,
                stored,
                draft.restores.is_some(),
                &choices,
            )
            .map_err(|e| Error::Invalid(e.to_string()))?;
            (plan.target, plan.conflicts)
        } else {
            (draft.document.clone(), Vec::new())
        };
        let file = PreviewFile {
            format: FORMAT,
            base_version: version,
            restores: draft.restores.filter(|_| target == draft.document),
            preview: preview::preview(stored, &target)
                .map_err(|e| Error::Invalid(e.to_string()))?,
            document: target,
            against: Some(stored.clone()),
            draft: Some(draft.clone()),
            choices,
            stale,
            conflicts,
        };
        write_json(&self.dir.join("preview.json"), &file, true)?;
        Ok(self.shown(&file))
    }

    /// Reads the stored settings, works out the effect of the unsaved edits and keeps it. A save
    /// writes exactly what this shows.
    /// # Errors
    /// Refused with nothing to preview or while settings can't be read.
    pub fn preview(&self, now: Timestamp) -> Result<Shown, Error> {
        let _lock = self.lock()?;
        let reading = self.read(now);
        self.run(&reading, Event::Preview)?;
        let (Reading::Readable { version, document }, Some(draft)) = (&reading, self.draft())
        else {
            return Err(Error::Refused(Refused::NothingToPreview));
        };
        let choices = self
            .stored_preview()
            .filter(|file| file.matches(*version, document, &draft))
            .map_or_else(BTreeMap::new, |file| file.choices);
        self.write_preview(*version, document, &draft, choices)
    }

    /// Resolves one overlap and generates a fresh preview without saving.
    /// # Errors
    /// Unreadable settings, no preview, unknown conflict or failed write.
    pub fn resolve(&self, setting: &str, keep: Keep, now: Timestamp) -> Result<Shown, Error> {
        let _lock = self.lock()?;
        let reading = self.read(now);
        self.run(&reading, Event::SaveStale)?;
        let (Reading::Readable { version, document }, Some(draft), Some(file)) =
            (&reading, self.draft(), self.stored_preview())
        else {
            return Err(Error::Refused(Refused::NoPreview));
        };
        if !file.matches(*version, document, &draft) {
            return self.write_preview(*version, document, &draft, BTreeMap::new());
        }
        if !file.conflicts.iter().any(|c| c.setting == setting) {
            return Err(Error::Invalid(format!(
                "No unresolved choice for {setting}."
            )));
        }
        let mut choices = file.choices;
        choices.insert(setting.to_owned(), keep);
        self.write_preview(*version, document, &draft, choices)
    }

    /// Writes the previewed document as a new version, if the stored settings are still the ones
    /// the preview was computed against. Otherwise writes nothing and returns a new preview.
    /// # Errors
    /// Refused without a preview or while settings can't be read; a failed write keeps the edits.
    pub fn save(&self, why: Option<&str>, now: Timestamp) -> Result<Saved, Error> {
        let result = self.save_local(why, now)?;
        if matches!(result, Saved::Written { .. }) {
            let _status = self.sync(now);
        }
        Ok(result)
    }

    /// Save locally, leaving publication to the caller.
    /// # Errors
    /// The same local save errors as [`Self::save`].
    pub fn save_local(&self, why: Option<&str>, now: Timestamp) -> Result<Saved, Error> {
        self.save_preview(None, why, now)
    }

    /// Saves only the preview this window actually showed, not another window's draft.
    /// Publication is left to the caller's background sync.
    /// # Errors
    /// No preview, unreadable settings, unresolved choices or a failed write.
    pub fn save_shown(
        &self,
        shown: &Shown,
        why: Option<&str>,
        now: Timestamp,
    ) -> Result<Saved, Error> {
        self.save_preview(Some(&shown.file), why, now)
    }

    fn save_preview(
        &self,
        expected: Option<&PreviewFile>,
        why: Option<&str>,
        now: Timestamp,
    ) -> Result<Saved, Error> {
        let _sync = self.sync_lock()?;
        let _edit = self.lock()?;
        let reading = self.read(now);
        let (Reading::Readable { version, document }, Some(file), Some(draft)) =
            (&reading, self.stored_preview(), self.draft())
        else {
            self.run(&reading, Event::Save)?;
            return Err(Error::Refused(Refused::NoPreview));
        };
        if !file.matches(*version, document, &draft) {
            self.run(&reading, Event::SaveStale)?;
            return self
                .write_preview(*version, document, &draft, BTreeMap::new())
                .map(|shown| Saved::Changed(Box::new(shown)));
        }
        if expected.is_some_and(|expected| *expected != file) {
            return Ok(Saved::Changed(Box::new(self.shown(&file))));
        }
        if !file.conflicts.is_empty() {
            return Err(Error::Invalid(
                "Choose which values to keep before saving.".into(),
            ));
        }
        let effects = self.run(&reading, Event::Save)?;
        if file.document == *document {
            return Err(Error::Invalid(
                "No setting would change, so there is nothing to save. Run settings discard."
                    .to_owned(),
            ));
        }
        let number = version.saturating_add(1);
        let sync = self.saved_checkpoint(*version, &file.document)?;
        let written = self.write_version(VersionFile {
            format: FORMAT,
            number,
            at: now.to_string(),
            by: "owner".to_owned(),
            why: why
                .map(str::trim)
                .filter(|w| !w.is_empty())
                .map(str::to_owned),
            restores: file.restores,
            document: file.document,
            sync,
        });
        if let Err(error) = written {
            if error.kind() == io::ErrorKind::AlreadyExists {
                // Another save won the race between the read and the write.
                let reading = self.read(now);
                if let Reading::Readable { version, document } = &reading {
                    self.run(&reading, Event::SaveStale)?;
                    return self
                        .write_preview(*version, document, &draft, BTreeMap::new())
                        .map(|shown| Saved::Changed(Box::new(shown)));
                }
            }
            let failed = self.run(&reading, Event::SaveFailed)?;
            self.drop_edits(failed)?;
            return Err(error.into());
        }
        self.drop_edits(effects)?;
        Ok(Saved::Written { version: number })
    }

    fn saved_checkpoint(
        &self,
        version: u32,
        document: &Document,
    ) -> Result<Option<sync::Checkpoint>, Error> {
        if !self.shared || version == 0 {
            return Ok(None);
        }
        let previous = self.version_file(version).map_err(Error::Unreadable)?;
        self.checkpoint_for_save(&previous, document).map(Some)
    }

    fn write_version(&self, file: VersionFile) -> io::Result<()> {
        self.write_version_record(&file)?;
        self.write_last_good(file.number, file.document, file.at)
    }

    fn write_version_record(&self, file: &VersionFile) -> io::Result<()> {
        write_json(&self.version_path(file.number), file, false)
    }

    fn write_last_good(&self, number: u32, document: Document, at: String) -> io::Result<()> {
        write_json(
            &self.dir.join("last-good.json"),
            &LastGoodFile {
                format: FORMAT,
                number,
                at,
                document,
            },
            true,
        )
    }

    /// Previews an update to the latest shipped version of the current template.
    /// # Errors
    /// No newer template, edits pending, unreadable settings, or a failed draft write.
    pub fn preview_template_update(&self, now: Timestamp) -> Result<Shown, Error> {
        self.preview_template_to(LATEST_TEMPLATE, now)
    }

    pub(super) fn preview_template_to(&self, to: u32, now: Timestamp) -> Result<Shown, Error> {
        let _lock = self.lock()?;
        let reading = self.read(now);
        let effects = self.run(&reading, Event::TemplateUpdate)?;
        let Reading::Readable { version, document } = reading else {
            return Err(Error::Refused(Refused::CantRead));
        };
        if to <= document.template_version {
            return Err(Error::Invalid("No newer template is available.".into()));
        }
        let mut target = document.clone();
        target.template_version = to;
        target
            .base()
            .map_err(|err| Error::Invalid(err.to_string()))?;
        let draft = DraftFile {
            format: FORMAT,
            base_version: version,
            base_document: Some(document.clone()),
            template_update: true,
            restores: None,
            document: target,
        };
        debug_assert!(effects.contains(&Effect::WriteDraft));
        write_json(&self.dir.join("draft.json"), &draft, true)?;
        self.write_preview(version, &document, &draft, BTreeMap::new())
    }

    /// Puts an earlier version's settings in as unsaved edits and previews them. Saving them
    /// writes a new version that says which one it restores.
    /// # Errors
    /// Refused while settings can't be read or with unsaved edits; an unknown or unreadable
    /// version; a version that is already the current one.
    pub fn restore(&self, number: u32, now: Timestamp) -> Result<Shown, Error> {
        let _lock = self.lock()?;
        let reading = self.read(now);
        let effects = self.run(&reading, Event::Restore)?;
        let Reading::Readable { version, document } = &reading else {
            return Err(Error::Refused(Refused::CantRead));
        };
        let mut old = self
            .version_file(number)
            .and_then(|file| self.document_of(number, &file.document))
            .map_err(Error::Invalid)?;
        // The move imports protected folders independently of settings edits. Restoring an
        // earlier edit must not discard that import when the old document predates the move.
        old.protected_paths.clone_from(&document.protected_paths);
        if &old == document {
            return Err(Error::Invalid(format!(
                "Version {number} has the same settings as the current version {version}."
            )));
        }
        let draft = DraftFile {
            format: FORMAT,
            base_version: *version,
            base_document: Some(document.clone()),
            template_update: false,
            restores: Some(number),
            document: old,
        };
        write_json(&self.dir.join("draft.json"), &draft, true)?;
        debug_assert!(effects.contains(&Effect::WritePreview));
        self.write_preview(*version, document, &draft, BTreeMap::new())
    }

    /// The last stored preview, without rewriting it against settings the owner has not seen.
    #[must_use]
    pub fn last_preview(&self) -> Option<Shown> {
        self.draft()?;
        self.stored_preview().map(|file| self.shown(&file))
    }

    fn history_entry(&self, number: u32) -> Result<(Entry, Document), String> {
        let file = self.version_file(number)?;
        let document = self.document_of(number, &file.document)?;
        Ok((
            Entry {
                version: number,
                at: file.at,
                by: file.by,
                why: file.why,
                restores: file.restores,
            },
            document,
        ))
    }

    /// Readable versions, oldest first, with the numbers of any unavailable versions.
    /// # Errors
    /// The history directory cannot be read.
    pub fn browse_history(&self, now: Timestamp) -> Result<History, Error> {
        let current = match self.read(now) {
            Reading::Readable { document, .. } => Some(document),
            Reading::Unreadable { .. } => None,
        };
        let mut history = History {
            rows: Vec::new(),
            unavailable: Vec::new(),
        };
        for number in self
            .numbers()
            .map_err(|e| Error::Unreadable(e.to_string()))?
        {
            match self.history_entry(number) {
                Ok((entry, document)) => history.rows.push(HistoryRow {
                    entry,
                    same_as_current: current.as_ref() == Some(&document),
                }),
                Err(_) => history.unavailable.push(number.to_string()),
            }
        }
        Ok(history)
    }

    /// Every saved version, oldest first.
    /// # Errors
    /// An unreadable store, or a version file that cannot be read.
    pub fn history(&self) -> Result<Vec<Entry>, Error> {
        self.numbers()?
            .into_iter()
            .map(|number| {
                self.history_entry(number)
                    .map(|(entry, _)| entry)
                    .map_err(Error::Unreadable)
            })
            .collect()
    }

    /// Where the build's rule copy is (or would be) kept.
    #[must_use]
    pub fn copy_path(&self, ticket: &str) -> PathBuf {
        match migration::cutover_path(self, ticket) {
            Ok(Some(path)) => path,
            Ok(None) | Err(_) => self.copies.join(format!("{ticket}.json")),
        }
    }

    /// The marker that says this project's merges follow its settings: the file `follows` in
    /// the project's settings folder, which the guard already protects. It is published last,
    /// after storing the imported document and the copies for builds already underway.
    #[must_use]
    pub fn follows_path(&self) -> PathBuf {
        self.dir.join("follows")
    }

    /// Whether this project uses settings. After the last move, new projects also use settings
    /// and start from Production.
    #[must_use]
    pub fn follows(&self) -> bool {
        self.follows_path().is_file() || migration::finished(self)
    }

    /// The build's rule copy if it has one. Unlike `rule_copy` this never creates one, so a
    /// merge check can't hand a build rules it did not start under.
    /// # Errors
    /// An unusable ticket name, or a copy that exists and can't be read.
    pub fn existing_copy(&self, ticket: &str) -> Result<Option<RuleCopy>, Error> {
        if !name_ok(ticket) {
            return Err(Error::Invalid(format!(
                "{ticket:?} is not a usable ticket ID"
            )));
        }
        if let Some(path) = migration::cutover_path(self, ticket)? {
            return read_json::<RuleCopy>(&path)?.map(Some).ok_or_else(|| {
                Error::Unreadable("this build's pre-move rules are missing".to_owned())
            });
        }
        read_json::<RuleCopy>(&self.copies.join(format!("{ticket}.json")))
            .map_err(|e| Error::Unreadable(format!("this build's rule copy can't be read: {e}")))
    }

    /// Saves the rules a build starts under, once. The copy is never replaced, and it takes the
    /// stored settings, the last good copy when they can't be read, or nothing (then the build
    /// has no copy and every merge needs the owner's Approve).
    /// # Errors
    /// An unusable ticket name, an existing copy that cannot be read, or a failed write.
    pub fn rule_copy(&self, ticket: &str, now: Timestamp) -> Result<Copied, Error> {
        if !name_ok(ticket) {
            return Err(Error::Invalid(format!(
                "{ticket:?} is not a usable ticket ID"
            )));
        }
        let _lock = self.lock()?;
        if let Some(copy) = self.existing_copy(ticket)? {
            return Ok(Copied::Existing(copy));
        }
        let path = self.copy_path(ticket);
        let (version, document, source) = match self.read_for_rules(now) {
            Reading::Readable {
                version: 0,
                document,
            } => (0, document, "starting_template"),
            Reading::Readable { version, document } => (version, document, "saved"),
            Reading::Unreadable { reason, last_good } => match last_good {
                Some(good) => (good.version, good.document, "last_good"),
                None => return Ok(Copied::None(reason)),
            },
        };
        let values = if source == "last_good" {
            document
                .values()
                .map_err(|error| Error::Unreadable(error.to_string()))
        } else {
            self.current_values(version, &document)
        };
        let values = match values {
            Ok(values) => values,
            Err(error) => return Ok(Copied::None(error.to_string())),
        };
        let copy = RuleCopy {
            format: FORMAT,
            ticket: ticket.to_owned(),
            project: self.project.clone(),
            settings_version: version,
            saved_at: now.to_string(),
            source: source.to_owned(),
            values,
            custom_steps: document.custom_steps,
            install_step: document.install_step,
        };
        match write_json(&path, &copy, false) {
            Ok(()) => Ok(Copied::Saved(copy)),
            // Two starts at once: the first copy stands.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                Ok(Copied::Existing(read_json(&path)?.ok_or_else(|| {
                    Error::Unreadable("the rule copy disappeared".to_owned())
                })?))
            }
            Err(e) => Err(e.into()),
        }
    }
}
