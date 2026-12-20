//! Which merge rules apply to one checkout's pull requests.
//!
//! A project whose work branch is not its default branch (linked, set in the cached
//! default branch's `docket.toml`, or registered with `docket work-branch`) only
//! approves recorded pull requests into that work branch. Rule 5 (passing checks,
//! latest work branch) stays linked-only. An unlinked project may also opt in to
//! records-only merges into its work branch, including the default branch.
use crate::{CodeLink, RecordsMerge, Repository};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rules {
    /// The work branch is the default branch: any target, any pull request.
    Open,
    /// Open rules plus the policy from the cached default branch.
    OpenConfigured {
        branch: String,
        records: Option<RecordsMerge>,
        release_branches: Vec<String>,
    },
    /// Only recorded pull requests into `branch`. `linked` adds Rule 5. `records`
    /// admits pull requests changing only `tickets/` and `builds/` without the owner's Approve.
    WorkBranch {
        branch: String,
        linked: bool,
        records: Option<RecordsMerge>,
        release_branches: Vec<String>,
    },
    /// The work branch could not be resolved. Approval is refused with this error.
    Unresolved(String),
}

impl Rules {
    /// Resolve from the committed link, else from `Repository::branches`, so the
    /// owner's local registration counts. Never fetches.
    #[must_use]
    pub fn resolve(root: &Path) -> Self {
        if let Some(link) = Repository::code_link(root) {
            return Self::from_link(link);
        }
        match Repository::branches(root) {
            Ok(branches) if branches.work_branch == branches.default_branch => {
                Self::OpenConfigured {
                    branch: branches.default_branch,
                    records: branches.records_merge,
                    release_branches: branches.policy.release_branches,
                }
            }
            Ok(branches) => Self::WorkBranch {
                branch: branches.work_branch,
                linked: false,
                records: branches.records_merge,
                release_branches: branches.policy.release_branches,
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
            records: None,
            release_branches: Vec::new(),
        }
    }

    pub(crate) fn from_link(link: CodeLink) -> Self {
        match link.branch_policy {
            Ok(policy) => Self::WorkBranch {
                branch: link.branch,
                linked: true,
                records: None,
                release_branches: policy.release_branches,
            },
            Err(error) => Self::Unresolved(error),
        }
    }

    #[must_use]
    pub fn is_release_target(&self, base: &str) -> bool {
        match self {
            Self::OpenConfigured {
                release_branches, ..
            }
            | Self::WorkBranch {
                release_branches, ..
            } => release_branches.iter().any(|name| name == base),
            Self::Open | Self::Unresolved(_) => false,
        }
    }

    #[must_use]
    pub const fn is_linked(&self) -> bool {
        matches!(self, Self::WorkBranch { linked: true, .. })
    }

    #[must_use]
    pub fn work_branch(&self) -> Option<&str> {
        match self {
            Self::WorkBranch { branch, .. } => Some(branch),
            Self::Open | Self::OpenConfigured { .. } | Self::Unresolved(_) => None,
        }
    }

    /// The work branch and policy when records-only merges are on. Never for linked
    /// projects or an unresolved checkout.
    #[must_use]
    pub fn records_merge(&self) -> Option<(&str, &RecordsMerge)> {
        match self {
            Self::WorkBranch {
                branch,
                linked: false,
                records: Some(records),
                ..
            }
            | Self::OpenConfigured {
                branch,
                records: Some(records),
                ..
            } => Some((branch, records)),
            Self::Open
            | Self::OpenConfigured { .. }
            | Self::WorkBranch { .. }
            | Self::Unresolved(_) => None,
        }
    }

    #[must_use]
    pub fn error(&self) -> Option<&str> {
        match self {
            Self::Unresolved(error) => Some(error),
            Self::Open | Self::OpenConfigured { .. } | Self::WorkBranch { .. } => None,
        }
    }

    /// Only the work branch is a permitted target. Unresolved permits none.
    #[must_use]
    pub fn allows_target(&self, base_ref_name: &str) -> bool {
        match self {
            Self::Open | Self::OpenConfigured { .. } => true,
            Self::WorkBranch { branch, .. } => branch == base_ref_name,
            Self::Unresolved(_) => false,
        }
    }
}
