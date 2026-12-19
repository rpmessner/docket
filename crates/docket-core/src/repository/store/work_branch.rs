//! The owner's local work branch: one branch name in the shared Git store, so a
//! project can name its work branch before any docket.toml reaches its default branch.
use super::{Repository, RepositoryError, directory, invalid, owner, read, remove, save};
use crate::{Role, config::cached_branch, store_paths as paths};
use std::path::{Path, PathBuf};

/// Only names Git could also print back unchanged; anything else is refused, never trimmed.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// The registered work branch and the file it came from, if any.
/// # Errors
/// Refuses an unreadable store or a file that is not exactly one branch name.
pub(crate) fn registered(root: &Path) -> Result<Option<(PathBuf, String)>, RepositoryError> {
    let store = Repository::common_dir(root)?.join(paths::ROOT);
    let path = store.join(paths::WORK_BRANCH);
    if !directory(&store)?
        || !(path.is_symlink() || path.try_exists().map_err(|e| super::io(&path, e))?)
    {
        return Ok(None);
    }
    let text = read(&path)?;
    match text.strip_suffix('\n') {
        Some(name) if plain(name) => Ok(Some((path, name.to_owned()))),
        _ => Err(invalid(&path, "Expected one branch name.")),
    }
}

impl Repository {
    /// Register or clear this project's work branch (owner only). Linked projects
    /// keep `work_branch` in docket.toml; a branch must be cached from origin.
    /// # Errors
    /// Refuses non-owners, linked projects, unknown branches and failed writes.
    pub fn register_work_branch(
        root: &Path,
        branch: Option<&str>,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        owner(root, role)?;
        if Self::code_link(root).is_some() {
            return Err(invalid(
                root,
                "This project sets code_repo; its work_branch stays in docket.toml.",
            ));
        }
        if let Some(name) = branch
            && !(plain(name) && cached_branch(root, name)?)
        {
            return Err(invalid(
                root,
                format!("The branch {name:?} is missing from the cached branches of origin."),
            ));
        }
        Self::with_store(root, |dir| {
            let path = dir.join(paths::WORK_BRANCH);
            match branch {
                Some(name) => save(&path, &format!("{name}\n")),
                None => remove(&path),
            }
        })
    }
}
