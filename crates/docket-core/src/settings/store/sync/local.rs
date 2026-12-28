//! Machine exceptions never go into a snapshot, even when an owner saves or restores a shared
//! version. Separate preview and save paths pin both the shared version and previous exceptions.
use super::{Error, Store, merge};
use crate::settings::{Direction, Edit, Line, Preview, Values, preview};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io, path::PathBuf};

use super::super::{Document, Reading, read_json, remove, write_json};

type Exceptions = BTreeMap<String, String>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    version: u32,
    before: Exceptions,
    after: Exceptions,
}

fn apply(mut document: Document, exceptions: &Exceptions) -> Result<Document, Error> {
    for (key, value) in exceptions {
        edit(key, value)?
            .apply(&mut document)
            .map_err(|why| Error::Invalid(why.to_string()))?;
    }
    Ok(document)
}

fn edit(key: &str, value: &str) -> Result<Edit, Error> {
    if key == "template" || value == "template" {
        return Err(Error::Invalid(
            "A machine exception names a specific value, not a template.".into(),
        ));
    }
    Edit::parse(&format!("{key}={value}")).map_err(Error::Invalid)
}

impl Store {
    fn exception_file(&self) -> PathBuf {
        self.dir.join("machine-exceptions.json")
    }
    fn exception_draft(&self) -> PathBuf {
        self.dir.join("machine-exceptions-preview.json")
    }

    /// The local exception values, not the shared settings or any pending draft.
    /// # Errors
    /// Malformed preferences or a failed read.
    pub fn machine_exceptions(&self) -> Result<BTreeMap<String, String>, Error> {
        let exceptions: Exceptions = read_json(&self.exception_file())?.unwrap_or_default();
        for (key, value) in &exceptions {
            edit(key, value)?;
        }
        Ok(exceptions)
    }

    /// Preview a machine-only value (`SETTING=VALUE`) or remove it (`SETTING=shared`).
    /// # Errors
    /// Invalid edits, unreadable shared settings, or a failed preview write.
    pub fn preview_machine_exceptions(
        &self,
        edits: &[&str],
        now: Timestamp,
    ) -> Result<Preview, Error> {
        let _lock = self.lock_sync_home()?;
        let Reading::Readable { version, document } = self.read(now) else {
            return Err(Error::Unreadable(
                "Machine exceptions need readable saved settings.".into(),
            ));
        };
        let before = self.machine_exceptions()?;
        let mut after = before.clone();
        for text in edits {
            let (key, value) = text
                .split_once('=')
                .ok_or_else(|| Error::Invalid("Use setting=value or setting=shared.".into()))?;
            if value == "shared" {
                if !crate::settings::format::KEYS.contains(&key) || key == "template" {
                    return Err(Error::Invalid(
                        "That setting has no machine exception.".into(),
                    ));
                }
                after.remove(key);
            } else {
                edit(key, value)?;
                after.insert(key.to_owned(), value.to_owned());
            }
        }
        let previous = apply(document.clone(), &before)?;
        let target = apply(document, &after)?;
        let mut shown =
            preview(&previous, &target).map_err(|why| Error::Invalid(why.to_string()))?;
        if shown.is_empty() {
            // Pinning today's value can still change the result of a future shared save.
            for key in before
                .keys()
                .chain(after.keys())
                .collect::<std::collections::BTreeSet<_>>()
            {
                if before.get(key) != after.get(key) {
                    let describe = |values: &Exceptions| {
                        values.get(key).map_or("use shared".into(), Clone::clone)
                    };
                    shown.looser.push(Line {
                        setting: key.clone(),
                        before: describe(&before),
                        after: describe(&after),
                        direction: Direction::Looser,
                    });
                }
            }
        }
        write_json(
            &self.exception_draft(),
            &Draft {
                version,
                before,
                after,
            },
            true,
        )?;
        Ok(shown)
    }

    /// Install exactly the machine exceptions previewed on this machine.
    /// # Errors
    /// Missing or stale preview, unreadable settings, or failed write.
    pub fn save_machine_exceptions(&self, now: Timestamp) -> Result<(), Error> {
        let _lock = self.lock_sync_home()?;
        let stale =
            || Error::Invalid("Preview the machine exceptions again before saving them.".into());
        let Reading::Readable { version, document } = self.read(now) else {
            return Err(stale());
        };
        let draft: Draft = read_json(&self.exception_draft())?.ok_or_else(stale)?;
        if draft.version != version || draft.before != self.machine_exceptions()? {
            return Err(stale());
        }
        apply(document, &draft.after)?;
        write_json(&self.exception_file(), &draft.after, true)?;
        remove(&self.exception_draft())?;
        Ok(())
    }

    /// Read the values in force on this machine, with exceptions and unanswered disagreements.
    #[must_use]
    pub fn read_for_rules(&self, now: Timestamp) -> Reading {
        self.apply_machine_exceptions(self.read(now))
    }

    /// Apply machine exceptions and pending decisions to a proposed document for rule examples.
    /// # Errors
    /// Neither invalid local preferences nor a broken checkpoint can be used in an example.
    pub fn example_values(&self, document: &Document, version: u32) -> Result<Values, Error> {
        let mut document = apply(document.clone(), &self.machine_exceptions()?)?;
        self.keep_disputed_values(&mut document, version)?;
        document
            .values()
            .map_err(|why| Error::Invalid(why.to_string()))
    }

    fn keep_disputed_values(&self, document: &mut Document, version: u32) -> Result<(), Error> {
        if self.shared && version != 0 {
            let checkpoint = if let Some(saved) = self.checkpoint_sidecar(version)? {
                saved
            } else if self.sync_config()?.is_some() {
                self.version_file(version)
                    .map_err(Error::Unreadable)?
                    .sync
                    .unwrap_or_default()
            } else {
                return Ok(());
            };
            merge::overlay_disputes(document, &checkpoint.disputes)
                .map_err(|_error| io::Error::other("Invalid saved settings disagreement"))?;
        }
        Ok(())
    }

    fn apply_exceptions(&self, mut document: Document, version: u32) -> Result<Document, Error> {
        let exceptions = self.machine_exceptions()?;
        if !exceptions.is_empty() {
            document = apply(document, &exceptions)?;
        }
        self.keep_disputed_values(&mut document, version)?;
        Ok(document)
    }

    pub(super) fn apply_machine_exceptions(&self, reading: Reading) -> Reading {
        match reading {
            Reading::Readable { version, document } => {
                match self.apply_exceptions(document, version) {
                    Ok(document) => Reading::Readable { version, document },
                    Err(error) => Reading::Unreadable {
                        reason: error.to_string(),
                        last_good: None,
                    },
                }
            }
            Reading::Unreadable { reason, last_good } => Reading::Unreadable {
                reason,
                last_good: last_good.and_then(|mut good| {
                    let Ok(document) = self.apply_exceptions(good.document, good.version) else {
                        return None;
                    };
                    good.document = document;
                    Some(good)
                }),
            },
        }
    }
}
