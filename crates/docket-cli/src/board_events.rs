//! Project accepted build events onto already-scheduled cards. Neither a card
//! move nor a refusal here authorizes a launch, answer or merge.
use docket_core::{
    Repository, RepositoryError, Status,
    column::{self, Actor, Change, Column, Event, Move, Run},
    pickup::{Hold, HoldKind},
};
use jiff::Timestamp;
use std::{
    io::{self, Write as _},
    path::Path,
};

pub(super) fn warn(id: &str, result: Result<(), impl std::fmt::Display>) {
    if let Err(error) = result {
        drop(writeln!(
            io::stderr().lock(),
            "{id}: board move not saved: {error}"
        ));
    }
}

pub(super) fn record_hold(root: &Path, id: &str, hold: &Hold) -> Result<(), RepositoryError> {
    let main = Repository::main_checkout(root)?;
    let (Some(mut card), Ok(at)) = (Card::load(&main, id)?, hold.at.parse()) else {
        return Ok(());
    };
    let reason = match hold.kind() {
        Some(HoldKind::Pull) => return card.handoff(at),
        Some(
            HoldKind::Ask
            | HoldKind::Ticket
            | HoldKind::Condition(_)
            | HoldKind::Until(_)
            | HoldKind::Machine(_),
        ) => format!("Waiting on {}.", hold.waits_on),
        Some(HoldKind::Owner) => "Waiting for the owner to act.".into(),
        Some(HoldKind::Instruction) => "Waiting for the owner's instruction to clear.".into(),
        Some(HoldKind::Rescope) => "Waiting for a decision on scope.".into(),
        Some(HoldKind::ParkedRepo(_)) => "Waiting for a parked project.".into(),
        None => return Ok(()),
    };
    // The legacy hold still owns its private reason and any recheck command.
    card.wait(Actor::Coordinator, &reason, at)
}

pub(super) fn release_hold(root: &Path, id: &str, at: Timestamp) -> io::Result<()> {
    let main = Repository::main_checkout(root).map_err(io::Error::other)?;
    let Some(mut card) = Card::load(&main, id).map_err(io::Error::other)? else {
        return Ok(());
    };
    if card.last.column() != Column::Blocked {
        return Ok(());
    }
    let can_clear = match card.last.actor() {
        Actor::Coordinator => true,
        // An open Foreman run clears its own wait on the answer ack. Once it
        // has ended, the coordinator can report that the failure was resolved.
        Actor::Foreman => !crate::connect::Ledger::read()?
            .active()
            .any(|(ticket, _)| ticket == id),
        Actor::Owner | Actor::Worker | Actor::Docket => false,
    };
    if can_clear {
        card.apply(Event::ClearWait, Actor::Coordinator, Run::Idle, None, at)
            .map_err(io::Error::other)?;
    }
    Ok(())
}

pub(super) struct Card<'a> {
    root: &'a Path,
    id: &'a str,
    last: Move,
}

impl<'a> Card<'a> {
    pub(super) fn load(root: &'a Path, id: &'a str) -> Result<Option<Self>, RepositoryError> {
        Ok(Self::from_repo(root, &Repository::load(root)?, id))
    }

    fn from_repo(root: &'a Path, repo: &Repository, id: &'a str) -> Option<Self> {
        let ticket = repo.get(id)?;
        if matches!(ticket.status(), Status::Closed | Status::Deferred)
            || matches!(ticket.column(), Column::Backlog | Column::Done)
        {
            return None;
        }
        let last = ticket.column_move()?.clone();
        Some(Self { root, id, last })
    }

    pub(super) fn last(&self) -> &Move {
        &self.last
    }

    pub(super) fn pickup(&mut self, actor: Actor, at: Timestamp) -> Result<(), RepositoryError> {
        let (event, actor) = if self.last.column() == Column::Review {
            (Event::FixNow, Actor::Worker)
        } else {
            (Event::PickUp, actor)
        };
        self.apply(event, actor, Run::Running, None, at)
    }

    pub(super) fn handoff(&mut self, at: Timestamp) -> Result<(), RepositoryError> {
        self.apply(Event::HandOff, Actor::Worker, Run::HandedOff, None, at)
    }

    pub(super) fn wait(
        &mut self,
        actor: Actor,
        reason: &str,
        at: Timestamp,
    ) -> Result<(), RepositoryError> {
        self.apply(Event::Wait, actor, Run::Idle, Some(reason), at)
    }

    pub(super) fn apply(
        &mut self,
        cause: Event,
        actor: Actor,
        run: Run,
        public_reason: Option<&str>,
        at: Timestamp,
    ) -> Result<(), RepositoryError> {
        if self.last.at() < at && column::step(self.last.column(), cause).is_ok() {
            self.last = Repository::move_column(
                self.root,
                self.id,
                Some(&self.last),
                Change {
                    cause,
                    actor,
                    run,
                    public_reason,
                    at,
                },
            )?;
        }
        Ok(())
    }
}
