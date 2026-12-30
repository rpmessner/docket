use super::{Move, Repository, RepositoryError, invalid, io, path, read};
use crate::column::Column;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const FILE: &str = "tickets/.board-cutover.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Seed {
    at: Timestamp,
    moves: BTreeMap<String, Move>,
}

/// One reviewed proposal, with the owner's resolution applied to any uncertainty.
#[derive(Debug)]
pub struct CutoverRow<'a> {
    pub id: &'a str,
    pub column: Column,
    pub reason: &'a str,
    pub target: Option<&'a str>,
    pub pull: Option<&'a str>,
    pub dependency: bool,
}

fn seed(main: &Path) -> Result<Option<Seed>, RepositoryError> {
    let path = main.join(FILE);
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io(&path, error)),
        Ok(meta) if !meta.is_file() => {
            return Err(invalid(&path, "expected a regular board cutover record"));
        }
        Ok(_) => {}
    }
    let text = fs::read_to_string(&path).map_err(|error| io(&path, error))?;
    let seed: Seed =
        serde_json::from_str(&text).map_err(|error| invalid(&path, error.to_string()))?;
    for saved in seed.moves.values() {
        saved.validate().map_err(|error| invalid(&path, error))?;
    }
    Ok(Some(seed))
}

fn board_checkout(root: &Path) -> Result<Option<Cow<'_, Path>>, RepositoryError> {
    let git = root.join(".git");
    if git.is_dir() {
        return Ok(Some(Cow::Borrowed(root)));
    }
    if git.try_exists().map_err(|error| io(&git, error))? {
        return Repository::main_checkout(root).map(|main| Some(Cow::Owned(main)));
    }
    Ok(None)
}

impl Repository {
    /// Check for a cutover record in a main checkout without opening the repository.
    #[must_use]
    pub fn board_cutover_present(main: &Path) -> bool {
        main.join(FILE).exists()
    }

    /// Whether this checkout's project runs from saved columns, not legacy approval.
    #[must_use]
    pub fn board_active(&self) -> bool {
        self.board_at.is_some()
    }

    /// Recheck mode after taking the machine slot lock, before acting on an earlier snapshot.
    /// # Errors
    /// Reports a failed Git or cutover record read.
    pub fn board_mode_current(&self) -> Result<bool, RepositoryError> {
        let Some(main) = board_checkout(&self.root)? else {
            return Ok(!self.board_active());
        };
        Ok(seed(&main)?.map(|seed| seed.at) == self.board_at)
    }

    pub(in crate::repository) fn load_board(&mut self) -> Result<(), RepositoryError> {
        let Some(main) = board_checkout(&self.root)? else {
            return Ok(());
        };
        let Some(mut seed) = seed(&main)? else {
            return Ok(());
        };
        self.board_at = Some(seed.at);
        for ticket in self.tickets.values_mut() {
            let latest = if main.as_ref() == self.root {
                ticket.column_move.take()
            } else {
                read(&path(&main, &ticket.id))?
            };
            let initial = seed.moves.remove(&ticket.id);
            ticket.column_move = match (initial, latest) {
                (Some(initial), Some(latest)) if latest.at() <= initial.at() => Some(initial),
                (initial, latest) => latest.or(initial),
            };
        }
        Ok(())
    }

    /// Atomically publish the seed and the mode together in the main checkout. Existing
    /// sidecars and the records for questions, receipts and running builds are not changed.
    /// # Errors
    /// Refuses a changed ticket snapshot, an already switched project or an invalid seed.
    pub fn switch_to_board(
        &self,
        rows: &[CutoverRow<'_>],
        at: Timestamp,
        crate::Role::Owner: crate::Role,
    ) -> Result<PathBuf, RepositoryError> {
        let main = Self::main_checkout(&self.root)?;
        let file = main.join(FILE);
        if main != self.root {
            return Err(invalid(&file, "switch in the main checkout"));
        }
        Self::with_store(&main, |_| {
            let current = Self::local_snapshot(&main, None, None)?;
            if self.board_active() || current.board_active() {
                return Err(invalid(&file, "the project already uses the board"));
            }
            if self.hashes != current.hashes
                || self.list(None, None).iter().any(|old| {
                    current.get(&old.id).and_then(crate::Ticket::column_move) != old.column_move()
                })
            {
                return Err(invalid(&file, "tickets changed; run column preview again"));
            }
            let expected: std::collections::BTreeSet<_> = current
                .tickets
                .values()
                .filter(|ticket| ticket.on_board())
                .map(|ticket| ticket.id.as_str())
                .collect();
            let proposed: std::collections::BTreeSet<_> = rows.iter().map(|row| row.id).collect();
            if expected != proposed || proposed.len() != rows.len() {
                return Err(invalid(
                    &file,
                    "the proposal must name each card exactly once",
                ));
            }
            let mut moves = BTreeMap::new();
            for row in rows {
                let previous = current.get(row.id).and_then(crate::Ticket::column_move);
                if previous.map_or(Column::Backlog, Move::column) == row.column {
                    continue;
                }
                if previous.is_some_and(|saved| saved.at() >= at) {
                    return Err(invalid(
                        &file,
                        "wait until the cutover is newer than the saved move",
                    ));
                }
                let saved = Move::cutover(
                    row.column,
                    at,
                    row.reason,
                    row.target,
                    row.pull,
                    row.dependency,
                )
                .map_err(|error| invalid(&file, error))?;
                moves.insert(row.id.to_owned(), saved);
            }
            let mut text = serde_json::to_string_pretty(&Seed { at, moves })
                .map_err(|error| invalid(&file, error.to_string()))?;
            text.push('\n');
            Self::publish(&file, &text, false, "", || Ok(()))?;
            Ok(file)
        })
    }
}
