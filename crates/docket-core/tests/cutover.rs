//! Installation policy oracle for verify-merge, not a runtime compatibility switch.
#[cfg(test)]
mod cutover {
    use std::io::Write;
    docket_fsm::machine! {
        states { Legacy, Paused, Tracked, Both }
        events { Pause, VerifiedTracked, VerifiedWatch, Question, Receipt, Watch }
        effects { PinnedMerge }
        refusals { Stop }
        transitions {
            Legacy | Paused | Tracked | Both + Pause => Paused;
            Paused + VerifiedTracked => Tracked;
            Tracked + VerifiedWatch => Both;
            Legacy + Question => Legacy / [PinnedMerge];
            Tracked + Receipt => Tracked / [PinnedMerge];
            Both + Receipt => Both / [PinnedMerge];
            Both + Watch => Both / [PinnedMerge];
        }
        refuse {
            Legacy | Tracked | Both + VerifiedTracked => Stop;
            Legacy | Paused | Both + VerifiedWatch => Stop;
            Paused | Tracked | Both + Question => Stop;
            Legacy | Paused + Receipt => Stop;
            Legacy | Paused | Tracked + Watch => Stop;
        }
    }

    #[test]
    fn reader_matrix() {
        for row in TABLE {
            for &state in row.from {
                let result = step(state, row.event);
                assert_eq!(result, row.result);
                if matches!(row.event, Event::Question | Event::Receipt | Event::Watch) {
                    let allow = result.is_ok_and(|s| s.effects == [Effect::PinnedMerge]);
                    assert_eq!(
                        allow,
                        matches!(
                            (state, row.event),
                            (State::Legacy, Event::Question)
                                | (State::Tracked | State::Both, Event::Receipt)
                                | (State::Both, Event::Watch)
                        )
                    );
                    writeln!(
                        std::io::stdout(),
                        "reader {state:?} {:?} {allow}",
                        row.event
                    )
                    .expect("matrix");
                }
            }
        }
        let mut state = State::Legacy;
        for event in [
            Event::Pause,
            Event::VerifiedTracked,
            Event::VerifiedWatch,
            Event::Pause,
        ] {
            state = step(state, event).expect("ordered cutover").to;
        }
        assert_eq!(state, State::Paused);
    }
}
