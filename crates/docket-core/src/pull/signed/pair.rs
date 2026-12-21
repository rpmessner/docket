//! Directed pairing ceremony and protected trust store (`docket-vbl`).
//!
//! Each pairing is strictly one-directional (`approving -> recording`), epoch-numbered,
//! and retains historical verification keys after revocation so committed v2 receipts
//! remain verifiable while revoked epochs can never accept new writes.
use super::crypto::{
    DOMAIN_PAIR_COMMIT, DOMAIN_PAIR_CONFIRM, DOMAIN_PAIR_POSSESS, DOMAIN_PAIR_REVOKE, KeyProvider,
    canonical_json, domain_message, key_id, random_nonce_256, sha256_hex, valid_nonce_256,
    valid_peer_name, verify_signature,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};

/// Maximum duration (in seconds) between transcript creation and both confirmations.
pub const PAIR_CONFIRM_WINDOW_SECS: i64 = 120;

/// Which end of a directed pairing this host plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// The window where the owner reviews and clicks `Approve on <recording>`.
    Approving,
    /// The machine that verifies signatures, writes v2 receipts, and enforces merges.
    Recording,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairContribution {
    pub role: Direction,
    pub name: String,
    pub endpoint_id: String,
    pub public_key: String,
    pub nonce: String,
    pub store: String,
    pub projects: Vec<String>,
}

impl PairContribution {
    /// Validate contribution fields strictly.
    ///
    /// # Errors
    /// Rejects invalid peer names, empty endpoint/store/projects, bad nonces, or bad keys.
    pub fn validate(&self) -> io::Result<()> {
        if !valid_peer_name(&self.name) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid peer display name",
            ));
        }
        if self.endpoint_id.is_empty() || self.endpoint_id.len() > 128 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid endpoint id",
            ));
        }
        if self.store.is_empty() || self.store.len() > 128 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid store id",
            ));
        }
        if self.projects.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "At least one tracked project is required",
            ));
        }
        let mut unique = BTreeSet::new();
        for project in &self.projects {
            if project.is_empty() || !unique.insert(project.as_str()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Projects must be non-empty and unique",
                ));
            }
        }
        if !valid_nonce_256(&self.nonce) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Contribution nonce must be 256-bit canonical base64url",
            ));
        }
        let _id = key_id(&self.public_key)?;
        Ok(())
    }

    /// SHA-256 commitment over `DOMAIN_PAIR_COMMIT || 0x00 || canonical(self)`.
    ///
    /// # Errors
    /// Fails if the contribution is invalid or cannot be canonicalized.
    pub fn commitment(&self) -> io::Result<String> {
        self.validate()?;
        let canonical = canonical_json(self)?;
        Ok(sha256_hex(&domain_message(DOMAIN_PAIR_COMMIT, &canonical)))
    }
}

/// Ordered complete pairing transcript for one directed pairing (`approving -> recording`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairTranscript {
    pub protocol: String,
    pub epoch: u64,
    pub created_at: String,
    pub approving: PairContribution,
    pub recording: PairContribution,
}

