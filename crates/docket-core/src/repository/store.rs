//! Serialize writers across worktrees. Readers take the shared directory lock
//! before opening any files, so even a multi-file action is one queue change.
use super::{Repository, RepositoryError, invalid, io};
use crate::{Role, Status, ticket::GoMark, valid_id};
use std::{fs, io::ErrorKind, path::Path};

mod holds;
pub mod message;
mod pauses;
pub use pauses::{FirstReceipt, PauseBuilds, PauseImpact, PauseReceipt};
pub(crate) mod records;
pub mod steps;
pub(crate) mod work_branch;
use crate::store_paths as paths;

pub(super) fn directory(path: &Path) -> Result<bool, RepositoryError> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => Ok(true),
        Ok(_) => Err(invalid(path, "expected a real directory")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io(path, e)),
    }
}

pub(crate) fn read(path: &Path) -> Result<String, RepositoryError> {
    if !fs::symlink_metadata(path)
        .map_err(|e| io(path, e))?
        .is_file()
    {
        return Err(invalid(path, "expected a regular file"));
    }
    fs::read_to_string(path).map_err(|e| io(path, e))
}

pub(super) fn owner(path: &Path, role: Option<Role>) -> Result<(), RepositoryError> {
    if role != Some(Role::Owner) {
        return Err(invalid(
            path,
            "only the owner may change live steering (requires --owner)",
        ));
    }
    Ok(())
}

pub(super) fn save(path: &Path, text: &str) -> Result<(), RepositoryError> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid(path, "missing parent"))?;
    fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
    Repository::publish(
        path,
        text,
        path.try_exists().map_err(|e| io(path, e))?,
        "read-only steering file",
        || Ok(()),
    )
}

pub(super) fn remove(path: &Path) -> Result<(), RepositoryError> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        result => result.map_err(|e| io(path, e)),
    }
}

pub(super) fn encode(path: &Path, mark: &GoMark) -> Result<String, RepositoryError> {
    serde_json::to_string(mark).map_err(|e| invalid(path, e.to_string()))
}

const FILERS: &str = "filers";

// A local, one-use hint, never part of the ticket or a reason to fail a write.
pub(super) fn record_filer(store: &Path, id: &str) {
    let dir = store.join(FILERS);
    if let Ok(address) = std::env::var("HC_TERMINAL_ID")
        && !address.is_empty()
        && directory(&dir).is_ok()
    {
        drop(save(&dir.join(id), &address));
    }
}

// A ticket may close without ever entering a live window's decision batch.
pub(super) fn forget_filer(store: &Path, id: &str) {
    let dir = store.join(FILERS);
    if matches!(directory(&dir), Ok(true)) {
        drop(remove(&dir.join(id)));
    }
}

impl Repository {
    /// Consume filing hints only for the terminal decision batch, after resolving its live route.
    pub fn filter_decision_notice(root: &Path, ids: &mut Vec<String>, address: Option<&str>) {
        let Ok(common) = Self::common_dir(root) else {
            return;
        };
        let store = common.join(paths::ROOT);
        let dir = store.join(FILERS);
        if !matches!(directory(&store), Ok(true)) || !matches!(directory(&dir), Ok(true)) {
            return;
        }
        ids.retain(|id| {
            if !valid_id(id) {
                return true;
            }
            let path = dir.join(id);
            let filer = read(&path);
            drop(remove(&path));
            !filer.is_ok_and(|by| Some(by.as_str()) == address)
        });
    }

    pub(super) fn with_store<T>(
        root: &Path,
        action: impl FnOnce(&Path) -> Result<T, RepositoryError>,
    ) -> Result<T, RepositoryError> {
        Self::with_write_lock(root, || Self::with_common_store_lock(root, action))
    }

    // Receipt writes touch only the common store. They must wait for other
    // writers rather than fail the checkout lock after a successful paste.
    pub(crate) fn with_common_store_lock<T>(
        root: &Path,
        action: impl FnOnce(&Path) -> Result<T, RepositoryError>,
    ) -> Result<T, RepositoryError> {
        let common = Self::common_dir(root)?;
        let lock = fs::File::open(&common).map_err(|e| io(&common, e))?;
        lock.lock().map_err(|e| io(&common, e))?;
        let dir = common.join(paths::ROOT);
        directory(&dir)?;
        action(&dir)
    }

