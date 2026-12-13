use std::{collections::BTreeMap, fs, io::Write, path::Path, process::Command};

use super::{Repository, RepositoryError, invalid, io};
use crate::{Ticket, parse, print};

impl Repository {
    /// Read, edit and validate under the same per-worktree lock as foreman.
    ///
    /// # Errors
    /// Refuses a busy checkout, invalid edit, concurrent change or failed I/O.
    pub fn write(
        root: &Path,
        edit: impl FnOnce(&Self) -> std::io::Result<Ticket>,
    ) -> Result<Ticket, RepositoryError> {
        let git = Command::new("git")
            .args(["rev-parse", "--absolute-git-dir"])
            .current_dir(root)
            .output()
            .map_err(|error| io(root, error))?;
        if !git.status.success() {
            return Err(invalid(root, "cannot locate git directory"));
        }
        let dir =
            String::from_utf8(git.stdout).map_err(|error| invalid(root, error.to_string()))?;
        let lock = Path::new(dir.trim_end_matches('\n')).join(".foreman-write-lock");
        fs::create_dir(&lock).map_err(|error| io(&lock, error))?;
        let result = Self::write_locked(root, edit);
        fs::remove_dir(&lock).map_err(|error| io(&lock, error))?;
        result
    }

    fn write_locked(
        root: &Path,
        edit: impl FnOnce(&Self) -> std::io::Result<Ticket>,
    ) -> Result<Ticket, RepositoryError> {
        let mut sources = BTreeMap::new();
        let mut repo = Self::load_snapshot(root, Some(&mut sources))?;
        let ticket = edit(&repo).map_err(|error| io(root, error))?;
        if repo.get(&ticket.id) == Some(&ticket) {
            return Ok(ticket);
        }
        let text = print(&ticket).map_err(|error| invalid(root, error.to_string()))?;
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
        let dir = root.join("tickets");
        let path = dir.join(format!("{}.md", ticket.id));
        let original = sources.get(&path);
        if original == Some(&text) {
            return Ok(ticket);
        }
        repo.tickets.insert(ticket.id.clone(), ticket.clone());
        repo.validate()?;
        let mut temp = tempfile::NamedTempFile::new_in(&dir).map_err(|error| io(&dir, error))?;
        if original.is_some() {
            let permissions = fs::metadata(&path)
                .map_err(|error| io(&path, error))?
                .permissions();
            if permissions.readonly() {
                return Err(invalid(&path, "read-only ticket"));
            }
            temp.as_file()
                .set_permissions(permissions)
                .map_err(|error| io(&path, error))?;
        }
        temp.write_all(text.as_bytes())
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|error| io(&path, error))?;
        let mut current = BTreeMap::new();
        Self::load_snapshot(root, Some(&mut current))?;
        if current != sources {
            return Err(invalid(root, "tickets changed since read"));
        }
        if original.is_some() {
            temp.persist(&path)
        } else {
            temp.persist_noclobber(&path)
        }
        .map_err(|error| io(&path, error.error))?;
        Ok(ticket)
    }
}
