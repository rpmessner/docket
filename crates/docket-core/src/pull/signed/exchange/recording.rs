use super::{
    super::{
        ApprovalJournal, DeploymentGate, Direction, PairContribution, PairStatus, PairTranscript,
        RevocationNotice, TrustStore,
        crypto::{
            DOMAIN_PAIR_CONFIRM, DOMAIN_PAIR_POSSESS, canonical_json, random_nonce_256,
            valid_nonce_256, verify_signature,
        },
        exchange_wire::{
            AttemptId, Call, Cancelled, CancelledState, Commit, Decision, Greeting, Offer, Offered,
            Possess, ProofTarget, Refusal, Request, Reveal, Revealed, Revoked, Stage, Status,
            VERSION, decode, respond,
        },
        pair::build_record,
    },
    Comparison, DECISION_DOMAIN, Identity, Key, KeyProvider, Now, Progress, REVOKED_DOMAIN, Scope,
    WINDOW, comparison, decision_bytes,
    machine::{self, Effect, Event, State},
    revoked_bytes,
};
use serde::Serialize;
use std::{collections::BTreeMap, io, sync::Arc, time::Instant};

const SESSION_BUDGET: usize = 64;

type ResultOf<T> = Result<T, Refusal>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConsentEffect {
    Wait,
    Publish,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Body {
    Greeting(Greeting),
    Offered(Offered),
    Revealed(Revealed),
    Possessed(ProofTarget),
    Status(Status),
    Cancelled(Cancelled),
    Revoked(Revoked),
}

struct Transcript {
    full: PairTranscript,
    canonical: Vec<u8>,
    target: ProofTarget,
    view: Comparison,
    reveal: Revealed,
    approving_possession: Option<String>,
    approving_confirmation: Option<String>,
    recording_confirmation: Option<String>,
}

struct Attempt {
    state: State,
    offer: Offer,
    offered: Offered,
    contribution: PairContribution,
    key: Key,
    deadline: Instant,
    transcript: Option<Transcript>,
}

struct Published {
    status: Status,
    approving_confirmation: String,
    epoch: u64,
}

enum Finished {
    Aborted(Refusal),
    Published(Published),
}

/// All inbound messages and recording clicks run on one serialized owner.
/// The caller resolves the recording scope afresh for each invocation.
pub struct Recorder {
    identity: Identity,
    provider: Arc<dyn KeyProvider>,
    trust: TrustStore,
    session: String,
    live: Option<Attempt>,
    finished: BTreeMap<String, Finished>,
    revoked: BTreeMap<(String, u64), (RevocationNotice, Revoked)>,
}

impl std::fmt::Debug for Recorder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Recorder")
            .field("active", &self.live.is_some())
            .finish_non_exhaustive()
    }
}

impl Recorder {
    /// # Errors
    /// Fails closed unless Rule 1 and the protected identity are available.
    pub fn new(
        gate: &DeploymentGate,
        identity: Identity,
        provider: Arc<dyn KeyProvider>,
        trust: TrustStore,
    ) -> io::Result<Self> {
        if !gate.is_enabled() || !identity.valid() {
            return Err(Refusal::Unavailable.error());
        }
        Ok(Self {
            identity,
            provider,
            trust,
            session: random_nonce_256()?,
            live: None,
            finished: BTreeMap::new(),
            revoked: BTreeMap::new(),
        })
    }

    /// # Errors
    /// Rejects malformed or oversized requests before processing them.
    pub fn receive(&mut self, bytes: &[u8], scope: &Scope, now: Now) -> io::Result<Vec<u8>> {
        let request: Request = decode(bytes)?;
        let result = self.dispatch(&request, scope, now);
        respond(&request, result)
    }

    fn dispatch(&mut self, request: &Request, scope: &Scope, now: Now) -> ResultOf<Body> {
        if request.v != VERSION || request.store.is_empty() || request.store.len() > 128 {
            return Err(Refusal::Invalid);
        }
        self.reap(scope, now);
        if request.store != scope.store {
            return Err(Refusal::ScopeChanged);
        }
        match &request.call {
            Call::Hello(_) => Ok(Body::Greeting(Greeting {
                session: self.session.clone(),
                recording_endpoint_id: self.identity.endpoint_id.clone(),
            })),
            Call::Offer(offer) => self.offer(offer, scope, now).map(Body::Offered),
            Call::Reveal(reveal) => self.reveal(reveal).map(Body::Revealed),
            Call::Possess(proof) => self.possess(proof).map(Body::Possessed),
            Call::Status(target) => self.status(target, scope).map(Body::Status),
            Call::Commit(consent) => self.commit(consent, scope, now).map(Body::Status),
            Call::Cancel(id) => self.cancel(id).map(Body::Cancelled),
            Call::Revoke(revoke) => self.revoke(&revoke.notice, scope, now).map(Body::Revoked),
        }
    }

