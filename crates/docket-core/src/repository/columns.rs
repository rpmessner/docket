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
            let moved = change
                .apply(ticket.column())
                .map_err(|e| invalid(&path, e))?;
            // One line makes concurrent moves of the same ticket a Git conflict, not a mixed receipt.
            let mut text =
                serde_json::to_string(&moved).map_err(|e| invalid(&path, e.to_string()))?;
            text.push('\n');
            Self::publish(
                &path,
                &text,
                expected.is_some(),
                "read-only column record",
                || {
                    if read(&path)?.as_ref() != expected {
                        return Err(invalid(&path, "column changed since read"));
                    }
                    Ok(())
                },
            )?;
            Ok(moved)
        })
    }
}
