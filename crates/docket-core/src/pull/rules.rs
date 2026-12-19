//! Which merge rules apply to one checkout's pull requests.
//!
//! A project whose work branch is not its default branch (linked, set in the cached
//! default branch's `docket.toml`, or registered with `docket work-branch`) only
//! approves recorded pull requests into that work branch. Rule 5 (passing checks,
//! latest work branch) stays linked-only.
use crate::Repository;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rules {
    /// The work branch is the default branch: any target, any pull request.
    Open,
    /// Only recorded pull requests into `branch`. `linked` adds Rule 5.
    WorkBranch { branch: String, linked: bool },
    /// The work branch could not be resolved. Approval is refused with this error.
    Unresolved(String),
}

impl Rules {
    /// Resolve from the committed link, else from `Repository::branches`, so the
    /// owner's local registration counts. Never fetches.
    #[must_use]
    pub fn resolve(root: &Path) -> Self {
        if let Some(link) = Repository::code_link(root) {
            return Self::linked(link.branch);
        }
        match Repository::branches(root) {
            Ok(branches) if branches.work_branch == branches.default_branch => Self::Open,
            Ok(branches) => Self::WorkBranch {
                branch: branches.work_branch,
                linked: false,
            },
            // The reason names any file it concerns; the checkout path adds nothing.
            Err(crate::RepositoryError::Invalid { reason, .. }) => Self::Unresolved(reason),
            Err(error) => Self::Unresolved(error.to_string()),
        }
    }

    #[must_use]
    pub const fn linked(branch: String) -> Self {
        Self::WorkBranch {
            branch,
            linked: true,
        }
    }

    /// Whether recorded and target checks apply.
    #[must_use]
    pub const fn restricted(&self) -> bool {
        !matches!(self, Self::Open)
    }

    #[must_use]
    pub const fn is_linked(&self) -> bool {
        matches!(self, Self::WorkBranch { linked: true, .. })
    }

    #[must_use]
    pub fn work_branch(&self) -> Option<&str> {
        match self {
            Self::WorkBranch { branch, .. } => Some(branch),
            Self::Open | Self::Unresolved(_) => None,
        }
    }

    #[must_use]
    pub fn error(&self) -> Option<&str> {
        match self {
            Self::Unresolved(error) => Some(error),
            Self::Open | Self::WorkBranch { .. } => None,
        }
    }

    /// Only the work branch is a permitted target. Unresolved permits none.
    #[must_use]
    pub fn allows_target(&self, base_ref_name: &str) -> bool {
        match self {
            Self::Open => true,
            Self::WorkBranch { branch, .. } => branch == base_ref_name,
            Self::Unresolved(_) => false,
        }
    }
}
