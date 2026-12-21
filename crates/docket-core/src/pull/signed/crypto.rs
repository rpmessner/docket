//! P-256 ECDSA/SHA-256 signing, RFC 8785 canonical JSON, domain separation,
//! strict unpadded base64url encoding, and the key-provider / isolation gate seam.
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use p256::ecdsa::{
    Signature, SigningKey, VerifyingKey,
    signature::{Signer as _, Verifier as _},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    io,
    sync::{Arc, Mutex},
};

pub const DOMAIN_PAIR_COMMIT: &str = "docket-pair-commit/1";
pub const DOMAIN_PAIR_POSSESS: &str = "docket-pair-possess/1";
pub const DOMAIN_PAIR_CONFIRM: &str = "docket-pair-confirm/1";
pub const DOMAIN_PAIR_REVOKE: &str = "docket-pair-revoke/1";
pub const DOMAIN_REVIEW_SNAPSHOT: &str = "docket-review-snapshot/1";
pub const DOMAIN_APPROVE_CHALLENGE: &str = "docket-approve-challenge/1";
pub const DOMAIN_APPROVE_CLICK: &str = "docket-approve-click/1";
pub const DOMAIN_APPROVE_OUTCOME: &str = "docket-approve-outcome/1";
pub const DOMAIN_APPROVE_RECEIPT: &str = "docket-approve-receipt/2";

/// Result of checking Rule 1 host isolation and non-exportable key provider policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IsolationStatus {
    Verified { provider: String },
    Unverified { reason: String },
}

impl IsolationStatus {
    #[must_use]
    pub fn is_verified(&self) -> bool {
        matches!(self, Self::Verified { .. })
    }
}

/// Deployment gate for Rule 1 (`docket-q-48bf40d57af0249a` / `docket-q-c8de38372ce1b5c7`).
///
/// The default production gate fails closed until both platform agent confinement
/// and a non-exportable hardware key provider are verified on the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeploymentGate {
    status: IsolationStatus,
}

impl Default for DeploymentGate {
    fn default() -> Self {
        Self::production_fail_closed()
    }
}

impl DeploymentGate {
    #[must_use]
    pub fn production_fail_closed() -> Self {
        Self {
            status: IsolationStatus::Unverified {
                reason: "Platform agent isolation and non-exportable hardware key provider are not enabled on this host"
                    .into(),
            },
        }
    }

    /// Construct a verified gate for explicit scratch/test environments.
    #[must_use]
    pub fn verified_for_provider(provider: impl Into<String>) -> Self {
        Self {
            status: IsolationStatus::Verified {
                provider: provider.into(),
            },
        }
    }

    #[must_use]
    pub fn status(&self) -> &IsolationStatus {
        &self.status
    }

    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.status.is_verified()
    }
}

/// Non-exportable per-pair key provider boundary.
pub trait KeyProvider: Send + Sync + std::fmt::Debug {
    /// Generate a fresh P-256 keypair bound to `handle` and return its canonical
    /// unpadded base64url compressed SEC1 public key.
    ///
    /// # Errors
    /// Fails if the provider cannot generate or store the key.
    fn generate(&self, handle: &str) -> io::Result<String>;

    /// Sign `domain || 0x00 || canonical_json` with the key for `handle`,
    /// returning a fixed-width 64-byte low-S P-256 signature as unpadded base64url.
    ///
    /// # Errors
    /// Fails if the key does not exist or signing is refused.
    fn sign(&self, handle: &str, domain: &str, canonical: &[u8]) -> io::Result<String>;

    /// Destroy the private key for `handle` immediately.
    ///
    /// # Errors
    /// Fails if the provider cannot destroy the key.
    fn destroy(&self, handle: &str) -> io::Result<()>;

    /// Return the public key for `handle` if it exists.
    #[must_use]
    fn public_key(&self, handle: &str) -> Option<String>;
}

