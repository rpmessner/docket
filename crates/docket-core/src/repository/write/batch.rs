use super::{Repository, RepositoryError, invalid, io};
use crate::{Role, repository::store, ticket::GoMark};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

/// Only marks created by one owner action, bound to their checkout and timestamps.
#[derive(Debug)]
pub struct GoReceipt {
    root: PathBuf,
    marks: BTreeMap<String, GoMark>,
}

impl GoReceipt {
    pub fn ids(&self) -> impl ExactSizeIterator<Item = &String> {
        self.marks.keys()
    }
}

impl Repository {
    #[must_use]
    pub fn unmarked_ready(&self, live: Option<&BTreeSet<String>>) -> BTreeSet<String> {
        self.ready_with_live(None, None, live)
            .into_iter()
            .filter(|ticket| self.go_source(&ticket.id).is_none())
            .map(|ticket| ticket.id.clone())
            .collect()
    }

    /// Mark exactly the previewed subset, never newly ready work.
    /// # Errors
    /// Refuses non-owner, stale, ineligible or unwritable selections.
    pub fn mark_ready(
        &mut self,
        ids: &BTreeSet<String>,
        live: Option<&BTreeSet<String>>,
        role: Option<Role>,
    ) -> Result<GoReceipt, RepositoryError> {
        self.batch_go(ids, live, role, None, false)
    }

    /// Approve only the previewed Decisions rows, including eligible empty epics.
    /// # Errors
    /// Refuses non-owner, changed or no longer undecided rows.
    pub fn mark_waiting(
        &mut self,
        ids: &BTreeSet<String>,
        live: Option<&BTreeSet<String>>,
        role: Option<Role>,
    ) -> Result<GoReceipt, RepositoryError> {
        self.batch_go(ids, live, role, None, true)
    }

    /// # Errors
    /// Refuses non-owner edits, replaced marks and failed writes.
    pub fn undo_go(
        &mut self,
        receipt: &GoReceipt,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        if receipt.root != self.root {
            return Err(invalid(&self.root, "different checkout"));
        }
        self.batch_go(
            &receipt.marks.keys().cloned().collect(),
            None,
            role,
            Some(receipt),
            false,
        )
        .map(drop)
    }

    fn unchanged_row(&self, repo: &Self, id: &str, live: Option<&BTreeSet<String>>) -> bool {
        self.hashes.get(id) == repo.hashes.get(id)
            && self.get(id).zip(repo.get(id)).is_some_and(|(old, new)| {
                crate::graph::state(self, old, live) == crate::graph::state(repo, new, live)
            })
    }

    fn check_waiting(
        &self,
        repo: &Self,
        ids: &BTreeSet<String>,
        live: Option<&BTreeSet<String>>,
    ) -> Result<(), RepositoryError> {
        let eligible = repo
            .waiting_go(live)
            .into_iter()
            .map(|t| t.id.clone())
            .collect();
        if ids.is_empty()
            || !ids.is_subset(&eligible)
            || ids.iter().any(|id| !self.unchanged_row(repo, id, live))
        {
            if let Some(problem) = ids
                .iter()
                .filter_map(|id| repo.get(id))
                .find_map(crate::work_approval::stale_form)
            {
                return Err(io(&self.root, std::io::Error::other(problem)));
            }
            return Err(invalid(
                &self.root,
                "Ready work changed. Review the Go list",
            ));
        }
        Ok(())
    }

    fn batch_go(
        &mut self,
        ids: &BTreeSet<String>,
        live: Option<&BTreeSet<String>>,
        role: Option<Role>,
        undo: Option<&GoReceipt>,
        waiting: bool,
    ) -> Result<GoReceipt, RepositoryError> {
        store::owner(&self.root, role)?;
        let root = self.root.clone();
        Self::with_store(&root, |store| {
            let mut sources = BTreeMap::new();
            let mut repo = Self::load_snapshot(&root, Some(&mut sources), Some(store))?;
            let affected = repo.affected(None);
            if waiting {
                self.check_waiting(&repo, ids, live)?;
            } else if ids.is_empty()
                || (undo.is_none() && !ids.is_subset(&repo.unmarked_ready(live)))
            {
                return Err(invalid(&root, "Ready work changed. Review the graph"));
            }
            let dir = store.join(crate::store_paths::GO);
            let mut marks = BTreeMap::new();
            for id in ids {
                let path = dir.join(id);
                let ticket = repo
                    .tickets
                    .get_mut(id)
                    .ok_or_else(|| invalid(&path, "Ticket removed"))?;
                if let Some(receipt) = undo {
                    if ticket.own_go() != receipt.marks.get(id) {
                        return Err(invalid(&path, "Go mark changed. Review the ticket"));
                    }
                } else if self.get(id) != Some(ticket) || self.hashes.get(id) != repo.hashes.get(id)
                {
                    return Err(invalid(
                        &path,
                        "Ticket changed. Review it before changing go",
                    ));
                }
                ticket
                    .set_go(undo.is_none(), role)
                    .map_err(|e| io(&path, e))?;
                if let Some(mark) = ticket.own_go() {
                    marks.insert(id.clone(), mark.clone());
                }
            }
            // No staging files or directories until every reviewed row passes.
            fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
            let backups = tempfile::tempdir_in(store).map_err(|e| io(store, e))?;
            let mut staged = Vec::new();
            for id in ids {
                let path = dir.join(id);
                if let Some(mark) = marks.get(id) {
                    let text = store::encode(&path, mark)?;
                    let temp = Self::stage(&path, &text, false, "")?.into_temp_path();
                    staged.push((path, Some(temp), backups.path().join(id)));
                } else {
                    staged.push((path, None, backups.path().join(id)));
                }
            }
            let mut current = BTreeMap::new();
            Self::load_snapshot(&root, Some(&mut current), Some(store))?;
            if current != sources {
                return Err(invalid(&root, "tickets changed since read"));
            }
            let parked = if undo.is_some() {
                repo.reconcile(affected, "Go approval undone")
            } else {
                Vec::new()
            };
            let saved = repo.save_parking(&parked, &sources)?;
            // Undo moves marks aside until every rename succeeds.
            let mut published = Vec::new();
            for (path, replacement, backup) in staged {
                let result = match replacement {
                    Some(temp) => temp.persist_noclobber(&path).map_err(|e| e.error),
                    None => fs::rename(&path, &backup),
                };
                if let Err(error) = result {
                    let mut failed = false;
                    for (original, destination) in published {
                        failed |= if undo.is_some() {
                            fs::rename(original, destination).is_err()
                        } else {
                            fs::remove_file(destination).is_err()
                        };
                    }
                    if failed {
                        return Err(invalid(
                            &path,
                            format!(
                                "Rollback failed. Inspect go marks and backups in {}",
                                backups.keep().display()
                            ),
                        ));
                    }
                    return Err(saved.rollback(io(&path, error)));
                }
                published.push((backup, path));
            }
            repo.resolve_inheritance();
            *self = repo;
            Ok(GoReceipt {
                root: root.clone(),
                marks,
            })
        })
    }
}
