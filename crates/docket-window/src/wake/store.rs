//! Local delivery receipts, not owner steering. Never store an address or a paste.
use super::{Entry, Receipt, Receipts, Response};
use docket_core::{Repository, Status};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Ready {
    pub mark: String,
    pub claimed: bool,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Outcome {
    Waiting,
    Delivered,
    // Written before the paste: a crash cannot prove non-delivery.
    Uncertain,
    Dropped(String),
}

impl Ready {
    fn new(repo: &Repository, id: &str) -> Option<Self> {
        Some(Self {
            mark: repo.go_source(id)?.own_go()?.at.clone(),
            claimed: repo.get(id)?.status() == Status::InProgress,
            outcome: Outcome::Waiting,
        })
    }

    fn current(&self, repo: &Repository, id: &str) -> bool {
        Self::new(repo, id)
            .is_some_and(|now| now.mark == self.mark && (self.claimed || !now.claimed))
    }
}

#[derive(Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Book {
    pub ready: BTreeMap<String, Ready>,
    #[serde(default)]
    pub other: Vec<super::deferred::Record>,
}

// A batch must still be covered by the same approvals when the worker runs.
// A mismatch refuses the entire paste; collect_ready splits it on refresh.
pub(super) fn confirmed(
    root: &Path,
    ids: &[String],
    snapshot: &docket_core::herdr::Snapshot,
) -> bool {
    let (Ok(book), Ok(repo)) = (load(root), Repository::load(root)) else {
        return false;
    };
    let live = snapshot.building_ids_for(&repo);
    let ready = repo.ready_go_with_live(None, None, Some(&live));
    ids.iter().all(|id| {
        !repo.unreadable_hold(id)
            && ready.iter().any(|t| t.id == *id)
            && book.ready.get(id).is_some_and(|record| {
                record.outcome == Outcome::Uncertain && record.current(&repo, id)
            })
    })
}

impl Receipts {
    pub(super) fn restore(
        &mut self,
        repo: &Repository,
        queue: &std::collections::BTreeSet<String>,
        model: &crate::model::Model,
    ) -> bool {
        if self.saved.is_some() {
            return true;
        }
        let book = match load(&repo.root) {
            Ok(book) => book,
            Err(e) => {
                self.problem = Some(e.to_string());
                return false;
            }
        };
        for (id, ready) in &book.ready {
            if !queue.contains(id)
                || Ready::new(repo, id).is_none_or(|now| now.mark != ready.mark)
                || matches!(ready.outcome, Outcome::Dropped(_)) && ready.current(repo, id)
            {
                continue;
            }
            // A live startup still takes the normal destination baseline. Offline,
            // do not manufacture a fresh pending notice from a confirmed paste.
            if ready.outcome == Outcome::Delivered && model.ready_coordinator(repo, id).is_some() {
                continue;
            }
            let Some(ticket) = repo.get(id) else { continue };
            let mut entry = Entry::new(ticket.status(), &std::sync::Arc::default(), true, false);
            if !ready.current(repo, id) || ready.outcome == Outcome::Delivered {
                entry.apply(Response::Retire);
            } else if ready.outcome == Outcome::Uncertain {
                entry.apply(Response::Reachable);
                entry.apply(Response::Ambiguous);
                entry.reason = Some("delivery not confirmed before restart".into());
            }
            self.ids.insert(id.clone(), entry);
        }
        self.saved = Some(book);
        self.problem = None;
        true
    }

    pub(super) fn save(&mut self, repo: &Repository) -> bool {
        let Some(before) = &self.saved else {
            return false;
        };
        let mut after = before.clone();
        for (id, ready) in &mut after.ready {
            if ready.outcome == Outcome::Delivered && self.ids.contains_key(id) {
                continue;
            }
            if !matches!(ready.outcome, Outcome::Dropped(_))
                && self
                    .ids
                    .get(id)
                    .is_none_or(|entry| entry.state == Receipt::Retired)
            {
                let reason = if repo
                    .get(id)
                    .is_some_and(|t| t.status() == Status::InProgress)
                {
                    "ticket already claimed"
                } else {
                    "ticket no longer ready"
                };
                ready.outcome = Outcome::Dropped(reason.into());
            }
        }
        for (id, entry) in &self.ids {
            let outcome = match entry.state {
                Receipt::Sending | Receipt::Uncertain => Outcome::Uncertain,
                Receipt::Waiting | Receipt::Retrying | Receipt::Failed => Outcome::Waiting,
                Receipt::Delivered => Outcome::Delivered,
                Receipt::Retired | Receipt::Baseline => continue,
            };
            if let Some(mut ready) = Ready::new(repo, id) {
                ready.outcome = outcome;
                after.ready.insert(id.clone(), ready);
            }
        }
        if &after == before {
            return true;
        }
        match update(&repo.root, |book| {
            if book.ready != before.ready {
                return false;
            }
            book.ready.clone_from(&after.ready);
            true
        }) {
            Ok(true) => {
                self.saved = Some(after);
                self.problem = None;
                true
            }
            result => {
                self.problem = result.err().map(|e| e.to_string());
                self.saved = None;
                self.ids.clear();
                false
            }
        }
    }
}

fn directory(root: &Path) -> io::Result<PathBuf> {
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
    let dir = common.join(docket_core::store_paths::ROOT);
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

pub(super) fn load(root: &Path) -> io::Result<Book> {
    read(&directory(root)?.join(FILE))
}

// Serialize only the local read/modify/rename, never Git or Herdr calls.
pub(super) fn update<T>(root: &Path, edit: impl FnOnce(&mut Book) -> T) -> io::Result<T> {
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
