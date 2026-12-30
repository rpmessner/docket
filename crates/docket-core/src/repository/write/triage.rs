use super::{Repository, RepositoryError, invalid, io as failure};
use crate::repository::store;
use crate::{
    Status, Ticket,
    status::{Event, today},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Triage {
    StillWanted,
    Park,
    BringBack,
    MarkGo,
    CloseStale,
    CloseFinished,
}

impl Triage {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::StillWanted => "still-wanted",
            Self::Park => "park",
            Self::BringBack => "bring-back",
            Self::MarkGo => "mark-go",
            Self::CloseStale => "close-stale",
            Self::CloseFinished => "close-finished",
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct TriageReceipt {
    path: PathBuf,
    before: String,
    after: String,
    granted: Option<crate::ticket::GoMark>,
    finished: bool,
    epic_children: Option<Vec<Self>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) epic_park: Option<Box<str>>,
}
/// A local Triage action's in-memory Undo, not a transferable authorization.
#[derive(Debug)]
pub struct WindowTriageUndo(WindowUndo);

#[derive(Debug)]
enum WindowUndo {
    Ticket(Box<TriageReceipt>),
    Backlog(Box<TriageReceipt>),
    Approval(Box<super::Withdrawal>),
}

impl WindowTriageUndo {
    /// # Errors
    /// Refuses stale receipts, changed approvals and failed writes.
    pub fn undo(&self, root: &Path, owner: crate::Role) -> Result<(), RepositoryError> {
        match &self.0 {
            WindowUndo::Ticket(receipt) => receipt.undo(root, owner),
            WindowUndo::Backlog(receipt) => {
                Repository::with_store(root, |store| receipt.restore_locked(root, store, true))
            }
            WindowUndo::Approval(receipt) => {
                let mut repo = Repository::load(root)?;
                let live = observed_builds(&repo);
                receipt.restore_approval(&mut repo, live.as_ref(), owner)
            }
        }
    }
}

fn observed_builds(repo: &Repository) -> Option<BTreeSet<String>> {
    // Unknown is not an empty list: withdrawal refuses unconfirmed builds.
    let Ok(ids) = crate::herdr::live_tickets_for(repo) else {
        return None;
    };
    Some(ids)
}

impl TriageReceipt {
    pub(super) fn new(path: PathBuf, before: String, after: String) -> Self {
        Self {
            path,
            before,
            after,
            granted: None,
            finished: false,
            epic_children: None,
            epic_park: None,
        }
    }

    /// Restore the original ticket, never a revoked Go mark. Reopened finished
    /// epics without inherited approval return to Backlog.
    /// # Errors
    /// Refuses another checkout, changed content, invalid references or failed I/O.
    pub fn undo(
        &self,
        root: &Path,
        crate::Role::Owner: crate::Role,
    ) -> Result<(), RepositoryError> {
        Repository::with_store(root, |store| self.undo_locked(root, store))
    }

    pub(super) fn undo_locked(&self, root: &Path, store: &Path) -> Result<(), RepositoryError> {
        self.restore_locked(root, store, false)
    }

    fn restore_locked(
        &self,
        root: &Path,
        store: &Path,
        to_backlog: bool,
    ) -> Result<(), RepositoryError> {
        if let Some(stamp) = &self.epic_park {
            return super::epic_park::undo(root, store, &self.path, stamp);
        }
        let mut sources = BTreeMap::new();
        let mut repo = Repository::load_snapshot(root, Some(&mut sources), Some(store))?;
        if sources.get(&self.path) != Some(&self.after) {
            return Err(invalid(
                &self.path,
                "Ticket changed since triage. Undo would overwrite edits.",
            ));
        }
        if let Some(children) = &self.epic_children {
            return self.undo_epic(children, &repo, store, &sources);
        }
        // A legacy inline mark may have been consumed since this receipt.
        let (mut original, _) =
            crate::codec::parse_stored(&self.before).map_err(|source| RepositoryError::Parse {
                path: self.path.clone(),
                source,
            })?;
        let mark = store.join(crate::store_paths::GO).join(&original.id);
        if repo.conflicts.contains(&original.id)
            || (to_backlog && repo.get(&original.id).and_then(Ticket::own_go).is_some())
            || (original.is_backlogged()
                && repo.get(&original.id).and_then(Ticket::own_go) != self.granted.as_ref())
        {
            return Err(invalid(&mark, "Go mark changed. Review the ticket."));
        }
        let id = original.id.clone();
        let affected = repo.affected(Some(&id));
        if !original.is_backlogged()
            && let Some(go) = repo.get(&id).and_then(Ticket::own_go)
        {
            original.load_mark(go.clone());
        }
        if to_backlog {
            original.park("No approval before closing as stale");
        }
        repo.tickets.insert(id.clone(), original);
        repo.validate()?;
        let mut parked = repo.reconcile(affected, &format!("Undo removed Go from {id}"));
        let restored = if to_backlog || parked.contains(&id) {
            if !to_backlog && !self.finished {
                return Err(invalid(
                    &self.path,
                    "Undo would leave this ticket without Go. Mark go instead.",
                ));
            }
            parked.retain(|other| other != &id);
            let epic = repo.get(&id).ok_or_else(|| invalid(root, "Missing epic"))?;
            Repository::checked_text(root, epic)?
        } else {
            self.before.clone()
        };
        let mut cascade = super::decision::Parking::default();
        Repository::publish(&self.path, &restored, true, "read-only ticket", || {
            let mut current = BTreeMap::new();
            Repository::load_snapshot(root, Some(&mut current), Some(store))?;
            if current != sources {
                return Err(invalid(root, "tickets changed since read"));
            }
            cascade = repo.save_parking(&parked, &sources)?;
            Ok(())
        })
        .map_err(|e| cascade.rollback(e))?;
        if self.granted.is_some()
            && let Err(error) = store::remove(&mark)
        {
            self.rollback(&self.before, &self.after)?;
            return Err(cascade.rollback(error));
        }
        Ok(())
    }

    fn undo_epic(
        &self,
        children: &[Self],
        repo: &Repository,
        store: &Path,
        sources: &BTreeMap<PathBuf, String>,
    ) -> Result<(), RepositoryError> {
        let id = self
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| invalid(&self.path, "Missing epic"))?;
        let mark = store.join(crate::store_paths::GO).join(id);
        if self.granted.is_none() || repo.get(id).and_then(Ticket::own_go) != self.granted.as_ref()
        {
            return Err(invalid(&mark, "Epic approval changed. Review the ticket."));
        }
        let mut edits = BTreeMap::from([(self.path.clone(), self.before.clone())]);
        for child in children {
            let child_id = child
                .path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| invalid(&child.path, "Missing child"))?;
            if sources.get(&child.path) != Some(&child.after)
                || repo.get(child_id).is_none_or(|t| t.own_go().is_some())
                || repo.go_source(child_id).is_none()
            {
                return Err(invalid(
                    &child.path,
                    "Child changed. Undo would overwrite a decision.",
                ));
            }
            edits.insert(child.path.clone(), child.before.clone());
        }
        // A later ticket relying on this grant must not lose it as a side effect.
        if repo.tickets.values().any(|t| {
            repo.go_source(&t.id).is_some_and(|source| source.id == id)
                && !edits.contains_key(&repo.root.join("tickets").join(format!("{}.md", t.id)))
        }) {
            return Err(invalid(&mark, "Other tickets now depend on this approval."));
        }
        let saved = Repository::save_edits(edits, sources)?;
        store::remove(&mark).map_err(|e| saved.rollback(e))
    }

    pub(super) fn restore_ticket(&self) -> Result<(), RepositoryError> {
        self.rollback(&self.after, &self.before)
    }

    fn rollback(&self, expected: &str, restore: &str) -> Result<(), RepositoryError> {
        Repository::publish(&self.path, restore, true, "read-only ticket", || {
            if std::fs::read_to_string(&self.path).map_err(|e| failure(&self.path, e))? != expected
            {
                return Err(invalid(&self.path, "Ticket changed during rollback."));
            }
            Ok(())
        })
    }
}

