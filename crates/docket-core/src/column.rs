//! The saved board is separate from the old status and pickup projections.
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

pub use State as Column;

docket_fsm::machine! {
    states { Backlog, Ready, InProgress, Review, Blocked, Done }
    events {
        Schedule, ScheduleBlocked, PickUp, PickUpReview, HandOff, Complete,
        FixNow, QueueFix, Wait, ClearWait, PutAside, CloseWithoutDelivery, Reopen
    }
    effects {}
    refusals { WrongColumn }
    transitions {
        Backlog + Schedule => Ready;
        Backlog + ScheduleBlocked => Blocked;
        Ready + PickUp => InProgress;
        Ready + PickUpReview => Review;
        InProgress + HandOff => Review;
        InProgress | Review + Complete => Done;
        Review + FixNow => InProgress;
        Review + QueueFix => Ready;
        Ready | InProgress | Review + Wait => Blocked;
        Blocked + ClearWait => Ready;
        Ready | InProgress | Review | Blocked + PutAside => Backlog;
        Backlog | Ready | InProgress | Review | Blocked + CloseWithoutDelivery => Done;
        Done + Reopen => Backlog;
    }
    refuse {
        Ready | InProgress | Review | Blocked | Done + Schedule => WrongColumn;
        Ready | InProgress | Review | Blocked | Done + ScheduleBlocked => WrongColumn;
        Backlog | InProgress | Review | Blocked | Done + PickUp => WrongColumn;
        Backlog | InProgress | Review | Blocked | Done + PickUpReview => WrongColumn;
        Backlog | Ready | Review | Blocked | Done + HandOff => WrongColumn;
        Backlog | Ready | Blocked | Done + Complete => WrongColumn;
        Backlog | Ready | InProgress | Blocked | Done + FixNow => WrongColumn;
        Backlog | Ready | InProgress | Blocked | Done + QueueFix => WrongColumn;
        Backlog | Blocked | Done + Wait => WrongColumn;
        Backlog | Ready | InProgress | Review | Done + ClearWait => WrongColumn;
        Backlog | Done + PutAside => WrongColumn;
        Done + CloseWithoutDelivery => WrongColumn;
        Backlog | Ready | InProgress | Review | Blocked + Reopen => WrongColumn;
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Column", rename_all = "snake_case")]
enum ColumnFormat {
    Backlog,
    Ready,
    InProgress,
    Review,
    Blocked,
    Done,
}

impl Column {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Backlog => "Backlog",
            Self::Ready => "Ready",
            Self::InProgress => "In progress",
            Self::Review => "Review",
            Self::Blocked => "Blocked",
            Self::Done => "Done",
        }
    }
}

impl Serialize for Column {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        ColumnFormat::serialize(self, serializer)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Event", rename_all = "snake_case")]
enum CauseFormat {
    Schedule,
    ScheduleBlocked,
    PickUp,
    PickUpReview,
    HandOff,
    Complete,
    FixNow,
    QueueFix,
    Wait,
    ClearWait,
    PutAside,
    CloseWithoutDelivery,
    Reopen,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    Owner,
    Coordinator,
    Foreman,
    Worker,
    Docket,
}

/// Facts asserted by the caller. The build integration will verify these against the run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Run {
    Idle,
    Running,
    HandedOff,
    StopAcknowledged,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Saved(pub Option<Move>);

impl Saved {
    pub(crate) const fn column(&self) -> Column {
        match &self.0 {
            Some(saved) => saved.column(),
            None => Column::Backlog,
        }
    }
}

impl Serialize for Saved {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.column().serialize(serializer)
    }
}

/// The latest move. Git retains earlier moves after they are committed.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    #[serde(with = "ColumnFormat")]
    from: Column,
    #[serde(deserialize_with = "ColumnFormat::deserialize")]
    column: Column,
    #[serde(with = "CauseFormat")]
    cause: Event,
    actor: Actor,
    at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    public_reason: Option<String>,
}

impl Move {
    #[must_use]
    pub const fn column(&self) -> Column {
        self.column
    }

    #[must_use]
    pub const fn at(&self) -> Timestamp {
        self.at
    }

    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if destination(self.from, self.cause, self.public_reason.as_deref())? != self.column {
            return Err("saved column does not match the move");
        }
        Ok(())
    }
}

/// A move request, not a grant to start, merge, or write on an owner's behalf.
/// Reasons are committed publicly; never pass private notes, paths or links here.
#[derive(Debug)]
pub struct Change<'a> {
    pub cause: Event,
    pub actor: Actor,
    pub run: Run,
    pub public_reason: Option<&'a str>,
    pub at: Timestamp,
}

impl Change<'_> {
    pub(crate) fn apply(self, from: Column) -> Result<Move, &'static str> {
        let column = destination(from, self.cause, self.public_reason)?;
        if !permits_actor(from, self.cause, self.actor) {
            return Err("actor cannot make this move");
        }
        if matches!(self.cause, Event::PutAside | Event::CloseWithoutDelivery)
            && self.run == Run::Running
        {
            return Err("the worker must hand off or acknowledge Stop first");
        }
        Ok(Move {
            from,
            column,
            cause: self.cause,
            actor: self.actor,
            at: self.at,
            public_reason: self.public_reason.map(str::trim).map(str::to_owned),
        })
    }
}

fn destination(
    from: Column,
    cause: Event,
    public_reason: Option<&str>,
) -> Result<Column, &'static str> {
    use Event as E;
    let next =
        step(from, cause).map_err(|Refused::WrongColumn| "move is not allowed from this column")?;
    if public_reason
        .is_some_and(|reason| reason.trim().is_empty() || reason.contains(char::is_control))
        || (matches!(
            cause,
            E::ScheduleBlocked | E::Wait | E::CloseWithoutDelivery
        ) && public_reason.is_none())
    {
        return Err("provide a nonblank, single-line public reason");
    }
    Ok(next.to)
}

fn permits_actor(from: Column, cause: Event, actor: Actor) -> bool {
    use Actor as A;
    use Event as E;
    match cause {
        // Scheduling policy is local to these events; saved moves are not reauthorized on read.
        E::Schedule | E::ScheduleBlocked => actor == A::Owner,
        E::PutAside | E::CloseWithoutDelivery | E::Reopen => {
            matches!(actor, A::Owner | A::Coordinator)
        }
        E::PickUp | E::PickUpReview => matches!(actor, A::Owner | A::Coordinator | A::Foreman),
        E::HandOff | E::FixNow | E::QueueFix => actor == A::Worker,
        E::Complete if from == Column::InProgress => {
            matches!(actor, A::Worker | A::Owner | A::Coordinator)
        }
        E::Complete => actor == A::Docket,
        E::ClearWait => matches!(actor, A::Docket | A::Coordinator),
        E::Wait => matches!(actor, A::Docket | A::Coordinator | A::Foreman),
    }
}
