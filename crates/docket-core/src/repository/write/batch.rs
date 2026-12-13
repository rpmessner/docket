use super::{Repository, RepositoryError, invalid, io};
use crate::{Role, parse, print, ticket::GoMark};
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
        self.ready(None, None)
            .into_iter()
            .filter(|ticket| {
                self.go_source(&ticket.id).is_none()
                    && !live.is_some_and(|ids| ids.contains(&ticket.id))
            })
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
        self.batch_go(ids, live, role, None)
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
        )
        .map(drop)
    }

    fn batch_go(
        &mut self,
        ids: &BTreeSet<String>,
        live: Option<&BTreeSet<String>>,
        role: Option<Role>,
        undo: Option<&GoReceipt>,
    ) -> Result<GoReceipt, RepositoryError> {
        let root = self.root.clone();
        Self::with_write_lock(&root, || {
            let mut sources = BTreeMap::new();
            let mut repo = Self::load_snapshot(&root, Some(&mut sources))?;
            if ids.is_empty() || (undo.is_none() && !ids.is_subset(&repo.unmarked_ready(live))) {
                return Err(invalid(&root, "Ready work changed. Review the graph"));
            }
            let dir = root.join("tickets");
            let backups = tempfile::tempdir_in(&dir).map_err(|e| io(&dir, e))?;
            let mut staged = Vec::new();
            let mut marks = BTreeMap::new();
            for id in ids {
                let path = dir.join(format!("{id}.md"));
                let ticket = repo
                    .tickets
                    .get_mut(id)
                    .ok_or_else(|| invalid(&path, "Ticket removed"))?;
                if let Some(receipt) = undo {
                    if ticket.go.as_ref() != receipt.marks.get(id) {
                        return Err(invalid(&path, "Go mark changed. Review the ticket"));
                    }
                } else if self.get(id) != Some(ticket) {
                    return Err(invalid(
                        &path,
                        "Ticket changed. Review it before changing go",
                    ));
                }
                ticket
                    .set_go(undo.is_none(), role)
                    .map_err(|e| io(&path, e))?;
                if let Some(mark) = &ticket.go {
                    marks.insert(id.clone(), mark.clone());
                }
                let text = print(ticket).map_err(|e| invalid(&path, e.to_string()))?;
                if parse(&text).map_err(|e| invalid(&path, e.to_string()))? != *ticket {
                    return Err(invalid(&path, "Invalid go edit"));
                }
                let replacement =
                    Self::stage(&path, &text, true, "read-only ticket")?.into_temp_path();
                let backup = backups.path().join(id);
                fs::hard_link(&path, &backup).map_err(|e| io(&path, e))?;
                staged.push((path, replacement, backup));
            }
            let mut current = BTreeMap::new();
            Self::load_snapshot(&root, Some(&mut current))?;
            if current != sources {
                return Err(invalid(&root, "tickets changed since read"));
            }
            // All writes and permission checks precede the first rename. Keep the old
            // inodes until the last rename succeeds so a late failure can roll back.
            let mut published = Vec::new();
            for (path, replacement, backup) in staged {
                if let Err(error) = replacement.persist(&path) {
                    let mut failed = false;
                    for (original, destination) in published {
                        failed |= fs::rename(original, destination).is_err();
                    }
                    if failed {
                        return Err(invalid(
                            &path,
                            format!(
                                "Rollback failed. Recover originals from {}",
                                backups.keep().display()
                            ),
                        ));
                    }
                    return Err(io(&path, error.error));
                }
                published.push((backup, path));
            }
            *self = repo;
            Ok(GoReceipt {
                root: root.clone(),
                marks,
            })
        })
    }
}
