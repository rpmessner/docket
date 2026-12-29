//! Window-only receipt. Ordinary triage must never re-grant a revoked mark.
use super::{Repository, RepositoryError, invalid, io};
use crate::{Role, Ticket, Triage, graph, repository::store};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    time::SystemTime,
};

#[derive(Debug)]
enum Restore {
    Original(String),
    // A reader's explicit Restore is a new owner decision. The message grant
    // itself can never be replayed, even by the withdrawal receipt.
    Reapprove(Box<Ticket>),
}

impl Restore {
    fn encode(&self, path: &std::path::Path) -> Result<String, RepositoryError> {
        match self {
            Self::Original(text) => Ok(text.clone()),
            Self::Reapprove(original) => {
                use crate::owner_request::{Event, State, step};
                step(State::Parked, Event::Approve)
                    .map_err(|_refused| invalid(path, "Approval changed"))?;
                let mut ticket = original.clone();
                ticket
                    .set_go(false, Some(Role::Owner))
                    .map_err(|e| io(path, e))?;
                ticket
                    .set_go(true, Some(Role::Owner))
                    .map_err(|e| io(path, e))?;
                store::encode(
                    path,
                    ticket
                        .own_go()
                        .ok_or_else(|| invalid(path, "Missing approval"))?,
                )
            }
        }
    }
}

#[derive(Debug)]
pub struct Withdrawal {
    id: String,
    root: PathBuf,
    mark: Option<Restore>,
    before: BTreeMap<PathBuf, String>,
    after: Vec<(Ticket, String, SystemTime)>,
    // Clearing a direct mark can leave the ticket bytes unchanged under an epic.
    // In that case expire conservatively on any intervening Go publication.
    mark_directory: Option<SystemTime>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Edit {
    Clear,
    Park,
    CloseStale,
}

fn mark_revision(dir: &std::path::Path) -> Result<Option<SystemTime>, RepositoryError> {
    let path = dir.join(crate::store_paths::GO);
    match std::fs::metadata(&path).and_then(|m| m.modified()) {
        Ok(at) => Ok(Some(at)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(&path, e)),
    }
}

fn available(ticket: &Ticket, live: Option<&BTreeSet<String>>) -> Result<(), RepositoryError> {
    if let Some(request) = ticket.owner_request() {
        use crate::owner_request::{Event, step};
        let state = request.state(
            jiff::Timestamp::now(),
            ticket.status(),
            live.map(|ids| ids.contains(&ticket.id)),
        );
        if step(state, Event::Undo).is_err() {
            return Err(invalid(
                std::path::Path::new(&ticket.id),
                "Undo locked. Check the build state before parking.",
            ));
        }
    }
    if graph::building(ticket, live) {
        return Err(invalid(
            std::path::Path::new(&ticket.id),
            "Both actions are locked during a build.",
        ));
    }
    Ok(())
}

impl Repository {
    /// Withdraw a displayed direct Go, or explicitly park even inherited work.
    /// # Errors
    /// Refuses stale or building work and failed writes.
    pub fn withdraw_approval(
        &mut self,
        id: &str,
        park: bool,
        live: Option<&BTreeSet<String>>,
        Role::Owner: Role,
    ) -> Result<Withdrawal, RepositoryError> {
        let root = self.root.clone();
        Self::with_store(&root, |dir| self.withdraw_locked(dir, id, park, live, ""))
    }

    pub(super) fn withdraw_locked(
        &mut self,
        dir: &std::path::Path,
        id: &str,
        park: bool,
        live: Option<&BTreeSet<String>>,
        reason: &str,
    ) -> Result<Withdrawal, RepositoryError> {
        let edit = if park { Edit::Park } else { Edit::Clear };
        self.withdraw_reviewed(dir, id, edit, live, reason)
    }

