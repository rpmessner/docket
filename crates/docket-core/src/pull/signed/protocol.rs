//! Signed review snapshots, 60-second single-use challenges, signed approval requests,
//! signed status replies, and the durable approval journal (`docket-vbl`).
use super::{
    crypto::{
        DOMAIN_APPROVE_CHALLENGE, DOMAIN_APPROVE_CLICK, DOMAIN_APPROVE_OUTCOME,
        DOMAIN_REVIEW_SNAPSHOT, KeyProvider, canonical_json, domain_message, random_nonce_256,
        sha256_hex, valid_nonce_256, verify_signature,
    },
    pair::PairingRecord,
};
use crate::{forge::pull_identity, pull::valid_head};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};

/// Challenge validity window in seconds (owner rule 2: 60 seconds).
pub const CHALLENGE_TTL_SECS: u64 = 60;
/// Protocol identifier embedded in every challenge.
pub const APPROVE_PROTOCOL: &str = "docket-approve/1";
/// Maximum serialized byte size accepted before parsing any signed payload.
pub const MAX_SIGNED_PAYLOAD_BYTES: usize = 262_144;

/// Pull request lifecycle status in a signed review snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PullLifecycle {
    Open,
    Draft,
    Closed,
}

/// Canonical review snapshot signed by the recording machine's verifier.
/// Excludes wall clocks and transport metadata so `review_version` is deterministic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewSnapshot {
    pub store: String,
    pub project: String,
    pub target: String,
    pub head: String,
    pub base_ref: String,
    pub base_oid: String,
    pub branch: String,
    pub title: String,
    pub body: String,
    pub files: Vec<String>,
    pub lifecycle: PullLifecycle,
    pub checks: Vec<String>,
    pub conflicts: bool,
    pub approved: bool,
    pub design: Vec<DesignDigest>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DesignDigest {
    pub ticket: String,
    pub proposal: Option<String>,
    pub pick: Option<String>,
    pub captures: Vec<String>,
}

impl ReviewSnapshot {
    /// Deterministic review digest: SHA-256 of canonical snapshot bytes.
    ///
    /// # Errors
    /// Fails if the snapshot cannot be canonicalized.
    pub fn review_version(&self) -> io::Result<String> {
        let canonical = canonical_json(self)?;
        Ok(sha256_hex(&domain_message(
            DOMAIN_REVIEW_SNAPSHOT,
            &canonical,
        )))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedReview {
    pub snapshot: ReviewSnapshot,
    pub review_version: String,
    pub recording_key_id: String,
    pub transcript_id: String,
    pub epoch: u64,
    pub signature: String,
}

#[derive(Serialize)]
struct SignedReviewBody<'a> {
    snapshot: &'a ReviewSnapshot,
    review_version: &'a str,
    recording_key_id: &'a str,
    transcript_id: &'a str,
    epoch: u64,
}

impl SignedReview {
    /// Sign a review snapshot with the recording machine's pairing key.
    ///
    /// # Errors
    /// Fails if canonicalization or signing fails.
    pub fn sign(
        snapshot: ReviewSnapshot,
        pair: &PairingRecord,
        provider: &dyn KeyProvider,
    ) -> io::Result<Self> {
        let review_version = snapshot.review_version()?;
        let body = SignedReviewBody {
            snapshot: &snapshot,
            review_version: &review_version,
            recording_key_id: &pair.recording_key_id,
            transcript_id: &pair.transcript_id,
            epoch: pair.epoch,
        };
        let canonical = canonical_json(&body)?;
        let signature = provider.sign(&pair.key_handle, DOMAIN_REVIEW_SNAPSHOT, &canonical)?;
        Ok(Self {
            snapshot,
            review_version,
            recording_key_id: pair.recording_key_id.clone(),
            transcript_id: pair.transcript_id.clone(),
            epoch: pair.epoch,
            signature,
        })
    }

