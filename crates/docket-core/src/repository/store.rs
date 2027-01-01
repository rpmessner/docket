//! Serialize writers across worktrees. Readers take the shared directory lock
//! before opening any files, so even a multi-file action is one queue change.
use super::{Repository, RepositoryError, invalid, io};
use crate::Role;
use std::{fs, io::ErrorKind, path::Path};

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
