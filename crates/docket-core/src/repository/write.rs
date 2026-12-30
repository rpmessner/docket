use std::{collections::BTreeMap, fs, io::Write, path::Path};

use docket_platform::write_lock::WriteLock;

use super::{Repository, RepositoryError, invalid, io};
use crate::{Ticket, parse, print};

mod batch;
mod decision;
mod epic_park;
pub use epic_park::{EpicParkPreview, EpicRestore, EpicRestoreReceipt, ParkedEpic};
mod withdrawal;
pub use withdrawal::Withdrawal;
mod keep;
mod triage;
pub use batch::GoReceipt;
pub use triage::{Triage, TriageReceipt, WindowTriageUndo};

enum Proposal {
    Required,
    IfWaiting,
    Exempt,
    ParkEpic,
}

const WRITE_LOCK: &str = ".docket-write-lock";

impl RepositoryError {
    /// Another writer holds this checkout's write lock.
    #[must_use]
    pub fn is_write_locked(&self) -> bool {
        matches!(self, Self::Io { path, source }
            if source.kind() == std::io::ErrorKind::AlreadyExists
                && path.ends_with(WRITE_LOCK))
    }
}

const CODES: u32 = 46_656;

fn code(bytes: [u8; 4]) -> String {
    let value = u32::from_be_bytes(bytes) % CODES;
    [value / 1296, value / 36, value]
        .into_iter()
        .filter_map(|digit| char::from_digit(digit % 36, 36))
        .collect()
}

impl Repository {
    /// Build a task with the same defaults as `docket new` inside a write callback.
    /// # Errors
    /// Returns the allocation error if no ID is available.
    pub fn new_task(&self, title: String, parent: Option<String>) -> std::io::Result<Ticket> {
        Ok(Ticket {
            id: self.next_id(parent.as_deref())?,
            title,
            ticket_type: crate::TicketType::Task,
            record: crate::ticket::Record::new(crate::Status::Open, ""),
            column_move: None,
            previous_wait: None,
            priority: 2,
            parent,
            blocked_by: Vec::new(),
            foreign_blockers: BTreeMap::new(),
            related: Vec::new(),
            supersedes: Vec::new(),
            discovered_from: None,
            provenance: None,
            labels: Vec::new(),
            created: crate::status::today(),
            closed: None,
            close_reason: None,
            kind: None,
            stage: None,
            body: String::new(),
        })
    }

    /// Allocate inside the write callback so the snapshot stays locked.
    ///
    /// # Errors
    /// Missing parent or prefix, exhausted namespace or unavailable randomness.
    pub fn next_id(&self, parent: Option<&str>) -> std::io::Result<String> {
        use std::io::Error;
        if let Some(parent) = parent {
            if self.get(parent).is_none() {
                return Err(Error::other("missing parent"));
            }
            return (1..=usize::MAX)
                .map(|n| format!("{parent}.{n}"))
                .find(|id| self.get(id).is_none())
                .ok_or_else(|| Error::other("child ids exhausted"));
        }
        let prefix = self.prefix().ok_or_else(|| {
            Error::other(
                "cannot infer a unique ticket prefix; set it in docket.toml, e.g. prefix = \"app\"",
            )
        })?;
        let occupied = self
            .tickets
            .keys()
            .filter(|id| {
                id.split_once('-')
                    .is_some_and(|(_, tail)| tail.len() == 3 && !tail.contains('.'))
            })
            .count();
        if u32::try_from(occupied) == Ok(CODES) {
            return Err(Error::other("ticket ids exhausted"));
        }
        loop {
            let mut bytes = [0; 4];
            getrandom::fill(&mut bytes).map_err(Error::other)?;
            let id = format!("{prefix}-{}", code(bytes));
            if self.get(&id).is_none() {
                return Ok(id);
            }
        }
    }

