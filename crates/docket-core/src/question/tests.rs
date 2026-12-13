use super::{Action, Effect, Event, Kind, State, TABLE, step};

#[test]
fn all_pairs_and_exactly_the_spec_edges() {
    let mut allowed = 0_usize;
    for row in TABLE {
        for &from in row.from {
            assert_eq!(step(from, row.event), row.result);
            if row.result.is_ok() {
                allowed = allowed.saturating_add(1);
            }
        }
    }
    assert_eq!(allowed, 11);
    for (from, event, to) in [
        (State::Absent, Event::Create, State::Open),
        (State::Open, Event::SetAside, State::SetAside),
        (State::Open, Event::Answer, State::Answered),
        (State::SetAside, Event::Answer, State::Answered),
        (State::Open, Event::RequestEvidence, State::NeedsEvidence),
        (
            State::SetAside,
            Event::RequestEvidence,
            State::NeedsEvidence,
        ),
        (State::NeedsEvidence, Event::AddEvidence, State::Open),
        (State::Answered, Event::Reopen, State::Open),
        (State::Open, Event::Withdraw, State::Withdrawn),
        (State::NeedsEvidence, Event::Withdraw, State::Withdrawn),
        (State::SetAside, Event::Withdraw, State::Withdrawn),
    ] {
        assert_eq!(step(from, event).expect("allowed").to, to);
    }
}
#[test]
fn no_deletion_and_every_answer_appends() {
    for row in TABLE {
        if let Ok(next) = row.result {
            assert_ne!(next.to, State::Absent);
            if next.to == State::Answered {
                assert!(next.effects.contains(&Effect::RecordAnswer));
            }
        }
    }
}
#[test]
fn agent_cannot_answer() {
    for state in [State::Open, State::SetAside] {
        assert!(step(state, Event::AgentAnswer).is_err());
    }
}
#[test]
fn publication_precedes_notification() {
    assert_eq!(
        step(State::Open, Event::Answer).expect("answer").effects,
        [Effect::RecordAnswer, Effect::Publish, Effect::Notify]
    );
}
#[test]
fn approval_needs_current_explicit_confirm_acceptance() {
    let answered = step(State::Open, Event::Answer).expect("answer").to;
    assert!(answered.accepted(Kind::Confirm, Some(&Action::Accept)));
    assert!(!answered.accepted(Kind::Text, Some(&Action::Accept)));
    assert!(!answered.accepted(Kind::Confirm, Some(&Action::Write("accept".into()))));
    assert!(!State::Open.accepted(Kind::Confirm, Some(&Action::Accept)));
}
#[test]
fn change_requires_reopen_and_notification() {
    assert!(step(State::Answered, Event::Answer).is_err());
    let next = step(State::Answered, Event::Reopen).expect("change");
    assert_eq!(next.to, State::Open);
    assert_eq!(
        next.effects,
        [Effect::ClearAnswer, Effect::Publish, Effect::Notify]
    );
}
#[test]
fn withdrawn_is_final() {
    assert!(step(State::Withdrawn, Event::Answer).is_err());
}