    pub(super) fn withdraw_reviewed(
        &mut self,
        dir: &std::path::Path,
        id: &str,
        edit: Edit,
        live: Option<&BTreeSet<String>>,
        reason: &str,
    ) -> Result<Withdrawal, RepositoryError> {
        let root = self.root.clone();
        let mut sources = BTreeMap::new();
        let mut repo = Self::load_snapshot(&root, Some(&mut sources), Some(dir))?;
        let affected = repo.affected(Some(id));
        let ticket = repo
            .get(id)
            .ok_or_else(|| invalid(&root, "Missing ticket"))?;
        if repo.go_source(id).is_none()
            || (edit != Edit::Park && ticket.own_go().is_none())
            || self.get(id) != Some(ticket)
            || self.hashes.get(id) != repo.hashes.get(id)
        {
            return Err(invalid(&root, "Approval changed. Review the ticket."));
        }
        let edit = if edit == Edit::Clear && ticket.owner_request().is_some() {
            Edit::Park
        } else {
            edit
        };
        let inherited = repo.go_source(id).filter(|source| source.id != id).cloned();
        if inherited
            .as_ref()
            .is_some_and(|source| self.get(&source.id) != Some(source))
        {
            return Err(invalid(&root, "Epic approval changed. Review the ticket."));
        }
        let path = dir.join(crate::store_paths::GO).join(id);
        let mark = if ticket
            .own_go()
            .is_some_and(|go| go.by == crate::ticket::Source::OwnerRequest)
        {
            Some(Restore::Reapprove(Box::new(ticket.clone())))
        } else {
            ticket
                .own_go()
                .map(|m| store::encode(&path, m).map(Restore::Original))
                .transpose()?
        };
        let mut ticket = match edit {
            Edit::Clear => Ok(ticket.clone()),
            Edit::Park => repo.triage_edit(id, Triage::Park, reason),
            Edit::CloseStale => repo.triage_edit(id, Triage::CloseStale, ""),
        }
        .map_err(|e| io(&root, e))?;
        ticket
            .set_go(false, Some(Role::Owner))
            .map_err(|e| io(&root, e))?;
        repo.tickets.insert(id.to_owned(), ticket);
        let mut changed = repo.reconcile(affected, &format!("Go removed from {id}"));
        if edit != Edit::Clear {
            changed.push(id.to_owned());
        }
        let mut before = BTreeMap::new();
        for key in &changed {
            let file = root.join("tickets").join(format!("{key}.md"));
            let text = sources
                .get(&file)
                .ok_or_else(|| invalid(&file, "Missing ticket"))?;
            before.insert(file, text.clone());
        }
        let mut reviewed = changed.clone();
        if !reviewed.iter().any(|key| key == id) {
            reviewed.push(id.to_owned());
        }
        for key in &reviewed {
            let seen = self
                .get(key)
                .ok_or_else(|| invalid(&root, "Review changed work."))?;
            available(seen, live)?;
            if self.hashes.get(key) != repo.hashes.get(key) {
                return Err(invalid(&root, "Review changed work."));
            }
        }
        let saved = repo.save_parking(&changed, &sources)?;
        if let Some(old) = repo.legacy.get(id) {
            store::save(&dir.join(crate::store_paths::MIGRATED).join(id), &old.at)
                .map_err(|e| saved.rollback(e))?;
        }
        store::remove(&path).map_err(|e| saved.rollback(e))?;
        if edit == Edit::CloseStale {
            store::forget_filer(dir, id);
        }
        *self = Self::load_snapshot(&root, None, Some(dir))?;
        let mark_directory = mark_revision(dir)?;
        let mut after = Vec::new();
        if let Some(source) = inherited {
            reviewed.push(source.id);
        }
        for key in reviewed {
            after.push(self.reviewed_work(&key)?);
        }
        Ok(Withdrawal {
            id: id.to_owned(),
            root: root.clone(),
            mark,
            mark_directory,
            before,
            after,
        })
    }

    fn reviewed_work(&self, id: &str) -> Result<(Ticket, String, SystemTime), RepositoryError> {
        let path = self.root.join("tickets").join(format!("{id}.md"));
        let ticket = self
            .get(id)
            .ok_or_else(|| invalid(&path, "Missing ticket"))?;
        let modified = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .map_err(|e| io(&path, e))?;
        let hash = self
            .hashes
            .get(id)
            .ok_or_else(|| invalid(&path, "Missing ticket hash"))?;
        Ok((ticket.clone(), hash.clone(), modified))
    }
}

impl Withdrawal {
    /// Restore precisely this withdrawal, never an ordinary triage edit.
    /// # Errors
    /// Refuses later edits, approvals, active builds and failed writes.
    pub fn restore_approval(
        &self,
        repo: &mut Repository,
        live: Option<&BTreeSet<String>>,
        Role::Owner: Role,
    ) -> Result<(), RepositoryError> {
        let root = &self.root;
        if &repo.root != root {
            return Err(invalid(root, "Wrong project."));
        }
        Repository::with_store(root, |dir| {
            let mut sources = BTreeMap::new();
            let current = Repository::load_snapshot(root, Some(&mut sources), Some(dir))?;
            if !self
                .before
                .contains_key(&root.join("tickets").join(format!("{}.md", self.id)))
                && mark_revision(dir)? != self.mark_directory
            {
                return Err(invalid(
                    root,
                    "Approvals changed. Review the ticket instead of undoing.",
                ));
            }
            for expected in &self.after {
                available(&expected.0, live)?;
                let id = &expected.0.id;
                if current.reviewed_work(id)? != *expected || current.conflicts.contains(id) {
                    return Err(invalid(
                        root,
                        "Work changed. Undo would overwrite a later decision.",
                    ));
                }
            }
            let path = dir.join(crate::store_paths::GO).join(&self.id);
            let mark = self.mark.as_ref().map(|m| m.encode(&path)).transpose()?;
            let saved = Repository::save_edits(self.before.clone(), &sources)?;
            if let Some(mark) = mark {
                store::save(&path, &mark).map_err(|e| saved.rollback(e))?;
            }
            *repo = Repository::load_snapshot(root, None, Some(dir))?;
            Ok(())
        })
    }
}