    /// Read, edit and validate under the per-worktree write lock.
    ///
    /// # Errors
    /// Refuses a busy checkout, invalid edit, concurrent change or failed I/O.
    pub fn write(
        root: &Path,
        edit: impl FnOnce(&Self) -> std::io::Result<Ticket>,
    ) -> Result<Ticket, RepositoryError> {
        Self::with_store(root, |dir| {
            Self::write_locked(root, dir, |repo| {
                let mut ticket = edit(repo)?;
                let previous = repo.get(&ticket.id);
                crate::question::review::check_write(root, repo, previous, &ticket)?;
                if ticket.is_backlogged() && previous.and_then(Ticket::own_go).is_some() {
                    return Err(std::io::Error::other(format!(
                        "Only the owner can park marked work. Run docket triage {} park --owner",
                        ticket.id
                    )));
                }
                let proposal = repo.proposal_policy(previous, &ticket);
                if !matches!(proposal, Proposal::Required)
                    && let Some(old) = previous
                {
                    if old.body != ticket.body {
                        crate::work_approval::require_visual_line(&ticket)?;
                    }
                    if (old.body != ticket.body || old.labels != ticket.labels)
                        && (ticket.status() != crate::Status::Closed
                            || old.status() == crate::Status::Closed)
                    {
                        crate::work_approval::require_specified(&ticket)?;
                    }
                }
                if ticket.is_backlogged() && !previous.is_some_and(Ticket::is_backlogged) {
                    ticket.park("Deferred by request");
                }
                Ok((ticket, proposal))
            })
            .map(|(ticket, _)| ticket)
        })
    }

    /// File one fresh ticket and publish a message grant last under the same lock.
    /// # Errors
    /// Rejects missing provenance, existing or non-open work and incomplete proposals.
    pub fn file_request(
        root: &Path,
        quote: &str,
        create: impl FnOnce(&Self) -> std::io::Result<Ticket>,
    ) -> Result<Ticket, RepositoryError> {
        use crate::owner_request::{Event, Request, State, step};
        use crate::ticket::{GoMark, Source};
        let terminal = match std::env::var("HC_TERMINAL_ID") {
            Ok(id) if !id.trim().is_empty() => id,
            _ => {
                return Err(invalid(
                    root,
                    "--owner-request requires HC_TERMINAL_ID; file normally instead",
                ));
            }
        };
        if quote.trim().is_empty() {
            return Err(invalid(root, "--owner-request requires a nonblank quote"));
        }
        Self::with_store(root, |dir| {
            let go = dir.join(crate::store_paths::GO);
            let history = go.join("history");
            let (ticket, _) = Self::write_locked(root, dir, |repo| {
                let mut t = create(repo)?;
                crate::question::review::check_write(root, repo, None, &t)?;
                let state = if repo.get(&t.id).is_some()
                    || go.join(&t.id).try_exists()?
                    || history.join(&t.id).try_exists()?
                {
                    State::OwnerApproved
                } else {
                    State::NotFiled
                };
                step(state, Event::File)
                    .map_err(|_existing| std::io::Error::other("request requires a new ticket"))?;
                if t.ticket_type == crate::TicketType::Epic || t.status() != crate::Status::Open {
                    return Err(std::io::Error::other(
                        "request requires one open non-epic ticket",
                    ));
                }
                let record = Request {
                    id: t.id.clone(),
                    terminal,
                    quote: quote.to_owned(),
                    at: jiff::Timestamp::now().to_string(),
                };
                t.load_mark(GoMark {
                    by: Source::OwnerRequest,
                    at: record.at.clone(),
                    request: Some(record),
                });
                Ok((t, Proposal::Required))
            })?;
            let publish = || {
                for folder in [&go, &history] {
                    if folder.is_symlink() {
                        return Err(invalid(folder, "expected a directory"));
                    }
                    if !folder.is_dir() {
                        fs::create_dir(folder).map_err(|e| io(folder, e))?;
                    }
                }
                let record = ticket
                    .owner_request()
                    .ok_or_else(|| invalid(root, "missing request"))?;
                let text =
                    serde_json::to_string(record).map_err(|e| invalid(root, e.to_string()))?;
                let mark = ticket
                    .own_go()
                    .ok_or_else(|| invalid(root, "missing approval"))?;
                let path = go.join(&ticket.id);
                let data = super::store::encode(&path, mark)?;
                Self::publish(
                    &history.join(&ticket.id),
                    &text,
                    false,
                    "request history",
                    || Ok(()),
                )?;
                Self::publish(&path, &data, false, "request approval", || Ok(()))?;
                Ok(())
            };
            publish().map_err(|error| {
                super::store::forget_filer(dir, &ticket.id);
                super::store::remove(&root.join("tickets").join(format!("{}.md", ticket.id)))
                    .err()
                    .unwrap_or(error)
            })?;
            Ok(ticket)
        })
    }

