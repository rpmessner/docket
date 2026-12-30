mod evidence;

use super::{Move, Repository, RepositoryError, invalid, io, path, read};
use crate::column::{Column, PreviousWait};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, collections::BTreeMap, fs, path::Path};

const FILE: &str = "tickets/.board-cutover.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Seed {
    at: Timestamp,
    moves: BTreeMap<String, Move>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    uncertain: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    previous_waits: BTreeMap<String, PreviousWait>,
}

fn publish(file: &Path, seed: &Seed) -> Result<(), RepositoryError> {
    let mut text =
        serde_json::to_string_pretty(seed).map_err(|error| invalid(file, error.to_string()))?;
    text.push('\n');
    Repository::publish(file, &text, false, "", || Ok(()))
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

fn placement_for<'a>(
    ticket: &crate::Ticket,
    main: &Path,
    observations: &'a evidence::Evidence,
    owner_step: Option<&'a str>,
    previous: Option<&'a PreviousWait>,
) -> (evidence::Placement<'a>, Option<&'a str>) {
    let stop = previous.filter(|wait| {
        ticket.status() != crate::Status::Closed
            && crate::instruction::binding_stop_target(ticket, &wait.waits_on) == Ok(true)
    });
    let wait = owner_step
        .map(|step| (step, "Waiting for the owner step"))
        .or_else(|| stop.map(|wait| (wait.waits_on.as_str(), wait.reason.as_str())));
    wait.map_or_else(
        || (observations.placement(ticket, main), None),
        |(target, reason)| {
            (
                evidence::Placement {
                    column: Column::Blocked,
                    reason,
                    pull: None,
                    uncertain: None,
                },
                Some(target),
            )
        },
    )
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

    /// Check that the slot reader's saved column inputs still match the main checkout.
    /// # Errors
    /// Reports a failed Git or column record read.
    pub fn columns_current(&self) -> Result<bool, RepositoryError> {
        let main = board_checkout(&self.root)?;
        let root = main.as_deref().unwrap_or(&self.root);
        let saved = if main.is_some() { seed(root)? } else { None };
        if saved.as_ref().map(|seed| seed.at) != self.board_at {
            return Ok(false);
        }
        for ticket in self.tickets.values().filter(|ticket| ticket.on_board()) {
            let latest = read(&path(root, &ticket.id))?;
            let initial = saved.as_ref().and_then(|s| s.moves.get(&ticket.id));
            if newest(initial, latest.as_ref()) != ticket.column_move() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Save columns before exposing an old project to any board reader. Linked
    /// worktrees share the main checkout's records; snapshots without Git are read-only.
    pub(in crate::repository) fn migrate_columns(root: &Path) -> Result<(), RepositoryError> {
        let Some(main) = board_checkout(root)? else {
            return Ok(());
        };
        let file = main.join(FILE);
        if fs::symlink_metadata(&file).is_ok() {
            return Ok(());
        }
        let before = Self::local_snapshot(&main, None, None)?;
        if before.board_at.is_some() {
            return Ok(());
        }
        let observations = evidence::read(&before);
        Self::with_common_store_lock(&main, |store| {
            if seed(&main)?.is_some() {
                return Ok(());
            }
            let mut current = Self::local_snapshot(&main, None, Some(store))?;
            if before.hashes != current.hashes
                || current.tickets.values().any(|ticket| {
                    before.get(&ticket.id).and_then(crate::Ticket::column_move)
                        != ticket.column_move()
                })
            {
                return Err(invalid(
                    &file,
                    "tickets changed during the board migration; retry",
                ));
            }
            current.load_legacy_admission(&main, store)?;
            let at = Timestamp::now();
            let owner_asks = crate::steps::Steps::import_owner_asks(&current, store)?;
            let previous_waits: BTreeMap<_, _> = current
                .holds
                .records
                .iter()
                .map(|(id, hold)| {
                    (
                        id.clone(),
                        PreviousWait {
                            reason: hold.reason.clone(),
                            waits_on: hold.waits_on.clone(),
                        },
                    )
                })
                .collect();
            let mut moves = BTreeMap::new();
            let mut uncertain = BTreeMap::new();
            for ticket in current.tickets.values().filter(|ticket| ticket.on_board()) {
                let (placement, target) = placement_for(
                    ticket,
                    &main,
                    &observations,
                    owner_asks.get(&ticket.id).map(String::as_str),
                    previous_waits.get(&ticket.id),
                );
                if let Some(reason) = placement.uncertain {
                    uncertain.insert(ticket.id.clone(), reason.to_owned());
                }
                let last = ticket.column_move();
                if last.map_or(Column::Backlog, Move::column) == placement.column
                    && (target.is_none() || last.and_then(Move::wait_target) == target)
                {
                    continue;
                }
                if ticket.column_move().is_some_and(|saved| saved.at() >= at) {
                    return Err(invalid(
                        &file,
                        "cannot migrate a column move dated in the future",
                    ));
                }
                let saved = Move::cutover(
                    placement.column,
                    at,
                    placement.reason,
                    target,
                    placement.pull,
                    false,
                )
                .map_err(|error| invalid(&file, error))?;
                moves.insert(ticket.id.clone(), saved);
            }
            publish(
                &file,
                &Seed {
                    at,
                    moves,
                    uncertain,
                    previous_waits,
                },
            )
        })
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
            ticket.previous_wait = seed.previous_waits.remove(&ticket.id);
            let latest = if main.as_ref() == self.root {
                ticket.column_move.take()
            } else {
                read(&path(&main, &ticket.id))?
            };
            let initial = seed.moves.get(&ticket.id);
            ticket.column_move = newest(initial, latest.as_ref()).cloned();
        }
        Ok(())
    }
}

fn newest<'a>(initial: Option<&'a Move>, latest: Option<&'a Move>) -> Option<&'a Move> {
    match (initial, latest) {
        (Some(initial), Some(latest)) if latest.at() <= initial.at() => Some(initial),
        (initial, latest) => latest.or(initial),
    }
}
