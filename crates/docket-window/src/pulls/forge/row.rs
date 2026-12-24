use crate::pulls::{Sources, decision::State};
use docket_core::{
    design_review::Review,
    owner_ops::pull_listing::{PullMetadata, Readiness},
    pull::sent_back::{self, Delivery, Record},
};
use std::{
    ops::{Deref, DerefMut},
    sync::Arc,
};

#[derive(Clone)]
pub(in crate::pulls) struct Pull {
    pub(in crate::pulls) metadata: PullMetadata,
    pub(in crate::pulls) review: Arc<Review>,
    pub(in crate::pulls) evidence: crate::pulls::design::Evidence,
    pub(in crate::pulls) sent_back: Option<Record>,
    pub(in crate::pulls) sent_back_receipt: Option<sent_back::Receipt>,
    pub(in crate::pulls) carried_from: Option<String>,
    pub(in crate::pulls) explanation: docket_core::pull::receipt::RowExplanation,
    pub(in crate::pulls) merge_info: Option<super::merge_info::MergeInfo>,
    pub(in crate::pulls) sources: Arc<Sources>,
    pub(in crate::pulls) body: Arc<str>,
    pub(in crate::pulls) screenshots: usize,
    pub(in crate::pulls) picture_source: docket_core::evidence::Source,
    pub(in crate::pulls) is_cross_repository: Option<bool>,
    pub(in crate::pulls) collision_files: Option<docket_core::slots::collision::Footprint>,
}

impl Deref for Pull {
    type Target = PullMetadata;

    fn deref(&self) -> &Self::Target {
        &self.metadata
    }
}

impl DerefMut for Pull {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.metadata
    }
}

impl Pull {
    pub(in crate::pulls) fn current_merge_info(&self) -> Option<&super::merge_info::MergeInfo> {
        self.merge_info.as_ref().filter(|info| info.matches(self))
    }

    pub(in crate::pulls) fn open_blockers(&self) -> &[String] {
        match &self.explanation.open_blockers {
            Ok(blockers) => blockers,
            Err(_unavailable) => &[],
        }
    }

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
            conflicts_with: (self.readiness() == Readiness::Conflicts)
                .then(|| self.base_ref_name.clone()),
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

    pub(in crate::pulls) fn status(&self) -> (State, Option<&'static str>) {
        let readiness = self.readiness();
        let reason = match readiness {
            Readiness::Conflicts => Some("Resolve conflicts"),
            Readiness::Failing => Some("Checks failed"),
            Readiness::CheckingChecks => Some("Waiting for checks"),
            Readiness::Draft => Some("Not ready for review"),
            Readiness::CheckingMergeability => Some("GitHub is checking"),
            Readiness::Mergeable => None,
        };
        (readiness.decision(), reason)
    }
}
