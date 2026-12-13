//! Serialize writers across worktrees. Readers take the shared directory lock
//! before opening any files, so even a multi-file action is one queue change.
use super::{Repository, RepositoryError, invalid, io};
use crate::{Role, Status, ticket::GoMark, valid_id};
use std::{fs, io::ErrorKind, path::Path};

fn directory(path: &Path) -> Result<bool, RepositoryError> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => Ok(true),
        Ok(_) => Err(invalid(path, "expected a real directory")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io(path, e)),
    }
}

fn read(path: &Path) -> Result<String, RepositoryError> {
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

fn save(path: &Path, text: &str) -> Result<(), RepositoryError> {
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

impl Repository {
    pub(super) fn with_store<T>(
        root: &Path,
        action: impl FnOnce(&Path) -> Result<T, RepositoryError>,
    ) -> Result<T, RepositoryError> {
        Self::with_write_lock(root, || {
            let common = Self::common_dir(root)?;
            let lock = fs::File::open(&common).map_err(|e| io(&common, e))?;
            lock.lock().map_err(|e| io(&common, e))?;
            let dir = common.join("docket");
            directory(&dir)?;
            action(&dir)
        })
    }

    pub(super) fn join_store(&mut self, dir: &Path) -> Result<(), RepositoryError> {
        directory(dir)?;
        let migrated = dir.join("migrated");
        let has_migrations = directory(&migrated)?;
        for ticket in self.tickets.values_mut() {
            if let Some(mark) = &ticket.go {
                let path = migrated.join(&ticket.id);
                self.legacy.insert(ticket.id.clone(), mark.clone());
                if has_migrations
                    && (path.is_symlink() || path.try_exists().map_err(|e| io(&path, e))?)
                {
                    let at = read(&path)?;
                    if !at.ends_with('Z') || at.parse::<jiff::Timestamp>().is_err() {
                        return Err(invalid(&path, "expected a UTC migration timestamp"));
                    }
                    if at == mark.at {
                        ticket.go = None;
                    }
                }
            }
        }
        let limit = dir.join("build-limit");
        if limit.is_symlink() || limit.try_exists().map_err(|e| io(&limit, e))? {
            self.repo_limit = Some(
                read(&limit)?
                    .trim()
                    .parse()
                    .map_err(|e: std::num::ParseIntError| invalid(&limit, e.to_string()))?,
            );
        }
        self.read_hidden(&dir.join("not-now"))?;
        let go = dir.join("go");
        if !directory(&go)? {
            return Ok(());
        }
        for entry in fs::read_dir(&go).map_err(|e| io(&go, e))? {
            let path = entry.map_err(|e| io(&go, e))?.path();
            let id = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| invalid(&path, "invalid go filename"))?;
            // NamedTempFile remnants from an interrupted staging pass are not marks.
            if id.starts_with(".tmp") {
                continue;
            }
            if !valid_id(id) {
                return Err(invalid(&path, "invalid go ticket id"));
            }
            let mark: GoMark =
                serde_json::from_str(&read(&path)?).map_err(|e| invalid(&path, e.to_string()))?;
            if !mark.at.ends_with('Z') || mark.at.parse::<jiff::Timestamp>().is_err() {
                return Err(invalid(&path, "expected a UTC go timestamp"));
            }
            match self.tickets.get_mut(id) {
                None => self.unknown.push(id.to_owned()),
                Some(t) if t.status == Status::Closed => self.stale.push(id.to_owned()),
                Some(t) => t.go = Some(mark),
            }
        }
        Ok(())
    }

    fn read_hidden(&mut self, dir: &Path) -> Result<(), RepositoryError> {
        if !directory(dir)? {
            return Ok(());
        }
        for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
            let path = entry.map_err(|e| io(dir, e))?.path();
            let id = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| invalid(&path, "invalid not-now filename"))?;
            if id.starts_with(".tmp") {
                continue;
            }
            if !valid_id(id) {
                return Err(invalid(&path, "invalid not-now ticket id"));
            }
            let digest = read(&path)?;
            if digest.len() != 64
                || !digest
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            {
                return Err(invalid(&path, "expected a lowercase SHA-256 ticket hash"));
            }
            match self.get(id) {
                None => self.deferred.missing.push(id.to_owned()),
                Some(t) if t.status == Status::Closed => self.deferred.closed.push(id.to_owned()),
                Some(_) if self.deferred.hashes.get(id) == Some(&digest) => {
                    self.deferred.hidden.insert(id.to_owned());
                }
                Some(_) => (),
            }
        }
        Ok(())
    }

    /// # Errors
    /// Refuses non-owner writes, changed or closed tickets and store errors.
    pub fn not_now(
        &mut self,
        id: &str,
        hide: bool,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        owner(&self.root, role)?;
        let root = self.root.clone();
        Self::with_store(&root, |dir| {
            let mut repo = Self::load_snapshot(&root, None, Some(dir))?;
            let hash = repo
                .deferred
                .hashes
                .get(id)
                .ok_or_else(|| invalid(&root, "Ticket removed"))?;
            if repo.open_ticket(id).is_none()
                || self.deferred.hashes.get(id) != Some(hash)
                || self.get(id) != repo.get(id)
                || self.is_hidden(id) != repo.is_hidden(id)
            {
                return Err(invalid(&root, "Ticket changed. Review it first."));
            }
            let path = dir.join("not-now").join(id);
            if hide {
                save(&path, hash)?;
                repo.deferred.hidden.insert(id.to_owned());
            } else {
                remove(&path)?;
                repo.deferred.hidden.remove(id);
            }
            *self = repo;
            Ok(())
        })
    }

    pub(crate) fn has_missing_steering(&self) -> bool {
        !self.unknown.is_empty() || !self.deferred.missing.is_empty()
    }

    pub(crate) fn unknown_go(&self) -> &[String] {
        &self.unknown
    }
    pub(crate) fn stale_go(&self) -> &[String] {
        &self.stale
    }

    /// # Errors
    /// Refuses non-owner cleanup, an unreadable store, or cleaning unknown marks
    /// from a linked worktree that may simply predate the tickets.
    pub fn clean_go(root: &Path, role: Option<Role>) -> Result<(), RepositoryError> {
        owner(root, role)?;
        Self::with_store(root, |dir| {
            let repo = Self::load_snapshot(root, None, Some(dir))?;
            if repo.has_missing_steering() && !Self::is_main_checkout(root)? {
                return Err(invalid(
                    root,
                    "Run docket check --clean-go --owner in the main checkout to clean Go marks and Not now entries for missing tickets.",
                ));
            }
            for id in repo
                .deferred
                .closed
                .into_iter()
                .chain(repo.deferred.missing)
            {
                remove(&dir.join("not-now").join(id))?;
            }
            for id in repo.stale.into_iter().chain(repo.unknown) {
                remove(&dir.join("go").join(id))?;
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
                let path = dir.join("go").join(id);
                if repo.get(id).is_some_and(|t| t.go.is_some())
                    && !path.try_exists().map_err(|e| io(&path, e))?
                {
                    save(&path, &encode(&path, mark)?)?;
                }
                save(&dir.join("migrated").join(id), &mark.at)?;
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
        Self::with_store(&root, |dir| {
            let mut repo = Self::load_snapshot(&root, None, Some(dir))?;
            let ticket = repo
                .tickets
                .get_mut(id)
                .ok_or_else(|| invalid(&root, "ticket not found"))?;
            if self.get(id) != Some(ticket) {
                return Err(invalid(
                    &root,
                    "Ticket changed. Review it before changing go.",
                ));
            }
            ticket.set_go(enabled, role).map_err(|e| io(&root, e))?;
            let path = dir.join("go").join(id);
            if let Some(mark) = &ticket.go {
                save(&path, &encode(&path, mark)?)?;
            }
            if let Some(old) = repo.legacy.get(id) {
                save(&dir.join("migrated").join(id), &old.at)?;
            }
            if !enabled {
                remove(&path)?;
            }
            *self = repo;
            Ok(())
        })
    }

    /// # Errors
    /// Refuses non-owner changes and failed writes.
    pub fn set_repo_limit(
        &mut self,
        value: Option<u32>,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        owner(&self.root, role)?;
        Self::with_store(&self.root, |dir| {
            let path = dir.join("build-limit");
            match value {
                Some(n) => save(&path, &n.to_string()),
                None => remove(&path),
            }
        })?;
        self.repo_limit = value;
        Ok(())
    }
}
