//! Versioned pairing courier messages. No local owner actions are wire operations.
use super::{PairContribution, RevocationNotice};
use serde::{Deserialize, Serialize};
use std::io;

pub const LIMIT: usize = 16 * 1024;
pub const VERSION: u8 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Request {
    pub v: u8,
    pub store: String,
    #[serde(flatten)]
    pub call: Call,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "op",
    content = "body",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Call {
    Hello(Hello),
    Offer(Offer),
    Reveal(Reveal),
    Possess(Possess),
    Status(ProofTarget),
    Commit(Commit),
    Cancel(AttemptId),
    Revoke(Revoke),
}

impl<'de> Deserialize<'de> for Request {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Envelope {
            v: u8,
            store: String,
            op: String,
            body: Body,
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Body {
            Hello(Hello),
            Offer(Offer),
            Reveal(Reveal),
            Possess(Possess),
            Status(ProofTarget),
            Commit(Commit),
            Cancel(AttemptId),
            Revoke(Revoke),
        }
        let Envelope { v, store, op, body } = Envelope::deserialize(input)?;
        let call = match (op.as_str(), body) {
            ("hello", Body::Hello(body)) => Call::Hello(body),
            ("offer", Body::Offer(body)) => Call::Offer(body),
            ("reveal", Body::Reveal(body)) => Call::Reveal(body),
            ("possess", Body::Possess(body)) => Call::Possess(body),
            ("status", Body::Status(body)) => Call::Status(body),
            ("commit", Body::Commit(body)) => Call::Commit(body),
            ("cancel", Body::Cancel(body)) => Call::Cancel(body),
            ("revoke", Body::Revoke(body)) => Call::Revoke(body),
            _ => return Err(serde::de::Error::custom("Invalid pairing operation body")),
        };
        Ok(Self { v, store, call })
    }
}

impl Call {
    #[must_use]
    pub fn operation(&self) -> &'static str {
        match self {
            Self::Hello(_) => "hello",
            Self::Offer(_) => "offer",
            Self::Reveal(_) => "reveal",
            Self::Possess(_) => "possess",
            Self::Status(_) => "status",
            Self::Commit(_) => "commit",
            Self::Cancel(_) => "cancel",
            Self::Revoke(_) => "revoke",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Greeting {
    pub session: String,
    pub recording_endpoint_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttemptId {
    pub session: String,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    pub session: String,
    pub id: String,
    pub projects: Vec<String>,
    pub approving_commitment: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offered {
    pub session: String,
    pub id: String,
    pub recording_commitment: String,
    pub epoch: u64,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reveal {
    pub session: String,
    pub id: String,
    pub approving_contribution: PairContribution,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revealed {
    pub session: String,
    pub id: String,
    pub recording_contribution: PairContribution,
    pub recording_possession: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProofTarget {
    pub session: String,
    pub id: String,
    pub transcript_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Possess {
    pub session: String,
    pub id: String,
    pub transcript_id: String,
    pub approving_possession: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    pub session: String,
    pub id: String,
    pub transcript_id: String,
    pub approving_confirmation: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Compare,
    Confirmed,
    Committed,
}

// Option alone also accepts an absent field. The schema requires explicit nulls.
fn nullable<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    input: D,
) -> Result<Option<T>, D::Error> {
    Option::deserialize(input)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub session: String,
    pub id: String,
    pub transcript_id: String,
    pub state: Stage,
    #[serde(deserialize_with = "nullable")]
    pub recording_confirmation: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub decision: Option<Decision>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub accepted_at: String,
    pub signature: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CancelledState {
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cancelled {
    pub session: String,
    pub id: String,
    pub state: CancelledState,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revoke {
    pub notice: RevocationNotice,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revoked {
    pub transcript_id: String,
    pub epoch: u64,
    pub acknowledgement: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reply<T> {
    pub v: u8,
    pub op: String,
    pub store: String,
    pub result: Verdict<T>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Verdict<T> {
    Ok { body: T },
    Refused { code: Refusal },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    Unavailable,
    Invalid,
    ScopeChanged,
    Busy,
    Inactive,
    ExchangeConflict,
    Cancelled,
    Expired,
    Revoked,
}

impl Refusal {
    #[must_use]
    pub fn error(self) -> io::Error {
        use io::ErrorKind as K;
        let (kind, message) = match self {
            Self::Unavailable => (K::Unsupported, "Pairing exchange is not available"),
            Self::Invalid => (K::InvalidData, "Invalid pairing exchange message"),
            Self::ScopeChanged => (K::PermissionDenied, "Pairing scope changed"),
            Self::Busy => (K::WouldBlock, "Another pairing is in progress"),
            Self::Inactive => (K::NotFound, "Pairing exchange is not active"),
            Self::ExchangeConflict => (K::InvalidData, "Pairing exchange changed"),
            Self::Cancelled => (K::Interrupted, "Pairing was cancelled"),
            Self::Expired => (K::TimedOut, "Pairing confirmation window expired"),
            Self::Revoked => (K::PermissionDenied, "Pairing was revoked"),
        };
        io::Error::new(kind, message)
    }
}

/// # Errors
/// Refuses oversized or invalid messages.
pub fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> io::Result<T> {
    if bytes.len() > LIMIT {
        return Err(Refusal::Invalid.error());
    }
    serde_json::from_slice(bytes).map_err(|_decode| Refusal::Invalid.error())
}

/// # Errors
/// Refuses oversized messages and serialization failures.
pub fn encode(value: &impl Serialize) -> io::Result<Vec<u8>> {
    let bytes = serde_json::to_vec(value)?;
    if bytes.len() > LIMIT {
        return Err(Refusal::Invalid.error());
    }
    Ok(bytes)
}

/// # Errors
/// Rejects malformed, refused or mismatched replies.
pub fn unpack<T: serde::de::DeserializeOwned>(request: &Request, bytes: &[u8]) -> io::Result<T> {
    let reply: Reply<T> = decode(bytes)?;
    if reply.v != VERSION || reply.op != request.call.operation() || reply.store != request.store {
        return Err(Refusal::Invalid.error());
    }
    match reply.result {
        Verdict::Ok { body } => Ok(body),
        Verdict::Refused { code } => Err(code.error()),
    }
}

/// # Errors
/// Refuses oversized replies and serialization failures.
pub fn respond<T: Serialize>(request: &Request, result: Result<T, Refusal>) -> io::Result<Vec<u8>> {
    encode(&Reply {
        v: VERSION,
        op: request.call.operation().into(),
        store: request.store.clone(),
        result: match result {
            Ok(body) => Verdict::Ok { body },
            Err(code) => Verdict::Refused { code },
        },
    })
}
