use super::{
    Repository, RepositoryError, Status, directory, invalid, io, owner, read, remove, valid_id,
};
use crate::{
    Role, Ticket, TicketType,
    first::{self, List, Move},
    pause::{self, Effect, Event, Pause, State},
    slots::{history::History, reading},
    store_paths::PAUSE,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Copy)]
enum Change<'a> {
    Set(Option<&'a str>),
    Clear,
}

impl Change<'_> {
    fn event(self) -> Event {
        match self {
            Self::Set(_) => Event::Pause,
            Self::Clear => Event::Resume,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PauseReceipt {
    root: PathBuf,
    id: String,
    before: Option<Pause>,
    after: Option<Pause>,
    order: Option<OrderChange>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct OrderChange {
    before: List,
    after: List,
}

impl OrderChange {
    // Both locks are held. Publish order first so a bad order path cannot
    // commit a pause. Restore it if publishing the pause fails.
    fn with_pause<T>(
        &self,
        data: &Path,
        write_pause: impl FnOnce() -> Result<T, RepositoryError>,
    ) -> Result<T, RepositoryError> {
        if self.before == self.after {
            return write_pause();
        }
        self.after.save(data).map_err(|error| io(data, error))?;
        let result = write_pause();
        if result.is_err() {
            self.before.save(data).map_err(|error| io(data, error))?;
        }
        result
    }
}

#[derive(Clone, Debug)]
pub struct FirstReceipt {
    root: PathBuf,
    id: String,
    order: OrderChange,
    resumed: Option<Pause>,
}

impl FirstReceipt {
    #[must_use]
    pub fn resumed(&self) -> bool {
        self.resumed.is_some()
    }

    #[must_use]
    pub fn position(&self) -> Option<(usize, usize)> {
        Some((
            self.order.after.index(&self.id)?.saturating_add(1),
            self.order.after.ids().len(),
        ))
    }

    /// # Errors
    /// Refuses stale receipts, non-owner writes and failed I/O.
    pub fn undo(&self, role: Role) -> Result<(), RepositoryError> {
        owner(&self.root, Some(role))?;
        Repository::change_first(&self.root, &self.id, &FirstWrite::Undo(self), &[]).map(|_| ())
    }
}

enum FirstWrite<'a> {
    Move(Move),
    Undo(&'a FirstReceipt),
}

impl PauseReceipt {
    #[must_use]
    pub fn record(&self) -> Option<&Pause> {
        self.after.as_ref()
    }

    /// Reverse this change only while the displayed receipt is current.
    /// # Errors
    /// Refuses stale receipts and reports failed I/O.
    pub fn undo(&self, roots: &[PathBuf], Role::Owner: Role) -> Result<(), RepositoryError> {
        let change = self
            .before
            .as_ref()
            .map_or(Change::Clear, |record| Change::Set(record.until.as_deref()));
        Repository::change_pause(&self.root, &self.id, change, Some(self), roots, None).map(|_| ())
    }
}

fn load(path: &Path, id: &str) -> Result<Pause, RepositoryError> {
    let pause: Pause =
        serde_json::from_str(&read(path)?).map_err(|e| invalid(path, e.to_string()))?;
    if pause.ticket != id
        || pause
            .until
            .as_deref()
            .is_some_and(|until| !valid_id(until) || until == id)
    {
        return Err(invalid(path, "invalid pause record"));
    }
    Ok(pause)
}

fn current(path: &Path, id: &str) -> Result<Option<Pause>, RepositoryError> {
    match fs::symlink_metadata(path) {
        Ok(_) => load(path, id).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(path, e)),
    }
}

fn eligible(ticket: &Ticket) -> bool {
    first::active(ticket)
}

impl Repository {
    pub(in crate::repository) fn read_pauses(&mut self, dir: &Path) -> Result<(), RepositoryError> {
        if !directory(dir)? {
            return Ok(());
        }
        for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
            let path = entry.map_err(|e| io(dir, e))?.path();
            let id = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            if id.starts_with(".tmp") {
                continue;
            }
            if !valid_id(id) {
                return Err(invalid(&path, "invalid pause ticket id"));
            }
            self.pauses.insert(id.to_owned(), load(&path, id)?);
        }
        Ok(())
    }

    #[must_use]
    pub fn first_list(&self) -> &List {
        &self.first
    }

    /// Apply a fresh machine-wide order to this checkout's in-memory view.
    pub fn sync_first_list(&mut self, observed: &List) {
        self.first.clone_from(observed);
    }

    /// The closest pause affecting this open ticket, whether approved or not.
    #[must_use]
    pub fn pause_for(&self, id: &str) -> Option<&Pause> {
        let mut ticket = self.get(id).filter(|ticket| eligible(ticket))?;
        loop {
            if (ticket.id == id || ticket.ticket_type == TicketType::Epic)
                && eligible(ticket)
                && let Some(pause) = self.pauses.get(&ticket.id)
            {
                return Some(pause);
            }
            if ticket.id == id && self.first.index(id).is_some() {
                return None;
            }
            ticket = self.get(ticket.parent.as_deref()?)?;
        }
    }

    /// The open tickets and epics affected by owner pauses in this snapshot.
    #[must_use]
    pub fn paused_ids(&self) -> BTreeSet<String> {
        if self.pauses.is_empty() {
            return BTreeSet::new();
        }
        self.tickets
            .keys()
            .filter(|id| self.pause_for(id).is_some())
            .cloned()
            .collect()
    }

    /// Re-read pause evidence after taking the machine slot lock. Forge reads may
    /// have begun before an owner paused some of the projects being ranked.
    /// # Errors
    /// An unreadable record is not safe evidence that work may start.
    pub fn pauses_for_slots(&self, roots: &[PathBuf]) -> Result<BTreeSet<String>, RepositoryError> {
        if !self.root.join(".git").exists() {
            return Ok(self.paused_ids());
        }
        let common = Self::common_dir(&self.root)?;
        let path = common.join(crate::store_paths::ROOT).join(PAUSE);
        if !directory(&path)?
            || fs::read_dir(&path)
                .map_err(|e| io(&path, e))?
                .next()
                .is_none()
        {
            return Ok(BTreeSet::new());
        }
        Self::load_with(&self.root, Some(roots)).map(|repo| repo.paused_ids())
    }

    fn pause_target_status(&self, target: &str, roots: &[PathBuf]) -> Option<Status> {
        match self.get(target) {
            Some(ticket) => Some(ticket.status()),
            None if self.foreign(target) => self
                .configured_target(target, roots)
                .map(|(_, status)| status),
            None => None,
        }
    }

    fn ending(&self, pause: &Pause, condition_closed: bool) -> bool {
        let Some(ticket) = self.get(&pause.ticket) else {
            return false;
        };
        let event = if ticket.status() == Status::Closed {
            Event::Finish
        } else if ticket.is_backlogged() {
            Event::Park
        } else if condition_closed {
            Event::UntilDone
        } else {
            return false;
        };
        pause::step(State::Paused, event).is_ok_and(|step| step.effects.contains(&Effect::Clear))
    }

    pub(in crate::repository) fn settle_local_pauses_locked(
        &mut self,
        store: &Path,
    ) -> Result<(), RepositoryError> {
        if self.pauses.is_empty() || !Self::is_main_checkout(&self.root)? {
            return Ok(());
        }
        let ended: Vec<_> = self
            .pauses
            .values()
            .filter(|pause| {
                self.ending(
                    pause,
                    pause
                        .until
                        .as_deref()
                        .and_then(|id| self.get(id))
                        .is_some_and(|target| target.status() == Status::Closed),
                )
            })
            .map(|pause| pause.ticket.clone())
            .collect();
        for id in ended {
            remove(&store.join(PAUSE).join(&id))?;
            self.pauses.remove(&id);
        }
        Ok(())
    }

    /// Apply confirmed completion after the shared snapshot lock has been released.
    /// Unreadable or missing conditions are not evidence of closure.
    pub(in crate::repository) fn settle_pauses(
        &mut self,
        roots: Option<&[PathBuf]>,
        cleanup: bool,
    ) -> Result<(), RepositoryError> {
        if self.pauses.is_empty() {
            return Ok(());
        }
        let configured;
        let roots = if let Some(roots) = roots {
            roots
        } else {
            configured = crate::coordinator::Config::read()
                .map_or_else(|_| Vec::new(), |config| config.repos);
            &configured
        };
        let targets = self
            .pauses
            .values()
            .filter_map(|record| record.until.as_deref())
            .filter(|id| self.get(id).is_none() && self.foreign(id))
            .collect();
        let foreign = self.configured_statuses(targets, roots);
        let ended: Vec<_> = self
            .pauses
            .values()
            .filter(|record| {
                let status = record.until.as_deref().and_then(|id| {
                    self.get(id)
                        .map(Ticket::status)
                        .or_else(|| foreign.get(id).copied())
                });
                self.ending(record, status == Some(Status::Closed))
            })
            .cloned()
            .collect();
        if ended.is_empty() {
            return Ok(());
        }
        if cleanup && Self::is_main_checkout(&self.root)? {
            Self::with_common_store_lock(&self.root, |dir| {
                for record in &ended {
                    let path = dir.join(PAUSE).join(&record.ticket);
                    if current(&path, &record.ticket)?.as_ref() == Some(record) {
                        remove(&path)?;
                    }
                }
                Ok(())
            })?;
        }
        for record in ended {
            self.pauses.remove(&record.ticket);
        }
        Ok(())
    }

    /// Change the owner's First list without changing ticket approval.
    /// # Errors
    /// Owner-only; refuses unavailable moves and failed writes.
    pub fn move_first(
        root: &Path,
        id: &str,
        movement: Move,
        roots: &[PathBuf],
        role: Option<Role>,
    ) -> Result<FirstReceipt, RepositoryError> {
        owner(root, role)?;
        Self::change_first(root, id, &FirstWrite::Move(movement), roots)
    }

    fn change_first(
        root: &Path,
        id: &str,
        write: &FirstWrite<'_>,
        roots: &[PathBuf],
    ) -> Result<FirstReceipt, RepositoryError> {
        if !valid_id(id) {
            return Err(invalid(root, "invalid ticket id"));
        }
        let root = Self::main_checkout(root)?;
        let data = docket_platform::data_dir().map_err(|error| io(&root, error))?;
        let history = History::new(&data);
        let _slots = history
            .lock(Duration::from_secs(15))
            .map_err(|error| io(&data, error))?;
        let peers: Vec<_> = roots
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
            .filter(|other| *other != root)
            .flat_map(|other| Self::load_with(&other, Some(roots)))
            .collect();
        Self::with_store(&root, |dir| {
            let path = dir.join(PAUSE).join(id);
            let mut repo = Self::local_snapshot(&root, None, Some(dir))?;
            repo.settle_local_pauses_locked(dir)?;
            let ticket = repo
                .get(id)
                .filter(|ticket| eligible(ticket))
                .ok_or_else(|| {
                    invalid(&path, "Only open work outside Backlog can be put first.")
                })?;
            let mut before = List::read(&data).map_err(|error| io(&data, error))?;
            let sources: Vec<_> = std::iter::once(&repo).chain(peers.iter()).collect();
            before.prune(&sources);
            let direct = repo.pauses.get(id).cloned();
            let mut after = before.clone();
            let resumed = match write {
                FirstWrite::Move(movement) => {
                    after
                        .change(id, movement)
                        .ok_or_else(|| invalid(&path, "That First move is not available."))?;
                    direct.filter(|_| movement.puts_first())
                }
                FirstWrite::Undo(receipt) => {
                    if before != receipt.order.after || direct.is_some() {
                        return Err(invalid(
                            &path,
                            "First or Pause changed. Review it before trying again.",
                        ));
                    }
                    after = receipt.order.before.clone();
                    after.prune(&sources);
                    None
                }
            };
            let order = OrderChange { before, after };
            order.with_pause(&data, || match write {
                FirstWrite::Move(_) if resumed.is_some() => remove(&path),
                FirstWrite::Undo(receipt) if let Some(record) = &receipt.resumed => {
                    repo.persist_pause(ticket, record, &history, &path)
                }
                FirstWrite::Move(_) | FirstWrite::Undo(_) => Ok(()),
            })?;
            Ok(FirstReceipt {
                root: root.clone(),
                id: id.to_owned(),
                order,
                resumed,
            })
        })
    }

    /// Pause starts for an epic or ticket without changing its approval.
    /// # Errors
    /// Owner-only; refuses inactive tickets, duplicate pauses, unusable conditions and failed writes.
    pub fn pause(
        root: &Path,
        id: &str,
        until: Option<&str>,
        roots: &[PathBuf],
        role: Option<Role>,
    ) -> Result<PauseReceipt, RepositoryError> {
        owner(root, role)?;
        Self::change_pause(root, id, Change::Set(until), None, roots, None)
    }

    /// Commit only the pause impact confirmed in the owner's reader.
    /// # Errors
    /// Refuses changed scope, unreadable build evidence or a failed write.
    pub fn pause_reviewed(
        root: &Path,
        id: &str,
        until: Option<&str>,
        roots: &[PathBuf],
        reviewed: &PauseImpact,
        Role::Owner: Role,
    ) -> Result<PauseReceipt, RepositoryError> {
        let snapshot = crate::herdr::window_snapshot().map_err(|e| io(root, e))?;
        Self::change_pause(
            root,
            id,
            Change::Set(until),
            None,
            roots,
            Some((reviewed, &snapshot)),
        )
    }

    /// Resume the ticket or epic where a pause was set (not a covered child).
    /// # Errors
    /// Owner-only; refuses missing pauses and failed writes.
    pub fn resume(
        root: &Path,
        id: &str,
        role: Option<Role>,
    ) -> Result<PauseReceipt, RepositoryError> {
        owner(root, role)?;
        Self::change_pause(root, id, Change::Clear, None, &[], None)
    }

    fn change_pause(
        root: &Path,
        id: &str,
        change: Change<'_>,
        receipt: Option<&PauseReceipt>,
        roots: &[PathBuf],
        confirmed: Option<(&PauseImpact, &crate::herdr::Snapshot)>,
    ) -> Result<PauseReceipt, RepositoryError> {
        if !valid_id(id) {
            return Err(invalid(root, "invalid ticket id"));
        }
        let root = Self::main_checkout(root)?;
        // A pause and grant redemption are ordered by the same machine lock.
        let data = docket_platform::data_dir().map_err(|e| io(&root, e))?;
        let history = History::new(&data);
        let _slots = history
            .lock(Duration::from_secs(15))
            .map_err(|e| io(&data, e))?;
        Self::with_store(&root, |dir| {
            let pauses = dir.join(PAUSE);
            directory(&pauses)?;
            let path = pauses.join(id);
            let mut repo = Self::local_snapshot(&root, None, Some(dir))?;
            repo.settle_local_pauses_locked(dir)?;
            repo.first = List::read(&data).map_err(|error| io(&data, error))?;
            let ticket = repo
                .get(id)
                .ok_or_else(|| invalid(&path, "ticket not found"))?;
            if let Some((reviewed, snapshot)) = confirmed {
                let lines = history.read_replay().map_err(|e| io(&data, e))?;
                let builds = PauseBuilds::observed(&repo, snapshot, &lines);
                if repo.pause_impact(id, &builds).as_ref() != Some(reviewed) {
                    return Err(invalid(
                        &path,
                        "What would wait changed. Review the counts before pausing.",
                    ));
                }
            }
            let before = repo.pauses.get(id).cloned();
            if receipt.is_some_and(|previous| previous.after != before) {
                return Err(invalid(
                    &path,
                    "Pause changed. Review it before trying again.",
                ));
            }
            let building = confirmed
                .is_some_and(|(_, snapshot)| snapshot.building_ids_for(&repo).contains(id));
            let state = State::observe(ticket, building, before.is_some());
            let step = pause::step(state, change.event()).map_err(|reason| {
                invalid(
                    &path,
                    match reason {
                        pause::Refused::AlreadyPaused => "Already paused.",
                        pause::Refused::NotPaused => "No pause on this ticket or epic.",
                        pause::Refused::NotOpen
                        | pause::Refused::CannotStart
                        | pause::Refused::NotBacklog => {
                            "Only open work outside Backlog can be paused."
                        }
                    },
                )
            })?;
            let mut order = OrderChange {
                before: repo.first.clone(),
                after: repo.first.clone(),
            };
            if let Some(previous) = receipt.and_then(|receipt| receipt.order.as_ref()) {
                if previous.after != order.before {
                    return Err(invalid(
                        &path,
                        "First changed. Review it before trying again.",
                    ));
                }
                order.after = previous.before.clone();
            } else if matches!(change, Change::Set(_)) {
                order.after.remove(id);
            }
            let after = order.with_pause(&data, || {
                if step.effects.contains(&Effect::Record)
                    && let Change::Set(until) = change
                {
                    repo.publish_pause(ticket, until, roots, &history, &path)
                        .map(Some)
                } else {
                    remove(&path)?;
                    Ok(None)
                }
            })?;
            Ok(PauseReceipt {
                root: root.clone(),
                id: id.to_owned(),
                before,
                after,
                order: (order.before != order.after).then_some(order),
            })
        })
    }

    fn covers(&self, paused: &Ticket, id: &str) -> bool {
        paused.id == id
            || (paused.ticket_type == TicketType::Epic
                && self
                    .lineage(id)
                    .iter()
                    .any(|ancestor| ancestor == &paused.id))
    }

    fn publish_pause(
        &self,
        ticket: &Ticket,
        until: Option<&str>,
        roots: &[PathBuf],
        history: &History,
        path: &Path,
    ) -> Result<Pause, RepositoryError> {
        if let Some(target) = until
            && (!valid_id(target)
                || target == ticket.id
                || !self
                    .pause_target_status(target, roots)
                    .is_some_and(|status| status != Status::Closed))
        {
            return Err(invalid(
                path,
                "Choose another open ticket or epic for Pause until.",
            ));
        }
        let record = Pause {
            ticket: ticket.id.clone(),
            by: pause::Owner::Owner,
            at: jiff::Timestamp::now(),
            until: until.map(str::to_owned),
        };
        self.persist_pause(ticket, &record, history, path)?;
        Ok(record)
    }

    fn persist_pause(
        &self,
        ticket: &Ticket,
        record: &Pause,
        history: &History,
        path: &Path,
    ) -> Result<(), RepositoryError> {
        let text = serde_json::to_string(record).map_err(|e| invalid(path, e.to_string()))?;
        let dir = path
            .parent()
            .ok_or_else(|| invalid(path, "Missing pause directory."))?;
        fs::create_dir_all(dir).map_err(|e| io(dir, e))?;
        Self::publish(path, &text, false, "read-only pause", || {
            let journal = history.path();
            let lines = history.read_replay().map_err(|e| io(&journal, e))?;
            let now = jiff::Timestamp::now();
            let now = jiff::Timestamp::from_second(now.as_second()).unwrap_or(now);
            let revoke = reading::revoke_paused_starts(&lines, now, |id| {
                self.covers(ticket, id) && (id == ticket.id || self.first.index(id).is_none())
            });
            history.append(&revoke).map_err(|e| io(&journal, e))
        })
    }

    /// Current running builds in the paused ticket or epic.
    #[must_use]
    pub fn pause_builds(&self, id: &str, builds: &PauseBuilds) -> usize {
        self.get(id).map_or(0, |ticket| {
            builds.running_in(|member| self.covers(ticket, member))
        })
    }

    /// Describe the costs of a new pause without counting work already paused.
    #[must_use]
    pub fn pause_impact(&self, id: &str, builds: &PauseBuilds) -> Option<PauseImpact> {
        let target = self.get(id).filter(|ticket| eligible(ticket))?;
        if self.pause_for(id).is_some() {
            return None;
        }
        let covered: BTreeSet<_> = self
            .tickets
            .values()
            .filter(|ticket| {
                eligible(ticket)
                    && self.covers(target, &ticket.id)
                    && (ticket.id == id || self.first.index(&ticket.id).is_none())
            })
            .map(|ticket| ticket.id.as_str())
            .collect();
        let mut impact = PauseImpact {
            finishing: builds.running_in(|id| covered.contains(id)),
            ..PauseImpact::default()
        };
        for ticket in self
            .tickets
            .values()
            .filter(|ticket| eligible(ticket) && ticket.ticket_type != TicketType::Epic)
        {
            if covered.contains(ticket.id.as_str()) {
                if !builds.begun.contains(&ticket.id) && self.pause_for(&ticket.id).is_none() {
                    impact.not_starting = impact.not_starting.saturating_add(1);
                }
            } else if ticket
                .blocked_by
                .iter()
                .any(|blocker| covered.contains(blocker.as_str()))
            {
                impact.waiting.push(ticket.title.clone());
            }
        }
        Some(impact)
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PauseBuilds {
    begun: BTreeSet<String>,
    running: BTreeMap<String, String>,
}

impl PauseBuilds {
    /// Group a running terminal's tickets as one build.
    #[must_use]
    pub fn from_live(
        live: &BTreeSet<String>,
        terminals: &BTreeMap<String, crate::herdr::Build>,
    ) -> Self {
        Self {
            begun: terminals.keys().chain(live).cloned().collect(),
            running: live
                .iter()
                .map(|id| {
                    let build = terminals.get(id).map_or(id, |terminal| &terminal.terminal);
                    (id.clone(), build.clone())
                })
                .collect(),
        }
    }

    pub fn include_self(&mut self, id: &str) {
        self.begun.insert(id.to_owned());
        self.running
            .entry(id.to_owned())
            .or_insert_with(|| id.to_owned());
    }

    fn running_in(&self, covered: impl Fn(&str) -> bool) -> usize {
        self.running
            .iter()
            .filter(|(id, _)| covered(id))
            .map(|(_, build)| build)
            .collect::<BTreeSet<_>>()
            .len()
    }

    fn observed(
        repo: &Repository,
        snapshot: &crate::herdr::Snapshot,
        lines: &[crate::slots::history::WaitLine],
    ) -> Self {
        use crate::slots::reading::{Standing, standings};
        let mut builds = Self::from_live(
            &snapshot.building_ids_for(repo),
            &snapshot.terminals_for(repo),
        );
        for (id, standing) in standings(lines, jiff::Timestamp::now()) {
            if standing == Standing::SelfBuild {
                builds.include_self(&id);
            }
        }
        builds
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PauseImpact {
    pub not_starting: usize,
    pub finishing: usize,
    pub waiting: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::{List, Move, OrderChange, PauseBuilds, invalid};
    use std::collections::BTreeMap;

    #[test]
    fn failed_pause_write_keeps_the_original_order() {
        let data = tempfile::tempdir().unwrap();
        let mut before = List::default();
        before.change("app-1", &Move::Add).unwrap();
        before.change("app-2", &Move::Add).unwrap();
        before.save(data.path()).unwrap();
        let mut after = before.clone();
        after.remove("app-1");
        let change = OrderChange {
            before: before.clone(),
            after,
        };
        assert!(
            change
                .with_pause(data.path(), || Err::<(), _>(invalid(
                    data.path(),
                    "pause failed"
                )))
                .is_err()
        );
        assert_eq!(List::read(data.path()).unwrap(), before);
    }

    #[test]
    fn two_tickets_on_one_running_terminal_count_as_one_build() {
        let builds = PauseBuilds {
            running: BTreeMap::from([
                ("app-1".into(), "t1".into()),
                ("app-2".into(), "t1".into()),
                ("app-3".into(), "t2".into()),
            ]),
            ..PauseBuilds::default()
        };
        assert_eq!(builds.running_in(|id| matches!(id, "app-1" | "app-2")), 1);
        assert_eq!(builds.running_in(|_| true), 2);
    }
}
