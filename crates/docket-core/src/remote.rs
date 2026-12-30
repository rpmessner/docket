//! Keys are opaque to the receiving window, never local paths.
mod actions;
mod coordinators;
mod home;
pub use home::*;
mod pulls;
mod revision;
mod tickets;
mod triage;
pub use actions::*;
pub use revision::{
    Effect as AgreementEffect, Event as AgreementEvent, State as AgreementState,
    step as agreement_step,
};
pub use revision::{PeerRevision, Updater, fresh_event, observe as observe_peer, read_updater};
pub use triage::{TriageCard, TriagePage, TriageSnapshot};
mod notify;
mod outcomes;
pub use coordinators::*;
pub use notify::{notifications, pickup};
pub use outcomes::{PullOutcome, outcomes, recent_merges};
pub use pulls::pulls;
pub use tickets::{Document, DocumentReply, DocumentRequest, TicketRow, tickets};
#[cfg(test)]
mod tests;
use crate::{Repository, graph, question::Question, steps::OwnerStep};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Overview {
    pub v: u32,
    pub ticket_version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_version: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triage_version: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed_approval_version: Option<u32>,
    /// Running revisions of the peer; absent from snapshots by older peers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<PeerRevision>,
    pub store: String,
    pub receipts: Vec<Receipt>,
    pub as_of: String,
    pub config: Config,
    pub reason: Option<String>,
    pub projects: Vec<Project>,
    pub global: Option<Coordinator>,
    /// Whether the peer accepts a separate ranked allocation read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocation_version: Option<u8>,
    pub next: (),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AllocationSnapshot {
    pub store: String,
    pub allocation: Option<crate::slots::reading::Allocation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Config {
    Ok,
    Missing,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Repos,
    Watch,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub key: String,
    pub name: String,
    pub kind: Kind,
    pub sections: Sections,
    pub coordinator: Option<Coordinator>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sections {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approvals: Option<Approvals>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tickets: Option<Section<TicketRow>>,
    pub questions: Section<Card>,
    pub steps: Section<OwnerStep>,
    pub step_versions: Option<std::collections::BTreeMap<String, String>>,
    pub go: Section<Work>,
    pub pulls: Section<Pull>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcomes: Option<Section<PullOutcome>>,
    pub outcome_notifications: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Approvals {
    pub pickup: Option<BTreeSet<String>>,
    pub notifications: Option<bool>,
    pub version: String,
    pub prefix: Option<String>,
    pub capacity: Option<crate::capacity::Capacity>,
    pub ready: BTreeSet<String>,
    pub proposals: std::collections::BTreeMap<String, BTreeSet<String>>,
    pub live: Option<BTreeSet<String>>,
    pub repo: Limit,
    pub global: Option<Limit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Limit {
    pub value: Option<u32>,
    pub version: String,
}

impl Limit {
    pub(crate) fn new(project: &str, value: Option<u32>) -> std::io::Result<Self> {
        Ok(Self {
            value,
            version: digest(&("limit", project, value))?,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Section<T> {
    pub as_of: String,
    pub rows: Option<Vec<T>>,
    pub error: Option<String>,
}

#[must_use]
pub fn now() -> String {
    jiff::Timestamp::now().to_string()
}

impl<T> Section<T> {
    #[must_use]
    pub fn new(data: Result<Vec<T>, &'static str>) -> Self {
        let (rows, error) = match data {
            Ok(rows) => (Some(rows), None),
            Err(reason) => (None, Some(reason.into())),
        };
        Self {
            as_of: now(),
            rows,
            error,
        }
    }
    #[must_use]
    pub fn valid(&self) -> bool {
        !self.as_of.is_empty()
            && matches!((&self.rows, &self.error), (Some(_), None) | (None, Some(_)))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Ledger {
    Owner(crate::stalled::ledger::Target),
    InHand(String, Option<String>),
    Waiting(String, String),
    Stuck(String),
}

pub fn ledger(
    repo: &Repository,
    evidence: &crate::stalled::Evidence<'_>,
    live: Option<&BTreeSet<String>>,
    rows: &mut [Work],
) {
    use crate::stalled::ledger::Row;
    let accounts = crate::stalled::account(repo, evidence);
    for row in rows.iter_mut().filter(|row| row.approved_by.is_some()) {
        let Some(ticket) = repo.get(&row.id) else {
            continue;
        };
        row.ledger = Some(
            match evidence.ledger_row(ticket, accounts.get(&row.id), live, false) {
                Row::Owner(target) => Ledger::Owner(target),
                Row::InHand(label, why) => Ledger::InHand(label.into(), why),
                Row::Waiting(root, why) => Ledger::Waiting(root, why),
                Row::Stuck(why) => Ledger::Stuck(why),
            },
        );
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Work {
    pub ledger: Option<Ledger>,
    ticket: Option<WorkTicket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_version: Option<String>,
    pub excluded: Option<usize>,
    pub id: String,
    pub title: String,
    pub priority: u8,
    pub approved_by: Option<String>,
    pub blocked_by: Vec<String>,
    pub progress: String,
    pub hold: Option<String>,
}

// Use the existing ticket codec for the proposal, not a second parser in the
// window. The grant source and build status are separate snapshot facts.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct WorkTicket(#[serde(with = "proposal")] crate::Ticket);
impl Work {
    #[must_use]
    pub fn ticket(&self) -> Option<&crate::Ticket> {
        self.ticket.as_ref().map(|t| &t.0)
    }
}
mod proposal {
    use serde::{Deserialize, Deserializer, Serializer};
    pub(super) fn serialize<S: Serializer>(
        ticket: &crate::Ticket,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.serialize_str(&crate::print(ticket).map_err(serde::ser::Error::custom)?)
    }
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<crate::Ticket, D::Error> {
        crate::parse(&String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// Identify the exact attachment list, without binding image reads to unrelated edits.
#[must_use]
pub fn work_image_version(ticket: &crate::Ticket) -> Option<String> {
    let pictures = crate::ticket_pictures::references(ticket);
    if pictures.is_empty() {
        return None;
    }
    let Ok(version) = digest(&("ticket-pictures", &ticket.id, pictures)) else {
        return None;
    };
    Some(version)
}

#[must_use]
pub fn work(repo: &Repository, roots: &[PathBuf], live: Option<&BTreeSet<String>>) -> Vec<Work> {
    let holds = repo.observed_holds(roots);
    repo.new_tickets()
        .into_iter()
        .chain(repo.waiting_go(live))
        .chain(repo.approved_work())
        .map(|t| Work {
            ledger: None,
            ticket: Some(WorkTicket(t.clone())),
            image_version: work_image_version(t),
            excluded: (t.ticket_type == crate::TicketType::Epic && repo.needs_decision(t))
                .then(|| repo.preview_new_epic(&t.id).1),
            id: t.id.clone(),
            title: t.title.clone(),
            priority: t.priority,
            approved_by: repo.go_approver(&t.id).map(str::to_owned),
            blocked_by: t.blocked_by.clone(),
            progress: format!("{:?}", graph::state(repo, t, live)),
            hold: if repo.unreadable_hold(&t.id) {
                Some(crate::pickup::HOLD_UNREADABLE.into())
            } else {
                holds.get(&t.id).map(|h| h.reason.clone())
            },
        })
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pull {
    pub number: u64,
    pub title: String,
    pub url: String,
    #[serde(rename = "isDraft")]
    pub draft: bool,
    #[serde(rename = "headRefName")]
    pub head: String,
    #[serde(rename = "baseRefName")]
    pub base: String,
    #[serde(rename = "headRefOid")]
    pub oid: String,
    pub body: String,
    pub approved: Option<bool>,
    #[serde(flatten)]
    pub details: PullDetails,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PullDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_ticket: Option<String>,
    #[serde(rename = "createdAt")]
    pub created: Option<String>,
    pub mergeable: Option<String>,
    #[serde(rename = "statusCheckRollup")]
    pub checks: Option<Vec<PullCheck>>,
    pub files: Option<Vec<PullFile>>,
    pub image_version: Option<String>,
    pub approval_version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed_review: Option<crate::pull::signed::SignedReview>,
    pub fix_version: Option<String>,
    pub sent_back: Option<crate::pull::sent_back::Record>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_back_receipt: Option<crate::pull::sent_back::Receipt>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PullCheck {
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PullFile {
    pub path: String,
    pub additions: u64,
    pub deletions: u64,
}

impl Pull {
    /// Older snapshots populated `approved` from legacy questions or watch files.
    #[must_use]
    pub fn approval(&self) -> Option<bool> {
        if self.details.approval_version == Some(1) {
            self.approved
        } else {
            None
        }
    }

    /// Bind an image lookup to the exact pull description reviewed in this snapshot.
    /// # Errors
    /// Returns an error if the version inputs cannot be serialized.
    pub fn image_version(&self) -> std::io::Result<String> {
        digest(&(&self.url, &self.oid, &self.body))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageRequest {
    pub v: u32,
    pub read: String,
    pub store: String,
    pub project: String,
    pub target: String,
    pub version: String,
    pub image: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImageReply {
    pub v: u32,
    pub store: String,
    pub as_of: String,
    pub next: (),
    pub detail: ImageDetail,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImageDetail {
    pub kind: String,
    pub text: (),
    pub bytes: Option<String>,
    pub error: Option<String>,
}