    /// Retire a lapsed provisional ceremony even without a new wire request.
    pub fn reap(&mut self, scope: &Scope, now: Now) {
        let Some(live) = self.live.as_ref() else {
            return;
        };
        let refusal = if now.monotonic >= live.deadline {
            Refusal::Expired
        } else if live.contribution.store != scope.store || !scope.allows(&live.offer.projects) {
            Refusal::ScopeChanged
        } else {
            return;
        };
        let _failed = self.abort(refusal);
    }

    fn id(&self, session: &str, id: &str) -> ResultOf<()> {
        if session != self.session || !valid_nonce_256(id) {
            return Err(Refusal::Inactive);
        }
        Ok(())
    }

    fn offer(&mut self, offer: &Offer, scope: &Scope, now: Now) -> ResultOf<Offered> {
        self.id(&offer.session, &offer.id)?;
        if !scope.allows(&offer.projects) || !digest(&offer.approving_commitment) {
            return Err(Refusal::ScopeChanged);
        }
        if let Some(finished) = self.finished.get(&offer.id) {
            return Err(finished.refusal());
        }
        if let Some(live) = &self.live {
            return if &live.offer == offer && live.state != State::Aborted {
                Ok(live.offered.clone())
            } else if live.offer.id == offer.id {
                Err(Refusal::ExchangeConflict)
            } else {
                Err(Refusal::Busy)
            };
        }
        if self.finished.len() >= SESSION_BUDGET {
            return Err(Refusal::Busy);
        }
        let transition = advance(State::Idle, Event::Offer, Effect::Reserve)?;
        let (key, contribution) = Key::contribution(
            Arc::clone(&self.provider),
            Direction::Recording,
            &self.identity,
            scope.store.clone(),
            offer.projects.clone(),
        )
        .map_err(unavailable)?;
        let offered = Offered {
            session: self.session.clone(),
            id: offer.id.clone(),
            recording_commitment: contribution.commitment().map_err(unavailable)?,
            epoch: self.trust.allocate_epoch().map_err(unavailable)?,
            created_at: now.utc.to_string(),
        };
        self.live = Some(Attempt {
            state: transition,
            offer: offer.clone(),
            offered: offered.clone(),
            contribution,
            key,
            deadline: now
                .monotonic
                .checked_add(WINDOW)
                .ok_or(Refusal::Unavailable)?,
            transcript: None,
        });
        Ok(offered)
    }

    fn live(&mut self, session: &str, id: &str) -> ResultOf<&mut Attempt> {
        self.id(session, id)?;
        self.live
            .as_mut()
            .filter(|live| live.offer.id == id && live.state != State::Aborted)
            .ok_or_else(|| {
                self.finished
                    .get(id)
                    .map_or(Refusal::Inactive, Finished::refusal)
            })
    }

    fn reveal(&mut self, reveal: &Reveal) -> ResultOf<Revealed> {
        let live = self.live(&reveal.session, &reveal.id)?;
        if let Some(previous) = &live.transcript {
            return if previous.full.approving == reveal.approving_contribution {
                Ok(previous.reveal.clone())
            } else {
                Err(Refusal::ExchangeConflict)
            };
        }
        live.reveal(reveal)
    }

    fn possess(&mut self, proof: &Possess) -> ResultOf<ProofTarget> {
        self.live(&proof.session, &proof.id)?.possess(proof)
    }

    /// The recording window's local view; no local confirmation is possible by wire.
    #[must_use]
    pub fn incoming(&self, now: Instant) -> Option<Comparison> {
        let live = self.live.as_ref()?;
        if now >= live.deadline
            || !matches!(
                live.state,
                State::Compare | State::ApprovingConfirmed | State::RecordingConfirmed
            )
        {
            return None;
        }
        let transcript = live.transcript.as_ref()?;
        Some(transcript.view.clone())
    }