    // Check both sides: replacing Notes can hide a waiting row, and reconciliation
    // can move a previously approved ticket back to New.
    fn proposal_policy(&self, previous: Option<&Ticket>, ticket: &Ticket) -> Proposal {
        let Some(old) = previous else {
            return Proposal::Required;
        };
        if ticket.status() == crate::Status::Closed {
            return Proposal::Exempt;
        }
        if old.status() == crate::Status::Closed {
            return Proposal::Required;
        }
        if ticket.is_backlogged()
            && !old.is_backlogged()
            && ticket.body == old.body
            && ticket.labels == old.labels
            && ticket.ticket_type == old.ticket_type
        {
            return Proposal::Exempt;
        }
        if self.waiting_for_approval(old) {
            Proposal::Required
        } else {
            Proposal::IfWaiting
        }
    }

    /// Append a note even if a legacy proposal needs repair.
    /// # Errors
    /// Refuses a missing ticket or failed write.
    pub fn note(root: &Path, id: &str, actor: &str, text: &str) -> Result<Ticket, RepositoryError> {
        Self::with_store(root, |dir| {
            Self::write_locked(root, dir, |repo| {
                let mut ticket = repo
                    .get(id)
                    .cloned()
                    .ok_or_else(|| std::io::Error::other("ticket not found"))?;
                ticket.add_note(actor, text);
                Ok((ticket, Proposal::Exempt))
            })
            .map(|(ticket, _)| ticket)
        })
    }

    /// Append a note built from the ticket as it stands under the write lock, or none.
    /// # Errors
    /// Refuses a missing ticket, a refusal from `build` or a failed write.
    pub fn note_checked(
        root: &Path,
        id: &str,
        actor: &str,
        build: impl FnOnce(&Ticket) -> Result<Option<String>, String>,
    ) -> Result<Ticket, RepositoryError> {
        Self::with_store(root, |dir| {
            Self::write_locked(root, dir, |repo| {
                let mut ticket = repo
                    .get(id)
                    .cloned()
                    .ok_or_else(|| std::io::Error::other("ticket not found"))?;
                if let Some(text) = build(&ticket).map_err(std::io::Error::other)? {
                    ticket.add_note(actor, &text);
                }
                Ok((ticket, Proposal::Exempt))
            })
            .map(|(ticket, _)| ticket)
        })
    }

    /// Path writers must hold while changing this checkout.
    /// # Errors
    /// The checkout's Git directory could not be resolved.
    pub fn write_lock_path(root: &Path) -> Result<std::path::PathBuf, RepositoryError> {
        Ok(Self::git_dir(root)?.join(WRITE_LOCK))
    }

    pub(crate) fn with_write_lock<T>(
        root: &Path,
        operation: impl FnOnce() -> Result<T, RepositoryError>,
    ) -> Result<T, RepositoryError> {
        let path = Self::write_lock_path(root)?;
        let lock = WriteLock::acquire(&path).map_err(|e| io(&path, e))?;
        let result = operation();
        lock.release().map_err(|e| io(&path, e))?;
        result
    }

    /// `with_write_lock` for filing an ask: a second filer waits for the first
    /// to finish, so it sees the first record and reuses it.
    pub(crate) fn with_write_lock_waiting<T>(
        root: &Path,
        operation: impl FnOnce() -> Result<T, RepositoryError>,
    ) -> Result<T, RepositoryError> {
        let path = Self::write_lock_path(root)?;
        let started = std::time::Instant::now();
        let lock = loop {
            match WriteLock::acquire(&path) {
                Ok(lock) => break lock,
                Err(e)
                    if e.kind() == std::io::ErrorKind::AlreadyExists
                        && started.elapsed() < std::time::Duration::from_secs(20) =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(e) => return Err(io(&path, e)),
            }
        };
        let result = operation();
        lock.release().map_err(|e| io(&path, e))?;
        result
    }

