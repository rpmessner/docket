//! Local v1 and paired remote v2 approval receipts. Never infer an approval from question history.
mod explanation;
mod store;
pub use super::merge_settings::SettingsAllowed;
use super::{
    pull_identity,
    signed::{
        ApprovalJournal, Direction, JournalBinding, KeyProvider, SignedApproveRequest, TrustLock,
        TrustStore,
        crypto::{DOMAIN_APPROVE_RECEIPT, canonical_json, valid_peer_name, verify_signature},
    },
    valid_head,
};
pub use explanation::{ChangeCheck, MergeEvaluation, ProjectType, Requirement, TypedPolicy};
use serde::{Deserialize, Serialize};
pub(crate) use store::skills_checkout;
pub use store::{
    Allowed, PairedPublish, PullChanges, PullHead, RowExplanation, Store, post_merge_required,
    review_routing, ticket_rule_answer,
};

/// Pre-pull build review routing.
#[derive(Debug, Default, Serialize)]
pub struct ReviewRouting {
    pub project_type: Option<String>,
    pub needs_review: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    OwnerApproved,
    /// docket-0my: every changed path is under `tickets/` or `builds/`, into the work branch, required
    /// checks pass and the project turned records merges on. No owner approval.
    RecordsOnly,
    /// docket-p9m.8: the owner approved an earlier head and every commit since is a clean tip
    /// merge. Reported with `approved_head`.
    ApprovalCarried,
    /// The project's type accepts the gate and clean review at this head.
    TypePersonal,
    /// The project's type accepts the build and tests at this head, without review.
    TypePrototyping,
    /// docket-n0r.3: the project follows its settings and they allow this merge at this head
    /// without the owner. Reported with `why`.
    SettingsAllowed,
    /// docket-p9m.10: approved, but the ticket the head branch names waits on an open ticket.
    /// Reported with `blockers`; never approved.
    Blocked,
    /// docket-n0r.14: review was skipped as not risky, but at this pull request docket's rules
    /// say review applies. No approval overrides it; never approved.
    ReviewSkipped,
    /// The target branch is managed outside Docket.
    ReleaseBranch,
    Missing,
    Malformed,
    UnsupportedVersion,
    WrongPull,
    WrongTarget,
    Unrecorded,
    WorkBranchUnresolved,
    ChecksMissing,
    ChecksPending,
    ChecksFailed,
    BaseBehind,
    NotOwner,
    NotWindow,
    Stale,
    Ambiguous,
    Unavailable,
    Closed,
    Unconfigured,
}

/// Why an open pull request may not merge (`Store::merge_verdict`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Every refusal but an open blocker.
    Verdict(Verdict),
    /// docket-p9m.10: the ticket the head branch names waits on these open tickets, as its
    /// `blocked_by` lists them. Never empty.
    Blocked(Vec<String>),
}

impl Refused {
    /// The reported reason: `Verdict::Blocked` for open blockers.
    #[must_use]
    pub const fn reason(&self) -> Verdict {
        match self {
            Self::Verdict(verdict) => *verdict,
            Self::Blocked(_) => Verdict::Blocked,
        }
    }
}

impl From<Verdict> for Refused {
    fn from(verdict: Verdict) -> Self {
        Self::Verdict(verdict)
    }
}

/// One GitHub `statusCheckRollup` entry (`CheckRun` or `StatusContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct CheckRollup {
    /// `CheckRun` name.
    #[serde(default)]
    pub name: Option<String>,
    /// `StatusContext` context.
    #[serde(default)]
    pub context: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub conclusion: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
}

/// Aggregate result of a pull request's GitHub checks at its current head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckStatus {
    Passed,
    Missing,
    Pending,
    Failed,
}

/// Freshness of a pull request's head relative to the latest `origin` work branch tip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseFreshness {
    ContainsLatest,
    Behind,
    Unavailable,
}

/// Live merge-time check and work-branch freshness inputs for linked repositories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveCheck {
    pub checks: CheckStatus,
    pub base: BaseFreshness,
}

impl LiveCheck {
    pub const PASSING: Self = Self {
        checks: CheckStatus::Passed,
        base: BaseFreshness::ContainsLatest,
    };
}

/// Classify a pull request's `statusCheckRollup` entries strictly: non-empty and all `SUCCESS`.
#[must_use]
pub fn evaluate_checks(checks: &[CheckRollup]) -> CheckStatus {
    if checks.is_empty() {
        return CheckStatus::Missing;
    }
    let mut pending = false;
    for check in checks {
        if let Some(status) = check.status.as_deref() {
            if status != "COMPLETED" {
                pending = true;
                continue;
            }
            match check.conclusion.as_deref() {
                Some("SUCCESS") => {}
                None | Some("") => pending = true,
                Some(_) => return CheckStatus::Failed,
            }
        } else {
            match check.state.as_deref() {
                Some("SUCCESS") => {}
                None | Some("" | "PENDING" | "EXPECTED") => pending = true,
                Some(_) => return CheckStatus::Failed,
            }
        }
    }
    if pending {
        CheckStatus::Pending
    } else {
        CheckStatus::Passed
    }
}