    /// Verify signature, pairing scope, endpoint key ID, and review digest.
    ///
    /// # Errors
    /// Fails closed on any mismatch or invalid signature.
    pub fn verify(&self, pair: &PairingRecord) -> io::Result<()> {
        if !pair.is_active()
            || self.transcript_id != pair.transcript_id
            || self.epoch != pair.epoch
            || self.recording_key_id != pair.recording_key_id
            || self.snapshot.store != pair.store
            || !pair.allows_project(&self.snapshot.project)
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Signed review does not match active pairing scope",
            ));
        }
        if pull_identity(&self.snapshot.target).is_none() || !valid_head(&self.snapshot.head) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid pull target or head in review snapshot",
            ));
        }
        if self.snapshot.review_version()? != self.review_version {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Review version digest mismatch",
            ));
        }
        let body = SignedReviewBody {
            snapshot: &self.snapshot,
            review_version: &self.review_version,
            recording_key_id: &self.recording_key_id,
            transcript_id: &self.transcript_id,
            epoch: self.epoch,
        };
        let canonical = canonical_json(&body)?;
        verify_signature(
            &pair.recording_key,
            DOMAIN_REVIEW_SNAPSHOT,
            &canonical,
            &self.signature,
        )
    }
}

/// Single-use challenge issued by the recording machine for one approval activation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    pub protocol: String,
    pub approving_key_id: String,
    pub recording_key_id: String,
    pub transcript_id: String,
    pub epoch: u64,
    pub nonce: String,
    pub issued_at: String,
    pub expires_at: String,
    pub v: u32,
    pub store: String,
    pub project: String,
    pub target: String,
    pub version: String,
    pub id: String,
    pub head: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedChallenge {
    pub challenge: Challenge,
    pub recording_signature: String,
}

/// Target fields for issuing a single-use challenge.
#[derive(Clone, Debug)]
pub struct ChallengeTarget {
    pub project: String,
    pub target: String,
    pub version: String,
    pub id: String,
    pub head: String,
}

impl SignedChallenge {
    /// Issue and sign a fresh 60-second challenge on the recording machine.
    ///
    /// # Errors
    /// Fails if inputs are invalid or signing fails.
    pub fn issue(
        pair: &PairingRecord,
        input: ChallengeTarget,
        issued_at: jiff::Timestamp,
        provider: &dyn KeyProvider,
    ) -> io::Result<Self> {
        let ChallengeTarget {
            project,
            target,
            version,
            id,
            head,
        } = input;
        if !pair.is_active() || !pair.allows_project(&project) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Pairing is not active for this project",
            ));
        }
        if pull_identity(&target).is_none()
            || !valid_head(&head)
            || id.is_empty()
            || version.is_empty()
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid challenge target, head, version or action id",
            ));
        }
        let ttl = i64::try_from(CHALLENGE_TTL_SECS)
            .map_err(|_error| io::Error::other("Invalid challenge TTL"))?;
        let expires_at = issued_at
            .checked_add(jiff::Span::new().seconds(ttl))
            .map_err(io::Error::other)?;
        let challenge = Challenge {
            protocol: APPROVE_PROTOCOL.into(),
            approving_key_id: pair.approving_key_id.clone(),
            recording_key_id: pair.recording_key_id.clone(),
            transcript_id: pair.transcript_id.clone(),
            epoch: pair.epoch,
            nonce: random_nonce_256()?,
            issued_at: issued_at.to_string(),
            expires_at: expires_at.to_string(),
            v: 1,
            store: pair.store.clone(),
            project,
            target,
            version,
            id,
            head,
        };
        let canonical = canonical_json(&challenge)?;
        let recording_signature =
            provider.sign(&pair.key_handle, DOMAIN_APPROVE_CHALLENGE, &canonical)?;
        Ok(Self {
            challenge,
            recording_signature,
        })
    }

    /// Verify challenge structure, interval (exact 60s), pairing binding, and recording signature.
    /// Does not check current wall-clock expiry so historical receipt verification can reuse it.
    ///
    /// # Errors
    /// Fails closed on any field mismatch, bad interval, or invalid signature.
    pub fn verify_against_pair(
        &self,
        pair: &PairingRecord,
    ) -> io::Result<(jiff::Timestamp, jiff::Timestamp)> {
        let c = &self.challenge;
        if c.protocol != APPROVE_PROTOCOL
            || c.v != 1
            || c.approving_key_id != pair.approving_key_id
            || c.recording_key_id != pair.recording_key_id
            || c.transcript_id != pair.transcript_id
            || c.epoch != pair.epoch
            || c.store != pair.store
            || !pair.allows_project(&c.project)
            || !valid_nonce_256(&c.nonce)
            || pull_identity(&c.target).is_none()
            || !valid_head(&c.head)
            || c.id.is_empty()
            || c.version.is_empty()
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Challenge fields do not match pairing",
            ));
        }
        let issued: jiff::Timestamp = c
            .issued_at
            .parse()
            .map_err(|_error| io::Error::new(io::ErrorKind::InvalidData, "Invalid issued_at"))?;
        let expires: jiff::Timestamp = c
            .expires_at
            .parse()
            .map_err(|_error| io::Error::new(io::ErrorKind::InvalidData, "Invalid expires_at"))?;
        let ttl = i64::try_from(CHALLENGE_TTL_SECS)
            .map_err(|_error| io::Error::other("Invalid challenge TTL"))?;
        match issued.checked_add(jiff::Span::new().seconds(ttl)) {
            Ok(expected) if expected == expires => {}
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Challenge expiry interval must be exactly 60 seconds",
                ));
            }
        }
        let canonical = canonical_json(c)?;
        verify_signature(
            &pair.recording_key,
            DOMAIN_APPROVE_CHALLENGE,
            &canonical,
            &self.recording_signature,
        )?;
        Ok((issued, expires))
    }
}

