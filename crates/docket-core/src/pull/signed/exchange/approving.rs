use super::{
    super::{
        DeploymentGate, Direction, PairTranscript, PairingRecord, RevocationNotice, TrustStore,
        crypto::{
            DOMAIN_PAIR_CONFIRM, DOMAIN_PAIR_POSSESS, canonical_json, random_nonce_256,
            valid_nonce_256, verify_signature,
        },
        exchange_wire::{
            AttemptId, Call, Cancelled, Commit, Decision, Greeting, Hello, Offer, Offered, Possess,
            ProofTarget, Refusal, Reply, Request, Reveal, Revealed, Revoke, Revoked, Stage, Status,
            VERSION, Verdict, decode, encode, unpack,
        },
        pair::build_record,
    },
    Comparison, DECISION_DOMAIN, Identity, Key, KeyProvider, Now, REVOKED_DOMAIN, WINDOW,
    comparison, decision_bytes, revoked_bytes, valid_projects,
};
use std::{io, sync::Arc, time::Instant};

/// Byte transport only. The production implementation pins the Herdr route identity.
pub trait Courier: Send + Sync {
    /// # Errors
    /// Fails when the remote process or its reply cannot be trusted as complete.
    fn send(&self, request: &[u8]) -> io::Result<Vec<u8>>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Comparing,
    PeerConfirmed,
    Paired { transcript_id: String, epoch: u64 },
    Cancelled,
    Expired,
    Unresolved,
}

pub struct Approver {
    identity: Identity,
    provider: Arc<dyn KeyProvider>,
    trust: TrustStore,
    store: String,
    courier: Arc<dyn Courier>,
    live: Option<Attempt>,
}

impl std::fmt::Debug for Approver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Approver")
            .field("active", &self.live.is_some())
            .finish_non_exhaustive()
    }
}

struct Attempt {
    transcript: PairTranscript,
    canonical: Vec<u8>,
    view: Comparison,
    key: Key,
    approving_possession: String,
    recording_possession: String,
    consent: Option<String>,
}

impl Approver {
    /// # Errors
    /// Requires a verified local deployment and protected identity.
    pub fn new(
        gate: &DeploymentGate,
        identity: Identity,
        provider: Arc<dyn KeyProvider>,
        trust: TrustStore,
        store: String,
        courier: Arc<dyn Courier>,
    ) -> io::Result<Self> {
        if !gate.is_enabled() || !identity.valid() || store.is_empty() || store.len() > 128 {
            return Err(Refusal::Unavailable.error());
        }
        Ok(Self {
            identity,
            provider,
            trust,
            store,
            courier,
            live: None,
        })
    }

    /// # Errors
    /// Refuses an overlapping attempt or invalid contributions and possession proof.
    pub fn begin(&mut self, mut projects: Vec<String>, now: Now) -> io::Result<Comparison> {
        projects.sort();
        if self.live.is_some() || !valid_projects(&projects) {
            return Err(Refusal::Invalid.error());
        }
        let greeting: Greeting = self.call(Call::Hello(Hello {}))?;
        if !valid_nonce_256(&greeting.session)
            || greeting.recording_endpoint_id == self.identity.endpoint_id
        {
            return Err(Refusal::Invalid.error());
        }
        let id = AttemptId {
            session: greeting.session.clone(),
            id: random_nonce_256()?,
        };
        let deadline = now
            .monotonic
            .checked_add(WINDOW)
            .ok_or_else(|| Refusal::Unavailable.error())?;
        match self.exchange(&greeting, &id, &projects, deadline) {
            Ok(live) => {
                let view = live.view.clone();
                self.live = Some(live);
                Ok(view)
            }
            Err(error) => {
                let _cancel = self.call::<Cancelled>(Call::Cancel(id));
                Err(error)
            }
        }
    }