/// Classify a live GitHub compare response between `<work_branch>` and `<head>`.
#[must_use]
pub fn evaluate_base_comparison(
    status: &str,
    behind_by: u64,
    base_sha: &str,
    merge_base_sha: &str,
) -> BaseFreshness {
    if !valid_head(base_sha) || !valid_head(merge_base_sha) {
        return BaseFreshness::Unavailable;
    }
    match status {
        "ahead" | "identical" if behind_by == 0 && merge_base_sha == base_sha => {
            BaseFreshness::ContainsLatest
        }
        "behind" | "diverged" if behind_by > 0 && merge_base_sha != base_sha => {
            BaseFreshness::Behind
        }
        _ => BaseFreshness::Unavailable,
    }
}

/// Verified provenance for a validated approval receipt (never exposes raw proof bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provenance {
    Local { at: jiff::Timestamp },
    Paired { window: String, at: jiff::Timestamp },
}

impl Provenance {
    #[must_use]
    pub fn at(&self) -> jiff::Timestamp {
        match self {
            Self::Local { at } | Self::Paired { at, .. } => *at,
        }
    }

    #[must_use]
    pub fn paired_window(&self) -> Option<&str> {
        match self {
            Self::Local { .. } => None,
            Self::Paired { window, .. } => Some(window.as_str()),
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u64,
    pull: String,
    head: String,
    by: String,
    source: String,
    at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReceiptV2 {
    pub version: u64,
    pub pull: String,
    pub head: String,
    pub by: String,
    pub source: String,
    pub at: String,
    pub window: String,
    pub proof: SignedApproveRequest,
    pub seal: String,
}

#[derive(Serialize)]
struct ReceiptV2SealBody<'a> {
    version: u64,
    pull: &'a str,
    head: &'a str,
    by: &'a str,
    source: &'a str,
    at: &'a str,
    window: &'a str,
    proof: &'a SignedApproveRequest,
}

impl ReceiptV2 {
    /// Construct and seal a strict remote v2 receipt on the recording machine.
    ///
    /// # Errors
    /// Fails if canonicalization or sealing fails.
    pub(crate) fn seal(
        pull: String,
        head: String,
        at: jiff::Timestamp,
        window: String,
        proof: SignedApproveRequest,
        key_handle: &str,
        provider: &dyn KeyProvider,
    ) -> std::io::Result<Self> {
        let at_str = at.to_string();
        let body = ReceiptV2SealBody {
            version: 2,
            pull: &pull,
            head: &head,
            by: "owner",
            source: "paired_window",
            at: &at_str,
            window: &window,
            proof: &proof,
        };
        let canonical = canonical_json(&body)?;
        let seal = provider.sign(key_handle, DOMAIN_APPROVE_RECEIPT, &canonical)?;
        Ok(Self {
            version: 2,
            pull,
            head,
            by: "owner".into(),
            source: "paired_window".into(),
            at: at_str,
            window,
            proof,
            seal,
        })
    }
}

#[derive(Deserialize)]
struct VersionHeader {
    version: u64,
}

/// Check one local v1 record against a canonical pull and its live open head.
/// Stateless callers without a protected trust store reject v2 receipts.
#[must_use]
pub fn validate(url: &str, live: Option<&str>, bytes: &[u8]) -> Verdict {
    let Some(head) = live.filter(|s| valid_head(s)) else {
        return Verdict::Unavailable;
    };
    decode_v1(url, head, bytes).map_or_else(|why| why, |_| Verdict::OwnerApproved)
}

#[derive(Clone, Copy)]
pub(super) enum TrustSource<'a> {
    Unlocked(&'a TrustStore),
    Locked(&'a TrustLock<'a>),
}

impl TrustSource<'_> {
    fn find_historical(
        self,
        transcript_id: &str,
        epoch: u64,
    ) -> std::io::Result<Option<super::signed::PairingRecord>> {
        match self {
            Self::Unlocked(store) => store.find_historical(transcript_id, epoch),
            Self::Locked(lock) => lock.find_historical(transcript_id, epoch),
        }
    }
}

/// Check one v1 or v2 record against a canonical pull, its live open head, and
/// the recording machine's protected trust store and approval journal.
#[must_use]
pub fn validate_with_trust(
    url: &str,
    live: Option<&str>,
    bytes: &[u8],
    trust: &TrustStore,
    journal: &ApprovalJournal,
) -> Verdict {
    let Some(head) = live.filter(|s| valid_head(s)) else {
        return Verdict::Unavailable;
    };
    decode_with_trust(
        url,
        head,
        bytes,
        Some((TrustSource::Unlocked(trust), journal)),
    )
    .map_or_else(|why| why, |_| Verdict::OwnerApproved)
}

fn decode_v1(url: &str, head: &str, bytes: &[u8]) -> Result<jiff::Timestamp, Verdict> {
    // Serde also accepts positional arrays for structs. Only objects are receipts.
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Verdict::Malformed);
    }
    let record: Receipt = serde_json::from_slice(bytes).map_err(|_error| Verdict::Malformed)?;
    let at = record.at.parse::<jiff::Timestamp>();
    let refusals = [
        (record.version != 1, Verdict::UnsupportedVersion),
        (
            pull_identity(url).is_none() || record.pull != url,
            Verdict::WrongPull,
        ),
        (!valid_head(&record.head) || at.is_err(), Verdict::Malformed),
        (record.by != "owner", Verdict::NotOwner),
        (record.source != "window", Verdict::NotWindow),
        (record.head != head, Verdict::Stale),
    ];
    for (reject, why) in refusals {
        if reject {
            return Err(why);
        }
    }
    at.map_err(|_error| Verdict::Malformed)
}

