//! Provenance for the existing park cascade, local to the checkout it changed.
use super::{Repository, RepositoryError, Triage, TriageReceipt, invalid};
use crate::repository::store;
use crate::{Role, Status, Ticket, TicketType, ticket::GoMark};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpicParkPreview {
    pub id: String,
    pub title: String,
    root: PathBuf,
    moving: BTreeSet<String>,
    staying: BTreeSet<String>,
    running: BTreeSet<String>,
    reviewed: BTreeMap<String, (String, Option<GoMark>)>,
}

impl EpicParkPreview {
    #[must_use]
    pub fn counts(&self) -> (usize, usize, usize) {
        (self.moving.len(), self.staying.len(), self.running.len())
    }
}

#[derive(Clone, Debug)]
pub struct ParkedEpic {
    pub id: String,
    pub members: BTreeSet<String>,
    pub was_approved: bool,
    stamp: String,
}

#[derive(Debug, Serialize)]
pub struct EpicRestore {
    pub restored: Vec<String>,
    pub skipped: Vec<String>,
    /// Reverses exactly this restore; absent from the CLI's JSON.
    #[serde(skip)]
    pub receipt: Option<EpicRestoreReceipt>,
}

/// What one successful restore wrote, so Undo can park the same group again
/// and refuse once any of those tickets, the approval or the record changed.
#[derive(Clone, Debug)]
pub struct EpicRestoreReceipt {
    id: String,
    record: Record,
    written: BTreeMap<PathBuf, String>,
    own_mark: Option<GoMark>,
}

impl EpicRestoreReceipt {
    /// Park the restored group again.
    /// # Errors
    /// Refuses when the group was parked again, any restored ticket or the
    /// epic's approval changed, or another approval would change.
    pub fn undo(&self, root: &Path, Role::Owner: Role) -> Result<(), RepositoryError> {
        Repository::with_store(root, |store| self.undo_locked(root, store))
    }

