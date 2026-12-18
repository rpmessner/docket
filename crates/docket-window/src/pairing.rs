//! Window pairing ceremony for far approval (`docket-6wr`, protocol `docket-vbl`).
//!
//! The sheet's flow is one explicit table. Effects are data and run outside `step`.
//! The exchange with the other window is behind [`Peer`]; production wires
//! [`Unavailable`], so nothing is started until `docket-6sw` supplies a transport.

use std::io;

docket_fsm::machine! {
    states { Closed, Start, Connecting, Compare, Waiting, Paired, UnpairConfirm, RevocationPending, Expired, Failed }
    events { Open, Begin, Ready, Unreachable, Confirm, ConfirmAfterPeer, PeerConfirmed, Timeout, Cancel, ClickUnpair, ConfirmUnpair, ConfirmUnpairOffline, Retry }
    effects { Exchange, Discard, SendConfirmation, PinConfirmedPair, RevokeAndDestroy, DisableSigningAndDestroyKey }
    refusals { AlreadyOpen, Inactive }
    transitions {
        Closed + Open => Start;
        Start + Begin => Connecting / [Exchange];
        Connecting + Ready => Compare;
        Connecting + Unreachable => Failed / [Discard];
        Compare + Confirm => Waiting / [SendConfirmation];
        Compare + ConfirmAfterPeer => Paired / [SendConfirmation, PinConfirmedPair];
        Compare + PeerConfirmed => Compare;
        Waiting + PeerConfirmed => Paired / [PinConfirmedPair];
        Compare | Waiting + Timeout => Expired / [Discard];
        Start | Connecting | Compare | Waiting + Cancel => Closed / [Discard];
        Paired | RevocationPending | Expired | Failed + Cancel => Closed;
        UnpairConfirm + Cancel => Paired;
        Paired + ClickUnpair => UnpairConfirm;
        UnpairConfirm + ConfirmUnpair => Closed / [RevokeAndDestroy];
        UnpairConfirm + ConfirmUnpairOffline => RevocationPending / [DisableSigningAndDestroyKey];
        Expired | Failed + Retry => Start;
    }
    refuse {
        Start | Connecting | Compare | Waiting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + Open => AlreadyOpen;
        Closed | Connecting | Compare | Waiting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + Begin => Inactive;
        Closed | Start | Compare | Waiting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + Ready => Inactive;
        Closed | Start | Compare | Waiting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + Unreachable => Inactive;
        Closed | Start | Connecting | Waiting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + Confirm => Inactive;
        Closed | Start | Connecting | Waiting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + ConfirmAfterPeer => Inactive;
        Closed | Start | Connecting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + PeerConfirmed => Inactive;
        Closed | Start | Connecting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + Timeout => Inactive;
        Closed + Cancel => Inactive;
        Closed | Start | Connecting | Compare | Waiting | UnpairConfirm | RevocationPending | Expired | Failed + ClickUnpair => Inactive;
        Closed | Start | Connecting | Compare | Waiting | Paired | RevocationPending | Expired | Failed + ConfirmUnpair => Inactive;
        Closed | Start | Connecting | Compare | Waiting | Paired | RevocationPending | Expired | Failed + ConfirmUnpairOffline => Inactive;
        Closed | Start | Connecting | Compare | Waiting | Paired | UnpairConfirm | RevocationPending + Retry => Inactive;
    }
}

/// Exchange with the other window. The real transport is `docket-6sw`.
pub(crate) trait Peer {
    /// Exchange commitments for `projects` and return the verification code to compare.
    ///
    /// # Errors
    /// Fails when the peer cannot be reached or refuses the exchange.
    fn begin(&self, projects: &[String]) -> io::Result<String>;

    /// Send this window's signed confirmation of the compared transcript.
    ///
    /// # Errors
    /// Fails when the confirmation cannot be delivered.
    fn confirm(&self) -> io::Result<()>;

    /// Ask the far window to revoke the epoch before this window destroys its key.
    /// `Ok` means acknowledged, so the local key may be destroyed at once. `Err` means the
    /// far window is unreachable and revocation must be finished there.
    ///
    /// # Errors
    /// Fails when the far window does not acknowledge the revocation.
    fn revoke(&self, transcript_id: &str, epoch: u64) -> io::Result<()>;
}

/// Production peer while the transport is absent: refuses every exchange.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Unavailable;

const UNAVAILABLE: &str = "Pairing exchange is not available yet (docket-6sw).";

impl Peer for Unavailable {
    fn begin(&self, _projects: &[String]) -> io::Result<String> {
        Err(io::Error::new(io::ErrorKind::Unsupported, UNAVAILABLE))
    }

    fn confirm(&self) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::Unsupported, UNAVAILABLE))
    }

    fn revoke(&self, _transcript_id: &str, _epoch: u64) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::Unsupported, UNAVAILABLE))
    }
}

#[cfg(test)]
mod tests;