pub(super) fn decode_with_trust(
    url: &str,
    head: &str,
    bytes: &[u8],
    trust: Option<(TrustSource<'_>, &ApprovalJournal)>,
) -> Result<Provenance, Verdict> {
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Verdict::Malformed);
    }
    let header: VersionHeader =
        serde_json::from_slice(bytes).map_err(|_error| Verdict::Malformed)?;
    match header.version {
        1 => decode_v1(url, head, bytes).map(|at| Provenance::Local { at }),
        2 => {
            let Some((trust_store, journal)) = trust else {
                return Err(Verdict::UnsupportedVersion);
            };
            decode_v2(url, head, bytes, trust_store, journal)
        }
        _ => Err(Verdict::UnsupportedVersion),
    }
}

fn decode_v2(
    url: &str,
    head: &str,
    bytes: &[u8],
    trust: TrustSource<'_>,
    journal: &ApprovalJournal,
) -> Result<Provenance, Verdict> {
    if bytes.len() > super::signed::protocol::MAX_SIGNED_PAYLOAD_BYTES {
        return Err(Verdict::Malformed);
    }
    let record: ReceiptV2 = serde_json::from_slice(bytes).map_err(|_error| Verdict::Malformed)?;
    let at = record
        .at
        .parse::<jiff::Timestamp>()
        .map_err(|_error| Verdict::Malformed)?;
    let refusals = [
        (record.version != 2, Verdict::UnsupportedVersion),
        (
            pull_identity(url).is_none() || record.pull != url,
            Verdict::WrongPull,
        ),
        (
            !valid_head(&record.head) || !valid_peer_name(&record.window),
            Verdict::Malformed,
        ),
        (record.by != "owner", Verdict::NotOwner),
        (record.source != "paired_window", Verdict::NotWindow),
        (record.head != head, Verdict::Stale),
        (
            record.proof.target != record.pull || record.proof.head != record.head,
            Verdict::WrongPull,
        ),
    ];
    for (reject, why) in refusals {
        if reject {
            return Err(why);
        }
    }

    let c = &record.proof.challenge.challenge;
    let pairing = trust
        .find_historical(&c.transcript_id, c.epoch)
        .map_err(|_error| Verdict::Unavailable)?
        .ok_or(Verdict::NotWindow)?;
    if pairing.local_role != Direction::Recording || pairing.approving_name != record.window {
        return Err(Verdict::NotWindow);
    }
    let (issued, expires) = record
        .proof
        .verify(&pairing)
        .map_err(|_error| Verdict::NotWindow)?;
    if at < issued || at > expires {
        return Err(Verdict::Malformed);
    }

    let seal_body = ReceiptV2SealBody {
        version: record.version,
        pull: &record.pull,
        head: &record.head,
        by: &record.by,
        source: &record.source,
        at: &record.at,
        window: &record.window,
        proof: &record.proof,
    };
    let canonical = canonical_json(&seal_body).map_err(|_error| Verdict::Malformed)?;
    verify_signature(
        &pairing.recording_key,
        DOMAIN_APPROVE_RECEIPT,
        &canonical,
        &record.seal,
    )
    .map_err(|_error| Verdict::NotWindow)?;

    let request_digest = record
        .proof
        .request_digest()
        .map_err(|_error| Verdict::Malformed)?;
    let bound = journal
        .has_committed_binding(JournalBinding {
            transcript_id: &c.transcript_id,
            epoch: c.epoch,
            id: &record.proof.id,
            request_digest: &request_digest,
            pull: &record.pull,
            head: &record.head,
            at: &record.at,
        })
        .map_err(|_error| Verdict::Unavailable)?;
    if !bound {
        return Err(Verdict::NotWindow);
    }

    Ok(Provenance::Paired {
        window: record.window,
        at,
    })
}