    fn exchange(
        &self,
        greeting: &Greeting,
        id: &AttemptId,
        projects: &[String],
        deadline: Instant,
    ) -> io::Result<Attempt> {
        let (key, contribution) = Key::contribution(
            Arc::clone(&self.provider),
            Direction::Approving,
            &self.identity,
            self.store.clone(),
            projects.to_owned(),
        )?;
        let commitment = contribution.commitment()?;
        let offered: Offered = self.call(Call::Offer(Offer {
            session: id.session.clone(),
            id: id.id.clone(),
            projects: projects.to_owned(),
            approving_commitment: commitment.clone(),
        }))?;
        check_id(id, &offered.session, &offered.id)?;
        let revealed: Revealed = self.call(Call::Reveal(Reveal {
            session: id.session.clone(),
            id: id.id.clone(),
            approving_contribution: contribution.clone(),
        }))?;
        check_id(id, &revealed.session, &revealed.id)?;
        if revealed.recording_contribution.endpoint_id != greeting.recording_endpoint_id
            || revealed.recording_contribution.projects != projects
        {
            return Err(Refusal::ExchangeConflict.error());
        }
        let created = offered
            .created_at
            .parse()
            .map_err(|_timestamp| Refusal::Invalid.error())?;
        let transcript = PairTranscript::build(
            offered.epoch,
            contribution,
            &commitment,
            revealed.recording_contribution,
            &offered.recording_commitment,
            created,
        )?;
        let canonical = canonical_json(&transcript)?;
        verify_signature(
            &transcript.recording.public_key,
            DOMAIN_PAIR_POSSESS,
            &canonical,
            &revealed.recording_possession,
        )?;
        let target = ProofTarget {
            session: id.session.clone(),
            id: id.id.clone(),
            transcript_id: transcript.transcript_id()?,
        };
        let approving_possession = transcript.sign_possession(&*key.provider, &key.handle)?;
        let accepted: ProofTarget = self.call(Call::Possess(Possess {
            session: target.session.clone(),
            id: target.id.clone(),
            transcript_id: target.transcript_id.clone(),
            approving_possession: approving_possession.clone(),
        }))?;
        if accepted != target || Instant::now() >= deadline {
            return Err(Refusal::Expired.error());
        }
        let view = comparison(&transcript, target, deadline)?;
        Ok(Attempt {
            transcript,
            canonical,
            view,
            key,
            approving_possession,
            recording_possession: revealed.recording_possession,
            consent: None,
        })
    }

    /// Sign from an explicit approving window activation only. An uncertain send is
    /// resolved by status; it is never silently re-signed or resent.
    /// # Errors
    /// Refuses absent, mismatched or expired comparison and reports uncertain delivery.
    pub fn confirm(&mut self, target: &ProofTarget, now: Now) -> io::Result<Progress> {
        let live = self.current(target)?;
        if now.monotonic.max(Instant::now()) >= live.view.deadline {
            return Err(Refusal::Expired.error());
        }
        if live.consent.is_some() {
            return self.status(target, now);
        }
        let signature = live
            .transcript
            .sign_confirmation(&*live.key.provider, &live.key.handle)?;
        live.consent = Some(signature.clone());
        let call = Call::Commit(Commit {
            session: target.session.clone(),
            id: target.id.clone(),
            transcript_id: target.transcript_id.clone(),
            approving_confirmation: signature,
        });
        self.progress(target, call)
    }

    /// # Errors
    /// An uncertain reply does not resolve or discard an authorized attempt.
    pub fn status(&mut self, target: &ProofTarget, now: Now) -> io::Result<Progress> {
        let live = self.current(target)?;
        if now.monotonic >= live.view.deadline && live.consent.is_none() {
            self.cancel(target, now)?;
            return Ok(Progress::Expired);
        }
        if live
            .view
            .deadline
            .checked_add(WINDOW)
            .is_none_or(|end| now.monotonic >= end)
        {
            return self.clear(Progress::Unresolved);
        }
        self.progress(target, Call::Status(target.clone()))
    }

    /// # Errors
    /// If previously confirmed, lack of a reply cannot be reported as cancellation.
    pub fn cancel(&mut self, target: &ProofTarget, now: Now) -> io::Result<Progress> {
        let confirmed = self.current(target)?.consent.is_some();
        let id = AttemptId {
            session: target.session.clone(),
            id: target.id.clone(),
        };
        match self.call::<Cancelled>(Call::Cancel(id.clone())) {
            Ok(reply) => {
                check_id(&id, &reply.session, &reply.id)?;
                self.clear(Progress::Cancelled)
            }
            Err(_) if confirmed => self.status(target, now),
            Err(_) => self.clear(Progress::Cancelled),
        }
    }

    fn call<T: serde::de::DeserializeOwned>(&self, call: Call) -> io::Result<T> {
        call_peer(&self.store, &*self.courier, call)
    }

    fn current(&mut self, target: &ProofTarget) -> io::Result<&mut Attempt> {
        self.live
            .as_mut()
            .filter(|live| &live.view.target == target)
            .ok_or_else(|| Refusal::Inactive.error())
    }

    fn clear(&mut self, progress: Progress) -> io::Result<Progress> {
        if let Some(live) = &mut self.live {
            live.key.destroy()?;
        }
        self.live = None;
        Ok(progress)
    }

