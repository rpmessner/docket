use super::{Repository, RepositoryError, invalid, io as failure};
use crate::repository::store;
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
    Park,
    BringBack,
    MarkGo,
    CloseStale,
    CloseFinished,
}

impl Triage {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::StillWanted => "still-wanted",
            Self::Park => "park",
            Self::BringBack => "bring-back",
            Self::MarkGo => "mark-go",
            Self::CloseStale => "close-stale",
            Self::CloseFinished => "close-finished",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TriageReceipt {
    path: PathBuf,
    before: String,
    after: String,
    granted: Option<crate::ticket::GoMark>,
    finished: bool,
}
impl TriageReceipt {
    pub(super) fn new(path: PathBuf, before: String, after: String) -> Self {
        Self {
            path,
            before,
            after,
            granted: None,
            finished: false,
        }
    }

    /// Restore the original ticket, never a revoked Go mark. Reopened finished
    /// epics without inherited approval return to Backlog.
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
            // A legacy inline mark may have been consumed since this receipt.
            let (mut original, _) = crate::codec::parse_stored(&self.before).map_err(|source| {
                RepositoryError::Parse {
                    path: self.path.clone(),
                    source,
                }
            })?;
            let mark = store.join(crate::store_paths::GO).join(&original.id);
            if repo.conflicts.contains(&original.id)
                || (original.is_backlogged()
                    && repo.get(&original.id).and_then(Ticket::own_go) != self.granted.as_ref())
            {
                return Err(invalid(&mark, "Go mark changed. Review the ticket."));
            }
            let id = original.id.clone();
            let affected = repo.affected(Some(&id));
            if !original.is_backlogged()
                && let Some(go) = repo.get(&id).and_then(Ticket::own_go)
            {
                original.load_mark(go.clone());
            }
            repo.tickets.insert(id.clone(), original);
            repo.validate()?;
            let mut parked = repo.reconcile(affected, &format!("Undo removed Go from {id}"));
            let restored = if parked.contains(&id) {
                if !self.finished {
                    return Err(invalid(
                        &self.path,
                        "Undo would leave this ticket without Go. Mark go instead.",
                    ));
                }
                parked.retain(|other| other != &id);
                let epic = repo.get(&id).ok_or_else(|| invalid(root, "Missing epic"))?;
                Repository::checked_text(root, epic)?
            } else {
                self.before.clone()
            };
            let mut cascade = super::decision::Parking::default();
            Repository::publish(&self.path, &restored, true, "read-only ticket", || {
                let mut current = BTreeMap::new();
                Repository::load_snapshot(root, Some(&mut current), Some(store))?;
                if current != sources {
                    return Err(invalid(root, "tickets changed since read"));
                }
                cascade = repo.save_parking(&parked, &sources)?;
                Ok(())
            })
            .map_err(|e| cascade.rollback(e))?;
            if self.granted.is_some()
                && let Err(error) = store::remove(&mark)
            {
                self.rollback(&self.before, &self.after)?;
                return Err(cascade.rollback(error));
            }
            Ok(())
        })
    }

    pub(super) fn restore_ticket(&self) -> Result<(), RepositoryError> {
        self.rollback(&self.after, &self.before)
    }

    fn rollback(&self, expected: &str, restore: &str) -> Result<(), RepositoryError> {
        Repository::publish(&self.path, restore, true, "read-only ticket", || {
            if std::fs::read_to_string(&self.path).map_err(|e| failure(&self.path, e))? != expected
            {
                return Err(invalid(&self.path, "Ticket changed during rollback."));
            }
            Ok(())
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
        Self::record_triage(root, id, action, "", None, crate::Role::Owner)
    }

    /// # Errors
    /// As for triage. Only parking accepts a single-line reason. A window passes
    /// the ticket it displayed so unseen edits cannot be approved.
    pub fn record_triage(
        root: &Path,
        id: &str,
        action: Triage,
        reason: &str,
        reviewed: Option<&Ticket>,
        owner: crate::Role,
    ) -> Result<(Ticket, TriageReceipt), RepositoryError> {
        Self::record_if(root, id, action, reason, owner, |repo| {
            reviewed.is_none() || repo.get(id) == reviewed
        })
    }

    /// Approve a displayed New row only if it still needs a decision under the writer lock.
    /// # Errors
    /// Refuses missing owner authority, stale rows and publication failures.
    pub fn approve_new(
        &mut self,
        id: &str,
        role: Option<crate::Role>,
    ) -> Result<TriageReceipt, RepositoryError> {
        store::owner(&self.root, role)?;
        let (ticket, receipt) = Self::record_if(
            &self.root,
            id,
            Triage::MarkGo,
            "",
            crate::Role::Owner,
            |repo| {
                self.hashes.get(id) == repo.hashes.get(id)
                    && self.get(id) == repo.get(id)
                    && repo.get(id).is_some_and(|t| repo.needs_decision(t))
            },
        )?;
        self.tickets.insert(id.to_owned(), ticket);
        self.resolve_inheritance();
        Ok(receipt)
    }

    fn record_if(
        root: &Path,
        id: &str,
        action: Triage,
        reason: &str,
        owner: crate::Role,
        matches_review: impl FnOnce(&Self) -> bool,
    ) -> Result<(Ticket, TriageReceipt), RepositoryError> {
        if reason.contains(['\n', '\r']) || (action != Triage::Park && !reason.is_empty()) {
            return Err(invalid(root, "Only parking accepts a one-line reason."));
        }
        Self::with_store(root, |store| {
            let (ticket, receipt) = Self::write_locked(root, store, |repo| {
                if !matches_review(repo) {
                    return Err(io::Error::other(
                        "Ticket changed. Review it before trying again.",
                    ));
                }
                let mut ticket = repo.triage_edit(id, action, reason.trim())?;
                if action == Triage::BringBack {
                    return Ok((ticket, super::Proposal::Required));
                }
                if action == Triage::MarkGo {
                    ticket.set_go(true, Some(owner))?;
                }
                Ok((ticket, super::Proposal::Exempt))
            })?;
            let mut receipt = receipt.ok_or_else(|| invalid(root, "ticket was not changed"))?;
            receipt.finished = action == Triage::CloseFinished;
            if action == Triage::MarkGo {
                let path = store.join(crate::store_paths::GO).join(id);
                let grant = || -> Result<(), RepositoryError> {
                    let mark = ticket
                        .own_go()
                        .ok_or_else(|| invalid(root, "Missing Go mark"))?;
                    store::save(&path, &store::encode(&path, mark)?)
                };
                if let Err(error) = grant() {
                    receipt.restore_ticket()?;
                    return Err(error);
                }
                receipt.granted = ticket.own_go().cloned();
            }
            Ok((ticket, receipt))
        })
    }

    fn triage_edit(&self, id: &str, action: Triage, reason: &str) -> io::Result<Ticket> {
        let mut ticket = self
            .get(id)
            .ok_or_else(|| io::Error::other("Ticket not found."))?
            .clone();
        if ticket.status() == Status::Closed {
            return Err(io::Error::other("Ticket already closed."));
        }
        match action {
            Triage::StillWanted => ticket.add_note("owner", "still wanted"),
            Triage::Park => {
                if ticket.is_backlogged() {
                    return Err(io::Error::other("Already in Backlog."));
                }
                if reason.is_empty() {
                    ticket.add_note("owner", "Backlog");
                } else {
                    ticket.add_note("owner", &format!("Backlog: {reason}"));
                }
                ticket.transition(Event::Defer, &today());
            }
            Triage::BringBack | Triage::MarkGo => {
                if !ticket.is_backlogged() {
                    return Err(io::Error::other("Ticket is not in Backlog."));
                }
                ticket.transition(Event::Reopen, &today());
            }
            Triage::CloseStale | Triage::CloseFinished => {
                if action == Triage::CloseFinished && self.finished_epic(id).is_none() {
                    return Err(io::Error::other(
                        "Epic no longer finished. Review its tickets.",
                    ));
                }
                if self
                    .tickets
                    .values()
                    .any(|t| t.parent.as_deref() == Some(id) && t.status() != Status::Closed)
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
                ticket.close_reason = Some(if action == Triage::CloseFinished {
                    "All tickets closed".into()
                } else {
                    "stale".into()
                });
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