    /// Read the local sheet outcome without issuing an inbound wire operation.
    /// # Errors
    /// Refuses a stale identity or a different transcript.
    pub fn progress_local(&self, target: &ProofTarget, now: Instant) -> io::Result<Progress> {
        self.id(&target.session, &target.id)
            .map_err(Refusal::error)?;
        if let Some(finished) = self.finished.get(&target.id) {
            return match finished {
                Finished::Published(p) if p.status.transcript_id == target.transcript_id => {
                    if self
                        .trust
                        .find_active_recording(&target.transcript_id, p.epoch)?
                        .is_none()
                    {
                        return Ok(Progress::Cancelled);
                    }
                    Ok(Progress::Paired {
                        transcript_id: p.status.transcript_id.clone(),
                        epoch: p.epoch,
                    })
                }
                Finished::Published(_) => Err(Refusal::ExchangeConflict.error()),
                Finished::Aborted(Refusal::Expired) => Ok(Progress::Expired),
                Finished::Aborted(_) => Ok(Progress::Cancelled),
            };
        }
        let live = self
            .live
            .as_ref()
            .filter(|live| live.offer.id == target.id)
            .ok_or_else(|| Refusal::Inactive.error())?;
        live.target(target).map_err(Refusal::error)?;
        if now >= live.deadline {
            return Ok(Progress::Expired);
        }
        Ok(if live.state == State::ApprovingConfirmed {
            Progress::PeerConfirmed
        } else {
            Progress::Comparing
        })
    }

    /// Record the actual recording window's confirmation of this exact comparison.
    /// # Errors
    /// Refuses stale, expired or otherwise ineligible consent.
    pub fn confirm_local(
        &mut self,
        target: &ProofTarget,
        scope: &Scope,
        now: Now,
    ) -> io::Result<Status> {
        self.reap(scope, now);
        self.consent(target, None, scope, now)
            .map_err(Refusal::error)
    }

    /// Discard a specific comparison from the recording window.
    /// # Errors
    /// Refuses stale or already committed comparisons.
    pub fn cancel_local(&mut self, target: &ProofTarget) -> io::Result<()> {
        let live = self
            .live(&target.session, &target.id)
            .map_err(Refusal::error)?;
        live.target(target).map_err(Refusal::error)?;
        self.abort(Refusal::Cancelled).map_err(Refusal::error)
    }

    fn status(&self, target: &ProofTarget, scope: &Scope) -> ResultOf<Status> {
        self.id(&target.session, &target.id)?;
        if let Some(finished) = self.finished.get(&target.id) {
            return match finished {
                Finished::Aborted(reason) => Err(*reason),
                Finished::Published(published) => self.published_status(target, scope, published),
            };
        }
        let live = self
            .live
            .as_ref()
            .filter(|live| live.offer.id == target.id)
            .ok_or(Refusal::Inactive)?;
        live.status(target)
    }

    fn published_status(
        &self,
        target: &ProofTarget,
        scope: &Scope,
        published: &Published,
    ) -> ResultOf<Status> {
        if published.status.transcript_id != target.transcript_id {
            return Err(Refusal::ExchangeConflict);
        }
        let record = self
            .trust
            .find_active_recording(&target.transcript_id, published.epoch)
            .map_err(unavailable)?
            .ok_or(Refusal::Revoked)?;
        if record.store != scope.store || !scope.allows(&record.projects) {
            return Err(Refusal::ScopeChanged);
        }
        Ok(published.status.clone())
    }

    fn commit(&mut self, consent: &Commit, scope: &Scope, now: Now) -> ResultOf<Status> {
        let target = ProofTarget {
            session: consent.session.clone(),
            id: consent.id.clone(),
            transcript_id: consent.transcript_id.clone(),
        };
        self.id(&target.session, &target.id)?;
        if let Some(Finished::Published(published)) = self.finished.get(&target.id) {
            if published.approving_confirmation != consent.approving_confirmation {
                return Err(Refusal::ExchangeConflict);
            }
            return self.published_status(&target, scope, published);
        }
        self.consent(&target, Some(&consent.approving_confirmation), scope, now)
    }