/// Strict `args` payload for far `act` `op = "approve_pull"`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApproveArgs {
    pub head: String,
    pub challenge: SignedChallenge,
    pub signature: String,
}

/// Complete signed approval proof stored inside a v2 receipt and verified on `act`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedApproveRequest {
    pub v: u32,
    pub store: String,
    pub project: String,
    pub target: String,
    pub version: String,
    pub id: String,
    pub op: String,
    pub head: String,
    pub challenge: SignedChallenge,
    pub signature: String,
}

#[derive(Serialize)]
struct ClickSignBody<'a> {
    v: u32,
    store: &'a str,
    project: &'a str,
    target: &'a str,
    version: &'a str,
    id: &'a str,
    op: &'a str,
    head: &'a str,
    challenge: &'a SignedChallenge,
}

impl SignedApproveRequest {
    /// Sign an approval click on the approving window after verifying the recording
    /// machine's challenge signature and exact match to the frozen reviewed pull.
    ///
    /// # Errors
    /// Fails if the challenge does not match the pairing or frozen review, or signing fails.
    pub fn sign_click(
        pair: &PairingRecord,
        challenge: SignedChallenge,
        provider: &dyn KeyProvider,
    ) -> io::Result<Self> {
        if !pair.is_active() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Pairing is not active",
            ));
        }
        let _interval = challenge.verify_against_pair(pair)?;
        let c = &challenge.challenge;
        let body = ClickSignBody {
            v: c.v,
            store: &c.store,
            project: &c.project,
            target: &c.target,
            version: &c.version,
            id: &c.id,
            op: "approve_pull",
            head: &c.head,
            challenge: &challenge,
        };
        let canonical = canonical_json(&body)?;
        let signature = provider.sign(&pair.key_handle, DOMAIN_APPROVE_CLICK, &canonical)?;
        Ok(Self {
            v: c.v,
            store: c.store.clone(),
            project: c.project.clone(),
            target: c.target.clone(),
            version: c.version.clone(),
            id: c.id.clone(),
            op: "approve_pull".into(),
            head: c.head.clone(),
            challenge,
            signature,
        })
    }

    /// Deterministic SHA-256 digest of this signed request (used for journal reservation & replay).
    ///
    /// # Errors
    /// Fails if canonicalization fails.
    pub fn request_digest(&self) -> io::Result<String> {
        let canonical = canonical_json(self)?;
        Ok(sha256_hex(&canonical))
    }

    /// Verify all outer fields match the inner challenge, verify the recording machine's
    /// challenge signature, and verify the approving window's click signature.
    ///
    /// # Errors
    /// Fails closed on any mismatch or invalid signature.
    pub fn verify(&self, pair: &PairingRecord) -> io::Result<(jiff::Timestamp, jiff::Timestamp)> {
        let c = &self.challenge.challenge;
        if self.v != 1
            || self.op != "approve_pull"
            || self.store != c.store
            || self.project != c.project
            || self.target != c.target
            || self.version != c.version
            || self.id != c.id
            || self.head != c.head
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Outer request fields do not match signed challenge",
            ));
        }
        let interval = self.challenge.verify_against_pair(pair)?;
        let body = ClickSignBody {
            v: self.v,
            store: &self.store,
            project: &self.project,
            target: &self.target,
            version: &self.version,
            id: &self.id,
            op: &self.op,
            head: &self.head,
            challenge: &self.challenge,
        };
        let canonical = canonical_json(&body)?;
        verify_signature(
            &pair.approving_key,
            DOMAIN_APPROVE_CLICK,
            &canonical,
            &self.signature,
        )?;
        Ok(interval)
    }

    /// Extract the `ApproveArgs` for transport in far `act`.
    #[must_use]
    pub fn into_args(self) -> ApproveArgs {
        ApproveArgs {
            head: self.head,
            challenge: self.challenge,
            signature: self.signature,
        }
    }
}