    fn undo_locked(&self, root: &Path, store: &Path) -> Result<(), RepositoryError> {
        let id = self.id.as_str();
        let path = record_dir(root)?.join(id);
        let mut sources = BTreeMap::new();
        let mut repo = Repository::load_snapshot(root, Some(&mut sources), Some(store))?;
        let stale = |reason: &str| invalid(&path, reason);
        if path.exists() {
            return Err(stale("Epic was parked again."));
        }
        if self
            .written
            .iter()
            .any(|(path, text)| sources.get(path) != Some(text))
            || repo.get(id).and_then(Ticket::own_go) != self.own_mark.as_ref()
            || repo.conflicts.contains(id)
        {
            return Err(stale(
                "Tickets changed since they were brought back. Undo would overwrite edits.",
            ));
        }
        let mut edits = BTreeMap::new();
        for key in self.written.keys() {
            let stem = key.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            let after = if stem == id {
                &self.record.epic.after
            } else {
                self.record
                    .members
                    .get(stem)
                    .map(|row| &row.after)
                    .ok_or_else(|| stale("Missing member of epic park"))?
            };
            edits.insert(key.clone(), after.clone());
        }
        let prior = repo
            .tickets
            .keys()
            .filter(|key| !edits.contains_key(&ticket_path(root, key)))
            .map(|key| (key.clone(), repo.go_source(key).map(|t| t.id.clone())))
            .collect::<Vec<_>>();
        for (key, text) in &edits {
            let (ticket, _) =
                crate::codec::parse_stored(text).map_err(|source| RepositoryError::Parse {
                    path: key.clone(),
                    source,
                })?;
            repo.tickets.insert(ticket.id.clone(), ticket);
        }
        repo.validate()?;
        repo.resolve_inheritance();
        if prior
            .iter()
            .any(|(key, source)| repo.go_source(key).map(|t| &t.id) != source.as_ref())
        {
            return Err(stale(
                "Parking this epic again would change another approval.",
            ));
        }
        let mut current = BTreeMap::new();
        Repository::load_snapshot(root, Some(&mut current), Some(store))?;
        if current != sources {
            return Err(invalid(
                root,
                "Tickets changed during undo. Review the Backlog.",
            ));
        }
        let text =
            serde_json::to_string(&self.record).map_err(|e| invalid(&path, e.to_string()))?;
        store::save(&path, &text)?;
        let mark = store.join(crate::store_paths::GO).join(id);
        let saved = match Repository::save_edits(edits, &sources) {
            Ok(saved) => saved,
            Err(error) => {
                return Err(store::remove(&path).err().unwrap_or(error));
            }
        };
        if self.own_mark.is_some()
            && let Err(error) = store::remove(&mark)
        {
            let error = saved.rollback(error);
            return Err(store::remove(&path).err().unwrap_or(error));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Row {
    title: String,
    before: String,
    after: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Record {
    stamp: String,
    approval: Option<(String, GoMark)>,
    epic: Row,
    members: BTreeMap<String, Row>,
}

fn record_dir(root: &Path) -> Result<PathBuf, RepositoryError> {
    let dir = Repository::git_dir(root)?.join("docket-epic-parks");
    store::directory(&dir)?;
    Ok(dir)
}

fn read(path: &Path) -> Result<Record, RepositoryError> {
    serde_json::from_str(&store::read(path)?).map_err(|e| invalid(path, e.to_string()))
}

fn ticket_path(root: &Path, id: &str) -> PathBuf {
    root.join("tickets").join(format!("{id}.md"))
}

impl Repository {
    /// Plan the approval loss using the same ancestor resolution as the cascade.
    #[must_use]
    pub fn preview_epic_park(
        &self,
        id: &str,
        live: Option<&BTreeSet<String>>,
    ) -> Option<EpicParkPreview> {
        let epic = self.get(id)?;
        if epic.ticket_type != TicketType::Epic
            || epic.status() == Status::Closed
            || epic.is_backlogged()
        {
            return None;
        }
        let mut plan = EpicParkPreview {
            id: id.to_owned(),
            title: epic.title.clone(),
            root: self.root.clone(),
            moving: BTreeSet::new(),
            staying: BTreeSet::new(),
            running: BTreeSet::new(),
            reviewed: BTreeMap::new(),
        };
        for ticket in self.tickets.values() {
            let source = self.go_source(&ticket.id);
            if ticket.id != id {
                if source.is_none() || !self.is_under(ticket, id) {
                    continue;
                }
                if source.is_some_and(|t| t.id == id)
                    && self.approved_ancestor_excluding(ticket, Some(id)).is_none()
                {
                    plan.moving.insert(ticket.id.clone());
                    if crate::graph::building(ticket, live) {
                        plan.running.insert(ticket.id.clone());
                    }
                } else if ticket.own_go().is_some() {
                    plan.staying.insert(ticket.id.clone());
                }
            }
            plan.reviewed.insert(
                ticket.id.clone(),
                (
                    self.hashes.get(&ticket.id)?.clone(),
                    source.and_then(Ticket::own_go).cloned(),
                ),
            );
        }
        Some(plan)
    }

    fn is_under(&self, ticket: &Ticket, id: &str) -> bool {
        std::iter::successors(ticket.parent.as_deref(), |parent| {
            self.get(parent)?.parent.as_deref()
        })
        .any(|parent| parent == id)
    }

    /// Park only the group shown at confirmation time.
    /// # Errors
    /// Refuses a stale preview or failed write.
    pub fn park_reviewed_epic(
        root: &Path,
        preview: &EpicParkPreview,
        live: Option<&BTreeSet<String>>,
        Role::Owner: Role,
    ) -> Result<TriageReceipt, RepositoryError> {
        Self::with_store(root, |store| {
            Self::triage_locked(root, store, &preview.id, Triage::Park, "", |repo| {
                repo.preview_epic_park(&preview.id, live).as_ref() == Some(preview)
            })
            .map(|(_, receipt)| receipt)
        })
    }

    /// Read groups whose epic is still parked. Members that changed are shown
    /// independently when still in Backlog, but remain in the restore result.
    #[must_use]
    pub fn parked_epics(&self) -> &[ParkedEpic] {
        &self.parked_epics
    }

    pub(in crate::repository) fn read_parked_epics(&mut self) {
        let mut epics = self
            .tickets
            .values()
            .filter(|t| t.ticket_type == TicketType::Epic && t.is_backlogged())
            .peekable();
        if epics.peek().is_none() {
            return;
        }
        let Ok(dir) = record_dir(&self.root) else {
            return;
        };
        self.parked_epics = epics
            .filter_map(|t| {
                let Ok(record) = read(&dir.join(&t.id)) else {
                    // Parks from older versions have no group record.
                    return None;
                };
                let members = record
                    .members
                    .iter()
                    .filter(|(id, row)| self.matches_parked(id, row))
                    .map(|(id, _)| id.clone())
                    .collect();
                Some(ParkedEpic {
                    id: t.id.clone(),
                    members,
                    was_approved: record.approval.is_some(),
                    stamp: record.stamp,
                })
            })
            .collect();
    }

    fn matches_parked(&self, id: &str, row: &Row) -> bool {
        self.get(id).is_some_and(Ticket::is_backlogged)
            && !self.conflicts.contains(id)
            && Self::source_hash(&self.root, &row.after)
                .is_ok_and(|hash| self.hashes.get(id) == Some(&hash))
    }

    /// Restore the latest recorded park (CLI), or the group displayed by the window.
    /// # Errors
    /// Refuses a missing or changed epic, a superseded group or failed writes.
    pub fn bring_back_epic(
        root: &Path,
        id: &str,
        reviewed: Option<&ParkedEpic>,
        Role::Owner: Role,
    ) -> Result<EpicRestore, RepositoryError> {
        if reviewed.is_some_and(|group| group.id != id) {
            return Err(invalid(root, "Review this epic before bringing it back."));
        }
        Self::with_store(root, |store| {
            restore(root, store, id, reviewed.map(|g| g.stamp.as_str()), false)
        })
    }
}

pub(super) fn save(
    repo: &Repository,
    epic: &Ticket,
    approval: Option<(String, GoMark)>,
    before: &BTreeMap<PathBuf, String>,
    after: &str,
    members: &BTreeMap<PathBuf, String>,
) -> Result<Box<str>, RepositoryError> {
    let row = |path: &Path, title: &str, after: &str| {
        let text = before
            .get(path)
            .ok_or_else(|| invalid(path, "Missing ticket before epic park"))?;
        Ok(Row {
            title: title.to_owned(),
            before: text.clone(),
            after: after.to_owned(),
        })
    };
    let entries = members
        .iter()
        .map(|(path, after)| {
            let ticket = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .and_then(|id| repo.get(id))
                .ok_or_else(|| invalid(path, "Missing member of epic park"))?;
            Ok((ticket.id.clone(), row(path, &ticket.title, after)?))
        })
        .collect::<Result<_, _>>()?;
    let record = Record {
        stamp: jiff::Timestamp::now().to_string(),
        approval,
        epic: row(&ticket_path(&repo.root, &epic.id), &epic.title, after)?,
        members: entries,
    };
    let path = record_dir(&repo.root)?.join(&epic.id);
    let text = serde_json::to_string(&record).map_err(|e| invalid(&path, e.to_string()))?;
    // Write provenance before changing tickets: a record alone cannot restore
    // anything until the epic's parked snapshot and absent approval match.
    store::save(&path, &text)?;
    Ok(record.stamp.into_boxed_str())
}

pub(super) fn undo(
    root: &Path,
    store: &Path,
    epic_path: &Path,
    stamp: &str,
) -> Result<(), RepositoryError> {
    let id = epic_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|id| ticket_path(root, id) == epic_path)
        .ok_or_else(|| invalid(epic_path, "Undo belongs to another checkout."))?;
    restore(root, store, id, Some(stamp), true).map(|_| ())
}

fn restore(
    root: &Path,
    store: &Path,
    id: &str,
    stamp: Option<&str>,
    strict: bool,
) -> Result<EpicRestore, RepositoryError> {
    if !crate::valid_id(id) {
        return Err(invalid(root, "Invalid epic ID."));
    }
    let path = record_dir(root)?.join(id);
    let record = read(&path)?;
    let mut sources = BTreeMap::new();
    let mut repo = Repository::load_snapshot(root, Some(&mut sources), Some(store))?;
    if stamp.is_some_and(|stamp| stamp != record.stamp) || !repo.matches_parked(id, &record.epic) {
        return Err(invalid(&path, "Epic changed since it was parked."));
    }
    let mut outcome = EpicRestore {
        restored: Vec::new(),
        skipped: Vec::new(),
        receipt: None,
    };
    let mut edits = BTreeMap::new();
    for (key, row) in &record.members {
        if !repo.matches_parked(key, row) {
            outcome.skipped.push(row.title.clone());
            continue;
        }
        edits.insert(ticket_path(root, key), row.before.clone());
        outcome.restored.push(key.clone());
    }
    if strict && !outcome.skipped.is_empty() {
        return Err(invalid(
            &path,
            "Parked tickets changed. Undo would overwrite a decision.",
        ));
    }
    edits.insert(ticket_path(root, id), record.epic.before.clone());
    let prior = repo
        .tickets
        .keys()
        .filter(|key| !edits.contains_key(&ticket_path(root, key)))
        .map(|key| (key.clone(), repo.go_source(key).map(|t| t.id.clone())))
        .collect::<Vec<_>>();
    let own_mark = record
        .approval
        .as_ref()
        .filter(|(source, _)| source == id)
        .map(|(_, mark)| mark);
    for (path, text) in &edits {
        let (mut ticket, _) =
            crate::codec::parse_stored(text).map_err(|source| RepositoryError::Parse {
                path: path.clone(),
                source,
            })?;
        if *path != ticket_path(root, &ticket.id)
            || ticket.is_backlogged()
            || ticket.status() == Status::Closed
        {
            return Err(invalid(path, "Invalid ticket in epic park record."));
        }
        if ticket.id == id
            && let Some(mark) = own_mark
        {
            ticket.load_mark(mark.clone());
        }
        repo.tickets.insert(ticket.id.clone(), ticket);
    }
    repo.validate()?;
    repo.resolve_inheritance();
    let source = repo
        .go_source(id)
        .and_then(|ticket| ticket.own_go().map(|mark| (&ticket.id, mark)));
    let approved_before = record.approval.as_ref().map(|(id, mark)| (id, mark));
    if source != approved_before
        || outcome
            .restored
            .iter()
            .any(|key| repo.go_source(key).is_none())
        || prior
            .iter()
            .any(|(key, source)| repo.go_source(key).map(|t| &t.id) != source.as_ref())
    {
        return Err(invalid(
            &path,
            "Restoring this epic would change another approval.",
        ));
    }
    let mut current = BTreeMap::new();
    Repository::load_snapshot(root, Some(&mut current), Some(store))?;
    if current != sources {
        return Err(invalid(
            root,
            "Tickets changed during restore. Review the Backlog.",
        ));
    }
    let written = edits.clone();
    publish_restore(store, id, &path, edits, &sources, own_mark)?;
    outcome.receipt = Some(EpicRestoreReceipt {
        id: id.to_owned(),
        record: record.clone(),
        written,
        own_mark: own_mark.cloned(),
    });
    Ok(outcome)
}

fn publish_restore(
    store: &Path,
    id: &str,
    record: &Path,
    edits: BTreeMap<PathBuf, String>,
    sources: &BTreeMap<PathBuf, String>,
    own_mark: Option<&GoMark>,
) -> Result<(), RepositoryError> {
    let mark_path = store.join(crate::store_paths::GO).join(id);
    let mark = own_mark
        .map(|mark| store::encode(&mark_path, mark))
        .transpose()?;
    let saved = Repository::save_edits(edits, sources)?;
    if let Some(mark) = mark
        && let Err(error) = store::save(&mark_path, &mark)
    {
        return Err(saved.rollback(error));
    }
    if let Err(error) = store::remove(record) {
        if own_mark.is_some() {
            store::remove(&mark_path).map_err(|e| saved.rollback(e))?;
        }
        return Err(saved.rollback(error));
    }
    Ok(())
}