    fn consent(
        &mut self,
        target: &ProofTarget,
        approving: Option<&str>,
        scope: &Scope,
        now: Now,
    ) -> ResultOf<Status> {
        let live = self.live(&target.session, &target.id)?;
        if live.consent(target, approving)? == ConsentEffect::Wait {
            return live.status(target);
        }
        // No further network operation or owner action occurs between validation and pin.
        let live = self.live.as_mut().ok_or(Refusal::Inactive)?;
        match live.publish(&self.trust, scope, now) {
            Ok(published) => {
                let status = published.status.clone();
                self.finished
                    .insert(target.id.clone(), Finished::Published(published));
                self.live = None;
                Ok(status)
            }
            Err(code) => {
                self.abort(code)?;
                Err(code)
            }
        }
    }

    fn cancel(&mut self, id: &AttemptId) -> ResultOf<Cancelled> {
        self.id(&id.session, &id.id)?;
        match self.finished.get(&id.id) {
            Some(Finished::Aborted(Refusal::Cancelled)) => {}
            Some(finished) => return Err(finished.refusal()),
            None => {
                self.live(&id.session, &id.id)?;
                self.abort(Refusal::Cancelled)?;
            }
        }
        Ok(Cancelled {
            session: id.session.clone(),
            id: id.id.clone(),
            state: CancelledState::Cancelled,
        })
    }

    fn abort(&mut self, refusal: Refusal) -> ResultOf<()> {
        let live = self.live.as_mut().ok_or(Refusal::Inactive)?;
        if live.state != State::Aborted {
            live.state = advance(live.state, Event::Abort, Effect::Discard)?;
        }
        live.key.destroy().map_err(unavailable)?;
        self.finished
            .insert(live.offer.id.clone(), Finished::Aborted(refusal));
        self.live = None;
        Ok(())
    }

    fn revoke(&mut self, notice: &RevocationNotice, scope: &Scope, now: Now) -> ResultOf<Revoked> {
        let id = (notice.transcript_id.clone(), notice.epoch);
        if let Some((previous, reply)) = self.revoked.get(&id) {
            return if previous == notice {
                Ok(reply.clone())
            } else {
                Err(Refusal::ExchangeConflict)
            };
        }
        if self.revoked.len() >= SESSION_BUDGET {
            return Err(Refusal::Busy);
        }
        let record = self
            .trust
            .find_historical(&notice.transcript_id, notice.epoch)
            .map_err(unavailable)?
            .ok_or(Refusal::Inactive)?;
        if record.store != scope.store || record.local_role != Direction::Recording {
            return Err(Refusal::ScopeChanged);
        }
        notice.verify(&record).map_err(invalid)?;
        let acknowledgement = self
            .provider
            .sign(
                &record.key_handle,
                REVOKED_DOMAIN,
                &revoked_bytes(&record.store, notice).map_err(invalid)?,
            )
            .map_err(unavailable)?;
        self.retire(
            &notice.transcript_id,
            notice.epoch,
            Direction::Approving,
            now,
        )
        .map_err(unavailable)?;
        let reply = Revoked {
            transcript_id: notice.transcript_id.clone(),
            epoch: notice.epoch,
            acknowledgement,
        };
        self.revoked.insert(id, (notice.clone(), reply.clone()));
        Ok(reply)
    }

    /// Revoke at the recording lock and destroy the signing key in the generating provider.
    /// # Errors
    /// A storage or deletion error is not a successful unpair.
    pub fn revoke_local(&mut self, transcript: &str, epoch: u64, now: Now) -> io::Result<()> {
        self.retire(transcript, epoch, Direction::Recording, now)
    }

    fn retire(&mut self, transcript: &str, epoch: u64, by: Direction, now: Now) -> io::Result<()> {
        advance(State::Committed, Event::Revoke, Effect::Retire).map_err(Refusal::error)?;
        let journal = ApprovalJournal::new(self.trust.root().to_owned());
        self.trust.with_lock(|lock| {
            let record = lock
                .find_historical(transcript, epoch)?
                .filter(|r| r.local_role == Direction::Recording)
                .ok_or_else(|| Refusal::Inactive.error())?;
            if !matches!(record.status, PairStatus::Revoked { .. }) {
                lock.revoke_recording(transcript, epoch, by, now.utc)?;
            }
            journal.retire_epoch(transcript, epoch)?;
            self.provider.destroy(&record.key_handle)
        })?;
        for finished in self.finished.values_mut() {
            if matches!(finished, Finished::Published(p) if p.status.transcript_id == transcript && p.epoch == epoch)
            {
                *finished = Finished::Aborted(Refusal::Revoked);
            }
        }
        Ok(())
    }
}

