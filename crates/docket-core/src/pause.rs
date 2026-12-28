//! Owner pauses are independent of approval, coordinator holds and the build lifecycle.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pause {
    pub ticket: String,
    pub by: Owner,
    pub at: jiff::Timestamp,
    pub until: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    Owner,
}

docket_fsm::machine! {
    states { InTurn, Paused, Building, PausedBuilding, Backlog, Done }
    events { Pause, Resume, UntilDone, Start, Park, Finish, BringBack }
    effects { Record, Clear }
    refusals { AlreadyPaused, NotPaused, NotOpen, CannotStart, NotBacklog }
    transitions {
        InTurn + Pause => Paused / [Record];
        Building + Pause => PausedBuilding / [Record];
        Paused + Resume => InTurn / [Clear];
        Paused + UntilDone => InTurn / [Clear];
        PausedBuilding + Resume => Building / [Clear];
        PausedBuilding + UntilDone => Building / [Clear];
        InTurn + Start => Building / [];
        InTurn | Building + Park => Backlog / [];
        Paused | PausedBuilding + Park => Backlog / [Clear];
        InTurn | Building | Backlog + Finish => Done / [];
        Paused | PausedBuilding + Finish => Done / [Clear];
        Backlog + BringBack => InTurn / [];
    }
    refuse {
        Paused | PausedBuilding + Pause => AlreadyPaused;
        Backlog | Done + Pause => NotOpen;
        InTurn | Building | Backlog | Done + Resume => NotPaused;
        InTurn | Building | Backlog | Done + UntilDone => NotPaused;
        Paused | Building | PausedBuilding | Backlog | Done + Start => CannotStart;
        Backlog | Done + Park => NotOpen;
        Done + Finish => NotOpen;
        InTurn | Building | Paused | PausedBuilding | Done + BringBack => NotBacklog;
    }
}

impl State {
    #[must_use]
    pub fn observe(ticket: &crate::Ticket, building: bool, paused: bool) -> Self {
        if ticket.status() == crate::Status::Closed {
            return Self::Done;
        }
        if ticket.is_backlogged() {
            return Self::Backlog;
        }
        match (building, paused) {
            (true, true) => Self::PausedBuilding,
            (false, true) => Self::Paused,
            (true, false) => Self::Building,
            (false, false) => Self::InTurn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, Refused, State, TABLE, step};

    #[test]
    fn paused_work_cannot_start_but_a_build_can_finish() {
        assert_eq!(step(State::Paused, Event::Start), Err(Refused::CannotStart));
        assert_eq!(
            step(State::PausedBuilding, Event::Finish).unwrap().to,
            State::Done
        );
        assert_eq!(
            step(State::PausedBuilding, Event::UntilDone).unwrap().to,
            State::Building
        );
        assert_eq!(
            step(State::Paused, Event::Park).unwrap().effects,
            [Effect::Clear]
        );
    }

    #[test]
    fn table_projects_every_event_and_never_starts_a_paused_build() {
        for row in TABLE {
            for from in row.from {
                assert_eq!(step(*from, row.event), row.result);
                if row.event == Event::Start
                    && matches!(from, State::Paused | State::PausedBuilding)
                {
                    assert!(row.result.is_err());
                }
            }
        }
    }
}