impl PairTranscript {
    /// Build a new transcript after verifying both commitments and matching scope.
    ///
    /// # Errors
    /// Rejects mismatched roles, stores, project scopes, or commitments.
    pub fn build(
        epoch: u64,
        approving: PairContribution,
        approving_commitment: &str,
        recording: PairContribution,
        recording_commitment: &str,
        created_at: jiff::Timestamp,
    ) -> io::Result<Self> {
        if epoch == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Pairing epoch must be positive",
            ));
        }
        if approving.role != Direction::Approving || recording.role != Direction::Recording {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Pairing requires one approving and one recording contribution",
            ));
        }
        approving.validate()?;
        recording.validate()?;
        if approving.commitment()? != approving_commitment {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Approving commitment mismatch",
            ));
        }
        if recording.commitment()? != recording_commitment {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Recording commitment mismatch",
            ));
        }
        if approving.store != recording.store {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Pairing store mismatch between peers",
            ));
        }
        let app_projects: BTreeSet<&str> = approving.projects.iter().map(String::as_str).collect();
        let rec_projects: BTreeSet<&str> = recording.projects.iter().map(String::as_str).collect();
        if app_projects != rec_projects {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Pairing project scope mismatch between peers",
            ));
        }
        if approving.public_key == recording.public_key {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Peers must use distinct keys",
            ));
        }
        Ok(Self {
            protocol: "docket-pair/1".into(),
            epoch,
            created_at: created_at.to_string(),
            approving,
            recording,
        })
    }

    /// Canonical SHA-256 transcript identifier (64 lowercase hex chars).
    ///
    /// # Errors
    /// Fails if the transcript cannot be canonicalized.
    pub fn transcript_id(&self) -> io::Result<String> {
        let canonical = canonical_json(self)?;
        Ok(sha256_hex(&domain_message(DOMAIN_PAIR_CONFIRM, &canonical)))
    }

    /// Grouped 128-bit fingerprint for in-person comparison on both screens.
    ///
    /// # Errors
    /// Fails if the transcript cannot be hashed.
    pub fn fingerprint(&self) -> io::Result<String> {
        let id = self.transcript_id()?;
        let upper = id.to_ascii_uppercase();
        let mut grouped = String::with_capacity(39);
        for (i, ch) in upper.chars().take(32).enumerate() {
            if i > 0 && i % 4 == 0 {
                grouped.push('-');
            }
            grouped.push(ch);
        }
        Ok(grouped)
    }

    /// Sign proof of possession for one side of the transcript.
    ///
    /// # Errors
    /// Fails if the key provider refuses to sign.
    pub fn sign_possession(
        &self,
        provider: &dyn KeyProvider,
        key_handle: &str,
    ) -> io::Result<String> {
        let canonical = canonical_json(self)?;
        provider.sign(key_handle, DOMAIN_PAIR_POSSESS, &canonical)
    }

    /// Sign explicit owner confirmation of the transcript.
    ///
    /// # Errors
    /// Fails if the key provider refuses to sign.
    pub fn sign_confirmation(
        &self,
        provider: &dyn KeyProvider,
        key_handle: &str,
    ) -> io::Result<String> {
        let canonical = canonical_json(self)?;
        provider.sign(key_handle, DOMAIN_PAIR_CONFIRM, &canonical)
    }

    /// Verify both proofs of possession and both signed confirmations within the 2-minute window.
    ///
    /// # Errors
    /// Rejects expired ceremonies, invalid signatures, or mismatched keys.
    pub fn verify_ceremony(
        &self,
        approving_possess: &str,
        recording_possess: &str,
        approving_confirm: &str,
        recording_confirm: &str,
        now: jiff::Timestamp,
    ) -> io::Result<()> {
        let created: jiff::Timestamp = self
            .created_at
            .parse()
            .map_err(|_error| io::Error::new(io::ErrorKind::InvalidData, "Invalid created_at"))?;
        let elapsed = now.as_second().saturating_sub(created.as_second());
        if !(0..=PAIR_CONFIRM_WINDOW_SECS).contains(&elapsed) {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Pairing confirmation window expired",
            ));
        }
        let canonical = canonical_json(self)?;
        verify_signature(
            &self.approving.public_key,
            DOMAIN_PAIR_POSSESS,
            &canonical,
            approving_possess,
        )?;
        verify_signature(
            &self.recording.public_key,
            DOMAIN_PAIR_POSSESS,
            &canonical,
            recording_possess,
        )?;
        verify_signature(
            &self.approving.public_key,
            DOMAIN_PAIR_CONFIRM,
            &canonical,
            approving_confirm,
        )?;
        verify_signature(
            &self.recording.public_key,
            DOMAIN_PAIR_CONFIRM,
            &canonical,
            recording_confirm,
        )?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum PairStatus {
    Active,
    RevocationPending { at: String },
    Revoked { at: String, by: Direction },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairingRecord {
    pub version: u32,
    pub transcript_id: String,
    pub fingerprint: String,
    pub epoch: u64,
    pub local_role: Direction,
    pub approving_name: String,
    pub recording_name: String,
    pub approving_endpoint_id: String,
    pub recording_endpoint_id: String,
    pub approving_key: String,
    pub approving_key_id: String,
    pub recording_key: String,
    pub recording_key_id: String,
    pub key_handle: String,
    pub store: String,
    pub projects: Vec<String>,
    pub status: PairStatus,
    pub created_at: String,
    pub approving_confirmation: String,
    pub recording_confirmation: String,
}

impl PairingRecord {
    #[must_use]
    pub fn is_active(&self) -> bool {
        matches!(self.status, PairStatus::Active)
    }

    #[must_use]
    pub fn allows_project(&self, project: &str) -> bool {
        self.projects.iter().any(|p| p == project)
    }
}

/// Authenticated revocation message sent by the approving window before key destruction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevocationNotice {
    pub protocol: String,
    pub transcript_id: String,
    pub epoch: u64,
    pub approving_key_id: String,
    pub at: String,
    pub signature: String,
}