impl Repository {
    /// The calling owner interface asserts authority, as for Go.
    /// # Errors
    /// Refuses closed tickets, closing a parent with open children or a ticket
    /// with a live build, and failed writes.
    pub fn triage(
        root: &Path,
        id: &str,
        action: Triage,
        crate::Role::Owner: crate::Role,
    ) -> Result<(Ticket, TriageReceipt), RepositoryError> {
        Self::record_triage(root, id, action, "", None, crate::Role::Owner)
    }

    /// # Errors
    /// As for triage. Only parking accepts a single-line reason. A window passes
    /// the ticket it displayed so unseen edits cannot be approved.
    pub fn record_triage(
        root: &Path,
        id: &str,
        action: Triage,
        reason: &str,
        reviewed: Option<&Ticket>,
        owner: crate::Role,
    ) -> Result<(Ticket, TriageReceipt), RepositoryError> {
        Self::record_if(root, id, action, reason, owner, |repo| {
            reviewed.is_none() || repo.get(id) == reviewed
        })
    }

    /// Apply a reviewed local Triage edit. Revoking direct approval uses the
    /// same guarded receipt as Approved work; CLI and remote receipts never do.
    /// # Errors
    /// Refuses changed tickets, unavailable edits and failed writes.
    pub fn record_window_triage(
        root: &Path,
        reviewed: &Ticket,
        action: Triage,
        reason: &str,
        owner: crate::Role,
    ) -> Result<(Ticket, Option<WindowTriageUndo>), RepositoryError> {
        use super::withdrawal::Edit;
        let id = &reviewed.id;
        let direct = reviewed.own_go().is_some();
        let epic = reviewed.ticket_type == crate::TicketType::Epic;
        if direct && (action == Triage::CloseStale || (action == Triage::Park && !epic)) {
            if reason.contains(['\n', '\r']) || (action != Triage::Park && !reason.is_empty()) {
                return Err(invalid(root, "Only parking accepts a one-line reason."));
            }
            if !Self::is_main_checkout(root)? {
                return Err(invalid(root, "Review this change in the main checkout."));
            }
            let mut repo = Self::load(root)?;
            if repo.get(id) != Some(reviewed) {
                return Err(invalid(
                    root,
                    "Ticket changed. Review it before trying again.",
                ));
            }
            let live = observed_builds(&repo);
            let edit = if action == Triage::Park {
                Edit::Park
            } else {
                Edit::CloseStale
            };
            let receipt = Self::with_store(root, |store| {
                repo.withdraw_reviewed(store, id, edit, live.as_ref(), reason.trim())
            })?;
            let ticket = repo
                .get(id)
                .ok_or_else(|| invalid(root, "Missing ticket"))?
                .clone();
            return Ok((
                ticket,
                Some(WindowTriageUndo(WindowUndo::Approval(Box::new(receipt)))),
            ));
        }
        let (ticket, receipt) =
            Self::record_triage(root, id, action, reason, Some(reviewed), owner)?;
        let undo = match (action, reviewed.unmarked()) {
            (Triage::Park, true) => None,
            (Triage::CloseStale, true) => Some(WindowUndo::Backlog(Box::new(receipt))),
            _ => Some(WindowUndo::Ticket(Box::new(receipt))),
        };
        Ok((ticket, undo.map(WindowTriageUndo)))
    }

