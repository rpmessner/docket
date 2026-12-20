//! Signed far pull request approval (`docket-vbl`).
//!
//! Any paired direction is supported (`<approving window> -> <recording machine>`,
//! e.g. `my_mac -> desktop`). Production signing and verification fail closed by
//! default until Rule 1 platform isolation and non-exportable hardware key providers
//! are verified on both hosts.
pub mod approval_machine;
pub mod crypto;
pub mod exchange;
pub mod exchange_wire;
pub mod pair;
pub mod pairing_machine;
pub mod protocol;

pub use crypto::{
    DeploymentGate, IsolationStatus, KeyProvider, MemoryKeyProvider, UnavailableKeyProvider,
};
pub use jiff::Timestamp;
pub use pair::{
    Direction, PairContribution, PairStatus, PairTranscript, PairingRecord, RevocationNotice,
    TrustLock, TrustStore,
};
pub use protocol::{
    APPROVE_PROTOCOL, ApprovalJournal, ApproveArgs, ApproveOutcome, CHALLENGE_TTL_SECS, Challenge,
    ChallengeTarget, DesignDigest, JournalBinding, JournalEntry, JournalEntryState, PullLifecycle,
    ReviewSnapshot, SignedApproveRequest, SignedChallenge, SignedReview, SignedStatusReply,
    StatusReplyInput,
};
