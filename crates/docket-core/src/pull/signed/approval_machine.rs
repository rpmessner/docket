//! Signed far approval card & click lifecycle state machine (`docket-vbl`).
//!
//! Only `Ready` permits owner activation. Only a verified current receipt transitions
//! to `Receipt`. Reply loss moves to `Unknown` (lookup only, never resend).

docket_fsm::machine! {
    states { Setup, Ready, Busy, Unknown, Receipt, Refused }
    events {
        TrustReady,
        TrustLost,
        OwnerActivate,
        VerifiedReceipt,
        VerifiedRefusal,
        ReplyLost,
        Refresh,
        NewHead,
    }
    effects {
        FreezeAndRequestChallenge,
        RecordVerifiedReceipt,
        ShowRefusal,
        MarkUnknownForLookup,
        RefreshSnapshot,
        ResetForNewHead,
    }
    refusals {
        NotReadyToActivate,
        AlreadyInFlight,
        NoPendingAttempt,
        RefreshRequired,
        AlreadyApproved,
    }
    transitions {
        Setup + TrustReady => Ready / [];
        Setup + Refresh => Setup / [RefreshSnapshot];
        Setup + NewHead => Setup / [ResetForNewHead];
        Setup + TrustLost => Setup / [];

        Ready + OwnerActivate => Busy / [FreezeAndRequestChallenge];
        Ready + TrustLost => Setup / [];
        Ready + Refresh => Ready / [RefreshSnapshot];
        Ready + NewHead => Setup / [ResetForNewHead];
        Ready + TrustReady => Ready / [];

        Busy + VerifiedReceipt => Receipt / [RecordVerifiedReceipt];
        Busy + VerifiedRefusal => Refused / [ShowRefusal];
        Busy + ReplyLost => Unknown / [MarkUnknownForLookup];

        Unknown + VerifiedReceipt => Receipt / [RecordVerifiedReceipt];
        Unknown + VerifiedRefusal => Refused / [ShowRefusal];
        Unknown + Refresh => Unknown / [RefreshSnapshot];

        Refused + Refresh => Setup / [RefreshSnapshot];
        Refused + NewHead => Setup / [ResetForNewHead];
        Refused + TrustLost => Setup / [];

        Receipt + NewHead => Setup / [ResetForNewHead];
        Receipt + Refresh => Receipt / [RefreshSnapshot];
        Receipt + TrustLost => Receipt / [];
    }
    refuse {
        Setup + OwnerActivate => NotReadyToActivate;
        Setup + VerifiedReceipt => NoPendingAttempt;
        Setup + VerifiedRefusal => NoPendingAttempt;
        Setup + ReplyLost => NoPendingAttempt;

        Ready + VerifiedReceipt => NoPendingAttempt;
        Ready + VerifiedRefusal => NoPendingAttempt;
        Ready + ReplyLost => NoPendingAttempt;

        Busy + TrustReady => AlreadyInFlight;
        Busy + TrustLost => AlreadyInFlight;
        Busy + OwnerActivate => AlreadyInFlight;
        Busy + Refresh => AlreadyInFlight;
        Busy + NewHead => AlreadyInFlight;

        Unknown + TrustReady => AlreadyInFlight;
        Unknown + TrustLost => AlreadyInFlight;
        Unknown + OwnerActivate => AlreadyInFlight;
        Unknown + ReplyLost => AlreadyInFlight;
        Unknown + NewHead => AlreadyInFlight;

        Refused + TrustReady => RefreshRequired;
        Refused + OwnerActivate => RefreshRequired;
        Refused + VerifiedReceipt => NoPendingAttempt;
        Refused + VerifiedRefusal => NoPendingAttempt;
        Refused + ReplyLost => NoPendingAttempt;

        Receipt + TrustReady => AlreadyApproved;
        Receipt + OwnerActivate => AlreadyApproved;
        Receipt + VerifiedReceipt => AlreadyApproved;
        Receipt + VerifiedRefusal => AlreadyApproved;
        Receipt + ReplyLost => AlreadyApproved;
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, Refused, State, TABLE, step};

    #[test]
    fn only_ready_permits_activation() {
        for state in [
            State::Setup,
            State::Ready,
            State::Busy,
            State::Unknown,
            State::Receipt,
            State::Refused,
        ] {
            let result = step(state, Event::OwnerActivate);
            if state == State::Ready {
                assert!(matches!(
                    result,
                    Ok(n) if n.to == State::Busy && n.effects == [Effect::FreezeAndRequestChallenge]
                ));
            } else {
                assert!(result.is_err(), "{state:?} must not allow activation");
            }
        }
    }

    #[test]
    fn only_busy_or_unknown_can_reach_receipt() {
        for state in [
            State::Setup,
            State::Ready,
            State::Refused,
            State::Receipt,
        ] {
            assert!(step(state, Event::VerifiedReceipt).is_err());
        }
        for state in [State::Busy, State::Unknown] {
            assert!(matches!(
                step(state, Event::VerifiedReceipt),
                Ok(n) if n.to == State::Receipt && n.effects == [Effect::RecordVerifiedReceipt]
            ));
        }
    }

    #[test]
    fn revocation_in_receipt_preserves_existing_approval() {
        assert!(matches!(
            step(State::Receipt, Event::TrustLost),
            Ok(n) if n.to == State::Receipt && n.effects.is_empty()
        ));
    }

    #[test]
    fn refused_requires_refresh_before_new_attempt() {
        assert_eq!(
            step(State::Refused, Event::OwnerActivate),
            Err(Refused::RefreshRequired)
        );
        assert_eq!(
            step(State::Refused, Event::TrustReady),
            Err(Refused::RefreshRequired)
        );
        assert!(matches!(
            step(State::Refused, Event::Refresh),
            Ok(n) if n.to == State::Setup
        ));
        assert_ne!(TABLE, []);
    }
}
