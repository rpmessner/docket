//! The job slot lifecycle against the spec's table, row for row.
#[cfg(test)]
mod tests {
    use docket_core::slots::lifecycle::{
        Effect::{self, *},
        Event::{self, *},
        Refused,
        State::{self, *},
        Step, TABLE, mermaid, step,
    };
    use std::fmt::Write;

    const STATES: [State; 7] = [
        NotStartable,
        Waiting,
        Granted,
        Starting,
        Running,
        Stopped,
        Done,
    ];
    const EVENTS: [Event; 12] = [
        BecomesStartable,
        FinishingAsked,
        Ranked,
        Left,
        TurnWorking,
        StartSeenIdle,
        StartSeenStopped,
        LaunchTurnWorking,
        Lapsed,
        Freed,
        Finished,
        SlotNeeded,
    ];

    fn to(to: State, effects: &'static [Effect]) -> Step {
        Step { to, effects }
    }

    /// docs/specs/build-slots.md, "A job's slot lifecycle", in table order.
    fn spec() -> Vec<(&'static [State], Event, Result<Step, Refused>)> {
        let wait = &[LogStartable, LogWaiting][..];
        vec![
            (&[NotStartable], BecomesStartable, Ok(to(Waiting, wait))),
            (&[NotStartable], FinishingAsked, Ok(to(Waiting, wait))),
            (&[Waiting], Ranked, Ok(to(Granted, &[LogGranted, Notify]))),
            (&[Waiting], Left, Ok(to(NotStartable, &[LogLeft]))),
            (&[Granted], TurnWorking, Ok(to(Running, &[LogStarted]))),
            (&[Granted], StartSeenIdle, Ok(to(Starting, &[LogIdleStart]))),
            (
                &[Starting],
                LaunchTurnWorking,
                Ok(to(Running, &[LogContinued])),
            ),
            (&[Starting], Freed, Ok(to(Stopped, &[LogFreed, Rerank]))),
            (
                &[Starting],
                TurnWorking,
                Ok(to(Running, &[LogFreed, LogStarted, LogUngranted, Warn])),
            ),
            (
                &[Granted],
                StartSeenStopped,
                Ok(to(Stopped, &[LogStarted, LogFreed, Rerank])),
            ),
            (
                &[Granted],
                Lapsed,
                Ok(to(Waiting, &[LogLapsed, PauseProject])),
            ),
            (&[Granted], Left, Ok(to(NotStartable, &[LogLeft, Rerank]))),
            (&[Running], Freed, Ok(to(Stopped, &[LogFreed, Rerank]))),
            (&[Stopped], FinishingAsked, Ok(to(Waiting, wait))),
            (&[Stopped], Finished, Ok(to(Done, &[]))),
            (
                &[Stopped],
                LaunchTurnWorking,
                Ok(to(Running, &[LogContinued])),
            ),
            (
                &[NotStartable, Waiting, Stopped],
                TurnWorking,
                Ok(to(Running, &[LogStarted, LogUngranted, Warn])),
            ),
            (&[Granted], Ranked, Err(Refused::OneGrantPerJob)),
            (&[Starting, Running], Ranked, Err(Refused::NoPreemption)),
            (&[Starting, Running], SlotNeeded, Err(Refused::NoPreemption)),
        ]
    }

    #[test]
    fn every_spec_row_holds_and_nothing_else_moves_a_job() {
        let rows = spec();
        for (from, event, result) in &rows {
            for state in *from {
                assert_eq!(step(*state, *event), *result, "{state:?} {event:?}");
            }
        }
        for state in STATES {
            for event in EVENTS {
                let listed = rows
                    .iter()
                    .any(|(from, e, _)| from.contains(&state) && *e == event);
                let result = step(state, event);
                assert!(
                    listed || result.is_err(),
                    "{state:?} {event:?} moves outside the spec"
                );
                assert!(TABLE.iter().any(|row| row.from.contains(&state)
                    && row.event == event
                    && row.result == result));
            }
        }
    }

    #[test]
    fn running_builds_are_never_stopped_and_done_is_final() {
        for state in [Starting, Running] {
            for event in [Ranked, SlotNeeded, Left] {
                assert_eq!(step(state, event), Err(Refused::NoPreemption));
            }
        }
        for event in EVENTS {
            assert_eq!(step(Done, event), Err(Refused::Ended));
        }
    }

    #[test]
    fn matrix_and_diagram_are_pinned() {
        let mut matrix = String::new();
        for row in TABLE {
            for from in row.from {
                writeln!(matrix, "{from:?} {:?}: {:?}", row.event, row.result).expect("format");
            }
        }
        assert_eq!(matrix.lines().count(), STATES.len() * EVENTS.len());
        assert_eq!(matrix, include_str!("fixtures/slots/lifecycle.matrix"));
        assert_eq!(mermaid(), include_str!("fixtures/slots/lifecycle.mmd"));
    }
}