    /// Eligible new descendants and the number of other descendants staying in Backlog.
    #[must_use]
    pub fn preview_new_epic(&self, id: &str) -> (BTreeSet<String>, usize) {
        let mut ids = BTreeSet::new();
        let mut excluded = 0usize;
        if !self
            .get(id)
            .is_some_and(|t| t.ticket_type == crate::TicketType::Epic && self.needs_decision(t))
        {
            return (ids, excluded);
        }
        for ticket in self.tickets.values().filter(|t| t.is_backlogged()) {
            let ancestors = std::iter::successors(ticket.parent.as_deref(), |parent| {
                self.get(parent)?.parent.as_deref()
            });
            if !ancestors.into_iter().any(|parent| parent == id) {
                continue;
            }
            if self.needs_decision(ticket) && crate::work_approval::incomplete(ticket).is_none() {
                ids.insert(ticket.id.clone());
            } else {
                excluded = excluded.saturating_add(1);
            }
        }
        (ids, excluded)
    }

    /// Reopen the exact preview under one writer lock. Children inherit the
    /// epic grant; no independent marks are created for them.
    /// # Errors
    /// Refuses missing owner authority, changed proposals or membership and failed writes.
    pub fn approve_new_epic(
        &mut self,
        id: &str,
        children: &BTreeSet<String>,
        role: Option<crate::Role>,
    ) -> Result<TriageReceipt, RepositoryError> {
        store::owner(&self.root, role)?;
        let root = self.root.clone();
        Self::with_store(&root, |store| self.epic_locked(store, id, children))
    }

