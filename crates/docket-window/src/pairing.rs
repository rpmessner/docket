//! Window pairing ceremony for far approval (`docket-6wr`, protocol `docket-vbl`).
//!
//! The sheet's flow is one explicit table. Effects are data and run outside `step`.
//! The exchange with the other window is behind [`Peer`]; production wires
//! [`Unavailable`], so nothing is started until `docket-6sw` supplies a transport.

use docket_core::pull::signed::{Direction, PairingRecord, TrustStore};
use std::{
    collections::BTreeSet,
    io,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

docket_fsm::machine! {
    states { Closed, Start, Connecting, Compare, Waiting, Paired, UnpairConfirm, RevocationPending, Expired, Failed }
    events { Open, Receive, Begin, Ready, Unreachable, Confirm, ConfirmAfterPeer, PeerConfirmed, Timeout, Cancel, ClickUnpair, ConfirmUnpair, ConfirmUnpairOffline, Retry }
    effects { Exchange, Discard, SendConfirmation, PinConfirmedPair, RevokeAndDestroy, DisableSigningAndDestroyKey }
    refusals { AlreadyOpen, Inactive }
    transitions {
        Closed + Open => Start;
        Closed + Receive => Compare;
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
        Start | Connecting | Compare | Waiting | Paired | UnpairConfirm | RevocationPending | Expired | Failed + Receive => AlreadyOpen;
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

    /// A pairing request from an approving window waiting for this machine to compare.
    /// Read-only and cheap; the badge on Pairing reads it on each frame.
    fn incoming(&self) -> Option<Incoming>;
}

/// A pairing request received by the recording machine (`docket-6sw` fills this in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Incoming {
    pub(crate) approving: String,
    pub(crate) projects: Vec<String>,
    pub(crate) code: String,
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

    fn incoming(&self) -> Option<Incoming> {
        None
    }
}

/// Window-side ceremony window after both screens show the code (`PAIR_CONFIRM_WINDOW_SECS`).
const CONFIRM_WINDOW: Duration = Duration::from_secs(120);

/// Memory-only ceremony state for the sheet. Nothing here is persisted before both
/// confirmations verify, and it is discarded on cancel, timeout, or close.
#[derive(Clone)]
pub(crate) struct Sheet {
    pub(crate) state: State,
    /// This window's name. Herdr exposes no name for this machine, so it falls back.
    pub(crate) approving: String,
    pub(crate) recording: String,
    /// Which end of the pairing this window plays.
    pub(crate) role: Direction,
    pub(crate) projects: Vec<String>,
    pub(crate) excluded: BTreeSet<String>,
    pub(crate) code: Option<String>,
    pub(crate) error: Option<String>,
    pub(crate) peer_confirmed: bool,
    pub(crate) deadline: Option<Instant>,
    /// Set by the render pass before the top bar; the Pairing button shows its icon when true.
    pub(crate) collapsed: bool,
    /// Transcript and epoch of the pairing shown in `Paired`, `UnpairConfirm` or `RevocationPending`.
    pub(crate) pair: Option<(String, u64)>,
    /// Trust store root; `None` is the protected default location.
    pub(crate) root: Option<PathBuf>,
    pub(crate) peer: Arc<dyn Peer + Send + Sync>,
}

impl Default for Sheet {
    fn default() -> Self {
        Self {
            state: State::Closed,
            approving: APPROVING_FALLBACK.into(),
            recording: String::new(),
            role: Direction::Approving,
            projects: Vec::new(),
            excluded: BTreeSet::new(),
            code: None,
            error: None,
            peer_confirmed: false,
            deadline: None,
            collapsed: false,
            pair: None,
            root: None,
            peer: Arc::new(Unavailable),
        }
    }
}

/// Shown for this window until Herdr exposes this machine's own name.
pub(crate) const APPROVING_FALLBACK: &str = "this window";

/// Shown for the recording machine until Herdr exposes its own name (see `APPROVING_FALLBACK`).
pub(crate) const RECORDING_FALLBACK: &str = "this machine";

/// Scrim over the window: black at alpha 0x87, matched to the approved pictures (about 0.47 of the baseline).
pub(crate) const SCRIM: u32 = 0x0000_0087;

impl Sheet {
    pub(crate) fn open(&self) -> bool {
        self.state != State::Closed
    }

    /// Tracked projects the owner has left checked for this pairing.
    pub(crate) fn selected(&self) -> Vec<String> {
        self.projects
            .iter()
            .filter(|p| !self.excluded.contains(*p))
            .cloned()
            .collect()
    }

    /// The trust store for this sheet, or the reason it cannot be opened.
    pub(crate) fn store(&self) -> io::Result<TrustStore> {
        match &self.root {
            Some(root) => Ok(TrustStore::new(root.clone())),
            None => TrustStore::default_location(),
        }
    }

    /// Current pairing records; a store that cannot be read shows as no records.
    pub(crate) fn records(&self) -> Vec<PairingRecord> {
        self.store()
            .and_then(|store| store.list())
            .unwrap_or_else(|_| Vec::new())
    }

    /// Recording side: an incoming request moves Closed to Compare with the code to compare.
    pub(crate) fn receive(&mut self, incoming: Incoming) {
        if self.state != State::Closed {
            return;
        }
        self.role = Direction::Recording;
        incoming.approving.clone_into(&mut self.approving);
        RECORDING_FALLBACK.clone_into(&mut self.recording);
        self.projects = incoming.projects;
        self.excluded.clear();
        self.code = Some(incoming.code);
        self.error = None;
        self.peer_confirmed = false;
        self.deadline = Instant::now().checked_add(CONFIRM_WINDOW);
        self.fire(Event::Receive);
    }

    /// Seconds left in the confirmation window, or `None` before the code is shown.
    pub(crate) fn remaining(&self, now: Instant) -> Option<Duration> {
        self.deadline.map(|d| d.saturating_duration_since(now))
    }

    /// Time out a Compare or Waiting ceremony once its window has passed.
    pub(crate) fn tick(&mut self, now: Instant) {
        if matches!(self.state, State::Compare | State::Waiting)
            && self.remaining(now) == Some(Duration::ZERO)
        {
            self.fire(Event::Timeout);
        }
    }

    /// Apply one event through the table, then run its effects. A refused event is a
    /// no-op: the table decides which events a state accepts, and the sheet only shows
    /// buttons for accepted events.
    pub(crate) fn fire(&mut self, event: Event) {
        let Ok(next) = step(self.state, event) else {
            return;
        };
        self.state = next.to;
        if event == Event::PeerConfirmed {
            self.peer_confirmed = true;
        }
        for effect in next.effects {
            self.effect(*effect);
        }
    }

    fn effect(&mut self, effect: Effect) {
        match effect {
            Effect::Exchange => match self.peer.begin(&self.selected()) {
                Ok(code) => {
                    self.code = Some(code);
                    self.error = None;
                    self.deadline = Instant::now().checked_add(CONFIRM_WINDOW);
                    self.fire(Event::Ready);
                }
                Err(e) => {
                    self.error = Some(e.to_string());
                    self.fire(Event::Unreachable);
                }
            },
            Effect::SendConfirmation => {
                if let Err(e) = self.peer.confirm() {
                    self.error = Some(e.to_string());
                }
            }
            Effect::Discard => {
                self.code = None;
                self.deadline = None;
                self.peer_confirmed = false;
            }
            // Pinning the verified transcript and destroying keys need the exchange
            // (`docket-6sw`); the table records them so they cannot be skipped.
            Effect::PinConfirmedPair
            | Effect::RevokeAndDestroy
            | Effect::DisableSigningAndDestroyKey => {}
        }
    }
}

pub(crate) mod sheet;
#[cfg(test)]
mod tests;
