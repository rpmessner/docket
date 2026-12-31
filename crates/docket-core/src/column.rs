//! The saved board is separate from the old status and pickup projections.
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

pub use State as Column;

docket_fsm::machine! {
    states { Backlog, Ready, InProgress, Review, Blocked, Done }
    events {
        Schedule, ScheduleBlocked, PickUp, PickUpReview, HandOff, Complete,
        FixNow, QueueFix, Wait, ClearWait, PutAside, CloseWithoutDelivery, Reopen,
        PullWait, PullReady, PullMerged, CloseOutWait, ResumeCloseOut, FinishCloseOut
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
        Ready | InProgress | Review | Blocked + PullWait => Blocked;
        Blocked + PullReady => Ready;
        Ready | InProgress | Review | Blocked + PullMerged => Review;
        Review + CloseOutWait => Blocked;
        Blocked + ResumeCloseOut => Review;
        Review | Blocked + FinishCloseOut => Done;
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
        Backlog | Done + PullWait => WrongColumn;
        Backlog | Ready | InProgress | Review | Done + PullReady => WrongColumn;
        Backlog | Done + PullMerged => WrongColumn;
        Backlog | Ready | InProgress | Blocked | Done + CloseOutWait => WrongColumn;
        Backlog | Ready | InProgress | Review | Done + ResumeCloseOut => WrongColumn;
        Backlog | Ready | InProgress | Done + FinishCloseOut => WrongColumn;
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

impl<'de> Deserialize<'de> for Column {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ColumnFormat::deserialize(deserializer)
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
    PullWait,
    PullReady,
    PullMerged,
    CloseOutWait,
    ResumeCloseOut,
    FinishCloseOut,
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

/// A wait carried over from the retired workflow. It does not block or schedule work.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviousWait {
    pub reason: String,
    pub waits_on: String,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pull: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wait_target: Option<String>,
}

impl Move {
    #[must_use]
    pub fn wait_target(&self) -> Option<&str> {
        self.wait_target.as_deref()
    }

    pub(crate) fn cutover(
        column: Column,
        at: Timestamp,
        reason: &str,
        target: Option<&str>,
        pull: Option<&str>,
        dependency: bool,
    ) -> Result<Self, &'static str> {
        use Event as E;
        let (from, cause, actor) = match column {
            Column::Backlog => (Column::Ready, E::PutAside, Actor::Owner),
            Column::Ready => (Column::Backlog, E::Schedule, Actor::Owner),
            Column::InProgress => (Column::Ready, E::PickUp, Actor::Coordinator),
            Column::Review => (Column::InProgress, E::HandOff, Actor::Worker),
            Column::Blocked if pull.is_some() => (Column::Review, E::PullWait, Actor::Docket),
            Column::Blocked if dependency => (Column::Backlog, E::ScheduleBlocked, Actor::Owner),
            Column::Blocked => (Column::InProgress, E::Wait, Actor::Coordinator),
            Column::Done => (Column::Backlog, E::CloseWithoutDelivery, Actor::Owner),
        };
        let mut saved = Change {
            cause,
            actor,
            run: Run::Idle,
            public_reason: Some(reason),
            at,
        }
        .apply(
            from,
            pull.filter(|_| matches!(column, Column::Blocked | Column::Review)),
        )?;
        if column == Column::Blocked
            && saved.pull.is_none()
            && let Some(target) = target
        {
            saved.set_wait_target(target)?;
        }
        Ok(saved)
    }

    #[must_use]
    pub const fn column(&self) -> Column {
        self.column
    }

    #[must_use]
    pub const fn actor(&self) -> Actor {
        self.actor
    }

    #[must_use]
    pub const fn at(&self) -> Timestamp {
        self.at
    }

    #[must_use]
    pub fn public_reason(&self) -> Option<&str> {
        self.public_reason.as_deref()
    }

    #[must_use]
    pub const fn cause(&self) -> Event {
        self.cause
    }

    #[must_use]
    pub fn pull(&self) -> Option<&str> {
        self.pull.as_deref()
    }

    pub(crate) fn set_wait_target(&mut self, target: &str) -> Result<(), &'static str> {
        check_wait_target(self.column, self.pull(), target)?;
        self.wait_target = Some(target.to_owned());
        Ok(())
    }

    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if let Some(target) = self.wait_target() {
            check_wait_target(self.column, self.pull(), target)?;
        }
        check_pull(self.cause, self.pull())?;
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
    pub(crate) fn apply(self, from: Column, pull: Option<&str>) -> Result<Move, &'static str> {
        check_pull(self.cause, pull)?;
        let column = destination(from, self.cause, self.public_reason)?;
        if !permits_actor(from, self.cause, self.actor) {
            return Err("actor cannot make this move");
        }
        if matches!(self.cause, Event::Wait | Event::ScheduleBlocked)
            && self
                .public_reason
                .is_some_and(crate::slots::wait_reason::is_slot_wait)
        {
            return Err(crate::slots::wait_reason::REFUSAL);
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
            pull: pull.map(str::to_owned),
            wait_target: None,
        })
    }
}

fn check_wait_target(column: Column, pull: Option<&str>, target: &str) -> Result<(), &'static str> {
    if column != Column::Blocked
        || pull.is_some()
        || target.trim().is_empty()
        || target.contains(char::is_control)
    {
        return Err("provide a single-line target for a blocked card without a pull request wait");
    }
    Ok(())
}

fn check_pull(cause: Event, pull: Option<&str>) -> Result<(), &'static str> {
    use Event as E;
    let needs_pull = matches!(
        cause,
        E::PullWait
            | E::PullReady
            | E::PullMerged
            | E::CloseOutWait
            | E::ResumeCloseOut
            | E::FinishCloseOut
    );
    if (needs_pull && pull.is_none())
        || (pull.is_some() && !(needs_pull || cause == E::HandOff))
        || pull.is_some_and(|url| crate::forge::pull_identity(url).is_none())
    {
        return Err("a pull move must name its GitHub pull request");
    }
    Ok(())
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
            E::ScheduleBlocked | E::Wait | E::CloseWithoutDelivery | E::PullWait | E::CloseOutWait
        ) && public_reason.is_none())
    {
        return Err("provide a nonblank, single-line public reason");
    }
    Ok(next.to)
}

/// Whether this actor may request the event. The write still checks the column and run.
#[must_use]
pub fn permits_actor(from: Column, cause: Event, actor: Actor) -> bool {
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
        E::Complete | E::PullWait | E::PullReady | E::PullMerged | E::FinishCloseOut => {
            actor == A::Docket
        }
        E::ClearWait => matches!(actor, A::Docket | A::Coordinator),
        E::Wait => matches!(actor, A::Docket | A::Coordinator | A::Foreman),
        E::CloseOutWait | E::ResumeCloseOut => actor == A::Coordinator,
    }
}
