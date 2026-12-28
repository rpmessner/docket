//! Preview and commit the switch from a factory type to a project settings document.
use super::{
    Error, LastGoodFile, Reading, RuleCopy, Store, VersionFile, read_json, remove, write_json,
};
use crate::{
    Repository, Status, config,
    pull::{
        merge_types::{FactoryPolicy, valid_paths},
        receipt::skills_checkout,
    },
    rules::{Settings, Template, When},
    settings::{Document, Values, format::FORMAT},
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// Registry and store for one main checkout. Commands always reread both.
#[derive(Clone, Debug)]
pub struct Project {
    data: PathBuf,
    registry: PathBuf,
    main: PathBuf,
    repos: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overview {
    UsesType { template: Template, fallback: bool },
    MayReturn { remaining: usize },
    Finished,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    Runner,
    Coordinator,
}

/// The complete comparison, including settings that the two displayed example tickets do
/// not exercise. Confirmation also checks that this exact preview is still current.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    pub before: Settings,
    pub after: Settings,
    pub template: Template,
    pub settings_template: Template,
    pub fallback: bool,
    pub before_paths: Vec<String>,
    pub after_paths: Vec<String>,
    pub before_handler: Handler,
    pub after_handler: Handler,
    pub differences: Vec<&'static str>,
    key: String,
    legacy_kind: Option<String>,
    original: Document,
    proposed: Document,
    version: u32,
}

impl Comparison {
    #[must_use]
    pub fn can_confirm(&self) -> bool {
        self.before == self.after
            && self.before_paths == self.after_paths
            && self.before_handler == self.after_handler
            && self.differences.is_empty()
    }
}

fn invalid(text: impl Into<String>) -> Error {
    Error::Invalid(text.into())
}

fn template_of(kind: Option<&str>) -> (Template, bool) {
    match kind {
        Some("production") => (Template::Production, false),
        Some("personal") => (Template::Personal, false),
        Some("prototyping") => (Template::Prototyping, false),
        _ => (Template::Production, true),
    }
}

impl Project {
    #[must_use]
    pub fn at(data: &Path, registry: &Path, main: &Path, repos: &[PathBuf]) -> Self {
        Self {
            data: data.into(),
            registry: registry.into(),
            main: main.into(),
            repos: repos.into(),
        }
    }

    fn registration(&self) -> Result<config::ProjectMergeSettings, Error> {
        config::read_project_merge_settings(&self.main, Some(&self.registry))
            .ok_or_else(|| invalid("This project's registration could not be read."))
    }

    fn store(&self, key: &str) -> Result<Store, Error> {
        Ok(Store::at(&self.data, key)?.for_checkout(&self.main, &self.registry))
    }

    fn remaining(&self) -> Result<usize, Error> {
        let keys =
            config::registered_project_keys(&self.registry).map_err(|e| invalid(e.to_string()))?;
        keys.into_iter().try_fold(0_usize, |count, key| {
            let store = Store::at(&self.data, &key)?;
            Ok(count.saturating_add(usize::from(!store.follows())))
        })
    }

    /// Which move controls the project has now.
    /// # Errors
    /// Unreadable or ambiguous project registry.
    pub fn overview(&self) -> Result<Overview, Error> {
        let registration = self.registration()?;
        let store = Store::at(&self.data, &registration.key)?;
        if !store.follows() {
            let (template, fallback) = template_of(registration.kind.as_deref());
            return Ok(Overview::UsesType { template, fallback });
        }
        match self.remaining()? {
            0 => Ok(Overview::Finished),
            remaining => Ok(Overview::MayReturn { remaining }),
        }
    }

    /// Which build handler can use the active source's rules.
    /// # Errors
    /// The project or its active settings cannot be read.
    pub fn handler(&self, now: Timestamp) -> Result<Handler, Error> {
        let registration = self.registration()?;
        let store = self.store(&registration.key)?;
        if template_of(registration.kind.as_deref()).1 {
            return Ok(Handler::Coordinator);
        }
        if !store.follows() {
            return Ok(Handler::Runner);
        }
        let (doc, effective) = store
            .effective_source(now)
            .ok_or_else(|| invalid("The project's settings could not be read."))?;
        let base = doc.base().map_err(|e| invalid(e.to_string()))?;
        Ok(
            if effective.values().settings() != base
                || !doc.custom_steps.is_empty()
                || doc.install_step.is_some()
            {
                Handler::Coordinator
            } else {
                Handler::Runner
            },
        )
    }

    /// Read the old rules and the settings that would replace them, without writing anything.
    /// # Errors
    /// Refuses a moved project or an unreadable comparison.
    pub fn compare(&self, now: Timestamp) -> Result<Comparison, Error> {
        let registration = self.registration()?;
        let store = self.store(&registration.key)?;
        if store.follows() {
            return Err(invalid("This project already uses settings."));
        }
        let (template, fallback) = template_of(registration.kind.as_deref());
        let legacy_kind = registration.kind;
        let before_paths = registration
            .protected
            .filter(|p| valid_paths(p))
            .ok_or_else(|| invalid("The old type's protected folders could not be read."))?;
        let factory = skills_checkout(&self.repos);
        let existing = legacy_kind
            .as_deref()
            .and_then(|kind| FactoryPolicy::load(factory.as_deref()?, kind, before_paths.clone()));
        let before = if let Some(policy) = existing {
            if fallback {
                return Err(invalid(
                    "This factory type does not have a settings template.",
                ));
            }
            let mut rules = policy.settings();
            if template == Template::Production {
                // The legacy merge evaluator does not grant a type-based bypass for production.
                rules.approve = When::Always;
            }
            rules
        } else if template == Template::Production {
            Settings::template(Template::Production)
        } else {
            return Err(invalid(
                "The old type's rules could not be read from the factory.",
            ));
        };
        let (version, original) = match store.read(now) {
            Reading::Readable { version, document } => (version, document),
            Reading::Unreadable { reason, .. } => return Err(Error::Unreadable(reason)),
        };
        let mut proposed = original.clone();
        // A local move must not replace an existing shared template. The owner can
        // reconcile the type and template explicitly before moving this machine.
        if proposed.template != template && (!store.shared || version == 0) {
            proposed.template = template;
            proposed.template_version = super::super::format::LATEST_TEMPLATE;
        }
        let after_paths = proposed
            .protected_paths
            .get_or_insert_with(|| before_paths.clone())
            .clone();
        proposed.normalize();
        let after = store.example_values(&proposed, version)?.settings();
        let before_handler = if fallback {
            Handler::Coordinator
        } else {
            Handler::Runner
        };
        let after_handler = if before_handler == Handler::Coordinator
            || after != proposed.base().map_err(|e| invalid(e.to_string()))?
            || !proposed.custom_steps.is_empty()
            || proposed.install_step.is_some()
        {
            Handler::Coordinator
        } else {
            Handler::Runner
        };
        let mut differences = changed_rules(before, after);
        differences.extend(
            [
                (template != proposed.template).then_some("Template"),
                (!proposed.custom_steps.is_empty()).then_some("Custom steps"),
                proposed.install_step.is_some().then_some("Install command"),
                (before_paths != after_paths).then_some("Extra protected folders"),
                (before_handler != after_handler).then_some("Who runs builds"),
            ]
            .into_iter()
            .flatten(),
        );
        Ok(Comparison {
            before,
            after,
            template,
            settings_template: proposed.template,
            fallback,
            before_paths,
            after_paths,
            before_handler,
            after_handler,
            differences,
            key: registration.key,
            legacy_kind,
            original,
            proposed,
            version,
        })
    }

    /// Install the compared document and copies before publishing the `follows` marker.
    /// A failed or stale confirmation leaves the old rules selected.
    /// # Errors
    /// Refuses a difference, a changed preview or a failed write.
    pub fn confirm(&self, shown: &Comparison, now: Timestamp) -> Result<(), Error> {
        let _migration = lock(&self.data.join(super::SETTINGS))?;
        let store = self.store(&shown.key)?;
        let _sync = store.sync_lock()?;
        let _settings = store.lock()?;
        let current = self.compare(now)?;
        if !current.can_confirm() || &current != shown {
            return Err(invalid(
                "The comparison changed. Compare again before moving.",
            ));
        }
        if store.unsaved().is_some() {
            return Err(invalid(
                "Save or discard the unsaved changes before moving.",
            ));
        }
        let last = self.remaining()? == 1;
        let tickets = self.builds(&store)?;
        let file = switch_version(
            &store,
            current.version,
            current.proposed,
            "Moved from project type",
            now,
        )?;
        let version = file.number;
        for ticket in &tickets {
            let copy = RuleCopy {
                format: FORMAT,
                ticket: ticket.clone(),
                project: store.project.clone(),
                settings_version: version,
                saved_at: now.to_string(),
                source: "before_move".to_owned(),
                values: Values::of(&current.before),
                custom_steps: Vec::new(),
                install_step: None,
            };
            write_json(&before_move_path(&store, version, ticket), &copy, true)?;
        }
        write_json(
            &store.dir.join("cutover.json"),
            &Cutover { tickets, version },
            true,
        )?;
        if last {
            // This latch does not take effect until the last project's marker is published.
            write_json(
                &self.data.join(super::SETTINGS).join("last-move.json"),
                &store.project,
                true,
            )?;
        }
        let mut marker = tempfile::NamedTempFile::new_in(&store.dir)?;
        marker.write_all(b"follows\n")?;
        marker.as_file().sync_all()?;
        record_switch(&store, file, || {
            marker
                .persist_noclobber(store.follows_path())
                .map(|_| ())
                .map_err(|e| e.error)
        })
    }

    /// Return this project alone to type, while at least one project is still on type.
    /// # Errors
    /// Refuses after the last move, on unreadable settings or on a failed write.
    pub fn return_to_type(&self, now: Timestamp) -> Result<(), Error> {
        let _migration = lock(&self.data.join(super::SETTINGS))?;
        let registration = self.registration()?;
        let store = self.store(&registration.key)?;
        let _sync = store.sync_lock()?;
        let _settings = store.lock()?;
        if !store.follows_path().is_file() || self.remaining()? == 0 {
            return Err(invalid(
                "You can return to type only while another project still uses its type.",
            ));
        }
        if store.unsaved().is_some() {
            return Err(invalid(
                "Save or discard the unsaved changes before returning to type.",
            ));
        }
        let (version, document) = match store.read(now) {
            Reading::Readable { version, document } => (version, document),
            Reading::Unreadable { reason, .. } => return Err(Error::Unreadable(reason)),
        };
        let file = switch_version(&store, version, document, "Returned to project type", now)?;
        record_switch(&store, file, || fs::remove_file(store.follows_path()))
    }

    fn builds(&self, store: &Store) -> Result<BTreeSet<String>, Error> {
        let repository = Repository::load(&self.main).map_err(|e| invalid(e.to_string()))?;
        let mut tickets = BTreeSet::new();
        for folder in [self.main.join("builds"), store.copies.clone()] {
            let entries = match fs::read_dir(folder) {
                Ok(entries) => entries,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            };
            for entry in entries {
                let path = entry?.path();
                let id = if path.is_dir() && path.join("loop.md").try_exists()? {
                    path.file_name()
                } else if path.extension().is_some_and(|ext| ext == "json") {
                    path.file_stem()
                } else {
                    None
                };
                if let Some(id) = id.and_then(std::ffi::OsStr::to_str)
                    && repository
                        .get(id)
                        .is_some_and(|ticket| ticket.status() != Status::Closed)
                {
                    tickets.insert(id.to_owned());
                }
            }
        }
        Ok(tickets)
    }
}

fn switch_version(
    store: &Store,
    previous: u32,
    document: Document,
    why: &str,
    now: Timestamp,
) -> Result<VersionFile, Error> {
    let number = previous
        .checked_add(1)
        .ok_or_else(|| invalid("Too many versions"))?;
    let sync = store.saved_checkpoint(previous, &document)?;
    Ok(VersionFile {
        format: FORMAT,
        number,
        at: now.to_string(),
        by: "owner".to_owned(),
        why: Some(why.to_owned()),
        restores: None,
        document,
        sync,
    })
}

/// Called with the project's edit lock held. Keep the new version and last good copy ready
/// before changing the marker. If publishing the source fails, keep the previous history.
fn record_switch(
    store: &Store,
    file: VersionFile,
    switch_source: impl FnOnce() -> io::Result<()>,
) -> Result<(), Error> {
    let path = store.dir.join("last-good.json");
    let previous = read_json::<LastGoodFile>(&path)?;
    let version = file.number;
    store.write_version_record(&file)?;
    if let Err(error) = store.write_last_good(version, file.document, file.at) {
        remove(&store.version_path(version))?;
        return Err(error.into());
    }
    if let Err(error) = switch_source() {
        remove(&store.version_path(version))?;
        match previous {
            Some(previous) => write_json(&path, &previous, true)?,
            None => remove(&path)?,
        }
        return Err(error.into());
    }
    Ok(())
}

fn changed_rules(a: Settings, b: Settings) -> Vec<&'static str> {
    [
        (a.go != b.go, "Starting work (Go)"),
        (a.design_pick != b.design_pick, "Who picks a design"),
        (a.design != b.design, "Design"),
        (a.review != b.review, "Review"),
        (
            a.visual_skips_review != b.visual_skips_review,
            "Review on visual changes",
        ),
        (a.try_it != b.try_it, "Try it"),
        (a.approve != b.approve, "Approve"),
        (a.install != b.install, "Install"),
        (a.checklist != b.checklist, "Risk checklist"),
    ]
    .into_iter()
    .filter_map(|(differs, label)| differs.then_some(label))
    .collect()
}