#[derive(Serialize)]
struct RevocationBody<'a> {
    protocol: &'a str,
    transcript_id: &'a str,
    epoch: u64,
    approving_key_id: &'a str,
    at: &'a str,
}

impl RevocationNotice {
    /// Sign a revocation notice before destroying the approving key.
    ///
    /// # Errors
    /// Fails if signing fails.
    pub fn sign(
        record: &PairingRecord,
        provider: &dyn KeyProvider,
        at: jiff::Timestamp,
    ) -> io::Result<Self> {
        let at_str = at.to_string();
        let body = RevocationBody {
            protocol: "docket-revoke/1",
            transcript_id: &record.transcript_id,
            epoch: record.epoch,
            approving_key_id: &record.approving_key_id,
            at: &at_str,
        };
        let canonical = canonical_json(&body)?;
        let signature = provider.sign(&record.key_handle, DOMAIN_PAIR_REVOKE, &canonical)?;
        Ok(Self {
            protocol: "docket-revoke/1".into(),
            transcript_id: record.transcript_id.clone(),
            epoch: record.epoch,
            approving_key_id: record.approving_key_id.clone(),
            at: at_str,
            signature,
        })
    }

    /// Verify this notice against a stored pairing record.
    ///
    /// # Errors
    /// Rejects mismatched fields or invalid signatures.
    pub fn verify(&self, record: &PairingRecord) -> io::Result<()> {
        if self.protocol != "docket-revoke/1"
            || self.transcript_id != record.transcript_id
            || self.epoch != record.epoch
            || self.approving_key_id != record.approving_key_id
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Revocation notice does not match pairing record",
            ));
        }
        let body = RevocationBody {
            protocol: &self.protocol,
            transcript_id: &self.transcript_id,
            epoch: self.epoch,
            approving_key_id: &self.approving_key_id,
            at: &self.at,
        };
        let canonical = canonical_json(&body)?;
        verify_signature(
            &record.approving_key,
            DOMAIN_PAIR_REVOKE,
            &canonical,
            &self.signature,
        )
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrustFile {
    version: u32,
    next_epoch: u64,
    pairings: Vec<PairingRecord>,
}

/// Protected trust store holding active and historical directed pairings.
///
/// Historical keys are never pruned so committed v2 receipts remain verifiable.
#[derive(Clone, Debug)]
pub struct TrustStore {
    root: PathBuf,
}

/// Proof that the caller holds the `TrustStore` lock (`pairings.lock`),
/// permitting reads and writes inside `TrustStore::with_lock` without recursive locking.
#[derive(Debug)]
pub struct TrustLock<'a> {
    store: &'a TrustStore,
}