    pub(super) fn epic_locked(
        &mut self,
        store: &Path,
        id: &str,
        children: &BTreeSet<String>,
    ) -> Result<TriageReceipt, RepositoryError> {
        let role = Some(crate::Role::Owner);
        let root = self.root.clone();
        let mut sources = BTreeMap::new();
        let mut repo = Self::load_snapshot(&root, Some(&mut sources), Some(store))?;
        if repo.board_active() {
            return Err(invalid(
                &root,
                "This project uses the board. Move the cards instead.",
            ));
        }
        if !repo
            .get(id)
            .is_some_and(|t| t.ticket_type == crate::TicketType::Epic && repo.needs_decision(t))
            || !self.get(id).is_some_and(|t| self.needs_decision(t))
            || &repo.preview_new_epic(id).0 != children
            || &self.preview_new_epic(id).0 != children
            || std::iter::once(id)
                .chain(children.iter().map(String::as_str))
                .any(|key| {
                    self.hashes.get(key) != repo.hashes.get(key) || self.get(key) != repo.get(key)
                })
        {
            if let Some(problem) = std::iter::once(id)
                .chain(children.iter().map(String::as_str))
                .filter_map(|key| repo.get(key))
                .find_map(crate::work_approval::stale_form)
            {
                return Err(failure(&root, io::Error::other(problem)));
            }
            return Err(invalid(
                &root,
                "Epic or children changed. Review them before approving.",
            ));
        }
        let mut edits = BTreeMap::new();
        let mut receipt = repo.reopen_new(id, store, role, &sources, &mut edits)?;
        let mut rows = Vec::new();
        for child in children {
            rows.push(repo.reopen_new(child, store, None, &sources, &mut edits)?);
        }
        receipt.epic_children = Some(rows);
        repo.validate()?;
        repo.resolve_inheritance();
        repo.resolve_blockers();
        if children.iter().any(|child| repo.go_source(child).is_none()) {
            return Err(invalid(&root, "A child cannot inherit approval."));
        }
        let path = store.join(crate::store_paths::GO).join(id);
        let grant = receipt
            .granted
            .as_ref()
            .ok_or_else(|| invalid(&path, "Missing epic approval"))?;
        let text = store::encode(&path, grant)?;
        let mut current = BTreeMap::new();
        Self::load_snapshot(&root, Some(&mut current), Some(store))?;
        if current != sources {
            return Err(invalid(&root, "Tickets changed since review."));
        }
        let saved = Self::save_edits(edits, &sources)?;
        if let Err(error) = store::save(&path, &text) {
            return Err(saved.rollback(error));
        }
        // Refresh file hashes as well as inheritance before another action can run.
        *self = match Self::load_snapshot(&root, None, Some(store)) {
            Ok(published) => published,
            Err(error) => {
                store::remove(&path)?;
                return Err(saved.rollback(error));
            }
        };
        Ok(receipt)
    }

