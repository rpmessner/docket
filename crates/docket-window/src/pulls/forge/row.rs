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
    pub(in crate::pulls) base_ref_name: String,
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
    #[serde(default, deserialize_with = "collision_origin")]
    is_cross_repository: Option<bool>,
    mergeable: String,
    status_check_rollup: Option<Vec<Check>>,
}
#[derive(Clone, Deserialize)]
pub(in crate::pulls) struct Check {
    #[serde(skip)]
    pub(in crate::pulls) advisory: bool,
    #[serde(flatten)]
    run: docket_core::remote::PullCheck,
}
impl Check {
    pub(in crate::pulls) fn label(&self) -> &str {
        self.run
            .name
            .as_deref()
            .or(self.run.context.as_deref())
            .unwrap_or("unnamed check")
    }
    pub(in crate::pulls) fn link(&self) -> Option<&str> {
        self.run
            .details_url
            .as_deref()
            .or(self.run.target_url.as_deref())
    }
    pub(in crate::pulls) fn failure(&self) -> Option<&str> {
        self.run.failure()
    }
}
// Accept or discard collision-only metadata without changing the displayed row.
fn collision_origin<'de, D: serde::Deserializer<'de>>(value: D) -> Result<Option<bool>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Origin {
        Flag(bool),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Origin::deserialize(value)? {
        Origin::Flag(cross) => Some(cross),
        Origin::Other(_) => None,
    })
}

impl Pull {
    pub(in crate::pulls) fn collision_pin(&self) -> Option<docket_core::slots::collision::PullPin> {
        Some(docket_core::slots::collision::PullPin {
            url: self.url.clone(),
            number: self.number,
            head_ref_name: self.head_ref_name.clone(),
            head_ref_oid: self.head_ref_oid.clone(),
            base_ref_name: self.base_ref_name.clone(),
            base_ref_oid: self.base_ref_oid.clone(),
            cross_repo: self.is_cross_repository?,
        })
    }

    pub(in crate::pulls) fn is_sent_back_at_head(&self) -> bool {
        self.sent_back
            .as_ref()
            .is_some_and(|r| r.pull == self.url && r.head == self.head_ref_oid)
    }
    pub(super) fn classify(&mut self, names: &std::collections::BTreeSet<String>) {
        for check in self.status_check_rollup.iter_mut().flatten() {
            check.advisory = check
                .run
                .name
                .as_ref()
                .or(check.run.context.as_ref())
                .is_some_and(|name| !name.is_empty() && names.contains(name));
        }
    }
    pub(in crate::pulls) fn issues(&self) -> impl Iterator<Item = &Check> {
        self.status_check_rollup
            .iter()
            .flatten()
            .filter(|c| !matches!(c.run.result(), Some("SUCCESS" | "NEUTRAL" | "SKIPPED")))
    }
    pub(in crate::pulls) fn request_fix(&self) -> Record {
        let checks = self
            .issues()
            .filter(|c| !c.advisory)
            .filter_map(|c| {
                Some(sent_back::Check {
                    conclusion: c.failure()?.to_owned(),
                    name: c.label().to_owned(),
                    link: c.link().map(str::to_owned),
                })
            })
            .collect();
        Record {
            pull: self.url.clone(),
            head: self.head_ref_oid.clone(),
            at: jiff::Timestamp::now().to_string(),
            conflicts_with: (self.mergeable == "CONFLICTING").then(|| self.base_ref_name.clone()),
            checks,
            design_gaps: self
                .review
                .gaps
                .iter()
                .map(ToString::to_string)
                .chain(self.evidence.reasons())
                .collect(),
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
        for check in self.issues().filter(|c| !c.advisory) {
            if check.failure().is_some() {
                return (State::Failing, Some("Checks failed"));
            }
            pending = true;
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
