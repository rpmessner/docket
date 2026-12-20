//! Directed pairing across a courier that cannot grant local consent.
mod approving;
mod machine;
mod recording;
pub use approving::{Approver, Courier, Progress, unpair_approving};
pub use recording::Recorder;

use super::{
    Direction, KeyProvider, PairContribution, PairTranscript, Timestamp,
    crypto::{canonical_json, random_nonce_256, valid_peer_name},
    pair::{PAIR_CONFIRM_WINDOW_SECS, new_contribution},
};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    io,
    sync::Arc,
    time::{Duration, Instant},
};

pub const WINDOW: Duration = Duration::from_secs(PAIR_CONFIRM_WINDOW_SECS.unsigned_abs());
const DECISION_DOMAIN: &str = "docket-pair-committed/1";
const REVOKED_DOMAIN: &str = "docket-pair-revoked/1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub endpoint_id: String,
}

impl Identity {
    fn valid(&self) -> bool {
        valid_peer_name(&self.name)
            && !self.endpoint_id.is_empty()
            && self.endpoint_id.len() <= 128
            && !self.endpoint_id.chars().any(char::is_control)
    }
}

/// Fresh authority resolved locally, never from the request's project strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub store: String,
    pub tracked: BTreeSet<String>,
}

impl Scope {
    fn allows(&self, projects: &[String]) -> bool {
        valid_projects(projects) && projects.iter().all(|key| self.tracked.contains(key))
    }
}

fn valid_projects(projects: &[String]) -> bool {
    !projects.is_empty()
        && projects.len() <= 32
        && projects
            .iter()
            .all(|key| !key.is_empty() && key.len() <= 128)
        && projects.windows(2).all(|p| p.first() < p.last())
}

#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub monotonic: Instant,
    pub utc: Timestamp,
}

impl Now {
    #[must_use]
    pub fn sample() -> Self {
        Self {
            monotonic: Instant::now(),
            utc: Timestamp::now(),
        }
    }
}

/// What a local window may show after both possession proofs have been checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    pub target: super::exchange_wire::ProofTarget,
    pub approving: String,
    pub recording: String,
    pub projects: Vec<String>,
    pub code: String,
    pub deadline: Instant,
}

fn comparison(
    transcript: &PairTranscript,
    target: super::exchange_wire::ProofTarget,
    deadline: Instant,
) -> io::Result<Comparison> {
    Ok(Comparison {
        target,
        approving: transcript.approving.name.clone(),
        recording: transcript.recording.name.clone(),
        projects: transcript.recording.projects.clone(),
        code: transcript.fingerprint()?,
        deadline,
    })
}

struct Key {
    provider: Arc<dyn KeyProvider>,
    handle: String,
    provisional: bool,
}

impl Key {
    fn contribution(
        provider: Arc<dyn KeyProvider>,
        role: Direction,
        identity: &Identity,
        store: String,
        projects: Vec<String>,
    ) -> io::Result<(Self, PairContribution)> {
        let key = Self {
            provider,
            handle: random_nonce_256()?,
            provisional: true,
        };
        let contribution = new_contribution(
            role,
            &identity.name,
            &identity.endpoint_id,
            &key.handle,
            store,
            projects,
            &*key.provider,
        )?;
        Ok((key, contribution))
    }

    fn keep(&mut self) {
        self.provisional = false;
    }

    fn destroy(&mut self) -> io::Result<()> {
        if self.provisional {
            self.provider.destroy(&self.handle)?;
            self.provisional = false;
        }
        Ok(())
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        let _failure = self.destroy();
    }
}

#[derive(Serialize)]
struct DecisionBody<'a> {
    v: u8,
    store: &'a str,
    session: &'a str,
    id: &'a str,
    transcript_id: &'a str,
    epoch: u64,
    accepted_at: &'a str,
}

fn decision_bytes(
    transcript: &PairTranscript,
    target: &super::exchange_wire::ProofTarget,
    accepted_at: &str,
) -> io::Result<Vec<u8>> {
    canonical_json(&DecisionBody {
        v: super::exchange_wire::VERSION,
        store: &transcript.recording.store,
        session: &target.session,
        id: &target.id,
        transcript_id: &target.transcript_id,
        epoch: transcript.epoch,
        accepted_at,
    })
}

#[derive(Serialize)]
struct RevokedBody<'a> {
    v: u8,
    store: &'a str,
    transcript_id: &'a str,
    epoch: u64,
    notice_digest: &'a str,
}

fn revoked_bytes(store: &str, notice: &super::RevocationNotice) -> io::Result<Vec<u8>> {
    let digest = super::crypto::sha256_hex(&canonical_json(notice)?);
    canonical_json(&RevokedBody {
        v: super::exchange_wire::VERSION,
        store,
        transcript_id: &notice.transcript_id,
        epoch: notice.epoch,
        notice_digest: &digest,
    })
}

#[cfg(test)]
mod tests;
