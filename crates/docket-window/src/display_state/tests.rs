use super::*;

const CLAIM: Facts = Facts {
    fallback: State::Ready,
    unreadable: None,
    registered: None,
    build: Build::Absent,
    claimed: true,
    handoff: None,
    grant_lapses: 0,
};

#[test]
fn only_the_four_escaped_builds_are_stalled_in_the_design_fixture() {
    let observations = [
        ("harbor-01", Build::Attention, None, None),
        ("harbor-02", Build::Absent, None, None),
        ("harbor-03", Build::UsageLimit, None, None),
        ("harbor-04", Build::GateStalled, None, None),
        ("harbor-05", Build::Ended, Some(Handoff::Review), None),
        ("harbor-06", Build::Ended, Some(Handoff::Review), None),
        ("harbor-07", Build::Ended, Some(Handoff::Review), None),
        ("harbor-08", Build::Ended, Some(Handoff::Review), None),
        ("harbor-09", Build::Ended, Some(Handoff::Publish), None),
        ("harbor-10", Build::Ended, Some(Handoff::Publish), None),
        ("harbor-11", Build::Running, None, None),
        ("harbor-12", Build::Running, None, None),
        ("harbor-13", Build::Absent, None, Some(Unreadable::Hold)),
    ];
    let stalled: Vec<_> = observations
        .into_iter()
        .filter_map(|(id, build, handoff, unreadable)| {
            matches!(
                project(Facts {
                    unreadable,
                    build,
                    handoff,
                    ..CLAIM
                }),
                Display::Stalled(_)
            )
            .then_some(id)
        })
        .collect();
    assert_eq!(
        stalled,
        ["harbor-01", "harbor-02", "harbor-03", "harbor-04"]
    );
}

#[test]
fn a_claim_without_a_live_read_does_not_make_a_stall() {
    assert!(matches!(
        project(Facts {
            build: Build::Unknown,
            fallback: State::Building,
            ..CLAIM
        }),
        Display::Ticket(State::Building)
    ));
}

#[test]
fn a_registered_slot_wait_is_not_a_stall_even_if_nothing_is_running() {
    assert!(matches!(
        project(Facts {
            registered: Some(State::Ready),
            ..CLAIM
        }),
        Display::Ticket(State::Ready)
    ));
}

#[test]
fn a_grant_lapse_does_not_replace_an_owner_wait() {
    assert!(matches!(
        project(Facts {
            registered: Some(State::Blocked),
            grant_lapses: 3,
            ..CLAIM
        }),
        Display::Ticket(State::Blocked)
    ));
}

#[test]
fn an_ended_turn_does_not_prove_a_normal_handoff() {
    let old_report = QueueEvidence::Report("t19".into());
    let display = project(Facts {
        build: Build::Ended,
        handoff: old_report.handoff(Some("t20")),
        ..CLAIM
    });
    assert!(matches!(display, Display::Stalled(Stall::NoHandoff)));
}