    fn checked_text(root: &Path, ticket: &Ticket) -> Result<String, RepositoryError> {
        let text = print(ticket).map_err(|error| invalid(root, error.to_string()))?;
        let checked = parse(&text).map_err(|source| RepositoryError::Parse {
            path: root.into(),
            source,
        })?;
        if checked.id != ticket.id
            || checked.parent != ticket.parent
            || checked.discovered_from != ticket.discovered_from
            || checked.kind.flatten() != ticket.kind.clone().flatten()
        {
            return Err(invalid(root, "invalid bare ticket field"));
        }
        Ok(text)
    }

    fn check_mark(&self, ticket: &Ticket, mark: &Path) -> Result<(), RepositoryError> {
        if ticket.ticket_type == crate::TicketType::Epic
            && self
                .get(&ticket.id)
                .and_then(Ticket::owner_request)
                .is_some()
        {
            return Err(invalid(mark, "a message approval cannot cover an epic"));
        }
        if self.conflicts.contains(&ticket.id) {
            return Err(invalid(
                &self.root,
                format!(
                    "Backlog has a Go mark. First run docket go {} --clear --owner",
                    ticket.id
                ),
            ));
        }
        if !ticket.is_backlogged()
            && self.legacy.contains_key(&ticket.id)
            && self.get(&ticket.id).is_some_and(|t| t.own_go().is_some())
            && !mark.try_exists().map_err(|e| io(mark, e))?
        {
            return Err(invalid(
                &self.root,
                "ask the owner to run docket go --migrate before editing this ticket",
            ));
        }
        Ok(())
    }

    fn write_locked(
        root: &Path,
        store: &Path,
        edit: impl FnOnce(&Self) -> std::io::Result<(Ticket, Proposal)>,
    ) -> Result<(Ticket, Option<TriageReceipt>), RepositoryError> {
        let mut sources = BTreeMap::new();
        let mut repo = Self::load_snapshot(root, Some(&mut sources), Some(store))?;
        let (ticket, proposal) = edit(&repo).map_err(|error| io(root, error))?;
        if !ticket.unmarked() && repo.get(&ticket.id) == Some(&ticket) {
            if matches!(proposal, Proposal::Required) {
                crate::work_approval::require(&ticket).map_err(|e| io(root, e))?;
            }
            return Ok((ticket, None));
        }
        let mark = store.join(crate::store_paths::GO).join(&ticket.id);
        repo.check_mark(&ticket, &mark)?;
        let closing = ticket.status() == crate::Status::Closed || repo.stale.contains(&ticket.id);
        let added = ticket.blocked_by.iter().any(|id| {
            repo.get(&ticket.id)
                .is_none_or(|old| !old.blocked_by.contains(id))
        });
        let id = ticket.id.clone();
        let affected = repo.affected(Some(&id));
        let reason = repo.edit_reason(&ticket);
        let epic = if matches!(proposal, Proposal::ParkEpic) {
            repo.get(&id).cloned().map(|epic| {
                let approval = repo.go_source(&id).and_then(|source| {
                    source
                        .own_go()
                        .cloned()
                        .map(|mark| (source.id.clone(), mark))
                });
                (epic, approval)
            })
        } else {
            None
        };
        repo.tickets.insert(id.clone(), ticket);
        repo.validate()?;
        let mut parked = repo.reconcile(affected, &reason);
        parked.retain(|other| other != &id);
        repo.resolve_blockers();
        let ticket = repo
            .get(&id)
            .cloned()
            .ok_or_else(|| invalid(root, "missing edited ticket"))?;
        if matches!(proposal, Proposal::Required)
            || (matches!(proposal, Proposal::IfWaiting) && repo.waiting_for_approval(&ticket))
        {
            crate::work_approval::require(&ticket).map_err(|error| io(root, error))?;
        }
        let text = Self::checked_text(root, &ticket)?;
        let dir = root.join("tickets");
        let path = dir.join(format!("{}.md", ticket.id));
        let original = sources.get(&path);
        if original == Some(&text) {
            return Ok((ticket, None));
        }
        if added
            && let Some((_, reason)) = repo
                .dependency_errors
                .iter()
                .find(|(id, _)| id == &ticket.id)
        {
            return Err(invalid(&path, reason.clone()));
        }
        let mut cascade = decision::Parking::default();
        let mut epic_park = None;
        Self::publish(&path, &text, original.is_some(), "read-only ticket", || {
            let mut current = BTreeMap::new();
            Self::load_snapshot(root, Some(&mut current), Some(store))?;
            if current != sources {
                return Err(invalid(root, "tickets changed since read"));
            }
            let edits = repo.parking_edits(&parked)?;
            if let Some((epic, approval)) = epic {
                epic_park = Some(epic_park::save(
                    &repo, &epic, approval, &sources, &text, &edits,
                )?);
            }
            cascade = Self::save_edits(edits, &sources)?;
            Ok(())
        })
        .map_err(|e| cascade.rollback(e))?;
        if original.is_none() {
            super::store::record_filer(store, &ticket.id);
        }
        let receipt = sources.remove(&path).map(|before| {
            let mut receipt = TriageReceipt::new(path, before, text);
            receipt.epic_park = epic_park;
            receipt
        });
        if closing {
            if Self::is_main_checkout(root)? {
                super::store::remove(&mark)?;
                super::store::forget_filer(store, &ticket.id);
            }
        } else if ticket.is_backlogged()
            && let Some(saved) = &receipt
        {
            repo.revoke_parked_mark(&ticket.id, store, &mark, saved, &cascade)?;
        }
        Ok((ticket, receipt))
    }

