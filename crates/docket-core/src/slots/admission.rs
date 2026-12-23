//! The input pin written with an enforced slot grant. Its identity is also
//! the single launch identity if redeemed. It is local to this wait journal.
use super::collision::{CollisionObservation, Footprint, Target};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct AdmissionGrant {
    pub id: usize,
    pub target: Target,
    pub tip: String,
    pub roster_at: Timestamp,
    pub footprint: Footprint,
    intent: Footprint,
}

impl AdmissionGrant {
    pub(super) fn checked(
        id: usize,
        score: &CollisionObservation,
        intent: Footprint,
    ) -> Option<Self> {
        if !score.verdict.permits_start() {
            return None;
        }
        Some(Self {
            id,
            target: score.target.clone()?,
            tip: score.tip.clone()?,
            roster_at: score.roster_at?,
            footprint: score.footprint.clone(),
            intent: intent.without_records(),
        })
    }

    /// A newer tip or roster may pass the same check; a scope or target change
    /// needs a new grant, even if the new scope would also be safe to start.
    pub(super) fn recheck(&self, score: &CollisionObservation, intent: Footprint) -> Option<Self> {
        let checked = Self::checked(self.id, score, intent)?;
        (self.target == checked.target
            && self.intent.same_scope(&checked.intent)
            && self.footprint.same_scope(&checked.footprint))
        .then_some(checked)
    }
}