impl Finished {
    fn refusal(&self) -> Refusal {
        match self {
            Self::Aborted(reason) => *reason,
            Self::Published(_) => Refusal::ExchangeConflict,
        }
    }
}

impl Attempt {
    fn reveal(&mut self, reveal: &Reveal) -> ResultOf<Revealed> {
        let state = advance(self.state, Event::Reveal, Effect::OpenTranscript)?;
        if reveal.approving_contribution.projects != self.offer.projects
            || reveal.approving_contribution.endpoint_id == self.contribution.endpoint_id
        {
            return Err(Refusal::ScopeChanged);
        }
        let created = self
            .offered
            .created_at
            .parse()
            .map_err(|_timestamp| Refusal::Invalid)?;
        let full = PairTranscript::build(
            self.offered.epoch,
            reveal.approving_contribution.clone(),
            &self.offer.approving_commitment,
            self.contribution.clone(),
            &self.offered.recording_commitment,
            created,
        )
        .map_err(invalid)?;
        let canonical = canonical_json(&full).map_err(invalid)?;
        let target = ProofTarget {
            session: self.offer.session.clone(),
            id: self.offer.id.clone(),
            transcript_id: full.transcript_id().map_err(invalid)?,
        };
        let reply = Revealed {
            session: self.offer.session.clone(),
            id: self.offer.id.clone(),
            recording_contribution: self.contribution.clone(),
            recording_possession: full
                .sign_possession(&*self.key.provider, &self.key.handle)
                .map_err(unavailable)?,
        };
        let view = comparison(&full, target.clone(), self.deadline).map_err(invalid)?;
        self.transcript = Some(Transcript {
            full,
            canonical,
            target,
            view,
            reveal: reply.clone(),
            approving_possession: None,
            approving_confirmation: None,
            recording_confirmation: None,
        });
        self.state = state;
        Ok(reply)
    }

    fn target(&self, target: &ProofTarget) -> ResultOf<&Transcript> {
        let transcript = self.transcript.as_ref().ok_or(Refusal::Inactive)?;
        if &transcript.target != target {
            return Err(Refusal::ExchangeConflict);
        }
        Ok(transcript)
    }

    fn possess(&mut self, proof: &Possess) -> ResultOf<ProofTarget> {
        let target = ProofTarget {
            session: proof.session.clone(),
            id: proof.id.clone(),
            transcript_id: proof.transcript_id.clone(),
        };
        let transcript = self.target(&target)?;
        if let Some(previous) = &transcript.approving_possession {
            return if previous == &proof.approving_possession {
                Ok(target)
            } else {
                Err(Refusal::ExchangeConflict)
            };
        }
        let state = advance(self.state, Event::Possess, Effect::ShowCode)?;
        verify_signature(
            &transcript.full.approving.public_key,
            DOMAIN_PAIR_POSSESS,
            &transcript.canonical,
            &proof.approving_possession,
        )
        .map_err(invalid)?;
        self.transcript
            .as_mut()
            .ok_or(Refusal::Inactive)?
            .approving_possession = Some(proof.approving_possession.clone());
        self.state = state;
        Ok(target)
    }

    fn consent(
        &mut self,
        target: &ProofTarget,
        approving: Option<&str>,
    ) -> ResultOf<ConsentEffect> {
        let transcript = self.target(target)?;
        let event = match approving {
            Some(signature) => {
                if let Some(previous) = &transcript.approving_confirmation {
                    return if previous == signature {
                        Ok(ConsentEffect::Wait)
                    } else {
                        Err(Refusal::ExchangeConflict)
                    };
                }
                verify_signature(
                    &transcript.full.approving.public_key,
                    DOMAIN_PAIR_CONFIRM,
                    &transcript.canonical,
                    signature,
                )
                .map_err(invalid)?;
                Event::ApprovingConsent
            }
            None if transcript.recording_confirmation.is_some() => return Ok(ConsentEffect::Wait),
            None => Event::RecordingConsent,
        };
        let next = machine::step(self.state, event).map_err(|_refused| Refusal::Inactive)?;
        let mut decision = ConsentEffect::Wait;
        for effect in next.effects {
            if *effect == Effect::Pin {
                decision = ConsentEffect::Publish;
            } else {
                self.retain_consent(*effect, approving)?;
            }
        }
        self.state = next.to;
        Ok(decision)
    }

