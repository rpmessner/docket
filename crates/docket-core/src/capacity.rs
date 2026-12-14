//! Build limits are preferences. The live terminal snapshot never goes to disk.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
};
use toml_edit::{DocumentMut, Item, Table, TableLike};

#[derive(Default, Deserialize)]
struct Settings {
    #[serde(default)]
    builds: Limits,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub global: Option<u32>,
    // Accept pre-cutover configs without applying one prefix's cap to other clones.
    #[serde(rename = "repos")]
    _legacy: BTreeMap<String, u32>,
}

#[derive(Debug, Serialize)]
pub struct Capacity {
    pub limit: Option<u32>,
    pub running: Option<usize>,
    pub repo_limit: Option<u32>,
    pub repo_running: Option<usize>,
    pub remaining: Option<usize>,
}

impl Limits {
    #[must_use]
    pub fn capacity(
        &self,
        prefix: Option<&str>,
        repo_limit: Option<u32>,
        live: Option<&[String]>,
    ) -> Capacity {
        let running = live.map(<[String]>::len);
        let repo_running = prefix.zip(live).map(|(key, labels)| {
            labels
                .iter()
                .filter(|label| {
                    crate::herdr::ticket_ids(label)
                        .any(|id| id.split_once('-').is_some_and(|(p, _)| p == key))
                })
                .count()
        });
        let remaining = [self.global.zip(running), repo_limit.zip(repo_running)]
            .into_iter()
            .flatten()
            .map(|(limit, count)| {
                usize::try_from(limit)
                    .unwrap_or(usize::MAX)
                    .saturating_sub(count)
            })
            .min();
        Capacity {
            limit: self.global,
            running,
            repo_limit,
            repo_running,
            remaining,
        }
    }

    /// # Errors
    /// Refuses unreadable or malformed settings rather than assuming unlimited work.
    pub fn read(path: &Path) -> io::Result<Self> {
        Ok(toml::from_str::<Settings>(&source(path)?)
            .map_err(io::Error::other)?
            .builds)
    }

    /// Edit one limit without rewriting unrelated preferences or comments.
    /// # Errors
    /// Refuses malformed config, competing writers and failed publication.
    pub fn set_global(path: &Path, limit: Option<u32>) -> io::Result<Self> {
        edit_config(path, |doc| {
            let builds = table(doc.as_table_mut(), "builds")?;
            if let Some(value) = limit {
                builds.insert("global", toml_edit::value(i64::from(value)));
            } else {
                builds.remove("global");
            }
            Ok(true)
        })
        .map(|(limits, _)| limits)
    }
}

// A false result leaves even the original TOML formatting and mtime untouched.
pub(crate) fn edit_config(
    path: &Path,
    edit: impl FnOnce(&mut DocumentMut) -> io::Result<bool>,
) -> io::Result<(Limits, bool)> {
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("missing config directory"))?;
    fs::create_dir_all(dir)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("config.lock"))?;
    lock.try_lock().map_err(io::Error::other)?;
    if path.is_symlink() {
        return Err(io::Error::other("cannot replace symlinked config"));
    }
    let text = source(path)?;
    let mut doc = text.parse::<DocumentMut>().map_err(io::Error::other)?;
    let changed = edit(&mut doc)?;
    let updated = doc.to_string();
    let settings = toml::from_str::<Settings>(&updated).map_err(io::Error::other)?;
    if !changed {
        return Ok((settings.builds, false));
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(updated.as_bytes())?;
    tmp.as_file().sync_all()?;
    if source(path)? != text {
        return Err(io::Error::other("config changed; retry"));
    }
    tmp.persist(path).map_err(|e| e.error)?;
    Ok((settings.builds, true))
}

fn source(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        result => result,
    }
}

fn table<'a>(parent: &'a mut dyn TableLike, key: &str) -> io::Result<&'a mut dyn TableLike> {
    parent
        .entry(key)
        .or_insert(Item::Table(Table::new()))
        .as_table_like_mut()
        .ok_or_else(|| io::Error::other(format!("expected a table for {key}")))
}
