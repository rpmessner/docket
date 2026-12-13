use crate::pulls::Sources;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::pulls) struct Pull {
    pub(in crate::pulls) number: u64,
    pub(in crate::pulls) title: String,
    pub(in crate::pulls) url: String,
    pub(in crate::pulls) head_ref_name: String,
    #[serde(skip)]
    pub(in crate::pulls) sources: std::sync::Arc<Sources>,
    #[serde(skip)]
    pub(in crate::pulls) body: std::sync::Arc<str>,
    pub(super) created_at: String,
    pub(in crate::pulls) is_draft: bool,
    mergeable: String,
    status_check_rollup: Option<Vec<Check>>,
}
#[derive(Clone, Deserialize)]
struct Check {
    state: Option<String>,
    status: Option<String>,
    conclusion: Option<String>,
}
impl Pull {
    pub(in crate::pulls) fn age(&self) -> Option<i32> {
        docket_core::ages::days_ago(
            &docket_core::status::today(),
            self.created_at.split_once('T')?.0,
        )
        .map(|d| d.max(0))
    }
    // Only rows without a blocker get a primary Approve button.
    pub(in crate::pulls) fn status(&self) -> (&'static str, Option<&'static str>) {
        if self.mergeable == "CONFLICTING" {
            return ("Conflicts", Some("Resolve conflicts"));
        }
        let mut pending = false;
        for check in self.status_check_rollup.iter().flatten() {
            let result = if check.status.as_deref() == Some("COMPLETED") {
                check.conclusion.as_deref()
            } else {
                check.state.as_deref()
            };
            match result {
                Some("SUCCESS" | "NEUTRAL" | "SKIPPED") => (),
                Some(
                    "ERROR" | "FAILURE" | "TIMED_OUT" | "CANCELLED" | "ACTION_REQUIRED"
                    | "STARTUP_FAILURE" | "STALE",
                ) => return ("Failing", Some("Checks failed")),
                _ => pending = true,
            }
        }
        if pending {
            ("Pending", Some("Waiting for checks"))
        } else if self.is_draft {
            ("Draft", Some("Not ready for review"))
        } else if self.mergeable != "MERGEABLE" {
            ("Pending", Some("GitHub is checking"))
        } else {
            ("Mergeable", None)
        }
    }
}