impl TrustLock<'_> {
    /// List all stored pairings (active and historical).
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn list(&self) -> io::Result<Vec<PairingRecord>> {
        Ok(self.store.load_unlocked()?.pairings)
    }

    /// Find a pairing by `(transcript_id, epoch)` regardless of active/revoked status.
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn find_historical(
        &self,
        transcript_id: &str,
        epoch: u64,
    ) -> io::Result<Option<PairingRecord>> {
        let file = self.store.load_unlocked()?;
        Ok(file
            .pairings
            .into_iter()
            .find(|p| p.transcript_id == transcript_id && p.epoch == epoch))
    }

    /// Find the active pairing for the approving window targeting `recording_name` and `store`.
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn find_active_approving(
        &self,
        recording_name: &str,
        store: &str,
    ) -> io::Result<Option<PairingRecord>> {
        let file = self.store.load_unlocked()?;
        Ok(file.pairings.into_iter().find(|p| {
            p.local_role == Direction::Approving
                && p.is_active()
                && p.recording_name == recording_name
                && p.store == store
        }))
    }

    /// Find the active pairing on the recording machine for `(transcript_id, epoch)`.
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn find_active_recording(
        &self,
        transcript_id: &str,
        epoch: u64,
    ) -> io::Result<Option<PairingRecord>> {
        let file = self.store.load_unlocked()?;
        Ok(file.pairings.into_iter().find(|p| {
            p.local_role == Direction::Recording
                && p.is_active()
                && p.transcript_id == transcript_id
                && p.epoch == epoch
        }))
    }

    /// Revoke a pairing on the recording machine while holding the pairing lock.
    ///
    /// # Errors
    /// Fails if the pairing is not found.
    pub fn revoke_recording(
        &self,
        transcript_id: &str,
        epoch: u64,
        by: Direction,
        at: jiff::Timestamp,
    ) -> io::Result<PairingRecord> {
        let mut file = self.store.load_unlocked()?;
        let record = file
            .pairings
            .iter_mut()
            .find(|p| p.transcript_id == transcript_id && p.epoch == epoch)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Pairing not found"))?;
        record.status = PairStatus::Revoked {
            at: at.to_string(),
            by,
        };
        let updated = record.clone();
        self.store.save_unlocked(&file)?;
        Ok(updated)
    }
}

impl TrustStore {
    /// Open or target a trust store at `root`.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Default protected location under `docket_platform::data_dir()/signed-approval`.
    ///
    /// # Errors
    /// Fails if the platform data directory cannot be resolved.
    pub fn default_location() -> io::Result<Self> {
        Ok(Self::new(
            docket_platform::data_dir()?.join(crate::store_paths::SIGNED_APPROVAL),
        ))
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn file_path(&self) -> PathBuf {
        self.root.join("pairings.json")
    }

    fn lock_path(&self) -> PathBuf {
        self.root.join("pairings.lock")
    }

    /// Execute `f` while holding the pairing lock (first in the global lock order:
    /// pair -> store action book -> main checkout -> receipt directory).
    ///
    /// # Errors
    /// Propagates lock or callback I/O errors.
    pub fn with_lock<T>(&self, f: impl FnOnce(&TrustLock<'_>) -> io::Result<T>) -> io::Result<T> {
        fs::create_dir_all(&self.root)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(self.lock_path())?;
        lock.lock()?;
        let guard = TrustLock { store: self };
        let result = f(&guard);
        let _unlocked = lock.unlock();
        result
    }

    fn load_unlocked(&self) -> io::Result<TrustFile> {
        let path = self.file_path();
        match fs::read(&path) {
            Ok(bytes) => {
                let file: TrustFile = serde_json::from_slice(&bytes).map_err(|_error| {
                    io::Error::new(io::ErrorKind::InvalidData, "Corrupt pairing trust store")
                })?;
                if file.version != 1 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Unsupported pairing trust store version",
                    ));
                }
                Ok(file)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(TrustFile {
                version: 1,
                next_epoch: 1,
                pairings: Vec::new(),
            }),
            Err(e) => Err(e),
        }
    }

    fn save_unlocked(&self, file: &TrustFile) -> io::Result<()> {
        self.save_checked(file, || Ok(()))
    }

    fn save_checked(
        &self,
        file: &TrustFile,
        check: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        let mut temp = tempfile::NamedTempFile::new_in(&self.root)?;
        serde_json::to_writer_pretty(&mut temp, file)?;
        temp.as_file().sync_all()?;
        let target = self.file_path();
        check()?;
        let _persisted = temp.persist(&target).map_err(|e| e.error)?;
        let dir = fs::File::open(&self.root)?;
        dir.sync_all()
    }