/// Authenticated status reply for an approval attempt or lost-reply ID lookup.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum ApproveOutcome {
    Committed { at: String },
    Refused { reason: String },
    Pending,
    Absent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedStatusReply {
    pub recording_key_id: String,
    pub store: String,
    pub project: String,
    pub target: String,
    pub head: String,
    pub version: String,
    pub id: String,
    pub request_digest: Option<String>,
    pub outcome: ApproveOutcome,
    pub query_nonce: String,
    pub signature: String,
}

#[derive(Serialize)]
struct StatusReplyBody<'a> {
    recording_key_id: &'a str,
    store: &'a str,
    project: &'a str,
    target: &'a str,
    head: &'a str,
    version: &'a str,
    id: &'a str,
    request_digest: Option<&'a str>,
    outcome: &'a ApproveOutcome,
    query_nonce: &'a str,
}

/// Payload fields for signing a status reply.
#[derive(Clone, Debug)]
pub struct StatusReplyInput {
    pub project: String,
    pub target: String,
    pub head: String,
    pub version: String,
    pub id: String,
    pub request_digest: Option<String>,
    pub outcome: ApproveOutcome,
    pub query_nonce: String,
}

impl SignedStatusReply {
    /// Sign a status reply on the recording machine bound to `query_nonce`.
    ///
    /// # Errors
    /// Fails if signing or nonce validation fails.
    pub fn sign(
        pair: &PairingRecord,
        input: StatusReplyInput,
        provider: &dyn KeyProvider,
    ) -> io::Result<Self> {
        let StatusReplyInput {
            project,
            target,
            head,
            version,
            id,
            request_digest,
            outcome,
            query_nonce,
        } = input;
        if !valid_nonce_256(&query_nonce) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Status query nonce must be 256-bit canonical base64url",
            ));
        }
        let body = StatusReplyBody {
            recording_key_id: &pair.recording_key_id,
            store: &pair.store,
            project: &project,
            target: &target,
            head: &head,
            version: &version,
            id: &id,
            request_digest: request_digest.as_deref(),
            outcome: &outcome,
            query_nonce: &query_nonce,
        };
        let canonical = canonical_json(&body)?;
        let signature = provider.sign(&pair.key_handle, DOMAIN_APPROVE_OUTCOME, &canonical)?;
        Ok(Self {
            recording_key_id: pair.recording_key_id.clone(),
            store: pair.store.clone(),
            project,
            target,
            head,
            version,
            id,
            request_digest,
            outcome,
            query_nonce,
            signature,
        })
    }

    /// Verify the recording machine's signature and exact match to the expected query nonce.
    ///
    /// # Errors
    /// Fails closed on any mismatch or invalid signature.
    pub fn verify(&self, pair: &PairingRecord, expected_nonce: &str) -> io::Result<()> {
        if self.recording_key_id != pair.recording_key_id
            || self.store != pair.store
            || self.query_nonce != expected_nonce
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Status reply does not match expected peer or query nonce",
            ));
        }
        let body = StatusReplyBody {
            recording_key_id: &self.recording_key_id,
            store: &self.store,
            project: &self.project,
            target: &self.target,
            head: &self.head,
            version: &self.version,
            id: &self.id,
            request_digest: self.request_digest.as_deref(),
            outcome: &self.outcome,
            query_nonce: &self.query_nonce,
        };
        let canonical = canonical_json(&body)?;
        verify_signature(
            &pair.recording_key,
            DOMAIN_APPROVE_OUTCOME,
            &canonical,
            &self.signature,
        )
    }

    /// Verify the status reply matches both the recording peer/nonce and the exact
    /// frozen approval attempt fields (`project`, `target`, `head`, `version`, `id`).
    ///
    /// # Errors
    /// Fails closed on any field mismatch or invalid signature.
    pub fn verify_for_attempt(
        &self,
        pair: &PairingRecord,
        expected_nonce: &str,
        expected: &ChallengeTarget,
    ) -> io::Result<()> {
        if self.project != expected.project
            || self.target != expected.target
            || self.head != expected.head
            || self.version != expected.version
            || self.id != expected.id
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Status reply does not match the frozen approval attempt",
            ));
        }
        self.verify(pair, expected_nonce)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum JournalEntryState {
    Reserved,
    Committed { at: String },
    Refused { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalEntry {
    pub transcript_id: String,
    pub epoch: u64,
    pub id: String,
    pub nonce: String,
    pub request_digest: String,
    pub pull: String,
    pub head: String,
    pub state: JournalEntryState,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct JournalFile {
    version: u32,
    entries: Vec<JournalEntry>,
    retired_epochs: Vec<(String, u64)>,
}

#[derive(Clone, Debug)]
struct LiveChallenge {
    signed: SignedChallenge,
    deadline: Instant,
}

/// Protected journal for single-use challenges (in-memory monotonic deadlines so restarts
/// invalidate pending challenges) and durable reservations / commit records on disk.
#[derive(Debug)]
pub struct ApprovalJournal {
    root: PathBuf,
    live: Mutex<BTreeMap<String, LiveChallenge>>,
}

/// Binding fields verified against the durable journal on v2 receipt reads.
#[derive(Clone, Copy, Debug)]
pub struct JournalBinding<'a> {
    pub transcript_id: &'a str,
    pub epoch: u64,
    pub id: &'a str,
    pub request_digest: &'a str,
    pub pull: &'a str,
    pub head: &'a str,
    pub at: &'a str,
}

impl ApprovalJournal {
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            live: Mutex::new(BTreeMap::new()),
        }
    }

    fn file_path(&self) -> PathBuf {
        self.root.join("journal.json")
    }

    fn lock_path(&self) -> PathBuf {
        self.root.join("journal.lock")
    }

    fn with_file_lock<T>(&self, f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        fs::create_dir_all(&self.root)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(self.lock_path())?;
        lock.lock()?;
        let result = f();
        let _unlocked = lock.unlock();
        result
    }

    fn load_file(&self) -> io::Result<JournalFile> {
        match fs::read(self.file_path()) {
            Ok(bytes) => {
                let file: JournalFile = serde_json::from_slice(&bytes).map_err(|_error| {
                    io::Error::new(io::ErrorKind::InvalidData, "Corrupt approval journal")
                })?;
                if file.version != 1 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Unsupported approval journal version",
                    ));
                }
                Ok(file)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(JournalFile {
                version: 1,
                entries: Vec::new(),
                retired_epochs: Vec::new(),
            }),
            Err(e) => Err(e),
        }
    }

    fn save_file(&self, file: &JournalFile) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        let mut temp = tempfile::NamedTempFile::new_in(&self.root)?;
        serde_json::to_writer_pretty(&mut temp, file)?;
        temp.as_file().sync_all()?;
        let _persisted = temp.persist(self.file_path()).map_err(|e| e.error)?;
        let dir = fs::File::open(&self.root)?;
        dir.sync_all()
    }

    /// Record a freshly issued challenge with a 60-second monotonic deadline.
    ///
    /// # Errors
    /// Fails if the live challenge map lock is poisoned or the epoch is retired.
    pub fn record_issued_challenge(&self, signed: SignedChallenge, now: Instant) -> io::Result<()> {
        self.with_file_lock(|| {
            let file = self.load_file()?;
            let key = (
                signed.challenge.transcript_id.clone(),
                signed.challenge.epoch,
            );
            if file.retired_epochs.contains(&key) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Pairing epoch is retired",
                ));
            }
            if file
                .entries
                .iter()
                .any(|e| e.id == signed.challenge.id || e.nonce == signed.challenge.nonce)
            {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Challenge ID or nonce was already used",
                ));
            }
            let deadline = now
                .checked_add(Duration::from_secs(CHALLENGE_TTL_SECS))
                .ok_or_else(|| io::Error::other("Monotonic deadline overflow"))?;
            let mut live = self
                .live
                .lock()
                .map_err(|_error| io::Error::other("Journal lock poisoned"))?;
            if live.contains_key(&signed.challenge.id)
                || live
                    .values()
                    .any(|c| c.signed.challenge.nonce == signed.challenge.nonce)
            {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Active challenge already exists for this ID or nonce",
                ));
            }
            let _prev = live.insert(
                signed.challenge.id.clone(),
                LiveChallenge { signed, deadline },
            );
            Ok(())
        })
    }

    /// Invalidate all outstanding challenges for a revoked `(transcript_id, epoch)` and
    /// mark the epoch retired in the durable journal.
    ///
    /// # Errors
    /// Fails on I/O errors.
    pub fn retire_epoch(&self, transcript_id: &str, epoch: u64) -> io::Result<()> {
        self.with_file_lock(|| {
            let mut live = self
                .live
                .lock()
                .map_err(|_error| io::Error::other("Journal lock poisoned"))?;
            live.retain(|_, c| {
                !(c.signed.challenge.transcript_id == transcript_id
                    && c.signed.challenge.epoch == epoch)
            });
            drop(live);
            let mut file = self.load_file()?;
            let pair = (transcript_id.to_owned(), epoch);
            if !file.retired_epochs.contains(&pair) {
                file.retired_epochs.push(pair);
                self.save_file(&file)?;
            }
            Ok(())
        })
    }

    /// Validate that an authenticated request matches an unexpired, unconsumed live
    /// challenge, and durably reserve `(id, nonce, request_digest)` before side effects.
    ///
    /// Replay (same ID or nonce) is always refused, never treated as a new success.
    ///
    /// # Errors
    /// Refuses missing/expired/mismatched challenges, replays, or retired epochs.
    pub fn reserve(&self, request: &SignedApproveRequest, now_mono: Instant) -> io::Result<String> {
        self.reserve_with_deadline(request, now_mono)
            .map(|(digest, _)| digest)
    }

    /// Reserve an approval request and return both its canonical digest and the
    /// challenge's monotonic deadline so publication can recheck expiry immediately
    /// before committing.
    ///
    /// # Errors
    /// Refuses missing/expired/mismatched challenges, replays, or retired epochs.
    pub fn reserve_with_deadline(
        &self,
        request: &SignedApproveRequest,
        now_mono: Instant,
    ) -> io::Result<(String, Instant)> {
        self.with_file_lock(|| {
            let digest = request.request_digest()?;
            let c = &request.challenge.challenge;
            let mut file = self.load_file()?;
            if file
                .retired_epochs
                .iter()
                .any(|(t, e)| t == &c.transcript_id && *e == c.epoch)
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Pairing epoch is retired",
                ));
            }
            if file
                .entries
                .iter()
                .any(|e| e.id == request.id || e.nonce == c.nonce)
            {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Replay of approval request or nonce refused",
                ));
            }

            let mut live = self
                .live
                .lock()
                .map_err(|_error| io::Error::other("Journal lock poisoned"))?;
            let Some(issued) = live.get(&request.id) else {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "No active challenge for this approval attempt",
                ));
            };
            let deadline = issued.deadline;
            if now_mono > deadline {
                let _removed = live.remove(&request.id);
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Challenge expired"));
            }
            if issued.signed != request.challenge {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Request challenge does not match issued challenge",
                ));
            }
            // Consume the single-use challenge and reserve durably.
            let _removed = live.remove(&request.id);
            drop(live);

            file.entries.push(JournalEntry {
                transcript_id: c.transcript_id.clone(),
                epoch: c.epoch,
                id: request.id.clone(),
                nonce: c.nonce.clone(),
                request_digest: digest.clone(),
                pull: request.target.clone(),
                head: request.head.clone(),
                state: JournalEntryState::Reserved,
            });
            self.save_file(&file)?;
            Ok((digest, deadline))
        })
    }

    /// Record durable commit binding for a reserved attempt.
    ///
    /// # Errors
    /// Fails if the reservation is missing or the journal cannot be written.
    pub fn mark_committed(&self, id: &str, at: jiff::Timestamp) -> io::Result<()> {
        self.with_file_lock(|| {
            let mut file = self.load_file()?;
            let entry = file
                .entries
                .iter_mut()
                .find(|e| e.id == id)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Reservation not found"))?;
            entry.state = JournalEntryState::Committed { at: at.to_string() };
            self.save_file(&file)
        })
    }

    /// Record durable refusal metadata for a consumed reservation (no approval written).
    ///
    /// # Errors
    /// Fails if the reservation does not exist or cannot be persisted.
    pub fn mark_refused(&self, id: &str, reason: impl Into<String>) -> io::Result<()> {
        let reason = reason.into();
        self.with_file_lock(|| {
            let mut file = self.load_file()?;
            let entry = file
                .entries
                .iter_mut()
                .find(|e| e.id == id)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Reservation not found"))?;
            entry.state = JournalEntryState::Refused { reason };
            self.save_file(&file)
        })
    }

    /// Lookup a journal entry by action ID.
    ///
    /// # Errors
    /// Fails if the journal is corrupt or unreadable.
    pub fn lookup(&self, id: &str) -> io::Result<Option<JournalEntry>> {
        self.with_file_lock(|| {
            let file = self.load_file()?;
            Ok(file.entries.into_iter().find(|e| e.id == id))
        })
    }

    /// Verify that a committed journal binding exists for the given receipt fields —
    /// called on every v2 receipt read.
    ///
    /// # Errors
    /// Fails closed if the journal is corrupt or unreadable.
    pub fn has_committed_binding(&self, binding: JournalBinding<'_>) -> io::Result<bool> {
        let file = self.load_file()?;
        Ok(file.entries.iter().any(|e| {
            e.transcript_id == binding.transcript_id
                && e.epoch == binding.epoch
                && e.id == binding.id
                && e.request_digest == binding.request_digest
                && e.pull == binding.pull
                && e.head == binding.head
                && matches!(&e.state, JournalEntryState::Committed { at: saved } if saved == binding.at)
        }))
    }

    /// Crash recovery for incomplete `Reserved` entries: if `receipt_at` confirms
    /// the durable v2 receipt exists with matching ID and digest, finalize as `Committed`;
    /// otherwise retire the burned attempt as `Refused` without executing.
    ///
    /// # Errors
    /// Fails on I/O errors.
    pub fn recover(
        &self,
        mut receipt_at: impl FnMut(&JournalEntry) -> io::Result<Option<String>>,
    ) -> io::Result<()> {
        self.with_file_lock(|| {
            let mut file = self.load_file()?;
            let mut changed = false;
            for entry in &mut file.entries {
                if matches!(entry.state, JournalEntryState::Reserved) {
                    if let Some(at) = receipt_at(entry)? {
                        entry.state = JournalEntryState::Committed { at };
                    } else {
                        entry.state = JournalEntryState::Refused {
                            reason: "Attempt interrupted before receipt commit".into(),
                        };
                    }
                    changed = true;
                }
            }
            if changed {
                self.save_file(&file)?;
            }
            Ok(())
        })
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull::signed::{
        crypto::MemoryKeyProvider,
        pair::{Direction, PairTranscript, TrustStore, build_record, new_contribution},
    };

    fn paired_records(
        dir: &Path,
        app_keys: &MemoryKeyProvider,
        rec_keys: &MemoryKeyProvider,
    ) -> io::Result<(PairingRecord, PairingRecord)> {
        let app_contrib = new_contribution(
            Direction::Approving,
            "my_mac",
            "ep-mac",
            "k-app",
            "store-desktop",
            vec!["docket".into()],
            app_keys,
        )?;
        let rec_contrib = new_contribution(
            Direction::Recording,
            "desktop",
            "ep-desk",
            "k-rec",
            "store-desktop",
            vec!["docket".into()],
            rec_keys,
        )?;
        let ac = app_contrib.commitment()?;
        let rc = rec_contrib.commitment()?;
        let now = jiff::Timestamp::now();
        let transcript = PairTranscript::build(1, app_contrib, &ac, rec_contrib, &rc, now)?;
        let app_conf = transcript.sign_confirmation(app_keys, "k-app")?;
        let rec_conf = transcript.sign_confirmation(rec_keys, "k-rec")?;
        let app_rec = build_record(
            &transcript,
            Direction::Approving,
            "k-app",
            app_conf.clone(),
            rec_conf.clone(),
        )?;
        let rec_rec = build_record(
            &transcript,
            Direction::Recording,
            "k-rec",
            app_conf,
            rec_conf,
        )?;
        let store = TrustStore::new(dir.join("trust"));
        store.pin(rec_rec.clone())?;
        Ok((app_rec, rec_rec))
    }

    #[test]
    fn challenge_sign_reserve_replay_and_expiry() {
        let dir = tempfile::tempdir().expect("tempdir");
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let (app_rec, rec_rec) =
            paired_records(dir.path(), &app_keys, &rec_keys).expect("paired records");

        let url = "https://github.com/demo/docket/pull/42";
        let head = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let snapshot = ReviewSnapshot {
            store: "store-desktop".into(),
            project: "docket".into(),
            target: url.into(),
            head: head.into(),
            base_ref: "main".into(),
            base_oid: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
            branch: "feat/test".into(),
            title: "Test PR".into(),
            body: "Body".into(),
            files: vec!["src/lib.rs".into()],
            lifecycle: PullLifecycle::Open,
            checks: vec!["ci:pass".into()],
            conflicts: false,
            approved: false,
            design: Vec::new(),
        };
        let signed_review = SignedReview::sign(snapshot, &rec_rec, &rec_keys).expect("sign review");
        signed_review.verify(&app_rec).expect("verify review");

        let now = jiff::Timestamp::now();
        let challenge = SignedChallenge::issue(
            &rec_rec,
            ChallengeTarget {
                project: "docket".into(),
                target: url.into(),
                version: signed_review.review_version.clone(),
                id: "act-1".into(),
                head: head.into(),
            },
            now,
            &rec_keys,
        )
        .expect("issue challenge");

        let journal = ApprovalJournal::new(dir.path().join("journal"));
        let t0 = Instant::now();
        journal
            .record_issued_challenge(challenge.clone(), t0)
            .expect("record challenge");

        let click = SignedApproveRequest::sign_click(&app_rec, challenge, &app_keys).expect("sign");
        let _interval = click.verify(&rec_rec).expect("verify click");

        // Reserve succeeds once, then replay is refused.
        let digest = journal.reserve(&click, t0).expect("reserve");
        assert!(journal.reserve(&click, t0).is_err());

        // Mark committed and verify binding.
        journal.mark_committed("act-1", now).expect("commit");
        assert!(
            journal
                .has_committed_binding(JournalBinding {
                    transcript_id: &rec_rec.transcript_id,
                    epoch: rec_rec.epoch,
                    id: "act-1",
                    request_digest: &digest,
                    pull: url,
                    head,
                    at: &now.to_string(),
                })
                .expect("binding")
        );

        // Challenge expired past 60s monotonic deadline fails.
        let ch2 = SignedChallenge::issue(
            &rec_rec,
            ChallengeTarget {
                project: "docket".into(),
                target: url.into(),
                version: signed_review.review_version,
                id: "act-2".into(),
                head: head.into(),
            },
            now,
            &rec_keys,
        )
        .expect("issue ch2");
        journal
            .record_issued_challenge(ch2.clone(), t0)
            .expect("record ch2");
        let click2 = SignedApproveRequest::sign_click(&app_rec, ch2, &app_keys).expect("sign2");
        let expired = t0.checked_add(Duration::from_secs(61)).expect("expired");
        assert!(journal.reserve(&click2, expired).is_err());
    }
}