/// Production fail-closed provider: refuses every operation until platform
/// hardware-backed providers (Secure Enclave on macOS, TPM on Linux) are provisioned.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableKeyProvider;

impl KeyProvider for UnavailableKeyProvider {
    fn generate(&self, _handle: &str) -> io::Result<String> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "No verified non-exportable key provider is configured on this host",
        ))
    }

    fn sign(&self, _handle: &str, _domain: &str, _canonical: &[u8]) -> io::Result<String> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "No verified non-exportable key provider is configured on this host",
        ))
    }

    fn destroy(&self, _handle: &str) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Cannot verify key deletion: no hardware key provider is configured on this host",
        ))
    }

    fn public_key(&self, _handle: &str) -> Option<String> {
        None
    }
}

/// In-memory P-256 software provider strictly for scratch homes and tests.
#[derive(Clone, Debug, Default)]
pub struct MemoryKeyProvider {
    keys: Arc<Mutex<BTreeMap<String, SigningKey>>>,
}

impl MemoryKeyProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl KeyProvider for MemoryKeyProvider {
    fn generate(&self, handle: &str) -> io::Result<String> {
        let mut raw = [0_u8; 32];
        let key = loop {
            getrandom::fill(&mut raw).map_err(io::Error::other)?;
            if let Ok(sk) = SigningKey::from_bytes(&raw.into()) {
                break sk;
            }
        };
        let pub_b64 = encode_verifying_key(key.verifying_key());
        let mut guard = self
            .keys
            .lock()
            .map_err(|_error| io::Error::other("Key provider lock poisoned"))?;
        guard.insert(handle.to_owned(), key);
        Ok(pub_b64)
    }

    fn sign(&self, handle: &str, domain: &str, canonical: &[u8]) -> io::Result<String> {
        let guard = self
            .keys
            .lock()
            .map_err(|_error| io::Error::other("Key provider lock poisoned"))?;
        let key = guard
            .get(handle)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Signing key not found"))?;
        let payload = domain_message(domain, canonical);
        let sig: Signature = key.sign(&payload);
        let low_s = sig.normalize_s();
        Ok(URL_SAFE_NO_PAD.encode(low_s.to_bytes()))
    }

    fn destroy(&self, handle: &str) -> io::Result<()> {
        let mut guard = self
            .keys
            .lock()
            .map_err(|_error| io::Error::other("Key provider lock poisoned"))?;
        let _removed = guard.remove(handle);
        Ok(())
    }

    fn public_key(&self, handle: &str) -> Option<String> {
        let Ok(guard) = self.keys.lock() else {
            return None;
        };
        guard
            .get(handle)
            .map(|k| encode_verifying_key(k.verifying_key()))
    }
}

/// Encode a P-256 verifying key as unpadded base64url compressed SEC1 bytes (33 bytes).
#[must_use]
pub fn encode_verifying_key(key: &VerifyingKey) -> String {
    let encoded = key.to_sec1_point(true);
    URL_SAFE_NO_PAD.encode(encoded.as_bytes())
}

/// Decode a canonical unpadded base64url compressed SEC1 P-256 public key.
///
/// # Errors
/// Rejects non-canonical base64url, wrong length, or invalid curve points.
pub fn decode_verifying_key(encoded: &str) -> io::Result<VerifyingKey> {
    let bytes = decode_b64url_strict(encoded)?;
    if bytes.len() != 33 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Public key must be 33 compressed SEC1 bytes",
        ));
    }
    VerifyingKey::from_sec1_bytes(&bytes)
        .map_err(|_error| io::Error::new(io::ErrorKind::InvalidData, "Invalid P-256 public key"))
}

/// SHA-256 hex digest of the canonical compressed public key bytes.
///
/// # Errors
/// Fails if `public_key_b64` is not a valid canonical P-256 public key.
pub fn key_id(public_key_b64: &str) -> io::Result<String> {
    let key = decode_verifying_key(public_key_b64)?;
    let bytes = key.to_sec1_point(true);
    Ok(sha256_hex(bytes.as_bytes()))
}