    pub(super) fn join_store(
        &mut self,
        dir: &Path,
        marks: &mut std::collections::BTreeMap<String, GoMark>,
    ) -> Result<(), RepositoryError> {
        directory(dir)?;
        let limit = dir.join(paths::BUILD_LIMIT);
        if limit.is_symlink() || limit.try_exists().map_err(|e| io(&limit, e))? {
            self.repo_limit = Some(
                read(&limit)?
                    .trim()
                    .parse()
                    .map_err(|e: std::num::ParseIntError| invalid(&limit, e.to_string()))?,
            );
        }
        if self.board_active() {
            return Ok(());
        }
        let migrated = dir.join(paths::MIGRATED);
        let has_migrations = directory(&migrated)?;
        for (id, mark) in &self.legacy {
            let path = migrated.join(id);
            if has_migrations
                && (path.is_symlink() || path.try_exists().map_err(|e| io(&path, e))?)
            {
                let at = read(&path)?;
                if !at.ends_with('Z') || at.parse::<jiff::Timestamp>().is_err() {
                    return Err(invalid(&path, "expected a UTC migration timestamp"));
                }
                if at == mark.at {
                    marks.remove(id);
                }
            }
        }
        self.read_holds(&dir.join(paths::HOLD))?;
        self.read_pauses(&dir.join(paths::PAUSE))?;
        if !self.holds.records.is_empty() {
            self.holds
                .approvals
                .extend(marks.values().map(|m| m.at.clone()));
        }
        Self::read_marks(&dir.join(paths::KEPT), |id, mark| {
            self.kept.insert(id.to_owned(), mark);
        })?;
        let mut invalid_epic = false;
        Self::read_marks(&dir.join(paths::GO), |id, mark| {
            invalid_epic |= mark.request.is_some()
                && self
                    .get(id)
                    .is_some_and(|t| t.ticket_type == crate::TicketType::Epic);
            if !self.holds.records.is_empty() {
                self.holds.approvals.insert(mark.at.clone());
            }
            match self.tickets.get(id) {
                None => self.unknown.push(id.to_owned()),
                Some(t) if t.status() == Status::Closed => self.stale.push(id.to_owned()),
                Some(_) => {
                    marks.insert(id.to_owned(), mark);
                }
            }
        })?;
        if invalid_epic {
            return Err(invalid(dir, "an epic cannot have message approval"));
        }
        Ok(())
    }