#[derive(Serialize, Deserialize)]
struct Cutover {
    tickets: BTreeSet<String>,
    version: u32,
}

pub(super) fn lock(dir: &Path) -> io::Result<fs::File> {
    fs::create_dir_all(dir)?;
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    Ok(lock)
}

pub(super) fn finished(store: &Store) -> bool {
    let Some(projects) = store.dir.parent() else {
        return false;
    };
    let Some(settings) = projects.parent() else {
        return false;
    };
    let Ok(Some(last)) = read_json::<String>(&settings.join("last-move.json")) else {
        return false;
    };
    super::name_ok(&last) && projects.join(last).join("follows").is_file()
}

fn before_move_path(store: &Store, version: u32, ticket: &str) -> PathBuf {
    store
        .copies
        .join("before-move")
        .join(version.to_string())
        .join(format!("{ticket}.json"))
}

pub(super) fn cutover_path(store: &Store, ticket: &str) -> io::Result<Option<PathBuf>> {
    if !store.follows_path().is_file() {
        return Ok(None);
    }
    let copy = read_json::<Cutover>(&store.dir.join("cutover.json"))?;
    Ok(copy
        .filter(|copy| copy.tickets.contains(ticket))
        .map(|copy| before_move_path(store, copy.version, ticket)))
}

#[cfg(test)]
mod tests;
