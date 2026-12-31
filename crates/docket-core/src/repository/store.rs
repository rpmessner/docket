//! Serialize writers across worktrees. Readers take the shared directory lock
//! before opening any files, so even a multi-file action is one queue change.
use super::{Repository, RepositoryError, invalid, io};
use crate::{Role, Status, ticket::GoMark, valid_id};
use std::{fs, io::ErrorKind, path::Path};

mod holds;
pub mod message;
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

impl Repository {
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

    pub(super) fn read_build_limit(&mut self, dir: &Path) -> Result<(), RepositoryError> {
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
        Ok(())
    }

    pub(super) fn read_legacy_admission(
        &mut self,
        dir: &Path,
        marks: &mut std::collections::BTreeMap<String, GoMark>,
    ) -> Result<(), RepositoryError> {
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
        if !self.holds.records.is_empty() {
            self.holds
                .approvals
                .extend(marks.values().map(|m| m.at.clone()));
        }
        let mut invalid_epic = false;
        Self::read_marks(&dir.join(paths::GO), |id, mark| {
            invalid_epic |= mark.request.is_some()
                && self
                    .get(id)
                    .is_some_and(|t| t.ticket_type == crate::TicketType::Epic);
            if !self.holds.records.is_empty() {
                self.holds.approvals.insert(mark.at.clone());
            }
            if self
                .get(id)
                .is_some_and(|ticket| ticket.status() != Status::Closed)
            {
                marks.insert(id.to_owned(), mark);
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