    fn progress(&mut self, target: &ProofTarget, call: Call) -> io::Result<Progress> {
        let request = Request {
            v: VERSION,
            store: self.store.clone(),
            call,
        };
        let bytes = self.courier.send(&encode(&request)?)?;
        let reply: Reply<Status> = decode(&bytes)?;
        if reply.v != VERSION
            || reply.store != request.store
            || reply.op != request.call.operation()
        {
            return Err(Refusal::Invalid.error());
        }
        let status = match reply.result {
            Verdict::Ok { body } => body,
            Verdict::Refused {
                code: Refusal::Expired,
            } => return self.clear(Progress::Expired),
            Verdict::Refused {
                code: Refusal::Cancelled | Refusal::Revoked,
            } => return self.clear(Progress::Cancelled),
            Verdict::Refused { code } => return Err(code.error()),
        };
        if status.id != target.id
            || status.session != target.session
            || status.transcript_id != target.transcript_id
        {
            return Err(Refusal::ExchangeConflict.error());
        }
        let live = self
            .live
            .as_mut()
            .ok_or_else(|| Refusal::Inactive.error())?;
        match (status.state, status.recording_confirmation, status.decision) {
            (Stage::Compare, None, None) => Ok(Progress::Comparing),
            (Stage::Confirmed, Some(recording), None) => {
                live.verify_confirmation(&recording)?;
                Ok(Progress::PeerConfirmed)
            }
            (Stage::Committed, Some(recording), Some(decision)) => {
                let record = live.record(target, recording, &decision)?;
                let epoch = record.epoch;
                self.trust.pin(record)?;
                live.key.keep();
                self.live = None;
                Ok(Progress::Paired {
                    transcript_id: target.transcript_id.clone(),
                    epoch,
                })
            }
            _ => Err(Refusal::Invalid.error()),
        }
    }
}

impl Attempt {
    fn verify_confirmation(&self, recording: &str) -> io::Result<()> {
        verify_signature(
            &self.transcript.recording.public_key,
            DOMAIN_PAIR_CONFIRM,
            &self.canonical,
            recording,
        )
    }

    fn record(
        &self,
        target: &ProofTarget,
        recording: String,
        decision: &Decision,
    ) -> io::Result<PairingRecord> {
        let approving = self
            .consent
            .as_ref()
            .ok_or_else(|| Refusal::Inactive.error())?;
        let at = decision
            .accepted_at
            .parse()
            .map_err(|_timestamp| Refusal::Invalid.error())?;
        self.transcript.verify_ceremony(
            &self.approving_possession,
            &self.recording_possession,
            approving,
            &recording,
            at,
        )?;
        verify_signature(
            &self.transcript.recording.public_key,
            DECISION_DOMAIN,
            &decision_bytes(&self.transcript, target, &decision.accepted_at)?,
            &decision.signature,
        )?;
        build_record(
            &self.transcript,
            Direction::Approving,
            &self.key.handle,
            approving.clone(),
            recording,
        )
    }
}

fn call_peer<T: serde::de::DeserializeOwned>(
    store: &str,
    courier: &dyn Courier,
    call: Call,
) -> io::Result<T> {
    let request = Request {
        v: VERSION,
        store: store.into(),
        call,
    };
    let reply = courier.send(&encode(&request)?)?;
    unpack(&request, &reply)
}

fn check_id(id: &AttemptId, session: &str, actual: &str) -> io::Result<()> {
    if id.session != session || id.id != actual {
        return Err(Refusal::ExchangeConflict.error());
    }
    Ok(())
}

/// Stop signing locally even if the far revocation acknowledgement is missing.
/// # Errors
/// Local storage or provider failures must not be shown as successful key removal.
pub fn unpair_approving(
    trust: &TrustStore,
    provider: &dyn KeyProvider,
    courier: &dyn Courier,
    transcript_id: &str,
    epoch: u64,
    now: Now,
) -> io::Result<bool> {
    let record = trust.stop_approving(transcript_id, epoch, now.utc)?;
    let acknowledged = revoke_peer(&record, provider, courier, now).is_ok();
    trust.revoke_approving(transcript_id, epoch, provider, acknowledged, now.utc)?;
    Ok(acknowledged)
}

fn revoke_peer(
    record: &PairingRecord,
    provider: &dyn KeyProvider,
    courier: &dyn Courier,
    now: Now,
) -> io::Result<()> {
    let notice = RevocationNotice::sign(record, provider, now.utc)?;
    let reply: Revoked = call_peer(
        &record.store,
        courier,
        Call::Revoke(Revoke {
            notice: notice.clone(),
        }),
    )?;
    if reply.transcript_id != record.transcript_id || reply.epoch != record.epoch {
        return Err(Refusal::ExchangeConflict.error());
    }
    verify_signature(
        &record.recording_key,
        REVOKED_DOMAIN,
        &revoked_bytes(&record.store, &notice)?,
        &reply.acknowledgement,
    )
}