/// Verify a fixed-width 64-byte low-S P-256 signature over `domain || 0x00 || canonical`.
///
/// # Errors
/// Rejects invalid keys, non-canonical base64url, high-S signatures, or failed verification.
pub fn verify_signature(
    public_key_b64: &str,
    domain: &str,
    canonical: &[u8],
    signature_b64: &str,
) -> io::Result<()> {
    let key = decode_verifying_key(public_key_b64)?;
    let sig_bytes = decode_b64url_strict(signature_b64)?;
    if sig_bytes.len() != 64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Signature must be 64 fixed-width bytes",
        ));
    }
    let sig = Signature::from_slice(&sig_bytes).map_err(|_error| {
        io::Error::new(io::ErrorKind::InvalidData, "Malformed P-256 signature")
    })?;
    // Enforce canonical low-S form strictly.
    if sig.normalize_s() != sig {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Non-canonical high-S signature rejected",
        ));
    }
    let payload = domain_message(domain, canonical);
    key.verify(&payload, &sig).map_err(|_error| {
        io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Signature verification failed",
        )
    })
}

/// Generate a 256-bit cryptographically random nonce as unpadded base64url.
///
/// # Errors
/// Requires OS randomness.
pub fn random_nonce_256() -> io::Result<String> {
    let mut raw = [0_u8; 32];
    getrandom::fill(&mut raw).map_err(io::Error::other)?;
    Ok(URL_SAFE_NO_PAD.encode(raw))
}

/// Validate a 256-bit unpadded base64url nonce.
#[must_use]
pub fn valid_nonce_256(nonce: &str) -> bool {
    decode_b64url_strict(nonce).is_ok_and(|b| b.len() == 32)
}

/// Strict unpadded base64url decoder that rejects padding or non-canonical trailing bits.
///
/// # Errors
/// Returns `InvalidData` if the input is not canonical unpadded base64url.
pub fn decode_b64url_strict(encoded: &str) -> io::Result<Vec<u8>> {
    if encoded.is_empty() || encoded.contains('=') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected non-empty unpadded base64url",
        ));
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|_error| io::Error::new(io::ErrorKind::InvalidData, "Invalid base64url"))?;
    if URL_SAFE_NO_PAD.encode(&bytes) != encoded {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Non-canonical base64url encoding",
        ));
    }
    Ok(bytes)
}

/// Construct `domain || 0x00 || canonical`.
#[must_use]
pub fn domain_message(domain: &str, canonical: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        domain
            .len()
            .saturating_add(1)
            .saturating_add(canonical.len()),
    );
    out.extend_from_slice(domain.as_bytes());
    out.push(0);
    out.extend_from_slice(canonical);
    out
}

/// Lowercase hex SHA-256 digest.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ignored = write!(out, "{b:02x}");
    }
    out
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CanonicalNode {
    Null,
    Bool(bool),
    Int(i64),
    Uint(u64),
    Str(String),
    Array(Vec<Self>),
    Object(BTreeMap<String, Self>),
}

/// Serialize a value to canonical RFC 8785 JSON bytes (keys sorted lexicographically
/// by UTF-16 code units, compact representation, no floats allowed).
///
/// # Errors
/// Fails if serialization fails or encounters a floating-point number.
pub fn canonical_json(value: &impl Serialize) -> io::Result<Vec<u8>> {
    let raw = serde_json::to_vec(value).map_err(io::Error::other)?;
    let node: CanonicalNode = serde_json::from_slice(&raw).map_err(|_error| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Floating-point or unsupported JSON value in signed payload",
        )
    })?;
    let mut out = Vec::with_capacity(raw.len());
    write_canonical(&node, &mut out)?;
    Ok(out)
}