    /// Allocate the next monotonic epoch number (never reused).
    ///
    /// # Errors
    /// Fails on I/O errors.
    pub fn allocate_epoch(&self) -> io::Result<u64> {
        self.with_lock(|_| {
            let mut file = self.load_unlocked()?;
            let epoch = file.next_epoch.max(1);
            file.next_epoch = epoch.checked_add(1).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Pairing epoch overflow")
            })?;
            self.save_unlocked(&file)?;
            Ok(epoch)
        })
    }

    /// Pin a confirmed pairing record. Never silently replaces an active pin for the
    /// same `(local_role, approving_name, recording_name, store)` or reuses an epoch.
    ///
    /// # Errors
    /// Refuses duplicate active pairings, reused epochs, or mismatched transcript IDs.
    pub fn pin(&self, record: PairingRecord) -> io::Result<()> {
        self.pin_checked(record, || Ok(()))
    }

    /// Check the live deadline under the pairing lock, immediately before publication.
    /// # Errors
    /// Fails after the deadline or if the trust store refuses the record.
    pub(crate) fn pin_before(
        &self,
        record: PairingRecord,
        deadline: std::time::Instant,
        sampled: std::time::Instant,
    ) -> io::Result<()> {
        self.pin_checked(record, || {
            if sampled.max(std::time::Instant::now()) >= deadline {
                return Err(io::ErrorKind::TimedOut.into());
            }
            Ok(())
        })
    }

    fn pin_checked(
        &self,
        record: PairingRecord,
        check: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        self.with_lock(|_| {
            let mut file = self.load_unlocked()?;
            if file
                .pairings
                .iter()
                .any(|p| p.transcript_id == record.transcript_id && p.epoch == record.epoch)
            {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Pairing transcript and epoch already exist",
                ));
            }
            if file.pairings.iter().any(|p| {
                p.local_role == record.local_role
                    && p.is_active()
                    && p.approving_name == record.approving_name
                    && p.recording_name == record.recording_name
                    && p.store == record.store
            }) {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "An active pairing already exists for this peer and store; revoke it first",
                ));
            }
            if record.epoch >= file.next_epoch {
                file.next_epoch = record.epoch.saturating_add(1);
            }
            file.pairings.push(record);
            self.save_checked(&file, check)
        })
    }

    /// List all stored pairings (active and historical).
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn list(&self) -> io::Result<Vec<PairingRecord>> {
        self.with_lock(|_| Ok(self.load_unlocked()?.pairings))
    }

    /// Find a pairing by `(transcript_id, epoch)` regardless of active/revoked status
    /// (used for verifying historical committed v2 receipts).
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn find_historical(
        &self,
        transcript_id: &str,
        epoch: u64,
    ) -> io::Result<Option<PairingRecord>> {
        self.with_lock(|lock| lock.find_historical(transcript_id, epoch))
    }

    /// Find the active pairing for the approving window targeting `recording_name` and `store`.
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn find_active_approving(
        &self,
        recording_name: &str,
        store: &str,
    ) -> io::Result<Option<PairingRecord>> {
        self.with_lock(|lock| lock.find_active_approving(recording_name, store))
    }

    /// Find the active pairing on the recording machine for `(transcript_id, epoch)`.
    ///
    /// # Errors
    /// Fails if the trust store is corrupt or unreadable.
    pub fn find_active_recording(
        &self,
        transcript_id: &str,
        epoch: u64,
    ) -> io::Result<Option<PairingRecord>> {
        self.with_lock(|lock| lock.find_active_recording(transcript_id, epoch))
    }

    /// Stop using an approving key before waiting for a far acknowledgement.
    /// # Errors
    /// Fails if the approving record cannot be read or disabled.
    pub(crate) fn stop_approving(
        &self,
        transcript_id: &str,
        epoch: u64,
        at: jiff::Timestamp,
    ) -> io::Result<PairingRecord> {
        self.with_lock(|_| {
            let mut file = self.load_unlocked()?;
            let record = find_approving_mut(&mut file, transcript_id, epoch)?;
            let previous = record.clone();
            if record.is_active() {
                record.status = PairStatus::RevocationPending { at: at.to_string() };
                self.save_unlocked(&file)?;
            }
            Ok(previous)
        })
    }

    /// Disable and destroy the approving key, recording `Revoked` only when acknowledged.
    ///
    /// # Errors
    /// Fails if the pairing is not found or key destruction fails.
    pub fn revoke_approving(
        &self,
        transcript_id: &str,
        epoch: u64,
        provider: &dyn KeyProvider,
        acknowledged: bool,
        at: jiff::Timestamp,
    ) -> io::Result<PairingRecord> {
        self.stop_approving(transcript_id, epoch, at)?;
        self.with_lock(|_| {
            let mut file = self.load_unlocked()?;
            let record = find_approving_mut(&mut file, transcript_id, epoch)?;
            provider.destroy(&record.key_handle)?;
            if acknowledged && !matches!(record.status, PairStatus::Revoked { .. }) {
                record.status = PairStatus::Revoked {
                    at: at.to_string(),
                    by: Direction::Approving,
                };
                let updated = record.clone();
                self.save_unlocked(&file)?;
                return Ok(updated);
            }
            Ok(record.clone())
        })
    }

    /// Revoke a pairing on the recording machine (retaining historical verification keys).
    ///
    /// # Errors
    /// Fails if the pairing is not found.
    pub fn revoke_recording(
        &self,
        transcript_id: &str,
        epoch: u64,
        by: Direction,
        at: jiff::Timestamp,
    ) -> io::Result<PairingRecord> {
        self.with_lock(|lock| lock.revoke_recording(transcript_id, epoch, by, at))
    }
}