    fn retain_consent(&mut self, effect: Effect, approving: Option<&str>) -> ResultOf<()> {
        let transcript = self.transcript.as_mut().ok_or(Refusal::Inactive)?;
        match effect {
            Effect::KeepApprovingConsent => {
                transcript.approving_confirmation = approving.map(str::to_owned);
            }
            Effect::KeepRecordingConsent => {
                transcript.recording_confirmation = Some(
                    transcript
                        .full
                        .sign_confirmation(&*self.key.provider, &self.key.handle)
                        .map_err(unavailable)?,
                );
            }
            Effect::Pin
            | Effect::Reserve
            | Effect::OpenTranscript
            | Effect::ShowCode
            | Effect::ReleaseDecision
            | Effect::Discard
            | Effect::Retire => return Err(Refusal::Inactive),
        }
        Ok(())
    }

    fn status(&self, target: &ProofTarget) -> ResultOf<Status> {
        let transcript = self.target(target)?;
        let state = match self.state {
            State::Compare | State::ApprovingConfirmed => Stage::Compare,
            State::RecordingConfirmed => Stage::Confirmed,
            State::Idle
            | State::Offered
            | State::Revealed
            | State::Commit
            | State::Committed
            | State::Aborted
            | State::Revoked => return Err(Refusal::Inactive),
        };
        Ok(transcript.status(state, None))
    }

    fn publish(&mut self, trust: &TrustStore, scope: &Scope, now: Now) -> ResultOf<Published> {
        let transition = advance(self.state, Event::Published, Effect::ReleaseDecision)?;
        let transcript = self.transcript.as_ref().ok_or(Refusal::Inactive)?;
        if transcript.full.recording.store != scope.store
            || !scope.allows(&transcript.full.recording.projects)
        {
            return Err(Refusal::ScopeChanged);
        }
        let app = transcript
            .approving_confirmation
            .as_ref()
            .ok_or(Refusal::Inactive)?;
        let rec = transcript
            .recording_confirmation
            .as_ref()
            .ok_or(Refusal::Inactive)?;
        transcript
            .full
            .verify_ceremony(
                transcript
                    .approving_possession
                    .as_deref()
                    .ok_or(Refusal::Inactive)?,
                &transcript.reveal.recording_possession,
                app,
                rec,
                now.utc,
            )
            .map_err(invalid)?;
        let accepted_at = now.utc.to_string();
        let signature = self
            .key
            .provider
            .sign(
                &self.key.handle,
                DECISION_DOMAIN,
                &decision_bytes(&transcript.full, &transcript.target, &accepted_at)
                    .map_err(invalid)?,
            )
            .map_err(unavailable)?;
        let record = build_record(
            &transcript.full,
            Direction::Recording,
            &self.key.handle,
            app.clone(),
            rec.clone(),
        )
        .map_err(invalid)?;
        trust
            .pin_before(record, self.deadline, now.monotonic)
            .map_err(|error| {
                if error.kind() == io::ErrorKind::TimedOut {
                    Refusal::Expired
                } else if error.kind() == io::ErrorKind::AlreadyExists {
                    Refusal::ExchangeConflict
                } else {
                    Refusal::Unavailable
                }
            })?;
        self.key.keep();
        self.state = transition;
        let status = transcript.status(
            Stage::Committed,
            Some(Decision {
                accepted_at,
                signature,
            }),
        );
        Ok(Published {
            status,
            approving_confirmation: app.clone(),
            epoch: transcript.full.epoch,
        })
    }
}

impl Transcript {
    fn status(&self, state: Stage, decision: Option<Decision>) -> Status {
        Status {
            session: self.target.session.clone(),
            id: self.target.id.clone(),
            transcript_id: self.target.transcript_id.clone(),
            state,
            recording_confirmation: self.recording_confirmation.clone(),
            decision,
        }
    }
}

fn advance(state: State, event: Event, effect: Effect) -> ResultOf<State> {
    let next = machine::step(state, event).map_err(|_refused| Refusal::Inactive)?;
    if next.effects != [effect] {
        return Err(Refusal::Inactive);
    }
    Ok(next.to)
}

fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn unavailable(_: io::Error) -> Refusal {
    Refusal::Unavailable
}
fn invalid(_: io::Error) -> Refusal {
    Refusal::Invalid
}