    fn read_marks(dir: &Path, mut accept: impl FnMut(&str, GoMark)) -> Result<(), RepositoryError> {
        if !directory(dir)? {
            return Ok(());
        }
        for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
            let path = entry.map_err(|e| io(dir, e))?.path();
            let id = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| invalid(&path, "invalid go filename"))?;
            if id == "history" && dir.ends_with(paths::GO) && directory(&path)? {
                continue;
            }
            // NamedTempFile remnants from an interrupted staging pass are not marks.
            if id.starts_with(".tmp") {
                continue;
            }
            if !valid_id(id) {
                return Err(invalid(&path, "invalid go ticket id"));
            }
            let mut mark: GoMark =
                serde_json::from_str(&read(&path)?).map_err(|e| invalid(&path, e.to_string()))?;
            if !mark.at.ends_with('Z') || mark.at.parse::<jiff::Timestamp>().is_err() {
                return Err(invalid(&path, "expected a UTC go timestamp"));
            }
            if mark.by == crate::ticket::Source::OwnerRequest {
                let history = dir.join("history");
                if !dir.ends_with(paths::GO) || !directory(&history)? {
                    return Err(invalid(&path, "missing request history"));
                }
                let record: crate::owner_request::Request =
                    serde_json::from_str(&read(&history.join(id))?)
                        .map_err(|e| invalid(&path, e.to_string()))?;
                if record.id != id
                    || record.at != mark.at
                    || record.quote.trim().is_empty()
                    || record.terminal.trim().is_empty()
                {
                    return Err(invalid(&path, "request history does not match approval"));
                }
                mark.request = Some(record);
            }
            accept(id, mark);
        }
        Ok(())
    }

    pub(crate) fn has_missing_steering(&self) -> bool {
        !self.unknown.is_empty()
    }

    pub(crate) fn unknown_go(&self) -> &[String] {
        &self.unknown
    }
    pub(crate) fn stale_go(&self) -> &[String] {
        &self.stale
    }

    /// Finish a linked close after the closed ticket file reaches main.
    /// # Errors
    /// Refuses any other checkout, missing or non-closed tickets and failed I/O.
    pub fn clean_closed(root: &Path, id: &str) -> Result<(), RepositoryError> {
        let checkout = root.canonicalize().map_err(|e| io(root, e))?;
        let root = checkout.as_path();
        Self::with_store(root, |dir| {
            let main = Self::main_checkout(root)?;
            if main.canonicalize().map_err(|e| io(&main, e))? != root {
                return Err(invalid(
                    root,
                    "Run check --clean-closed in the main checkout.",
                ));
            }
            let repo = Self::local_snapshot(root, None, Some(dir))?;
            let ticket = repo
                .get(id)
                .ok_or_else(|| invalid(root, "ticket not found"))?;
            if ticket.status() != Status::Closed {
                return Err(invalid(
                    root,
                    format!("{id} is not closed in the main checkout"),
                ));
            }
            remove(&dir.join(paths::GO).join(&ticket.id))
        })
    }

    /// # Errors
    /// Refuses non-owner cleanup, an unreadable store, or cleaning closed or
    /// missing tickets from a linked worktree.
    pub fn clean_go(root: &Path, role: Option<Role>) -> Result<(), RepositoryError> {
        owner(root, role)?;
        Self::with_store(root, |dir| {
            let repo = Self::load_snapshot(root, None, Some(dir))?;
            if (repo.has_missing_steering() || !repo.stale.is_empty())
                && !Self::is_main_checkout(root)?
            {
                return Err(invalid(
                    root,
                    "Run docket check --clean-go --owner in the main checkout to clean Go marks for closed or missing tickets.",
                ));
            }
            for id in repo.stale.into_iter().chain(repo.unknown) {
                remove(&dir.join(paths::GO).join(id))?;
            }
            Ok(())
        })
    }

    /// Copy once. Remember consumed timestamps so clearing cannot reapprove a
    /// ticket from an older branch, even if migration is run again.
    /// # Errors
    /// Refuses non-owner changes and failed reads or writes.
    pub fn migrate_go(root: &Path, role: Option<Role>) -> Result<Vec<String>, RepositoryError> {
        owner(root, role)?;
        Self::with_store(root, |dir| {
            let repo = Self::load_snapshot(root, None, Some(dir))?;
            let mut files = Vec::new();
            for (id, mark) in &repo.legacy {
                let path = dir.join(paths::GO).join(id);
                if repo.get(id).is_some_and(|t| t.own_go().is_some())
                    && !path.try_exists().map_err(|e| io(&path, e))?
                {
                    save(&path, &encode(&path, mark)?)?;
                }
                save(&dir.join(paths::MIGRATED).join(id), &mark.at)?;
                files.push(format!("tickets/{id}.md"));
            }
            Ok(files)
        })
    }

    /// # Errors
    /// Refuses non-owner edits, closed approvals, stale snapshots and failed writes.
    pub fn edit_go(
        &mut self,
        id: &str,
        enabled: bool,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        owner(&self.root, role)?;
        let root = self.root.clone();
        if enabled && self.get(id).is_some_and(crate::Ticket::is_backlogged) {
            Self::record_triage(
                &root,
                id,
                crate::Triage::MarkGo,
                "",
                self.get(id),
                Role::Owner,
            )?;
            *self = Self::load(&root)?;
            return Ok(());
        }
        Self::with_store(&root, |dir| self.edit_go_locked(dir, id, enabled, role))
    }

    pub(super) fn edit_go_locked(
        &mut self,
        dir: &Path,
        id: &str,
        enabled: bool,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        let root = self.root.clone();
        let mut sources = std::collections::BTreeMap::new();
        let mut repo = Self::load_snapshot(&root, Some(&mut sources), Some(dir))?;
        if repo.board_active() {
            return Err(invalid(
                &root,
                "this project uses the board; move the card instead",
            ));
        }
        let affected = repo.affected(Some(id));
        let ticket = repo
            .tickets
            .get_mut(id)
            .ok_or_else(|| invalid(&root, "ticket not found"))?;
        if self.get(id) != Some(ticket) || (enabled && self.hashes.get(id) != repo.hashes.get(id)) {
            return Err(invalid(
                &root,
                "Ticket changed. Review it before changing go.",
            ));
        }
        ticket.set_go(enabled, role).map_err(|e| io(&root, e))?;
        let path = dir.join(paths::GO).join(id);
        if let Some(mark) = ticket.own_go() {
            let mut current = std::collections::BTreeMap::new();
            Self::load_snapshot(&root, Some(&mut current), Some(dir))?;
            if current != sources {
                return Err(invalid(&root, "tickets changed since read"));
            }
            save(&path, &encode(&path, mark)?)?;
        }
        let parked = if enabled {
            Vec::new()
        } else {
            repo.reconcile(affected, &format!("Go removed from {id}"))
        };
        let saved = repo.save_parking(&parked, &sources)?;
        if let Some(old) = repo.legacy.get(id) {
            save(&dir.join(paths::MIGRATED).join(id), &old.at).map_err(|e| saved.rollback(e))?;
        }
        if !enabled {
            remove(&path).map_err(|e| saved.rollback(e))?;
        }
        *self = Self::load_snapshot(&root, None, Some(dir))?;
        Ok(())
    }

    /// # Errors
    /// Refuses non-owner changes and failed writes.
    pub fn set_repo_limit(
        &mut self,
        value: Option<u32>,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        owner(&self.root, role)?;
        Self::with_store(&self.root, |dir| Self::limit_locked(dir, value))?;
        self.repo_limit = value;
        Ok(())
    }

    pub(super) fn limit_locked(dir: &Path, value: Option<u32>) -> Result<(), RepositoryError> {
        let path = dir.join(paths::BUILD_LIMIT);
        match value {
            Some(n) => save(&path, &n.to_string()),
            None => remove(&path),
        }
    }
}