    fn reopen_new(
        &mut self,
        id: &str,
        store: &Path,
        grant: Option<crate::Role>,
        sources: &BTreeMap<PathBuf, String>,
        edits: &mut BTreeMap<PathBuf, String>,
    ) -> Result<TriageReceipt, RepositoryError> {
        let path = self.root.join("tickets").join(format!("{id}.md"));
        let mut ticket = self
            .triage_edit(id, Triage::MarkGo, "")
            .map_err(|e| failure(&path, e))?;
        self.check_mark(&ticket, &store.join(crate::store_paths::GO).join(id))?;
        if grant.is_some() {
            ticket.set_go(true, grant).map_err(|e| failure(&path, e))?;
        }
        let before = sources
            .get(&path)
            .ok_or_else(|| invalid(&path, "Missing ticket"))?;
        let after = Self::checked_text(&path, &ticket)?;
        edits.insert(path.clone(), after.clone());
        let mut receipt = TriageReceipt::new(path, before.clone(), after);
        receipt.granted = ticket.own_go().cloned();
        self.tickets.insert(id.to_owned(), ticket);
        Ok(receipt)
    }

    /// Approve a displayed New row only if it still needs a decision under the writer lock.
    /// # Errors
    /// Refuses missing owner authority, stale rows and publication failures.
    pub fn approve_new(
        &mut self,
        id: &str,
        role: Option<crate::Role>,
    ) -> Result<TriageReceipt, RepositoryError> {
        store::owner(&self.root, role)?;
        let (ticket, receipt) = Self::record_if(
            &self.root,
            id,
            Triage::MarkGo,
            "",
            crate::Role::Owner,
            |repo| {
                self.hashes.get(id) == repo.hashes.get(id)
                    && self.get(id) == repo.get(id)
                    && repo.get(id).is_some_and(|t| repo.needs_decision(t))
            },
        )?;
        self.tickets.insert(id.to_owned(), ticket);
        self.resolve_inheritance();
        Ok(receipt)
    }

    fn record_if(
        root: &Path,
        id: &str,
        action: Triage,
        reason: &str,
        crate::Role::Owner: crate::Role,
        matches_review: impl FnOnce(&Self) -> bool,
    ) -> Result<(Ticket, TriageReceipt), RepositoryError> {
        Self::with_store(root, |store| {
            Self::triage_locked(root, store, id, action, reason, matches_review)
        })
    }

    pub(super) fn triage_locked(
        root: &Path,
        store: &Path,
        id: &str,
        action: Triage,
        reason: &str,
        matches_review: impl FnOnce(&Self) -> bool,
    ) -> Result<(Ticket, TriageReceipt), RepositoryError> {
        let owner = crate::Role::Owner;
        if reason.contains(['\n', '\r']) || (action != Triage::Park && !reason.is_empty()) {
            return Err(invalid(root, "Only parking accepts a one-line reason."));
        }
        let (ticket, receipt) = Self::write_locked(root, store, |repo| {
            if repo.board_active() {
                return Err(io::Error::other(
                    "This project uses the board. Move the cards instead.",
                ));
            }
            if !matches_review(repo) {
                if action == Triage::MarkGo
                    && let Some(problem) = repo.get(id).and_then(crate::work_approval::stale_form)
                {
                    return Err(io::Error::other(problem));
                }
                return Err(io::Error::other(
                    "Ticket changed. Review it before trying again.",
                ));
            }
            let mut ticket = repo.triage_edit(id, action, reason.trim())?;
            if action == Triage::BringBack {
                return Ok((ticket, super::Proposal::Required));
            }
            if action == Triage::MarkGo {
                if store
                    .join(crate::store_paths::GO)
                    .join("history")
                    .join(id)
                    .try_exists()?
                {
                    use crate::owner_request::{Event, State, step};
                    let state = if repo.get(id).is_some_and(Ticket::is_backlogged) {
                        State::Parked
                    } else {
                        State::OwnerApproved
                    };
                    step(state, Event::Approve).map_err(|_stale| {
                        io::Error::other("Approval changed. Review the ticket.")
                    })?;
                }
                ticket.set_go(true, Some(owner))?;
            }
            let proposal =
                if action == Triage::Park && ticket.ticket_type == crate::TicketType::Epic {
                    super::Proposal::ParkEpic
                } else {
                    super::Proposal::Exempt
                };
            Ok((ticket, proposal))
        })?;
        let mut receipt = receipt.ok_or_else(|| invalid(root, "ticket was not changed"))?;
        receipt.finished = action == Triage::CloseFinished;
        if action == Triage::MarkGo {
            let path = store.join(crate::store_paths::GO).join(id);
            let grant = || -> Result<(), RepositoryError> {
                let mark = ticket
                    .own_go()
                    .ok_or_else(|| invalid(root, "Missing Go mark"))?;
                store::save(&path, &store::encode(&path, mark)?)
            };
            if let Err(error) = grant() {
                receipt.restore_ticket()?;
                return Err(error);
            }
            receipt.granted = ticket.own_go().cloned();
        }
        Ok((ticket, receipt))
    }

