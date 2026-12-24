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

    const STATES: [State; 9] = [
        NotStartable,
        Waiting,
        Granted,
        Launching,
        Starting,
        Running,
        Stopped,
        Paused,
        Done,
    ];
    const EVENTS: [Event; 22] = [
        BecomesStartable,
        FinishingAsked,
        Withdrawn,
        Ranked,
        CollisionBlocked,
        Admitted,
        Redeemed,
        SelfRedeemed,
        Invalidated,
        LaunchFailed,
        UnredeemedWorking,
        UnredeemedIdle,
        Left,
        TurnWorking,
        StartSeenIdle,
        StartSeenStopped,
        LaunchTurnWorking,
        Lapsed,
        Freed,
        OwnerPaused,
        Finished,
        SlotNeeded,
    ];

    fn to(to: State, effects: &'static [Effect]) -> Step {
        Step { to, effects }
    }

    type Row = (&'static [State], Event, Result<Step, Refused>);

    /// docs/specs/collision.md, "Admission and slot lifecycle".
    fn admission_rows() -> Vec<Row> {
        vec![
            (&[Waiting], CollisionBlocked, Ok(to(Waiting, &[]))),
            (
                &[Waiting],
                Admitted,
                Ok(to(Granted, &[LogGranted, ReserveClaim, Notify])),
            ),
            (&[Granted], Redeemed, Ok(to(Launching, &[LogRedeemed]))),
            (
                &[Granted],
                SelfRedeemed,
                Ok(to(Running, &[LogStarted, KeepClaim])),
            ),
            (
                &[Granted],
                Invalidated,
                Ok(to(Waiting, &[LogRevoked, ReleaseReservation, Rerank])),
            ),
            (
                &[Launching],
                LaunchFailed,
                Ok(to(Waiting, &[LogLaunchFailed, ReleaseReservation, Rerank])),
            ),
            (
                &[Granted],
                UnredeemedWorking,
                Ok(to(Running, &[LogStarted, LogUngranted, Warn, KeepClaim])),
            ),
            (
                &[Granted],
                UnredeemedIdle,
                Ok(to(Starting, &[LogIdleStart, LogUngranted, Warn, KeepClaim])),
            ),
            (
                &[Launching],
                TurnWorking,
                Ok(to(Running, &[LogStarted, KeepClaim])),
            ),
            (
                &[Launching],
                StartSeenIdle,
                Ok(to(Starting, &[LogIdleStart, KeepClaim])),
            ),
            (
                &[Launching],
                StartSeenStopped,
                Ok(to(Stopped, &[LogStarted, LogFreed, KeepClaim, Rerank])),
            ),
        ]
    }

    /// docs/specs/build-slots.md, "A job's slot lifecycle".
    fn spec() -> Vec<Row> {
        let wait = &[LogStartable, LogWaiting][..];
        let mut rows: Vec<Row> = vec![
            (
                &[NotStartable, Stopped],
                BecomesStartable,
                Ok(to(Waiting, wait)),
            ),
            (&[NotStartable], FinishingAsked, Ok(to(Waiting, wait))),
            (
                &[NotStartable, Waiting],
                Withdrawn,
                Ok(to(Stopped, &[LogWithdrawn])),
            ),
            (
                &[Granted],
                Withdrawn,
                Ok(to(Stopped, &[LogWithdrawn, ReleaseReservation, Rerank])),
            ),
            (
                &[Launching, Starting, Running],
                Withdrawn,
                Err(Refused::NoPreemption),
            ),
            (&[Waiting], Ranked, Ok(to(Granted, &[LogGranted, Notify]))),
            (&[Waiting], Left, Ok(to(NotStartable, &[LogLeft]))),
            (&[Granted], TurnWorking, Ok(to(Running, &[LogStarted]))),
            (
                &[Granted],
                StartSeenIdle,
                Ok(to(Starting, &[LogIdleStart, KeepClaim])),
            ),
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
                Ok(to(Stopped, &[LogStarted, LogFreed, KeepClaim, Rerank])),
            ),
            (
                &[Granted],
                Lapsed,
                Ok(to(Waiting, &[LogLapsed, PauseProject, ReleaseReservation])),
            ),
            (
                &[Granted],
                Left,
                Ok(to(NotStartable, &[LogLeft, ReleaseReservation, Rerank])),
            ),
            (&[Running], Freed, Ok(to(Stopped, &[LogFreed, Rerank]))),
            (
                &[NotStartable, Stopped],
                OwnerPaused,
                Ok(to(Paused, &[LogOwnerPaused])),
            ),
            (&[Stopped, Paused], FinishingAsked, Ok(to(Waiting, wait))),
            (&[Stopped, Paused], Finished, Ok(to(Done, &[]))),
            (
                &[Stopped],
                LaunchTurnWorking,
                Ok(to(Running, &[LogContinued])),
            ),
            (
                &[NotStartable, Waiting, Stopped, Paused],
                TurnWorking,
                Ok(to(Running, &[LogStarted, LogUngranted, Warn])),
            ),
            (&[Granted], Ranked, Err(Refused::OneGrantPerJob)),
            (&[Starting, Running], Ranked, Err(Refused::NoPreemption)),
            (&[Starting, Running], SlotNeeded, Err(Refused::NoPreemption)),
        ];
        rows.extend(admission_rows());
        rows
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
        for state in [Launching, Starting, Running] {
            for event in [Ranked, SlotNeeded, Left, OwnerPaused] {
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
