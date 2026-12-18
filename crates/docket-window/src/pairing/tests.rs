use super::{Effect, Event, Peer, Refused, State, Unavailable, step};

fn to(state: State, event: Event) -> State {
    step(state, event).expect("transition").to
}

#[test]
fn both_windows_confirm_and_pin_the_pair() {
    let mut s = State::Closed;
    for event in [Event::Open, Event::Begin, Event::Ready] {
        s = to(s, event);
    }
    assert_eq!(s, State::Compare);
    let next = step(s, Event::ConfirmAfterPeer).expect("paired");
    assert_eq!(next.to, State::Paired);
    assert_eq!(
        next.effects,
        [Effect::SendConfirmation, Effect::PinConfirmedPair]
    );
}

#[test]
fn confirm_here_then_peer_confirms_pins_once() {
    let waiting = step(State::Compare, Event::Confirm).expect("waiting");
    assert_eq!(waiting.to, State::Waiting);
    assert_eq!(waiting.effects, [Effect::SendConfirmation]);
    let paired = step(State::Waiting, Event::PeerConfirmed).expect("paired");
    assert_eq!(paired.effects, [Effect::PinConfirmedPair]);
}

#[test]
fn cancel_and_timeout_discard_provisional_state_and_pin_nothing() {
    for from in [
        State::Start,
        State::Connecting,
        State::Compare,
        State::Waiting,
    ] {
        let next = step(from, Event::Cancel).expect("cancel");
        assert_eq!(next.to, State::Closed);
        assert_eq!(next.effects, [Effect::Discard]);
    }
    for from in [State::Compare, State::Waiting] {
        let next = step(from, Event::Timeout).expect("timeout");
        assert_eq!(next.to, State::Expired);
        assert_eq!(next.effects, [Effect::Discard]);
    }
    assert_eq!(
        step(State::Compare, Event::Timeout).map(|n| n.to),
        Ok(State::Expired)
    );
}

#[test]
fn unreachable_peer_fails_without_pairing() {
    let next = step(State::Connecting, Event::Unreachable).expect("failed");
    assert_eq!(next.to, State::Failed);
    assert_eq!(next.effects, [Effect::Discard]);
    assert_eq!(to(State::Failed, Event::Retry), State::Start);
}

#[test]
fn escape_in_unpair_confirm_keeps_the_pairing() {
    assert_eq!(to(State::Paired, Event::ClickUnpair), State::UnpairConfirm);
    let kept = step(State::UnpairConfirm, Event::Cancel).expect("keep");
    assert_eq!(kept.to, State::Paired);
    assert_eq!(kept.effects, &[]);
}

#[test]
fn unpair_acknowledged_destroys_key_offline_leaves_revocation_pending() {
    let done = step(State::UnpairConfirm, Event::ConfirmUnpair).expect("revoked");
    assert_eq!(done.to, State::Closed);
    assert_eq!(done.effects, [Effect::RevokeAndDestroy]);
    let offline = step(State::UnpairConfirm, Event::ConfirmUnpairOffline).expect("pending");
    assert_eq!(offline.to, State::RevocationPending);
    assert_eq!(offline.effects, [Effect::DisableSigningAndDestroyKey]);
}

#[test]
fn ceremony_events_are_refused_outside_their_states() {
    assert_eq!(step(State::Closed, Event::Confirm), Err(Refused::Inactive));
    assert_eq!(step(State::Compare, Event::Open), Err(Refused::AlreadyOpen));
    assert_eq!(step(State::Paired, Event::Begin), Err(Refused::Inactive));
    assert_eq!(step(State::Closed, Event::Cancel), Err(Refused::Inactive));
}

#[test]
fn production_peer_starts_nothing() {
    let peer = Unavailable;
    let err = peer.begin(&["docket".into()]).expect_err("unavailable");
    assert_eq!(err.kind(), std::io::ErrorKind::Unsupported);
    assert!(peer.confirm().is_err());
    assert!(peer.revoke("t", 1).is_err());
}

#[test]
fn incoming_request_opens_compare_on_the_recording_side_only_from_closed() {
    assert_eq!(to(State::Closed, Event::Receive), State::Compare);
    for from in [State::Start, State::Compare, State::Paired, State::Expired] {
        assert_eq!(step(from, Event::Receive), Err(Refused::AlreadyOpen));
    }
}
