mod cutover;

use super::{Repository, RepositoryError, invalid, io};
use crate::column::{Actor, Change, Event, Move};
use std::{
    fs,
    path::{Path, PathBuf},
};

const SUFFIX: &str = ".column.json";

pub(super) fn ticket_id(path: &Path) -> Option<&str> {
    path.file_name()?.to_str()?.strip_suffix(SUFFIX)
}

fn path(root: &Path, id: &str) -> PathBuf {
    root.join("tickets").join(format!("{id}{SUFFIX}"))
}

pub(super) fn read(path: &Path) -> Result<Option<Move>, RepositoryError> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io(path, error)),
        Ok(metadata) if !metadata.is_file() => {
            return Err(invalid(path, "expected a regular column record"));
        }
        Ok(_) => {}
    }
    let text = fs::read_to_string(path).map_err(|e| io(path, e))?;
    let saved: Move = serde_json::from_str(&text).map_err(|e| invalid(path, e.to_string()))?;
    saved.validate().map_err(|e| invalid(path, e))?;
    Ok(Some(saved))
}

impl Repository {
    pub(crate) fn recorded_ask_target(&self, id: &str) -> Option<&str> {
        let card = self.get(id)?.column_move()?;
        if card.cause() == Event::PullWait {
            card.pull()
        } else {
            card.wait_target()
        }
    }

    /// Save one move without editing the Markdown ticket or any legacy work control.
    ///
    /// `expected` is the last move the caller read (none for an untouched Backlog card).
    /// Actor and run evidence must come from the caller's authenticated workflow.
    ///
    /// # Errors
    /// Refuses stale reads, bad moves, and failed writes. Does not authorize pickup or merge.
    pub fn move_column(
        root: &Path,
        id: &str,
        expected: Option<&Move>,
        change: Change<'_>,
    ) -> Result<Move, RepositoryError> {
        Self::save_column(root, id, expected, change, None, None)
    }

    /// Record a real wait and the public identifier of the event that clears it.
    /// # Errors
    /// Refuses stale moves and unusable wait targets.
    pub fn move_wait_column(
        root: &Path,
        id: &str,
        expected: &Move,
        change: Change<'_>,
        target: &str,
    ) -> Result<Move, RepositoryError> {
        Self::save_column(root, id, Some(expected), change, None, Some(target))
    }

    /// Save a move for a verified pull observation or coordinator close-out.
    /// The caller verifies the forge response; the move never grants merge approval.
    /// # Errors
    /// Refuses stale reads, unrelated pulls, invalid close-out and failed writes.
    pub fn move_pull_column(
        root: &Path,
        id: &str,
        expected: &Move,
        change: Change<'_>,
        pull: &str,
    ) -> Result<Move, RepositoryError> {
        Self::save_column(root, id, Some(expected), change, Some(pull), None)
    }

    fn save_column(
        root: &Path,
        id: &str,
        expected: Option<&Move>,
        change: Change<'_>,
        pull: Option<&str>,
        wait_target: Option<&str>,
    ) -> Result<Move, RepositoryError> {
        Self::with_write_lock(root, || {
            let repo = Self::local_snapshot(root, None, None)?;
            let ticket = repo
                .get(id)
                .ok_or_else(|| invalid(root, "ticket not found"))?;
            let path = path(root, id);
            if ticket.column_move() != expected
                || expected.is_some_and(|last| last.at() >= change.at)
            {
                return Err(invalid(
                    &path,
                    "column changed since read or move time is not newer",
                ));
            }
            let epic_action = matches!(
                (change.cause, change.actor),
                (Event::PickUp | Event::PickUpReview, Actor::Owner)
                    | (Event::Complete, Actor::Owner | Actor::Coordinator)
            );
            if epic_action && ticket.ticket_type != crate::TicketType::Epic {
                return Err(invalid(
                    &path,
                    "this actor can make that move only for an epic",
                ));
            }
            if let (Some(last), Some(url)) = (expected, pull) {
                pull_move(last, change.cause, url).map_err(|error| invalid(&path, error))?;
            }
            let mut moved = change
                .apply(ticket.column(), pull)
                .map_err(|e| invalid(&path, e))?;
            if !ticket.schedulable()
                && (moved.column() == crate::column::Column::Ready
                    || moved.cause() == Event::ScheduleBlocked)
            {
                return Err(invalid(&path, "decision cards cannot be scheduled"));
            }
            if let Some(target) = wait_target {
                moved
                    .set_wait_target(target)
                    .map_err(|error| invalid(&path, error))?;
            }
            // One line makes concurrent moves of the same ticket a Git conflict, not a mixed receipt.
            let mut text =
                serde_json::to_string(&moved).map_err(|e| invalid(&path, e.to_string()))?;
            text.push('\n');
            if repo.board_active() && Self::main_checkout(root)? != root {
                return Err(invalid(&path, "move cards in the main checkout"));
            }
            if !ticket.on_board() && repo.board_active() {
                return Err(invalid(&path, "epics and planning maps do not have cards"));
            }
            let sidecar = read(&path)?;
            Self::publish(
                &path,
                &text,
                sidecar.is_some(),
                "read-only column record",
                || {
                    if read(&path)? != sidecar {
                        return Err(invalid(&path, "column changed since read"));
                    }
                    Ok(())
                },
            )?;
            Ok(moved)
        })
    }
}

fn pull_move(last: &Move, cause: Event, url: &str) -> Result<(), &'static str> {
    use Event as E;
    if last.pull().is_some_and(|saved| saved != url) {
        return Err("card is already following a different pull request");
    }
    let allowed = match cause {
        E::PullWait | E::PullMerged => {
            !matches!(
                last.cause(),
                E::PullMerged | E::CloseOutWait | E::ResumeCloseOut
            ) && (last.column() != crate::column::Column::Blocked || last.cause() == E::PullWait)
        }
        E::PullReady => last.cause() == E::PullWait,
        E::CloseOutWait => matches!(last.cause(), E::PullMerged | E::ResumeCloseOut),
        E::ResumeCloseOut => last.cause() == E::CloseOutWait,
        E::FinishCloseOut => matches!(
            last.cause(),
            E::PullMerged | E::CloseOutWait | E::ResumeCloseOut
        ),
        E::Schedule
        | E::ScheduleBlocked
        | E::PickUp
        | E::PickUpReview
        | E::HandOff
        | E::Complete
        | E::FixNow
        | E::QueueFix
        | E::Wait
        | E::ClearWait
        | E::PutAside
        | E::CloseWithoutDelivery
        | E::Reopen => false,
    };
    if !allowed {
        return Err("pull event does not match the card's current wait or close-out");
    }
    Ok(())
}
