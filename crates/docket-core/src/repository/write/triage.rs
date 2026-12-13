use super::{Repository, RepositoryError, invalid};
use crate::{
    Status, Ticket,
    status::{Event, today},
};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Triage {
    StillWanted,
    Defer,
    CloseStale,
}

impl Triage {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::StillWanted => "still-wanted",
            Self::Defer => "defer",
            Self::CloseStale => "close-stale",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TriageReceipt {
    path: PathBuf,
    before: String,
    after: String,
}
impl TriageReceipt {
    pub(super) fn new(path: PathBuf, before: String, after: String) -> Self {
        Self {
            path,
            before,
            after,
        }
    }

    /// Restore the exact ticket bytes, never a revoked Go mark.
    /// # Errors
    /// Refuses another checkout, changed content, invalid references or failed I/O.
    pub fn undo(
        &self,
        root: &Path,
        crate::Role::Owner: crate::Role,
    ) -> Result<(), RepositoryError> {
        Repository::with_store(root, |store| {
            let mut sources = BTreeMap::new();
            let mut repo = Repository::load_snapshot(root, Some(&mut sources), Some(store))?;
            if sources.get(&self.path) != Some(&self.after) {
                return Err(invalid(
                    &self.path,
                    "Ticket changed since triage. Undo would overwrite edits.",
                ));
            }
            let original = crate::parse(&self.before).map_err(|source| RepositoryError::Parse {
                path: self.path.clone(),
                source,
            })?;
            repo.tickets.insert(original.id.clone(), original);
            repo.validate()?;
            Repository::publish(&self.path, &self.before, true, "read-only ticket", || {
                let mut current = BTreeMap::new();
                Repository::load_snapshot(root, Some(&mut current), Some(store))?;
                if current != sources {
                    return Err(invalid(root, "tickets changed since read"));
                }
                Ok(())
            })
        })
    }
}

impl Repository {
    /// The calling owner interface asserts authority, as for Go.
    /// # Errors
    /// Refuses closed tickets, closing a parent with open children or a ticket
    /// with a live build, and failed writes.
    pub fn triage(
        root: &Path,
        id: &str,
        action: Triage,
        crate::Role::Owner: crate::Role,
    ) -> Result<(Ticket, TriageReceipt), RepositoryError> {
        let (ticket, receipt) = Self::with_store(root, |store| {
            Self::write_locked(root, store, |repo| repo.triage_edit(id, action))
        })?;
        Ok((
            ticket,
            receipt.ok_or_else(|| invalid(root, "ticket was not changed"))?,
        ))
    }

    fn triage_edit(&self, id: &str, action: Triage) -> io::Result<Ticket> {
        let mut ticket = self
            .get(id)
            .ok_or_else(|| io::Error::other("Ticket not found."))?
            .clone();
        if ticket.status == Status::Closed {
            return Err(io::Error::other("Ticket already closed."));
        }
        match action {
            Triage::StillWanted => ticket.add_note("owner", "still wanted"),
            Triage::Defer => {
                ticket.transition(Event::Defer, &today());
                ticket.add_note("owner", "deferred");
            }
            Triage::CloseStale => {
                if self
                    .tickets
                    .values()
                    .any(|t| t.parent.as_deref() == Some(id) && t.status != Status::Closed)
                {
                    return Err(io::Error::other("Close open children first."));
                }
                match crate::herdr::live_tickets() {
                    Ok(ids) if crate::graph::building(&ticket, Some(&ids)) => {
                        return Err(io::Error::other("Build active. Wait for it to finish."));
                    }
                    Err(_) if crate::graph::building(&ticket, None) => {
                        return Err(io::Error::other("In progress. Herdr unavailable."));
                    }
                    Ok(_) | Err(_) => {}
                }
                ticket.transition(Event::Close, &today());
                ticket.close_reason = Some("stale".into());
            }
        }
        Ok(ticket)
    }
}

impl Ticket {
    pub fn add_note(&mut self, actor: &str, text: &str) {
        let line = format!("- {} {actor}: {text}\n", today());
        let mut section = false;
        let mut before = String::new();
        let mut lines = self.body.split_inclusive('\n');
        while let Some(part) = lines.next() {
            if section && part.starts_with("## ") {
                self.body = format!(
                    "{}\n{line}\n{part}{}",
                    before.trim_end_matches('\n'),
                    lines.collect::<String>()
                );
                return;
            }
            section |= part.trim_end_matches([' ', '\t', '\r', '\n']) == "## Notes";
            before.push_str(part);
        }
        let body = before.trim_end_matches('\n');
        self.body = if section {
            format!("{body}\n{line}")
        } else if body.is_empty() {
            format!("## Notes\n{line}")
        } else {
            format!("{body}\n\n## Notes\n{line}")
        };
    }
}
