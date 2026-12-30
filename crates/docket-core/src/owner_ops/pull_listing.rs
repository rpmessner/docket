//! The open-pull inputs used both for the listing and for the locked approval recheck.
use crate::{ages, forge, status};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullMetadata {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub head_ref_name: String,
    pub head_ref_oid: String,
    pub base_ref_name: String,
    #[serde(default)]
    pub base_ref_oid: String,
    pub created_at: String,
    pub is_draft: bool,
    mergeable: String,
    status_check_rollup: Option<Vec<Check>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullCheck {
    pub name: Option<String>,
    pub context: Option<String>,
    pub status: Option<String>,
    pub conclusion: Option<String>,
    #[serde(rename = "detailsUrl")]
    pub details_url: Option<String>,
    #[serde(rename = "targetUrl")]
    pub target_url: Option<String>,
    pub state: Option<String>,
}

impl PullCheck {
    #[must_use]
    fn result(&self) -> Option<&str> {
        // GitHub can publish a conclusion before the check status catches up.
        self.conclusion
            .as_deref()
            .filter(|value| !value.is_empty())
            .or(self.state.as_deref())
    }
    #[must_use]
    fn failure(&self) -> Option<&str> {
        self.result().filter(|v| {
            matches!(
                *v,
                "ERROR"
                    | "FAILURE"
                    | "TIMED_OUT"
                    | "CANCELLED"
                    | "ACTION_REQUIRED"
                    | "STARTUP_FAILURE"
                    | "STALE"
            )
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Check {
    #[serde(skip)]
    pub advisory: bool,
    #[serde(flatten)]
    run: PullCheck,
}

impl Check {
    #[must_use]
    pub fn label(&self) -> &str {
        self.run
            .name
            .as_deref()
            .or(self.run.context.as_deref())
            .unwrap_or("unnamed check")
    }

    #[must_use]
    pub fn link(&self) -> Option<&str> {
        self.run
            .details_url
            .as_deref()
            .or(self.run.target_url.as_deref())
    }

    #[must_use]
    pub fn failure(&self) -> Option<&str> {
        self.run.failure()
    }

    /// Whether this check has a final result that will not change by itself.
    #[must_use]
    pub fn finished(&self) -> bool {
        let text = |v: &Option<String>| v.as_deref().is_some_and(|v| !v.is_empty());
        let run = &self.run;
        if text(&run.conclusion) {
            return run.status.as_deref().is_none_or(|s| s == "COMPLETED");
        }
        run.state
            .as_deref()
            .is_some_and(|s| matches!(s, "SUCCESS" | "FAILURE" | "ERROR"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness {
    Conflicts,
    Failing,
    CheckingChecks,
    Draft,
    CheckingMergeability,
    Mergeable,
}

impl PullMetadata {
    /// Whether the check list was read (a cheap listing leaves it unread).
    #[must_use]
    pub fn has_checks(&self) -> bool {
        self.status_check_rollup.is_some()
    }

    pub fn set_checks(&mut self, checks: Option<Vec<Check>>) {
        self.status_check_rollup = checks;
    }

    pub fn classify(&mut self, names: &BTreeSet<String>) {
        for check in self.status_check_rollup.iter_mut().flatten() {
            check.advisory = check
                .run
                .name
                .as_ref()
                .or(check.run.context.as_ref())
                .is_some_and(|name| !name.is_empty() && names.contains(name));
        }
    }

    /// The full check list for the merge verdict, including successful checks.
    #[must_use]
    pub fn check_rollup(&self) -> Vec<crate::pull::receipt::CheckRollup> {
        self.status_check_rollup
            .iter()
            .flatten()
            .map(|check| {
                let run = &check.run;
                crate::pull::receipt::CheckRollup {
                    name: run.name.clone(),
                    context: run.context.clone(),
                    status: run.status.clone(),
                    conclusion: run.conclusion.clone(),
                    state: run.state.clone(),
                }
            })
            .collect()
    }

    pub fn issues(&self) -> impl Iterator<Item = &Check> {
        self.status_check_rollup
            .iter()
            .flatten()
            .filter(|c| !matches!(c.run.result(), Some("SUCCESS" | "NEUTRAL" | "SKIPPED")))
    }

    #[must_use]
    pub fn age(&self) -> Option<i32> {
        ages::days_ago(&status::today(), self.created_at.split_once('T')?.0).map(|d| d.max(0))
    }

    #[must_use]
    pub fn readiness(&self) -> Readiness {
        if self.mergeable == "CONFLICTING" {
            return Readiness::Conflicts;
        }
        let mut pending = false;
        for check in self.issues().filter(|c| !c.advisory) {
            if check.failure().is_some() {
                return Readiness::Failing;
            }
            pending = true;
        }
        if pending {
            Readiness::CheckingChecks
        } else if self.is_draft {
            Readiness::Draft
        } else if self.mergeable == "MERGEABLE" {
            Readiness::Mergeable
        } else {
            Readiness::CheckingMergeability
        }
    }

    #[must_use]
    pub fn same_review_refs(&self, other: &Self) -> bool {
        self.url == other.url
            && self.head_ref_oid == other.head_ref_oid
            && self.base_ref_oid == other.base_ref_oid
            && self.head_ref_name == other.head_ref_name
            && self.base_ref_name == other.base_ref_name
    }
}

#[derive(Debug, Deserialize)]
pub struct OpenPull {
    #[serde(flatten)]
    pub metadata: PullMetadata,
    /// Optional collision evidence, not part of approval metadata.
    #[serde(
        default,
        rename = "isCrossRepository",
        deserialize_with = "forge::optional_evidence"
    )]
    pub is_cross_repository: Option<bool>,
    pub body: String,
    #[serde(default)]
    pub files: Vec<ChangedPath>,
    #[serde(default, deserialize_with = "forge::optional_evidence")]
    pub changed_files: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedPath {
    pub path: String,
    pub change_type: String,
}

/// # Errors
/// Refuses malformed listings, divergent identities and duplicate numbers.
pub fn parse_open_pulls(bytes: &[u8]) -> Result<Vec<OpenPull>, &'static str> {
    const INVALID: &str = "Invalid gh response";
    let mut rows: Vec<OpenPull> = serde_json::from_slice(bytes).map_err(|_error| INVALID)?;
    let mut seen = BTreeSet::new();
    if rows.iter().any(|row| {
        let p = &row.metadata;
        forge::pull_identity(&p.url).is_none_or(|(_, n)| n != p.number)
            || !seen.insert(p.number)
            || p.age().is_none()
    }) {
        return Err(INVALID);
    }
    rows.sort_by(|a, b| a.metadata.created_at.cmp(&b.metadata.created_at));
    Ok(rows)
}
