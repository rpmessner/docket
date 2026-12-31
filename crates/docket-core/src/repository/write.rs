use std::{collections::BTreeMap, fs, io::Write, path::Path};

use docket_platform::write_lock::WriteLock;

use super::{Repository, RepositoryError, invalid, io};
use crate::{Ticket, parse, print};

enum Proposal {
    Required,
    IfWaiting,
    Exempt,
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
            Self::write_record(root, dir, |repo| {
                let ticket = edit(repo)?;
                let previous = repo.get(&ticket.id);
                crate::question::review::check_write(root, repo, previous, &ticket)?;
                let proposal = Self::proposal_policy(previous, &ticket);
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
                Ok((ticket, proposal))
            })
        })
    }

    // Check both sides: replacing Notes can remove a historical deferral.
    fn proposal_policy(previous: Option<&Ticket>, ticket: &Ticket) -> Proposal {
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
        if crate::work_approval::needs_proposal(old) {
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
            Self::write_record(root, dir, |repo| {
                let mut ticket = repo
                    .get(id)
                    .cloned()
                    .ok_or_else(|| std::io::Error::other("ticket not found"))?;
                ticket.add_note(actor, text);
                Ok((ticket, Proposal::Exempt))
            })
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
            Self::write_record(root, dir, |repo| {
                let mut ticket = repo
                    .get(id)
                    .cloned()
                    .ok_or_else(|| std::io::Error::other("ticket not found"))?;
                if let Some(text) = build(&ticket).map_err(std::io::Error::other)? {
                    ticket.add_note(actor, &text);
                }
                Ok((ticket, Proposal::Exempt))
            })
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

    // A ticket edit does not alter a saved card or any migration input.
    fn write_record(
        root: &Path,
        store: &Path,
        edit: impl FnOnce(&Self) -> std::io::Result<(Ticket, Proposal)>,
    ) -> Result<Ticket, RepositoryError> {
        let mut sources = BTreeMap::new();
        let mut repo = Self::load_snapshot(root, Some(&mut sources), Some(store))?;
        let (ticket, proposal) = edit(&repo).map_err(|error| io(root, error))?;
        let id = ticket.id.clone();
        let added_dep = ticket.blocked_by.iter().any(|blocker| {
            repo.get(&id)
                .is_none_or(|old| !old.blocked_by.contains(blocker))
        });
        let previous = repo.tickets.insert(id.clone(), ticket);
        repo.validate()?;
        repo.resolve_blockers();
        let ticket = repo
            .tickets
            .remove(&id)
            .ok_or_else(|| invalid(root, "missing edited ticket"))?;
        if matches!(proposal, Proposal::Required)
            || (matches!(proposal, Proposal::IfWaiting)
                && crate::work_approval::needs_proposal(&ticket))
        {
            crate::work_approval::require(&ticket).map_err(|error| io(root, error))?;
        }
        let path = root.join("tickets").join(format!("{id}.md"));
        if added_dep
            && let Some((_, reason)) = repo.dependency_errors.iter().find(|(key, _)| key == &id)
        {
            return Err(invalid(&path, reason.clone()));
        }
        if previous.as_ref() == Some(&ticket) {
            return Ok(ticket);
        }
        let text = Self::checked_text(root, &ticket)?;
        let original = sources.get(&path);
        if original != Some(&text) {
            Self::publish(&path, &text, original.is_some(), "read-only ticket", || {
                let mut current = BTreeMap::new();
                Self::load_snapshot(root, Some(&mut current), Some(store))?;
                if current != sources {
                    return Err(invalid(root, "tickets changed since read"));
                }
                Ok(())
            })?;
        }
        Ok(ticket)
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
