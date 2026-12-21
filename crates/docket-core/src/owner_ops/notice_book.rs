//! Local delivery receipts, not owner steering. Never store an address or a paste.
use crate::{Repository, Status, Triage};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Ready {
    pub mark: String,
    pub claimed: bool,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Outcome {
    Waiting,
    Delivered,
    // Written before the paste: a crash cannot prove non-delivery.
    Uncertain,
    Dropped(String),
}

impl Ready {
    #[must_use]
    pub fn new(repo: &Repository, id: &str) -> Option<Self> {
        Some(Self {
            mark: repo.go_source(id)?.own_go()?.at.clone(),
            claimed: repo.get(id)?.status() == Status::InProgress,
            outcome: Outcome::Waiting,
        })
    }

    #[must_use]
    pub fn current(&self, repo: &Repository, id: &str) -> bool {
        Self::new(repo, id)
            .is_some_and(|now| now.mark == self.mark && (self.claimed || !now.claimed))
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Subject {
    Decision(String),
    Triage(String, Option<Triage>),
    Removed(String),
    Proposal(String),
    Closed(String, u64, Option<String>),
    SentBack(String, String, Option<String>),
    Advisory(String, String, String, Option<String>),
    Approval(String, String, bool),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Record {
    pub subject: Subject,
    pub outcome: Outcome,
    #[serde(default)]
    pub resends: u8,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub ready: BTreeMap<String, Ready>,
    #[serde(default)]
    pub other: Vec<Record>,
}

pub(super) fn directory(root: &Path) -> io::Result<PathBuf> {
    let git = root.join(".git");
    let common = if git.is_file() {
        Repository::main_checkout(root)
            .map_err(io::Error::other)?
            .join(".git")
    } else {
        git
    };
    if !common.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("expected a Git directory"));
    }
    let dir = common.join(crate::store_paths::ROOT);
    if dir.is_symlink() {
        return Err(io::Error::other("expected a real record directory"));
    }
    Ok(dir)
}

fn read(path: &Path) -> io::Result<Book> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Book::default()),
        Err(e) => Err(e),
        Ok(m) if m.is_file() => Ok(serde_json::from_slice(&fs::read(path)?)?),
        Ok(_) => Err(io::Error::other("expected a regular notice file")),
    }
}

const FILE: &str = "notices.json";

/// # Errors
/// Refuses an inaccessible, malformed or redirected notice store.
pub fn load(root: &Path) -> io::Result<Book> {
    read(&directory(root)?.join(FILE))
}

/// Serialize only the local read/modify/rename, never Git or Herdr calls.
/// # Errors
/// As for `load`, or if the locked write cannot be published.
pub fn update<T>(root: &Path, edit: impl FnOnce(&mut Book) -> T) -> io::Result<T> {
    let dir = directory(root)?;
    fs::create_dir_all(&dir)?;
    let lock = fs::File::open(&dir)?;
    lock.lock()?;
    let path = dir.join(FILE);
    let mut book = read(&path)?;
    let before = book.clone();
    let result = edit(&mut book);
    if before != book {
        let temp = tempfile::NamedTempFile::new_in(&dir)?;
        serde_json::to_writer(temp.as_file(), &book)?;
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|e| e.error)?;
    }
    Ok(result)
}
