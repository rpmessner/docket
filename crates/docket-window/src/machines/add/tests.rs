use super::{Effect, Event, Machine, State, TABLE, io, outcome, step};

#[test]
fn only_drafts_can_start_checks_and_only_checks_can_confirm() {
    for state in [
        State::Closed,
        State::Editing,
        State::Checking,
        State::Failed,
        State::Added,
    ] {
        for event in [
            Event::Open,
            Event::Close,
            Event::Edit,
            Event::Submit,
            Event::Connected,
            Event::Rejected,
        ] {
            let mut rows = TABLE
                .iter()
                .filter(|row| row.from.contains(&state) && row.event == event);
            let result = step(state, event);
            assert_eq!(rows.next().map(|r| r.result), Some(result));
            assert!(rows.next().is_none());
            assert_eq!(
                result.is_ok_and(|s| s.effects.contains(&Effect::Check)),
                matches!(state, State::Editing | State::Failed) && event == Event::Submit
            );
            assert_eq!(
                result.is_ok_and(|s| s.effects.contains(&Effect::Confirm)),
                state == State::Checking && event == Event::Connected
            );
        }
    }
}

fn route(state: &str) -> Machine {
    Machine {
        name: "studio".into(),
        key: super::super::Identity {
            id: "studio".into(),
            session: None,
        },
        state: state.into(),
        since_ms: None,
    }
}

#[test]
fn fresh_route_decides_even_after_a_client_failure() {
    let connected = [route("connected")];
    assert_eq!(outcome("studio", false, Ok(()), Some(&connected)), Ok(()));
    assert_eq!(
        outcome(
            "studio",
            false,
            Err(io::ErrorKind::TimedOut.into()),
            Some(&connected)
        ),
        Ok(())
    );
    assert!(outcome("laptop", false, Ok(()), Some(&connected)).is_err());
    assert!(outcome("studio", false, Ok(()), None).is_err());
    let refused = || Err(io::Error::other("Name already taken"));
    assert_eq!(
        outcome("studio", true, refused(), Some(&connected)),
        Err("Name already taken".into())
    );
    assert_eq!(
        outcome("studio", false, refused(), Some(&[])),
        Err("Name already taken".into())
    );
    assert!(
        outcome("studio", false, Err(io::ErrorKind::NotFound.into()), None)
            .unwrap_err()
            .contains("Herdr is unavailable")
    );
}

#[test]
fn retained_entries_get_an_action_not_a_success() {
    assert_eq!(
        outcome("studio", false, Ok(()), Some(&[route("needs_login")])),
        Err(
            "studio is listed but not connected. Run hc machine login studio in a terminal.".into()
        )
    );
    let reason = outcome(
        "studio",
        false,
        Err(io::Error::other("No route")),
        Some(&[route("offline")]),
    )
    .unwrap_err();
    assert!(reason.contains("listed but not connected"));
    assert!(reason.contains("No route"));
}
