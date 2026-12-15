use crate::pulls::{Sources, decision::State};
use docket_core::pull::sent_back::{self, Delivery, Record};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::pulls) struct Pull {
    pub(in crate::pulls) number: u64,
    pub(in crate::pulls) title: String,
    pub(in crate::pulls) url: String,
    pub(in crate::pulls) head_ref_name: String,
    pub(in crate::pulls) head_ref_oid: String,
    base_ref_name: String,
    #[serde(default)]
    pub(in crate::pulls) base_ref_oid: String,
    #[serde(skip)]
    pub(in crate::pulls) review: std::sync::Arc<docket_core::design_review::Review>,
    #[serde(skip)]
    pub(in crate::pulls) evidence: crate::pulls::design::Evidence,
    #[serde(skip)]
    pub(in crate::pulls) sent_back: Option<Record>,
    #[serde(skip)]
    pub(in crate::pulls) sources: std::sync::Arc<Sources>,
    #[serde(skip)]
    pub(in crate::pulls) body: std::sync::Arc<str>,
    #[serde(skip)]
    pub(in crate::pulls) screenshots: usize,
    pub(in crate::pulls) created_at: String,
    pub(in crate::pulls) is_draft: bool,
    mergeable: String,
    status_check_rollup: Option<Vec<Check>>,
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Check {
    name: Option<String>,
    context: Option<String>,
    details_url: Option<String>,
    target_url: Option<String>,
    state: Option<String>,
    status: Option<String>,
    conclusion: Option<String>,
}
impl Check {
    fn result(&self) -> Option<&str> {
        if self.status.as_deref() == Some("COMPLETED") {
            self.conclusion.as_deref()
        } else {
            self.state.as_deref()
        }
    }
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
impl Pull {
    pub(in crate::pulls) fn request_fix(&self) -> Record {
        let checks = self
            .status_check_rollup
            .iter()
            .flatten()
            .filter_map(|c| {
                Some(sent_back::Check {
                    conclusion: c.failure()?.to_owned(),
                    name: c
                        .name
                        .clone()
                        .or_else(|| c.context.clone())
                        .unwrap_or_else(|| "unnamed check".into()),
                    link: c.details_url.clone().or_else(|| c.target_url.clone()),
                })
            })
            .collect();
        Record {
            pull: self.url.clone(),
            head: self.head_ref_oid.clone(),
            at: jiff::Timestamp::now().to_string(),
            conflicts_with: (self.mergeable == "CONFLICTING").then(|| self.base_ref_name.clone()),
            checks,
            design_gaps: self.review.gaps.iter().map(ToString::to_string).collect(),
            delivery: Delivery::Unknown,
        }
    }
    pub(in crate::pulls) fn age(&self) -> Option<i32> {
        docket_core::ages::days_ago(
            &docket_core::status::today(),
            self.created_at.split_once('T')?.0,
        )
        .map(|d| d.max(0))
    }
    pub(in crate::pulls) fn status(&self) -> (State, Option<&'static str>) {
        if self.mergeable == "CONFLICTING" {
            return (State::Conflicts, Some("Resolve conflicts"));
        }
        let mut pending = false;
        for check in self.status_check_rollup.iter().flatten() {
            match check.result() {
                Some("SUCCESS" | "NEUTRAL" | "SKIPPED") => (),
                _ if check.failure().is_some() => return (State::Failing, Some("Checks failed")),
                _ => pending = true,
            }
        }
        if pending {
            (State::Pending, Some("Waiting for checks"))
        } else if self.is_draft {
            (State::Draft, Some("Not ready for review"))
        } else if self.mergeable != "MERGEABLE" {
            (State::Pending, Some("GitHub is checking"))
        } else {
            (State::Mergeable, None)
        }
    }
}
