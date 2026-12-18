//! Directed pairing lifecycle state machine (`docket-vbl`).
//!
//! Each pairing is strictly one-directional (`<approving window> -> <recording machine>`).
//! Effects are returned as data and applied outside this table.

docket_fsm::machine! {
    states { Off, Compare, Paired, Revoked }
    events {
        StartPairing,
        ConfirmBoth,
        CancelOrMismatch,
        Timeout,
        LocalStop,
        FarRevoke,
    }
    effects {
        GenerateProvisionalKey,
        PinConfirmedPair,
        DiscardProvisional,
        DisableSigningAndDestroyKey,
        RevokeEpochAndChallenges,
    }
    refusals {
        AlreadyPairing,
        NotComparing,
        NotPaired,
        EpochRetired,
    }
    transitions {
        Off + StartPairing => Compare / [GenerateProvisionalKey];
        Compare + ConfirmBoth => Paired / [PinConfirmedPair];
        Compare + CancelOrMismatch => Off / [DiscardProvisional];
        Compare + Timeout => Off / [DiscardProvisional];
        Paired + LocalStop => Revoked / [DisableSigningAndDestroyKey];
        Paired + FarRevoke => Revoked / [RevokeEpochAndChallenges];
    }
    refuse {
        Compare + StartPairing => AlreadyPairing;
        Paired + StartPairing => AlreadyPairing;
        Revoked + StartPairing => EpochRetired;
        Off + ConfirmBoth => NotComparing;
        Paired + ConfirmBoth => NotComparing;
        Revoked + ConfirmBoth => EpochRetired;
        Off + CancelOrMismatch => NotComparing;
        Paired + CancelOrMismatch => NotComparing;
        Revoked + CancelOrMismatch => EpochRetired;
        Off + Timeout => NotComparing;
        Paired + Timeout => NotComparing;
        Revoked + Timeout => EpochRetired;
        Off + LocalStop => NotPaired;
        Compare + LocalStop => NotPaired;
        Revoked + LocalStop => EpochRetired;
        Off + FarRevoke => NotPaired;
        Compare + FarRevoke => NotPaired;
        Revoked + FarRevoke => EpochRetired;
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, Refused, State, TABLE, step};

    #[test]
    fn pairing_happy_path_and_revocation() {
        let next = step(State::Off, Event::StartPairing);
        assert!(
            matches!(next, Ok(n) if n.to == State::Compare && n.effects == [Effect::GenerateProvisionalKey])
        );
        let next = step(State::Compare, Event::ConfirmBoth);
        assert!(
            matches!(next, Ok(n) if n.to == State::Paired && n.effects == [Effect::PinConfirmedPair])
        );
        let next = step(State::Paired, Event::FarRevoke);
        assert!(
            matches!(next, Ok(n) if n.to == State::Revoked && n.effects == [Effect::RevokeEpochAndChallenges])
        );
        // Retired epochs can never be reused.
        for event in [
            Event::StartPairing,
            Event::ConfirmBoth,
            Event::CancelOrMismatch,
            Event::Timeout,
            Event::LocalStop,
            Event::FarRevoke,
        ] {
            assert_eq!(step(State::Revoked, event), Err(Refused::EpochRetired));
        }
        assert_ne!(TABLE, []);
    }

    #[test]
    fn mismatch_or_timeout_discards_provisional_state() {
        for event in [Event::CancelOrMismatch, Event::Timeout] {
            let next = step(State::Compare, event);
            assert!(
                matches!(next, Ok(n) if n.to == State::Off && n.effects == [Effect::DiscardProvisional])
            );
        }
    }
}
