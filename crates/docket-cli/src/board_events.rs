//! Project accepted build events onto already-scheduled cards. Neither a card
//! move nor a refusal here authorizes a launch, answer or merge.
pub(super) mod command;

use docket_core::{
    Repository, RepositoryError, Status,
    column::{self, Actor, Change, Column, Event, Move, Run},
    pickup::{Hold, HoldKind},
    pull::receipt::Verdict,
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
    if matches!(card.last.cause(), Event::PullMerged | Event::ResumeCloseOut) {
        let url = card.last.pull().unwrap_or_default().to_owned();
        return card.pull_move(
            Event::CloseOutWait,
            Actor::Coordinator,
            &url,
            Some("Close-out is blocked. Check the coordinator's install or release instructions."),
            at,
        );
    }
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
    if card.last.cause() == Event::CloseOutWait {
        let url = card.last.pull().unwrap_or_default().to_owned();
        return card
            .pull_move(
                Event::ResumeCloseOut,
                Actor::Coordinator,
                &url,
                Some(MERGED),
                at,
            )
            .map_err(io::Error::other);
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

const MERGED: &str = "Merged. Finish any required install or release, then close the ticket.";
const GATE_FAILED: &str = "The coordinator's gate failed. Fix and rerun the gate.";

#[derive(Clone, Copy)]
pub(super) enum PullEvent {
    Open { verdict: Verdict, gate_passed: bool },
    GateFailed,
    Merged,
    Closed,
}

pub(super) fn observe_pull(
    root: &Path,
    id: &str,
    url: &str,
    event: PullEvent,
    at: Timestamp,
) -> Result<(), RepositoryError> {
    use Event as E;
    let Some(mut card) = Card::load(root, id)? else {
        return Ok(());
    };
    if card.last.at() >= at
        || card.last.pull().is_some_and(|previous| previous != url)
        || matches!(
            card.last.cause(),
            E::PullMerged | E::CloseOutWait | E::ResumeCloseOut
        )
        || (card.last.column() == Column::Blocked && card.last.cause() != E::PullWait)
    {
        return Ok(());
    }
    let reason = match event {
        PullEvent::Merged => {
            return card.pull_move(E::PullMerged, Actor::Docket, url, Some(MERGED), at);
        }
        PullEvent::Closed => "Pull request closed without merging.",
        PullEvent::GateFailed => GATE_FAILED,
        PullEvent::Open {
            gate_passed: false, ..
        } if card.last.public_reason() == Some(GATE_FAILED) => return Ok(()),
        PullEvent::Open { verdict, .. } if crate::pull::is_approved(verdict) => {
            return if card.last.cause() == E::PullWait {
                card.pull_move(
                    E::PullReady,
                    Actor::Docket,
                    url,
                    Some("Ready to pick up for merge."),
                    at,
                )
            } else {
                card.handoff(at)
            };
        }
        PullEvent::Open { verdict, .. } => match verdict {
            Verdict::Unavailable | Verdict::Unconfigured | Verdict::WrongPull => return Ok(()),
            Verdict::Missing | Verdict::Stale => {
                "Waiting for approval of the current pull request commit."
            }
            Verdict::ChecksFailed => "Required checks failed. Fix and rerun the checks.",
            Verdict::ChecksMissing | Verdict::ChecksPending => {
                "Waiting for required checks on the current commit."
            }
            Verdict::ReviewSkipped => "Required review did not run. Return the change to review.",
            other @ (Verdict::OwnerApproved
            | Verdict::RecordsOnly
            | Verdict::ApprovalCarried
            | Verdict::TypePersonal
            | Verdict::TypePrototyping
            | Verdict::SettingsAllowed
            | Verdict::Blocked
            | Verdict::ReleaseBranch
            | Verdict::Malformed
            | Verdict::UnsupportedVersion
            | Verdict::WrongTarget
            | Verdict::Unrecorded
            | Verdict::WorkBranchUnresolved
            | Verdict::BaseBehind
            | Verdict::NotOwner
            | Verdict::NotWindow
            | Verdict::Ambiguous
            | Verdict::Closed) => crate::pull::message(other),
        },
    };
    if card.last.cause() == E::PullWait && card.last.public_reason() == Some(reason) {
        return Ok(());
    }
    card.pull_move(E::PullWait, Actor::Docket, url, Some(reason), at)
}

pub(super) fn verify_manual_status(root: &Path, id: &str, closing: bool) -> io::Result<()> {
    let repo = Repository::load(root).map_err(io::Error::other)?;
    if !repo.board_active() || !repo.get(id).is_some_and(docket_core::Ticket::on_board) {
        return Ok(());
    }
    if Repository::main_checkout(root).map_err(io::Error::other)? != root {
        return Err(crate::usage(
            "close or reopen the card in the main checkout",
        ));
    }
    let last = repo.get(id).and_then(docket_core::Ticket::column_move);
    if closing && let Some(last) = last {
        if last.pull().is_some()
            && !matches!(
                last.cause(),
                Event::PullMerged | Event::ResumeCloseOut | Event::FinishCloseOut
            )
        {
            return Err(crate::usage(
                "finish the pull request and any required close-out before closing",
            ));
        }
        if matches!(
            last.column(),
            Column::InProgress | Column::Review | Column::Blocked
        ) {
            let snapshot = docket_core::herdr::snapshot()?;
            if snapshot
                .terminals_for(&repo)
                .get(id)
                .is_some_and(|build| build.turn == docket_core::herdr::Turn::Building)
            {
                return Err(crate::usage(
                    "the worker must hand off or acknowledge Stop first",
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn reopen(root: &Path, id: &str) -> Result<(), RepositoryError> {
    let repo = Repository::load(root)?;
    if repo.board_active()
        && let Some(ticket) = repo.get(id).filter(|ticket| ticket.on_board())
        && ticket.column() == Column::Done
    {
        Repository::move_column(
            root,
            id,
            ticket.column_move(),
            Change {
                cause: Event::Reopen,
                actor: Actor::Coordinator,
                run: Run::Idle,
                public_reason: None,
                at: Timestamp::now(),
            },
        )?;
    }
    Ok(())
}

pub(super) fn complete(root: &Path, id: &str, foreman: bool) -> Result<(), RepositoryError> {
    // A legacy close in a records/build worktree is not a close-out in main.
    if Repository::main_checkout(root)? != root {
        return Ok(());
    }
    let repo = Repository::load(root)?;
    let Some(ticket) = repo.get(id) else {
        return Ok(());
    };
    if repo.board_active() && !ticket.on_board() {
        return Ok(());
    }
    let Some(last) = ticket.column_move() else {
        if repo.board_active()
            && let Some(reason) = ticket.close_reason.as_deref()
        {
            Repository::move_column(
                root,
                id,
                None,
                Change {
                    cause: Event::CloseWithoutDelivery,
                    actor: Actor::Coordinator,
                    run: Run::Idle,
                    public_reason: Some(reason),
                    at: Timestamp::now(),
                },
            )?;
            clear_dependents(root, id)?;
        }
        return Ok(());
    };
    let mut card = Card {
        root,
        id,
        last: last.clone(),
    };
    let at = Timestamp::now();
    if let Some(url) = last.pull().filter(|_| {
        matches!(
            last.cause(),
            Event::PullMerged | Event::CloseOutWait | Event::ResumeCloseOut
        )
    }) {
        card.pull_move(Event::FinishCloseOut, Actor::Docket, url, None, at)?;
    } else if foreman || repo.board_active() {
        match last.column() {
            Column::InProgress => {
                card.apply(Event::Complete, Actor::Worker, Run::HandedOff, None, at)?;
            }
            Column::Review => {
                card.apply(Event::Complete, Actor::Docket, Run::HandedOff, None, at)?;
            }
            Column::Backlog | Column::Ready | Column::Blocked
                if repo.board_active() && !foreman =>
            {
                card.apply(
                    Event::CloseWithoutDelivery,
                    Actor::Coordinator,
                    Run::Idle,
                    ticket.close_reason.as_deref(),
                    at,
                )?;
            }
            Column::Backlog | Column::Ready | Column::Blocked | Column::Done => {}
        }
    }
    if card.last.column() == Column::Done {
        clear_dependents(root, id)?;
    }
    Ok(())
}

/// Settle only waits whose recorded trigger can actually be read. A failed read leaves the card blocked.
pub(super) fn settle_waits(repo: &Repository, now: Timestamp) -> Result<(), RepositoryError> {
    if !repo.board_active() || Repository::main_checkout(&repo.root)? != repo.root {
        return Ok(());
    }
    for ticket in repo
        .list(None, None)
        .into_iter()
        .filter(|ticket| ticket.on_board())
    {
        let Some(last) = ticket.column_move() else {
            continue;
        };
        if last.column() != Column::Blocked
            || last.at() >= now
            || last.pull().is_some()
            || last.actor() == Actor::Foreman
        {
            continue;
        }
        let deps = last.cause() == Event::ScheduleBlocked
            || last
                .wait_target()
                .is_some_and(|id| ticket.blocked_by.iter().any(|blocker| blocker == id));
        let clear = if deps {
            ticket
                .blocked_by
                .iter()
                .all(|id| repo.blocker_closed(ticket, id))
        } else if let Some(target) = last
            .wait_target()
            .filter(|id| id.contains("-q-") || id.contains("-s-"))
        {
            command::ask_is_pending(&repo.root, &ticket.id, target).is_ok_and(|pending| !pending)
        } else {
            false
        };
        if clear {
            Repository::move_column(
                &repo.root,
                &ticket.id,
                Some(last),
                Change {
                    cause: Event::ClearWait,
                    actor: Actor::Docket,
                    run: Run::Idle,
                    public_reason: None,
                    at: now,
                },
            )?;
        }
    }
    Ok(())
}

pub(super) fn clear_dependents(root: &Path, id: &str) -> Result<(), RepositoryError> {
    let mut roots = std::collections::BTreeSet::from([root.to_path_buf()]);
    match docket_core::coordinator::Config::read() {
        Ok(config) => roots.extend(config.repos.into_iter().map(docket_platform::expand_home)),
        Err(error) => warn(id, Err(error)),
    }
    let configured = roots.into_iter().collect::<Vec<_>>();
    let repos: std::collections::BTreeMap<_, _> = configured
        .iter()
        .filter_map(|checkout| {
            let Ok(repo) = Repository::load_with(checkout, Some(&configured)) else {
                return None;
            };
            Some((checkout, repo))
        })
        .collect();
    for (checkout, repo) in &repos {
        for ticket in repo.list(None, None) {
            let Some(last) = ticket.column_move() else {
                continue;
            };
            if last.cause() != Event::ScheduleBlocked
                || !ticket.blocked_by.iter().any(|blocker| blocker == id)
                || !ticket.blocked_by.iter().all(|blocker| {
                    repo.get(blocker).map_or_else(
                        || {
                            ticket
                                .foreign_blockers
                                .get(blocker)
                                .and_then(|edge| edge.repo.as_ref())
                                .and_then(|other| repos.get(other))
                                .and_then(|other| other.get(blocker))
                                .is_some_and(|t| t.column() == Column::Done)
                        },
                        |t| t.column() == Column::Done,
                    )
                })
            {
                continue;
            }
            if let Some(mut card) = Card::from_repo(checkout, repo, &ticket.id) {
                card.apply(
                    Event::ClearWait,
                    Actor::Docket,
                    Run::Idle,
                    None,
                    Timestamp::now(),
                )?;
            }
        }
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
        if !Repository::board_cutover_present(root)
            && !root
                .join("tickets")
                .join(format!("{id}.column.json"))
                .exists()
        {
            return Ok(None);
        }
        Ok(Self::from_repo(root, &Repository::load(root)?, id))
    }

    fn from_repo(root: &'a Path, repo: &Repository, id: &'a str) -> Option<Self> {
        let ticket = repo.get(id)?;
        if (repo.board_active() && !ticket.on_board())
            || (!repo.board_active()
                && matches!(ticket.status(), Status::Closed | Status::Deferred))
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

    pub(super) fn wait_for_ask(
        &mut self,
        id: &str,
        reason: &str,
        at: Timestamp,
    ) -> Result<(), RepositoryError> {
        if self.last.wait_target() == Some(id)
            || column::step(self.last.column(), Event::Wait).is_err()
        {
            return Ok(());
        }
        self.last = Repository::move_wait_column(
            self.root,
            self.id,
            &self.last,
            Change {
                cause: Event::Wait,
                actor: Actor::Foreman,
                run: Run::Idle,
                public_reason: Some(reason),
                at,
            },
            id,
        )?;
        Ok(())
    }

    fn pull_move(
        &mut self,
        cause: Event,
        actor: Actor,
        url: &str,
        public_reason: Option<&str>,
        at: Timestamp,
    ) -> Result<(), RepositoryError> {
        self.last = Repository::move_pull_column(
            self.root,
            self.id,
            &self.last,
            Change {
                cause,
                actor,
                run: Run::HandedOff,
                public_reason,
                at,
            },
            url,
        )?;
        Ok(())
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