fn find_approving_mut<'a>(
    file: &'a mut TrustFile,
    transcript_id: &str,
    epoch: u64,
) -> io::Result<&'a mut PairingRecord> {
    file.pairings
        .iter_mut()
        .find(|p| {
            p.transcript_id == transcript_id
                && p.epoch == epoch
                && p.local_role == Direction::Approving
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Approving pairing not found"))
}

/// Helper to create a fresh `PairContribution` with a newly generated key and 256-bit nonce.
///
/// # Errors
/// Fails if key generation, randomness, or validation fails.
pub fn new_contribution(
    role: Direction,
    name: impl Into<String>,
    endpoint_id: impl Into<String>,
    key_handle: &str,
    store: impl Into<String>,
    projects: Vec<String>,
    provider: &dyn KeyProvider,
) -> io::Result<PairContribution> {
    let public_key = provider.generate(key_handle)?;
    let nonce = random_nonce_256()?;
    let contrib = PairContribution {
        role,
        name: name.into(),
        endpoint_id: endpoint_id.into(),
        public_key,
        nonce,
        store: store.into(),
        projects,
    };
    contrib.validate()?;
    Ok(contrib)
}

/// Helper to build a `PairingRecord` from a verified ceremony.
///
/// # Errors
/// Fails if transcript hashing or key ID computation fails.
pub fn build_record(
    transcript: &PairTranscript,
    local_role: Direction,
    key_handle: impl Into<String>,
    approving_confirmation: String,
    recording_confirmation: String,
) -> io::Result<PairingRecord> {
    Ok(PairingRecord {
        version: 1,
        transcript_id: transcript.transcript_id()?,
        fingerprint: transcript.fingerprint()?,
        epoch: transcript.epoch,
        local_role,
        approving_name: transcript.approving.name.clone(),
        recording_name: transcript.recording.name.clone(),
        approving_endpoint_id: transcript.approving.endpoint_id.clone(),
        recording_endpoint_id: transcript.recording.endpoint_id.clone(),
        approving_key: transcript.approving.public_key.clone(),
        approving_key_id: key_id(&transcript.approving.public_key)?,
        recording_key: transcript.recording.public_key.clone(),
        recording_key_id: key_id(&transcript.recording.public_key)?,
        key_handle: key_handle.into(),
        store: transcript.recording.store.clone(),
        projects: transcript.recording.projects.clone(),
        status: PairStatus::Active,
        created_at: transcript.created_at.clone(),
        approving_confirmation,
        recording_confirmation,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull::signed::crypto::MemoryKeyProvider;

    fn run_pair(
        app_keys: &MemoryKeyProvider,
        rec_keys: &MemoryKeyProvider,
        epoch: u64,
        now: jiff::Timestamp,
    ) -> (PairTranscript, PairingRecord, PairingRecord) {
        let projects = vec!["docket".into(), "skills".into(), "dotfiles".into()];
        let app_contrib = new_contribution(
            Direction::Approving,
            "my_mac",
            "ep-my-mac",
            "pair-1-app",
            "store-desktop",
            projects.clone(),
            app_keys,
        )
        .expect("app contrib");
        let rec_contrib = new_contribution(
            Direction::Recording,
            "desktop",
            "ep-desktop",
            "pair-1-rec",
            "store-desktop",
            projects,
            rec_keys,
        )
        .expect("rec contrib");
        let app_commit = app_contrib.commitment().expect("app commit");
        let rec_commit = rec_contrib.commitment().expect("rec commit");
        let transcript = PairTranscript::build(
            epoch,
            app_contrib,
            &app_commit,
            rec_contrib,
            &rec_commit,
            now,
        )
        .expect("transcript");
        let app_conf = transcript
            .sign_confirmation(app_keys, "pair-1-app")
            .expect("app conf");
        let rec_conf = transcript
            .sign_confirmation(rec_keys, "pair-1-rec")
            .expect("rec conf");
        let app_rec = build_record(
            &transcript,
            Direction::Approving,
            "pair-1-app",
            app_conf.clone(),
            rec_conf.clone(),
        )
        .expect("app rec");
        let rec_rec = build_record(
            &transcript,
            Direction::Recording,
            "pair-1-rec",
            app_conf,
            rec_conf,
        )
        .expect("rec rec");
        (transcript, app_rec, rec_rec)
    }

    #[test]
    fn pairing_ceremony_verifies_and_rejects_expiry() {
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let (transcript, app_rec, rec_rec) = run_pair(&app_keys, &rec_keys, 1, now);
        assert_eq!(transcript.fingerprint().expect("fp").len(), 39);
        let app_pos = transcript
            .sign_possession(&app_keys, "pair-1-app")
            .expect("app pos");
        let rec_pos = transcript
            .sign_possession(&rec_keys, "pair-1-rec")
            .expect("rec pos");
        transcript
            .verify_ceremony(
                &app_pos,
                &rec_pos,
                &app_rec.approving_confirmation,
                &rec_rec.recording_confirmation,
                now,
            )
            .expect("verify ceremony");
        let late = now
            .checked_add(jiff::Span::new().seconds(121))
            .expect("late");
        assert!(
            transcript
                .verify_ceremony(
                    &app_pos,
                    &rec_pos,
                    &app_rec.approving_confirmation,
                    &rec_rec.recording_confirmation,
                    late,
                )
                .is_err()
        );
    }

    #[test]
    fn revocation_destroys_approving_key_and_retains_recording_history() {
        let dir = tempfile::tempdir().expect("tempdir");
        let app_store = TrustStore::new(dir.path().join("approving"));
        let rec_store = TrustStore::new(dir.path().join("recording"));
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let epoch = rec_store.allocate_epoch().expect("epoch");
        assert_eq!(epoch, 1);
        let now = jiff::Timestamp::now();
        let (_transcript, app_rec, rec_rec) = run_pair(&app_keys, &rec_keys, epoch, now);
        app_store.pin(app_rec.clone()).expect("pin app");
        rec_store.pin(rec_rec.clone()).expect("pin rec");
        assert!(rec_store.pin(rec_rec.clone()).is_err());

        let notice = RevocationNotice::sign(&app_rec, &app_keys, now).expect("notice");
        notice.verify(&rec_rec).expect("verify notice");
        let _revoked_app = app_store
            .revoke_approving(&app_rec.transcript_id, app_rec.epoch, &app_keys, true, now)
            .expect("revoke app");
        assert!(app_keys.public_key("pair-1-app").is_none());
        let _revoked_rec = rec_store
            .revoke_recording(
                &rec_rec.transcript_id,
                rec_rec.epoch,
                Direction::Approving,
                now,
            )
            .expect("revoke rec");
        assert!(
            rec_store
                .find_active_recording(&rec_rec.transcript_id, rec_rec.epoch)
                .expect("find active")
                .is_none()
        );
        assert!(
            rec_store
                .find_historical(&rec_rec.transcript_id, rec_rec.epoch)
                .expect("find hist")
                .is_some()
        );
    }
}
