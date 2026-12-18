//! Approving-window signed far approval state and Destination card model (`docket-vbl`).
//!
//! Driven strictly by `docket_core::pull::signed::approval_machine`. Production defaults
//! to `DeploymentGate::production_fail_closed()` (Setup state) until Rule 1 platform
//! confinement and non-exportable hardware key providers are verified on both hosts.
use super::Identity;
use docket_core::{
    pull::signed::{
        DeploymentGate, Direction, PairingRecord, PullLifecycle,
        approval_machine::{self, Effect, Event, State},
    },
    remote::{Kind, Overview, Project, Pull},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct PullKey {
    pub machine: Identity,
    pub project: String,
    pub url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RefusalKind {
    Stale,
    Expired,
    Unpaired,
}

#[derive(Clone, Debug)]
pub(super) struct Attempt {
    pub state: State,
    pub frozen_head: String,
    pub frozen_version: String,
    pub action_id: Option<String>,
    pub refusal: Option<RefusalKind>,
    pub receipt_from: Option<String>,
    pub receipt_at: Option<String>,
}

impl Attempt {
    fn setup(head: String) -> Self {
        Self {
            state: State::Setup,
            frozen_head: head,
            frozen_version: String::new(),
            action_id: None,
            refusal: None,
            receipt_from: None,
            receipt_at: None,
        }
    }
}

/// Resolved Destination card state for rendering one far pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CardFace {
    Setup,
    Ready,
    Busy,
    Unknown,
    Stale,
    Expired,
    Unpaired,
    Receipt {
        from: Option<String>,
        at: Option<String>,
    },
}

/// Memory-only state for signed far approvals in the approving window.
/// Never persists retryable signed requests or raw proof bytes.
#[derive(Clone, Default)]
pub(super) struct SignedApprovals {
    pub gate: DeploymentGate,
    pub pairings: BTreeMap<(Identity, String), PairingRecord>,
    pub attempts: BTreeMap<PullKey, Attempt>,
}

impl SignedApprovals {
    /// Whether any signed far approval attempt is currently in flight (`Busy`).
    pub(super) fn has_pending(&self) -> bool {
        self.attempts.values().any(|a| a.state == State::Busy)
    }

    /// Compute the active verified pairing and review version if this pull is eligible
    /// for one-click signed approval from this approving window.
    pub(super) fn eligible_review(
        &self,
        machine: &Identity,
        machine_name: &str,
        data: &Overview,
        project: &Project,
        pull: &Pull,
    ) -> Option<String> {
        if !self.gate.is_enabled()
            || data.signed_approval_version != Some(1)
            || project.kind != Kind::Repos
            || pull.approval() != Some(false)
            || pull.draft
            || pull.details.mergeable.as_deref() != Some("MERGEABLE")
            || pull
                .details
                .checks
                .iter()
                .flatten()
                .any(|c| c.failure().is_some())
        {
            return None;
        }
        let pair = self.pairings.get(&(machine.clone(), data.store.clone()))?;
        if !pair.is_active()
            || pair.local_role != Direction::Approving
            || pair.recording_name != machine_name
            || pair.store != data.store
            || (!pair.allows_project(&project.name) && !pair.allows_project(&project.key))
        {
            return None;
        }
        let review = pull.details.signed_review.as_ref()?;
        if review.verify(pair).is_err() {
            return None;
        }
        let s = &review.snapshot;
        if s.target != pull.url
            || s.head != pull.oid
            || s.title != pull.title
            || s.body != pull.body
            || s.lifecycle != PullLifecycle::Open
            || s.conflicts
            || s.approved
        {
            return None;
        }
        Some(review.review_version.clone())
    }

    /// Reconcile in-memory attempt states against a newly installed snapshot.
    pub(super) fn observe(
        &mut self,
        machine: &Identity,
        machine_name: &str,
        connected: bool,
        data: &Overview,
    ) {
        for project in &data.projects {
            for pull in project.sections.pulls.rows.iter().flatten() {
                let key = PullKey {
                    machine: machine.clone(),
                    project: project.key.clone(),
                    url: pull.url.clone(),
                };
                if pull.approval() == Some(true) {
                    self.attempts.remove(&key);
                    continue;
                }
                let eligible = connected
                    .then(|| self.eligible_review(machine, machine_name, data, project, pull))
                    .flatten();
                let entry = self
                    .attempts
                    .entry(key)
                    .or_insert_with(|| Attempt::setup(pull.oid.clone()));
                if entry.frozen_head != pull.oid
                    && let Ok(next) = approval_machine::step(entry.state, Event::NewHead)
                {
                    entry.state = next.to;
                    entry.frozen_head.clone_from(&pull.oid);
                    entry.frozen_version.clear();
                    entry.action_id = None;
                    entry.refusal = None;
                }
                match entry.state {
                    State::Setup => {
                        if let Some(version) = eligible
                            && let Ok(next) = approval_machine::step(entry.state, Event::TrustReady)
                        {
                            entry.state = next.to;
                            entry.frozen_head.clone_from(&pull.oid);
                            entry.frozen_version = version;
                            entry.refusal = None;
                        }
                    }
                    State::Ready => match eligible {
                        Some(version) => {
                            entry.frozen_head.clone_from(&pull.oid);
                            entry.frozen_version = version;
                        }
                        None => {
                            if let Ok(next) = approval_machine::step(entry.state, Event::TrustLost)
                            {
                                entry.state = next.to;
                                entry.frozen_version.clear();
                            }
                        }
                    },
                    State::Busy | State::Unknown | State::Receipt | State::Refused => {}
                }
            }
        }
    }

    /// Direct owner click activation on the Destination card's `Approve on <recording>` button.
    /// Freezes the reviewed identity and generates a fresh random action ID.
    /// Never callable from CLI, automation sockets, or background refresh.
    pub(super) fn activate(
        &mut self,
        machine: &Identity,
        machine_name: &str,
        data: &Overview,
        project: &Project,
        pull: &Pull,
    ) -> Option<String> {
        let review_version = self.eligible_review(machine, machine_name, data, project, pull)?;
        let key = PullKey {
            machine: machine.clone(),
            project: project.key.clone(),
            url: pull.url.clone(),
        };
        let entry = self
            .attempts
            .entry(key)
            .or_insert_with(|| Attempt::setup(pull.oid.clone()));
        if entry.state == State::Setup
            && let Ok(next) = approval_machine::step(entry.state, Event::TrustReady)
        {
            entry.state = next.to;
            entry.frozen_head.clone_from(&pull.oid);
            entry.frozen_version.clone_from(&review_version);
        }
        if entry.frozen_head != pull.oid || entry.frozen_version != review_version {
            return None;
        }
        let Ok(next) = approval_machine::step(entry.state, Event::OwnerActivate) else {
            return None;
        };
        if !next.effects.contains(&Effect::FreezeAndRequestChallenge) {
            return None;
        }
        let Ok(action_id) = docket_core::remote::random_id() else {
            return None;
        };
        entry.state = next.to;
        entry.action_id = Some(action_id.clone());
        entry.refusal = None;
        Some(action_id)
    }

    /// Mark an in-flight activation as `Unknown` on disconnect, and drop `Ready` back to `Setup`.
    pub(super) fn on_disconnect(&mut self, machine: &Identity) {
        for (key, entry) in &mut self.attempts {
            if &key.machine != machine {
                continue;
            }
            match entry.state {
                State::Busy => {
                    if let Ok(next) = approval_machine::step(entry.state, Event::ReplyLost) {
                        entry.state = next.to;
                    }
                }
                State::Ready => {
                    if let Ok(next) = approval_machine::step(entry.state, Event::TrustLost) {
                        entry.state = next.to;
                        entry.frozen_version.clear();
                    }
                }
                State::Setup | State::Unknown | State::Receipt | State::Refused => {}
            }
        }
    }

    /// Reconcile a signed approval receipt returned by the recording machine against
    /// any matching in-flight `Busy` or `Unknown` attempt.
    pub(super) fn reconcile_receipt(
        &mut self,
        machine: &Identity,
        store: &str,
        receipt: &docket_core::remote::Receipt,
    ) {
        use docket_core::remote::Outcome;
        if receipt.v != 1 || receipt.store != store {
            return;
        }
        let Some((key, _)) = self
            .attempts
            .iter()
            .find(|(k, a)| &k.machine == machine && a.action_id.as_deref() == Some(&receipt.id))
            .map(|(k, a)| (k.clone(), a.state))
        else {
            return;
        };
        let approving_name = self
            .pairings
            .get(&(machine.clone(), store.to_owned()))
            .map_or_default(|p| p.approving_name.clone());
        match &receipt.outcome {
            Outcome::Confirmed { at, .. } if !approving_name.is_empty() => {
                self.confirm_receipt(&key, approving_name, at.clone());
            }
            Outcome::Changed { .. } => {
                self.record_refusal(&key, RefusalKind::Stale);
            }
            Outcome::Refused { reason } => {
                let lower = reason.to_ascii_lowercase();
                let kind = if lower.contains("expired") {
                    RefusalKind::Expired
                } else if lower.contains("pair") || lower.contains("revok") {
                    RefusalKind::Unpaired
                } else {
                    RefusalKind::Stale
                };
                self.record_refusal(&key, kind);
            }
            Outcome::Pending
            | Outcome::Absent
            | Outcome::Duplicate { .. }
            | Outcome::Confirmed { .. } => {
                self.mark_reply_lost(&key);
            }
        }
    }

    /// Explicit refresh on a machine resets refused attempts back to `Setup` before re-checking.
    pub(super) fn refresh_machine(&mut self, machine: &Identity) {
        let keys: Vec<PullKey> = self
            .attempts
            .keys()
            .filter(|k| &k.machine == machine)
            .cloned()
            .collect();
        for key in keys {
            self.refresh_after_refusal(&key);
        }
    }

    /// Apply a verified receipt reply from the recording machine.
    pub(super) fn confirm_receipt(&mut self, key: &PullKey, approving_name: String, at: String) {
        if let Some(entry) = self.attempts.get_mut(key)
            && let Ok(next) = approval_machine::step(entry.state, Event::VerifiedReceipt)
        {
            entry.state = next.to;
            entry.refusal = None;
            entry.receipt_from = Some(approving_name);
            entry.receipt_at = Some(at);
        }
    }

    /// Apply a verified refusal from the recording machine (`Stale`, `Expired`, `Unpaired`).
    pub(super) fn record_refusal(&mut self, key: &PullKey, kind: RefusalKind) {
        if let Some(entry) = self.attempts.get_mut(key)
            && let Ok(next) = approval_machine::step(entry.state, Event::VerifiedRefusal)
        {
            entry.state = next.to;
            entry.refusal = Some(kind);
            entry.action_id = None;
        }
    }

    /// Mark an in-flight activation as `Unknown` when the reply is lost (lookup only, never resend).
    pub(super) fn mark_reply_lost(&mut self, key: &PullKey) {
        if let Some(entry) = self.attempts.get_mut(key)
            && let Ok(next) = approval_machine::step(entry.state, Event::ReplyLost)
        {
            entry.state = next.to;
        }
    }

    /// Explicit refresh after a refusal resets the card to `Setup` before re-evaluating eligibility.
    pub(super) fn refresh_after_refusal(&mut self, key: &PullKey) {
        if let Some(entry) = self.attempts.get_mut(key)
            && let Ok(next) = approval_machine::step(entry.state, Event::Refresh)
        {
            entry.state = next.to;
            if entry.state == State::Setup {
                entry.refusal = None;
                entry.action_id = None;
            }
        }
    }

    /// Resolve the Destination card display state for a pull row.
    pub(super) fn face(
        &self,
        machine: &Identity,
        machine_name: &str,
        connected: bool,
        data: &Overview,
        project: &Project,
        pull: &Pull,
    ) -> CardFace {
        let key = PullKey {
            machine: machine.clone(),
            project: project.key.clone(),
            url: pull.url.clone(),
        };
        if let Some(entry) = self.attempts.get(&key) {
            match entry.state {
                State::Busy => return CardFace::Busy,
                State::Unknown => return CardFace::Unknown,
                State::Refused => {
                    return match entry.refusal {
                        Some(RefusalKind::Expired) => CardFace::Expired,
                        Some(RefusalKind::Unpaired) => CardFace::Unpaired,
                        Some(RefusalKind::Stale) | None => CardFace::Stale,
                    };
                }
                State::Receipt => {
                    return CardFace::Receipt {
                        from: entry.receipt_from.clone(),
                        at: entry.receipt_at.clone(),
                    };
                }
                State::Setup | State::Ready => {}
            }
        }
        if pull.approval() == Some(true) {
            return CardFace::Receipt {
                from: pull.details.approved_from.clone(),
                at: pull.details.approved_at.clone(),
            };
        }
        if connected
            && self
                .eligible_review(machine, machine_name, data, project, pull)
                .is_some()
        {
            CardFace::Ready
        } else {
            CardFace::Setup
        }
    }
}

/// Format an RFC 3339 timestamp as `HH:MM UTC` for the Destination receipt line.
pub(super) fn format_utc_hhmm(at: Option<&str>) -> Option<String> {
    let Ok(ts) = at?.parse::<jiff::Timestamp>() else {
        return None;
    };
    Some(ts.strftime("%H:%M UTC").to_string())
}