    pub(super) fn triage_edit(&self, id: &str, action: Triage, reason: &str) -> io::Result<Ticket> {
        let mut ticket = self
            .get(id)
            .ok_or_else(|| io::Error::other("Ticket not found."))?
            .clone();
        if ticket.status() == Status::Closed {
            return Err(io::Error::other("Ticket already closed."));
        }
        match action {
            Triage::StillWanted => ticket.add_note("owner", "still wanted"),
            Triage::Park => {
                if ticket.is_backlogged() {
                    return Err(io::Error::other("Already in Backlog."));
                }
                if reason.is_empty() {
                    ticket.add_note("owner", "Backlog");
                } else {
                    ticket.add_note("owner", &format!("Backlog: {reason}"));
                }
                ticket.transition(Event::Defer, &today());
            }
            Triage::BringBack | Triage::MarkGo => {
                if !ticket.is_backlogged() {
                    return Err(io::Error::other("Ticket is not in Backlog."));
                }
                ticket.transition(Event::Reopen, &today());
            }
            Triage::CloseStale | Triage::CloseFinished => {
                if action == Triage::CloseFinished && self.finished_epic(id).is_none() {
                    return Err(io::Error::other(
                        "Epic no longer finished. Review its tickets.",
                    ));
                }
                if self
                    .tickets
                    .values()
                    .any(|t| t.parent.as_deref() == Some(id) && t.status() != Status::Closed)
                {
                    return Err(io::Error::other("Close open children first."));
                }
                match crate::herdr::live_tickets_for(self) {
                    Ok(ids) if crate::graph::building(&ticket, Some(&ids)) => {
                        return Err(io::Error::other("Build active. Wait for it to finish."));
                    }
                    Err(_) if crate::graph::building(&ticket, None) => {
                        return Err(io::Error::other("In progress. Herdr unavailable."));
                    }
                    Ok(_) | Err(_) => {}
                }
                ticket.transition(Event::Close, &today());
                ticket.close_reason = Some(if action == Triage::CloseFinished {
                    "All tickets closed".into()
                } else {
                    "stale".into()
                });
            }
        }
        Ok(ticket)
    }
}

impl Ticket {
    pub fn add_note(&mut self, actor: &str, text: &str) {
        let line = format!("- {} {actor}: {text}\n", today());
        let mut section = false;
        let mut before = String::new();
        let mut lines = self.body.split_inclusive('\n');
        while let Some(part) = lines.next() {
            if section && part.starts_with("## ") {
                self.body = format!(
                    "{}\n{line}\n{part}{}",
                    before.trim_end_matches('\n'),
                    lines.collect::<String>()
                );
                return;
            }
            section |= part.trim_end_matches([' ', '\t', '\r', '\n']) == "## Notes";
            before.push_str(part);
        }
        let body = before.trim_end_matches('\n');
        self.body = if section {
            format!("{body}\n{line}")
        } else if body.is_empty() {
            format!("## Notes\n{line}")
        } else {
            format!("{body}\n\n## Notes\n{line}")
        };
    }
}