    fn revoke_parked_mark(
        &self,
        id: &str,
        store: &Path,
        mark: &Path,
        saved: &TriageReceipt,
        cascade: &decision::Parking,
    ) -> Result<(), RepositoryError> {
        let consume = self.legacy.get(id).map_or(Ok(()), |old| {
            super::store::save(&store.join(crate::store_paths::MIGRATED).join(id), &old.at)
        });
        if let Err(error) = consume.and_then(|()| super::store::remove(mark)) {
            saved.restore_ticket()?;
            return Err(cascade.rollback(error));
        }
        Ok(())
    }

    fn stage(
        path: &Path,
        text: &str,
        replace: bool,
        read_only_error: &str,
    ) -> Result<tempfile::NamedTempFile, RepositoryError> {
        let dir = path
            .parent()
            .ok_or_else(|| invalid(path, "missing parent"))?;
        let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|error| io(dir, error))?;
        if replace {
            let permissions = fs::metadata(path)
                .map_err(|error| io(path, error))?
                .permissions();
            if permissions.readonly() {
                return Err(invalid(path, read_only_error));
            }
            temp.as_file()
                .set_permissions(permissions)
                .map_err(|error| io(path, error))?;
        }
        temp.write_all(text.as_bytes())
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|error| io(path, error))?;
        Ok(temp)
    }

    pub(crate) fn publish(
        path: &Path,
        text: &str,
        replace: bool,
        read_only_error: &str,
        recheck: impl FnOnce() -> Result<(), RepositoryError>,
    ) -> Result<(), RepositoryError> {
        let temp = Self::stage(path, text, replace, read_only_error)?;
        recheck()?;
        if replace {
            temp.persist(path)
        } else {
            temp.persist_noclobber(path)
        }
        .map_err(|error| io(path, error.error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::code;

    #[test]
    fn big_endian_modulo_and_padding() {
        assert_eq!(code([0, 0, 0, 10]), "00a");
        assert_eq!(code(46_655_u32.to_be_bytes()), "zzz");
        assert_eq!(code(46_656_u32.to_be_bytes()), "000");
    }
}
