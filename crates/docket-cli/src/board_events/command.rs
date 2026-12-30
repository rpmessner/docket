use super::{Actor, Change, Column, Event, Repository, Run, Timestamp};
use crate::{CliError, args::Args, output, usage};
use docket_core::{
    question::{Questions, State},
    steps::{self, Steps},
};
use std::{io, path::Path};

pub(crate) fn run(root: &Path, args: &Args<'_>) -> Result<(), CliError> {
    let repo = Repository::load(root)?;
    if !repo.board_active() {
        return Err(usage("this project has not switched to the board").into());
    }
    let [id] = args.words.as_slice() else {
        return Err(usage("provide one ticket ID").into());
    };
    let ticket = repo
        .get(id)
        .filter(|ticket| ticket.on_board())
        .ok_or_else(|| usage("card not found"))?;
    let last = ticket
        .column_move()
        .ok_or_else(|| usage("schedule the card before recording a wait"))?;
    let at = Timestamp::now();
    let change = |cause, reason| Change {
        cause,
        actor: Actor::Coordinator,
        run: Run::Idle,
        public_reason: reason,
        at,
    };
    let saved = if args.cmd.path == "column wait" {
        let reason = args
            .options
            .get("--reason")
            .copied()
            .ok_or_else(|| usage("provide a public --reason"))?;
        if last.column() == Column::Blocked
            && last.actor() == Actor::Coordinator
            && last.public_reason() == Some(reason)
            && last.wait_target() == args.options.get("--waits-on").copied()
        {
            return output::json(last).map_err(CliError::Stdout);
        }
        if matches!(last.cause(), Event::PullMerged | Event::ResumeCloseOut) {
            Repository::move_pull_column(
                root,
                id,
                last,
                change(Event::CloseOutWait, Some(reason)),
                last.pull().unwrap_or_default(),
            )?
        } else if let Some(target) = args.options.get("--waits-on") {
            if !ticket.blocked_by.iter().any(|blocker| blocker == target)
                && !ask_is_pending(root, id, target).unwrap_or(false)
            {
                return Err(usage(
                    "wait target must be a dependency, open ask or binding stop for this card",
                )
                .into());
            }
            Repository::move_wait_column(root, id, last, change(Event::Wait, Some(reason)), target)?
        } else {
            Repository::move_column(root, id, Some(last), change(Event::Wait, Some(reason)))?
        }
    } else {
        if last.actor() == Actor::Coordinator
            && matches!(last.cause(), Event::ClearWait | Event::ResumeCloseOut)
        {
            return output::json(last).map_err(CliError::Stdout);
        }
        let coordinator_can_clear = matches!(last.actor(), Actor::Owner | Actor::Coordinator)
            || (last.actor() == Actor::Foreman
                && last.cause() == Event::Wait
                && last.wait_target().is_none()
                && !crate::connect::Ledger::read()?
                    .active()
                    .any(|(ticket, _)| ticket == *id));
        if last.column() != Column::Blocked || !coordinator_can_clear {
            return Err(usage("the card is not waiting on a coordinator's clearance").into());
        }
        if ticket
            .blocked_by
            .iter()
            .any(|blocker| !repo.blocker_closed(ticket, blocker))
        {
            return Err(usage("a dependency is still open").into());
        }
        if let Some(target) = last.wait_target()
            && ask_is_pending(root, id, target).unwrap_or(true)
        {
            return Err(
                usage("the linked question or step is still open, or could not be read").into(),
            );
        }
        if last.cause() == Event::CloseOutWait {
            Repository::move_pull_column(
                root,
                id,
                last,
                change(Event::ResumeCloseOut, None),
                last.pull().unwrap_or_default(),
            )?
        } else {
            Repository::move_column(root, id, Some(last), change(Event::ClearWait, None))?
        }
    };
    output::json(&saved).map_err(CliError::Stdout)
}

pub(super) fn ask_is_pending(root: &Path, ticket: &str, target: &str) -> io::Result<bool> {
    if let Some(id) = target.strip_prefix("instruction:") {
        let repo = Repository::load(root).map_err(io::Error::other)?;
        let record = repo.get(ticket).ok_or_else(|| usage("card not found"))?;
        let items =
            docket_core::instruction::read(ticket, &record.body).map_err(io::Error::other)?;
        return Ok(docket_core::instruction::binding_stops(&items)
            .iter()
            .any(|item| item.id == id));
    }
    if target.contains("-q-") {
        let row = Questions::open(root)
            .and_then(|store| store.show(target))
            .map_err(io::Error::other)?;
        if row.header.ticket.as_deref() != Some(ticket) {
            return Err(usage("question belongs to a different ticket"));
        }
        return Ok(!matches!(
            row.header.status,
            State::Answered | State::Withdrawn
        ));
    }
    if target.contains("-s-") {
        let row = Steps::open(root)
            .and_then(|store| store.show(target))
            .map_err(io::Error::other)?;
        if row.ticket.as_deref() != Some(ticket) {
            return Err(usage("step belongs to a different ticket"));
        }
        return Ok(row.state == steps::State::Open);
    }
    Ok(false)
}