fn write_canonical(val: &CanonicalNode, out: &mut Vec<u8>) -> io::Result<()> {
    match val {
        CanonicalNode::Null => out.extend_from_slice(b"null"),
        CanonicalNode::Bool(true) => out.extend_from_slice(b"true"),
        CanonicalNode::Bool(false) => out.extend_from_slice(b"false"),
        CanonicalNode::Int(n) => out.extend_from_slice(n.to_string().as_bytes()),
        CanonicalNode::Uint(n) => out.extend_from_slice(n.to_string().as_bytes()),
        CanonicalNode::Str(s) => {
            serde_json::to_writer(&mut *out, s).map_err(io::Error::other)?;
        }
        CanonicalNode::Array(items) => {
            out.push(b'[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(b',');
                }
                write_canonical(item, out)?;
            }
            out.push(b']');
        }
        CanonicalNode::Object(map) => {
            // RFC 8785 sorts object keys by UTF-16 code units.
            let mut entries: Vec<(&String, &CanonicalNode)> = map.iter().collect();
            entries.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
            out.push(b'{');
            for (idx, (k, v)) in entries.into_iter().enumerate() {
                if idx > 0 {
                    out.push(b',');
                }
                serde_json::to_writer(&mut *out, k).map_err(io::Error::other)?;
                out.push(b':');
                write_canonical(v, out)?;
            }
            out.push(b'}');
        }
    }
    Ok(())
}

/// Constrained display name for a paired machine (1..=64 ASCII `[A-Za-z0-9._-]`,
/// cannot start with `-`).
#[must_use]
pub fn valid_peer_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;

    #[test]
    fn sign_and_verify_round_trip_and_domain_separation() {
        #[derive(Serialize)]
        struct Pair<'a> {
            b: u32,
            a: &'a str,
        }
        let provider = MemoryKeyProvider::new();
        let pub_key = provider.generate("test-key").expect("generate key");
        assert_ne!(pub_key, "");
        let id = key_id(&pub_key).expect("key id");
        assert_eq!(id.len(), 64);

        let payload = canonical_json(&Pair { b: 1, a: "x" }).expect("canonical json");
        assert_eq!(payload, br#"{"a":"x","b":1}"#);

        let sig = provider
            .sign("test-key", DOMAIN_APPROVE_CLICK, &payload)
            .expect("sign");
        assert!(verify_signature(&pub_key, DOMAIN_APPROVE_CLICK, &payload, &sig).is_ok());
        // Cross-domain reuse must fail.
        assert!(verify_signature(&pub_key, DOMAIN_APPROVE_CHALLENGE, &payload, &sig).is_err());
        // Mutated payload must fail.
        assert!(
            verify_signature(&pub_key, DOMAIN_APPROVE_CLICK, br#"{"a":"y","b":1}"#, &sig).is_err()
        );
    }

    #[test]
    fn production_gate_fails_closed_by_default() {
        let gate = DeploymentGate::default();
        assert!(!gate.is_enabled());
        let provider = UnavailableKeyProvider;
        assert!(provider.generate("k").is_err());
        assert!(provider.sign("k", DOMAIN_APPROVE_CLICK, b"{}").is_err());
    }

    #[test]
    fn canonical_json_rejects_floats_and_sorts_keys() {
        #[derive(Serialize)]
        struct S {
            z: u32,
            a: u32,
        }
        #[derive(Serialize)]
        struct F {
            x: f64,
        }
        let bytes = canonical_json(&S { z: 2, a: 1 }).expect("canonical");
        assert_eq!(bytes, br#"{"a":1,"z":2}"#);
        assert!(canonical_json(&F { x: 1.5 }).is_err());
    }

    #[test]
    fn peer_name_constraints() {
        assert!(valid_peer_name("my_mac"));
        assert!(valid_peer_name("desktop"));
        assert!(valid_peer_name("work-mac.local"));
        assert!(!valid_peer_name(""));
        assert!(!valid_peer_name("-bad"));
        assert!(!valid_peer_name("has space"));
        assert!(!valid_peer_name("bad/slash"));
    }
}
