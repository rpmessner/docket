use super::{
    Repository, RepositoryError, Status, directory, invalid, io, read, remove, save, valid_id,
};
use crate::{
    TicketType, graph,
    pickup::{
        Hold, HoldKind, Recheck, ask_id,
        retention::{Effect, Event, State, observe},
        slot_wait::{REFUSAL, is_slot_wait},
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

fn line(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains(char::is_control)
}

mod asks;
use asks::Asks;

const FOREMAN_CLOSE_OUT: &str = "foreman-close-out";

impl Hold {
    fn valid(&self, id: &str) -> bool {
        let Some(target) = HoldKind::parse(&self.waits_on) else {
            return false;
        };
        let recheck_ok = if let HoldKind::Until(at) = target {
            self.recheck.as_ref().is_some_and(|r| {
                r.command.is_none() && r.reset_at.as_deref() == Some(at.to_string().as_str())
            })
        } else if target.requires_recheck() {
            self.recheck.as_ref().is_some_and(Recheck::valid)
        } else {
            self.recheck.is_none()
        };
        self.ask_text.is_none()
            && self.owner.is_none()
            && self.clearable.is_none()
            && recheck_ok
            && line(&self.reason)
            && line(&self.by)
            && self.waits_on != id
            && [&self.at, &self.approved_at]
                .iter()
                .all(|s| s.ends_with('Z') && s.parse::<jiff::Timestamp>().is_ok())
    }
}

// The original hold stays readable and releasable by older Docket versions.
// New readers only attach the private target to the exact fallback it was written for.
const MACHINE_WAITS: &str = "hold-machine";

#[derive(serde::Deserialize, serde::Serialize)]
struct MachineWait {
    at: String,
    name: String,
}

fn machine_waits(store: &Path) -> Result<PathBuf, RepositoryError> {
    let path = store.join(MACHINE_WAITS);
    directory(&path)?;
    Ok(path)
}

fn remove_machine_wait(store: &Path, id: &str) -> Result<(), RepositoryError> {
    if let Ok(dir) = machine_waits(store) {
        remove(&dir.join(id))?;
    }
    Ok(())
}

fn remove_hold(store: &Path, id: &str) -> Result<(), RepositoryError> {
    remove(&store.join(crate::store_paths::HOLD).join(id))?;
    remove_machine_wait(store, id)
}

fn save_hold(store: &Path, id: &str, hold: &Hold) -> Result<(), RepositoryError> {
    let dir = store.join(crate::store_paths::HOLD);
    let path = dir.join(id);
    let encode =
        |record: &Hold| serde_json::to_string(record).map_err(|e| invalid(&path, e.to_string()));
    let Some(HoldKind::Machine(name)) = hold.kind() else {
        save(&path, &encode(hold)?)?;
        return remove_machine_wait(store, id);
    };
    let machine = machine_waits(store)?.join(id);
    let wait = MachineWait {
        at: hold.at.clone(),
        name: name.into(),
    };
    let metadata = serde_json::to_string(&wait).map_err(|e| invalid(&machine, e.to_string()))?;
    let mut fallback = hold.clone();
    fallback.waits_on = "rescope".into();
    fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
    // Stage the legacy record first; a failed metadata write must not replace it.
    Repository::publish(
        &path,
        &encode(&fallback)?,
        path.try_exists().map_err(|e| io(&path, e))?,
        "read-only steering file",
        || save(&machine, &metadata),
    )
}

fn read_hold(path: &Path, id: &str) -> Result<Hold, RepositoryError> {
    let hold: Hold =
        serde_json::from_str(&read(path)?).map_err(|e| invalid(path, e.to_string()))?;
    if !hold.valid(id) {
        return Err(invalid(path, "invalid hold"));
    }
    Ok(hold)
}

impl Repository {
    pub(super) fn read_holds(&mut self, dir: &Path) -> Result<(), RepositoryError> {
        if !directory(dir)? {
            return Ok(());
        }
        let machines = dir
            .parent()
            .map(|store| store.join(MACHINE_WAITS))
            .filter(|path| matches!(directory(path), Ok(true)));
        for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
            let path = entry.map_err(|e| io(dir, e))?.path();
            let id = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if id.starts_with(".tmp") {
                continue;
            }
            if !valid_id(id) {
                return Err(invalid(&path, "invalid hold ticket id"));
            }
            match read_hold(&path, id) {
                Ok(mut hold) => {
                    if hold.waits_on == "rescope"
                        && let Some(machines) = &machines
                        && let Ok(text) = read(&machines.join(id))
                        && let Ok(wait) = serde_json::from_str::<MachineWait>(&text)
                        && wait.at == hold.at
                        && crate::herdr::valid_machine_name(&wait.name)
                    {
                        hold.waits_on = format!("machine:{}", wait.name);
                    }
                    self.holds.records.insert(id.to_owned(), hold);
                }
                Err(_) => {
                    self.holds.unreadable.insert(id.to_owned());
                }
            }
        }
        Ok(())
    }

    /// The ticket has a hold record, but its contents cannot be used as evidence.
    #[must_use]
    pub fn unreadable_hold(&self, id: &str) -> bool {
        self.holds.unreadable.contains(id)
    }

    /// Tickets whose hold records could not be read in this snapshot.
    pub fn unreadable_hold_ids(&self) -> impl Iterator<Item = &String> {
        self.holds.unreadable.iter()
    }

    pub(crate) fn unknown_holds(&self) -> impl Iterator<Item = &String> {
        self.holds
            .records
            .keys()
            .filter(|id| self.get(id).is_none())
    }

    /// The same approval and hold snapshot used to project an owner step.
    /// A live build temporarily hides the request on ticket surfaces.
    #[must_use]
    pub fn owner_hold(&self, id: &str, live: Option<&BTreeSet<String>>) -> Option<&Hold> {
        let hold = self.holds.records.get(id)?;
        (hold.waits_on == "owner"
            && !live.is_some_and(|ids| ids.contains(id))
            && self.go_source(id).is_some()
            && self.evidence(id, hold, None) == Event::Keep)
            .then_some(hold)
    }

    /// What the ticket's hold record waits on, as written.
    #[must_use]
    pub(crate) fn hold_waits_on(&self, id: &str) -> Option<&str> {
        self.holds.records.get(id).map(|h| h.waits_on.as_str())
    }

    /// Release a hold while the caller already holds the checkout write lock.
    pub(crate) fn release_locked(root: &Path, id: &str) -> Result<(), RepositoryError> {
        if !valid_id(id) {
            return Err(invalid(root, "invalid ticket id"));
        }
        Self::with_common_store_lock(root, |dir| Self::retire_hold(dir, id, Event::Release))
    }

    /// Holds an open ticket keeps on another ticket, as (holder, target), for
    /// slot ranking. A hold made against a Go that is no longer present is not kept.
    pub(crate) fn ticket_holds(&self) -> impl Iterator<Item = (&str, &str)> {
        self.holds
            .records
            .iter()
            .filter(|(id, hold)| {
                HoldKind::parse(&hold.waits_on) == Some(HoldKind::Ticket)
                    && self.get(id).is_some_and(|t| t.status() != Status::Closed)
                    && self.holds.approvals.contains(&hold.approved_at)
            })
            .map(|(id, hold)| (id.as_str(), hold.waits_on.as_str()))
    }

    /// Reflect a published outcome in this snapshot only, never a replacement hold.
    pub fn observe_step_outcome(&mut self, step: &crate::steps::OwnerStep) {
        if step.state != crate::steps::State::Open
            && let Some(id) = &step.ticket
            && self
                .owner_hold(id, None)
                .is_some_and(|hold| hold.at == step.created)
        {
            self.holds.records.remove(id);
        }
    }

    fn ready_approval(&self, id: &str) -> Option<&str> {
        let ticket = self.get(id)?;
        if ticket.ticket_type == TicketType::Epic
            || self.unreadable_hold(id)
            || graph::eligibility(self, ticket, Some(&BTreeSet::new())) != graph::State::Ready
        {
            return None;
        }
        Some(&self.go_source(id)?.own_go()?.at)
    }

    // Never lock another store while holding our exclusive lock. An absent or
    // unreadable target is not evidence that the awaited ticket closed.
    fn target(&self, id: &str, roots: &[PathBuf]) -> Option<(PathBuf, Status)> {
        if let Some(ticket) = self.get(id) {
            return Some((self.root.clone(), ticket.status()));
        }
        self.configured_target(id, roots)
    }

    fn resolve(&self, hold: &mut Hold, roots: &[PathBuf]) -> Option<(PathBuf, Status)> {
        let id = &hold.waits_on;
        match HoldKind::parse(id)? {
            HoldKind::Ticket => return self.target(id, roots),
            HoldKind::Owner
            | HoldKind::Instruction
            | HoldKind::Rescope
            | HoldKind::Pull
            | HoldKind::Condition(_)
            | HoldKind::Until(_)
            | HoldKind::Machine(_)
            | HoldKind::ParkedRepo(_) => return None,
            HoldKind::Ask => {}
        }
        let root = Self::configured_ask_root(id, roots)?;
        let Ok(repo) = Self::load(&root) else {
            return None;
        };
        let Ok(store) = Asks::open(&root) else {
            return None;
        };
        let (status, text) = store.lookup(&repo, id)?;
        hold.ask_text = Some(text);
        Some((root, status))
    }

    /// # Errors
    /// Returns unreadable ask stores rather than reporting a false negative.
    pub fn other_open_asks(
        &self,
        holds: &BTreeMap<String, Hold>,
    ) -> Result<BTreeMap<String, String>, RepositoryError> {
        if holds.is_empty() {
            return Ok(BTreeMap::new());
        }
        let ids = Asks::open(&self.root)?.open_ids(self)?;
        Ok(Self::duplicate_asks(
            holds,
            ids.iter().map(|(ticket, ask)| (ticket, ask)),
        ))
    }

    pub(crate) fn duplicate_asks<'a>(
        holds: &BTreeMap<String, Hold>,
        ids: impl Iterator<Item = (&'a String, &'a String)>,
    ) -> BTreeMap<String, String> {
        let mut others = BTreeMap::new();
        for (ticket, ask) in ids {
            if holds.get(ticket).is_some_and(|h| &h.waits_on != ask) && !ask.contains("-s-hold-") {
                others.entry(ticket.clone()).or_insert_with(|| ask.clone());
            }
        }
        others
    }

    /// # Errors
    /// Requires ready approval, an identified session and an open wait target.
    pub fn hold(
        &self,
        id: &str,
        reason: &str,
        waits_on: &str,
        by: &str,
        roots: &[PathBuf],
    ) -> Result<Hold, RepositoryError> {
        self.hold_with_recheck(id, reason, waits_on, by, None, roots)
    }

    fn validate_recheck(
        &self,
        target: HoldKind<'_>,
        recheck: Option<&Recheck>,
    ) -> Result<(), RepositoryError> {
        if matches!(target, HoldKind::Until(_)) {
            if recheck.is_some() {
                return Err(invalid(
                    &self.root,
                    "give the deadline in --waits-on until:<timestamp> without --recheck or --reset-at",
                ));
            }
        } else if target.requires_recheck() {
            if !recheck.is_some_and(Recheck::valid) {
                return Err(invalid(
                    &self.root,
                    "condition hold requires --recheck or --reset-at (UTC timestamp ending in Z)",
                ));
            }
        } else if recheck.is_some() {
            return Err(invalid(
                &self.root,
                "--recheck and --reset-at require --waits-on condition:<auth|quota|harness>",
            ));
        }
        Ok(())
    }

    fn write_target<'a>(&self, waits_on: &'a str) -> Result<HoldKind<'a>, RepositoryError> {
        let parked_repo_key = "use a main checkout path from docket coordinator --json";
        let target = HoldKind::parse(waits_on).ok_or_else(|| {
            let message = if waits_on.starts_with("parked-repo:") {
                parked_repo_key
            } else if waits_on.starts_with("until:") {
                "use a UTC RFC 3339 timestamp for until:, such as 2099-01-01T00:00:00Z"
            } else if waits_on.starts_with("machine:") {
                "use machine:<name> with a name from hc machine ls"
            } else {
                "expected a valid wait target"
            };
            invalid(&self.root, message)
        })?;
        if let HoldKind::ParkedRepo(path) = target {
            let config = crate::coordinator::Config::read().map_err(|e| io(&self.root, e))?;
            match config.parked_checkout(path) {
                Some(true) => {}
                Some(false) => {
                    return Err(invalid(
                        path,
                        "project is not parked; use a different wait target",
                    ));
                }
                None => return Err(invalid(path, parked_repo_key)),
            }
        }
        if let HoldKind::Machine(name) = target {
            match crate::herdr::knows_machine(name) {
                Ok(true) => {}
                Ok(false) => return Err(invalid(&self.root, "unknown machine; see hc machine ls")),
                Err(_) => return Err(invalid(&self.root, "cannot read machines from Herdr")),
            }
        }
        Ok(target)
    }

    fn deadline_recheck(
        dir: &Path,
        target: HoldKind<'_>,
        now: jiff::Timestamp,
        recheck: Option<Recheck>,
    ) -> Result<Option<Recheck>, RepositoryError> {
        let HoldKind::Until(at) = target else {
            return Ok(recheck);
        };
        if at <= now {
            return Err(invalid(dir, "the until: deadline must be in the future"));
        }
        Ok(Some(Recheck {
            command: None,
            reset_at: Some(at.to_string()),
        }))
    }

    /// # Errors
    /// Requires ready approval, an identified session, an open wait target, and valid recheck rules.
    /// Refuses a reason that is a slot wait (docs/specs/build-slots.md, decision 26), for every wait target.
    pub fn hold_with_recheck(
        &self,
        id: &str,
        reason: &str,
        waits_on: &str,
        by: &str,
        recheck: Option<Recheck>,
        roots: &[PathBuf],
    ) -> Result<Hold, RepositoryError> {
        if is_slot_wait(reason) {
            return Err(invalid(&self.root, REFUSAL));
        }
        let target = self.write_target(waits_on)?;
        self.validate_recheck(target, recheck.as_ref())?;
        if target == HoldKind::Ticket
            && !matches!(self.target(waits_on,roots),Some((_, status)) if status != Status::Closed)
        {
            return Err(invalid(
                &self.root,
                "expected an open ticket in a configured repo",
            ));
        }
        let ask_error = || {
            invalid(
                &self.root,
                "expected an open question or step in a configured repo",
            )
        };
        let mut external = None;
        let asks = match target {
            HoldKind::Owner => Some(Asks::open(&self.root)?),
            HoldKind::Ticket
            | HoldKind::Instruction
            | HoldKind::Rescope
            | HoldKind::Pull
            | HoldKind::Condition(_)
            | HoldKind::Until(_)
            | HoldKind::Machine(_)
            | HoldKind::ParkedRepo(_) => None,
            HoldKind::Ask => {
                let root = Self::configured_ask_root(waits_on, roots).ok_or_else(ask_error)?;
                let store = Asks::open(&root)?;
                if root == Self::main_checkout(&self.root)? {
                    Some(store)
                } else {
                    external = store.lookup(&Self::load(&root)?, waits_on);
                    None
                }
            }
        };
        Self::with_store(&self.root, |dir| {
            let current = Self::load_snapshot(&self.root, None, Some(dir))?;
            let approved_at = current
                .ready_approval(id)
                .ok_or_else(|| invalid(dir, "hold requires a ready approved ticket"))?;
            let mut ask_text = None;
            if target == HoldKind::Owner {
                if let Some(store) = asks {
                    store.check_owner(&current, id, reason)?;
                }
            } else if target == HoldKind::Ask {
                let Some((Status::Open, text)) = asks
                    .and_then(|store| store.lookup_locked(&current, waits_on))
                    .or(external)
                else {
                    return Err(ask_error());
                };
                if waits_on
                    .split_once("-s-hold-")
                    .and_then(|(_, tail)| tail.rsplit_once('-'))
                    .is_some_and(|(ticket, _)| ticket == id)
                {
                    return Err(ask_error());
                }
                ask_text = Some(text);
            }
            let now = jiff::Timestamp::now();
            let recheck = Self::deadline_recheck(dir, target, now, recheck)?;
            let mut hold = Hold {
                reason: reason.trim().into(),
                waits_on: waits_on.into(),
                by: by.into(),
                at: now.to_string(),
                approved_at: approved_at.into(),
                recheck,
                ask_text: None,
                owner: None,
                clearable: None,
            };
            if !hold.valid(id) {
                return Err(invalid(
                    dir,
                    "give a one-line reason, session address and valid wait target",
                ));
            }
            save_hold(dir, id, &hold)?;
            hold.ask_text = ask_text;
            hold.populate_derived(now);
            Ok(hold)
        })
    }

    /// Keep the already merged pull linked while the coordinator finishes close-out.
    /// # Errors
    /// Refuses an invalid pull URL, a ticket without ready approval, or a store failure.
    pub fn hold_after_foreman_merge(&self, id: &str, url: &str) -> Result<Hold, RepositoryError> {
        if crate::forge::pull_identity(url).is_none() {
            return Err(invalid(&self.root, "expected the merged pull request URL"));
        }
        self.hold(
            id,
            "Merged. Finish any required install or release, then close the ticket.",
            url,
            FOREMAN_CLOSE_OUT,
            &[],
        )
    }

    /// Whether the ticket holds on exactly this wait target.
    #[must_use]
    pub fn waits_on(&self, id: &str, target: &str) -> bool {
        self.holds
            .records
            .get(id)
            .is_some_and(|hold| hold.waits_on == target)
    }

    /// # Errors
    /// Invalid ticket id or store access failure.
    pub fn release(&self, id: &str) -> Result<(), RepositoryError> {
        if !valid_id(id) {
            return Err(invalid(&self.root, "invalid ticket id"));
        }
        Self::with_store(&self.root, |dir| Self::retire_hold(dir, id, Event::Release))
    }

    // The caller holds the shared store's writer lock, including when a step
    // outcome has just been published. Do not acquire it again via release().
    pub(super) fn retire_hold(dir: &Path, id: &str, event: Event) -> Result<(), RepositoryError> {
        let holds = dir.join(crate::store_paths::HOLD);
        directory(&holds)?;
        if observe(State::First, event)
            .effects
            .contains(&Effect::Remove)
        {
            let path = holds.join(id);
            match fs::symlink_metadata(&path) {
                Ok(_) => {
                    read_hold(&path, id)?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(io(&path, e)),
            }
            remove_hold(dir, id)?;
        }
        Ok(())
    }

    // Readiness is an admission check, not evidence of revocation. A direct
    // mark can shadow the epic mark this hold was originally made against.
    fn evidence(&self, id: &str, hold: &Hold, target: Option<Status>) -> Event {
        let Some(ticket) = self.get(id) else {
            return Event::Keep;
        };
        if (valid_id(&hold.waits_on) || ask_id(&hold.waits_on)) && target.is_none() {
            return Event::Keep;
        }
        if ticket.status() == Status::Closed {
            Event::SourceClosed
        } else if target == Some(Status::Closed) {
            Event::TargetClosed
        } else if self.holds.approvals.contains(&hold.approved_at) {
            Event::Keep
        } else {
            Event::GoRevoked
        }
    }

    /// Retain a recorded wait unless its approval or target is known to be gone.
    /// Ask outcomes are supplied by the migration preview's passive record read.
    #[must_use]
    pub fn column_preview_hold<'a>(
        &'a self,
        id: &str,
        roots: &[PathBuf],
        ask_status: impl FnOnce(&str) -> Option<Status>,
    ) -> Option<&'a Hold> {
        let hold = self.holds.records.get(id)?;
        let status = match hold.kind()? {
            HoldKind::Ticket => self.target(&hold.waits_on, roots).map(|(_, status)| status),
            HoldKind::Ask => ask_status(&hold.waits_on),
            HoldKind::Owner
            | HoldKind::Instruction
            | HoldKind::Rescope
            | HoldKind::Pull
            | HoldKind::Condition(_)
            | HoldKind::Until(_)
            | HoldKind::Machine(_)
            | HoldKind::ParkedRepo(_) => None,
        };
        (self.evidence(id, hold, status) == Event::Keep).then_some(hold)
    }

    /// Observe current holds without retiring expired records in the store.
    #[must_use]
    pub fn observed_holds(&self, roots: &[PathBuf]) -> BTreeMap<String, Hold> {
        let now = jiff::Timestamp::now();
        self.holds
            .records
            .iter()
            .filter_map(|(id, hold)| {
                self.go_source(id)?;
                let mut row = hold.clone();
                let target = self.resolve(&mut row, roots);
                row.populate_derived(now);
                (self.evidence(id, hold, target.map(|(_, status)| status)) == Event::Keep)
                    .then(|| (id.clone(), row))
            })
            .collect()
    }

    /// Both reads scan and validate the entire checkout and join its store.
    /// Missing participants are inconclusive even if the scan succeeded.
    /// # Errors
    /// Returns store access failures when retiring expired holds.
    pub fn active_holds(
        &self,
        roots: &[PathBuf],
    ) -> Result<BTreeMap<String, Hold>, RepositoryError> {
        self.refresh_holds(roots, None)
    }

    /// Use only a verified terminal response from the existing pull lookup.
    /// Never apply a response to a hold written while the lookup was in flight.
    /// # Errors
    /// Returns checkout or store failures. Pull verdicts do not depend on cleanup.
    pub fn retire_pull_holds(
        root: &Path,
        url: &str,
        started: std::time::SystemTime,
    ) -> Result<(), RepositoryError> {
        if crate::forge::pull_identity(url).is_some() && Self::is_main_checkout(root)? {
            Self::load(root)?.refresh_holds(&[], Some((url, started)))?;
        }
        Ok(())
    }

    fn refresh_holds(
        &self,
        roots: &[PathBuf],
        closed: Option<(&str, std::time::SystemTime)>,
    ) -> Result<BTreeMap<String, Hold>, RepositoryError> {
        let now = jiff::Timestamp::now();
        let mut active = BTreeMap::new();
        let mut pending = Vec::new();
        for (id, hold) in &self.holds.records {
            let mut row = hold.clone();
            let target = if let Some((url, started)) = closed {
                if hold.by == FOREMAN_CLOSE_OUT
                    || !hold.waits_on.eq_ignore_ascii_case(url)
                    || !hold
                        .at
                        .parse::<jiff::Timestamp>()
                        .is_ok_and(|at| std::time::SystemTime::from(at) < started)
                {
                    continue;
                }
                Some((self.root.clone(), Status::Closed))
            } else {
                self.resolve(&mut row, roots)
            };
            row.populate_derived(now);
            if self.go_source(id).is_some() {
                active.insert(id.clone(), row);
            }
            let evidence = self.evidence(id, hold, target.as_ref().map(|(_, status)| *status));
            let first = observe(State::First, evidence);
            if !first.effects.contains(&Effect::Recheck) {
                continue;
            }
            // Re-read the same external checkout before taking our store lock.
            let external = if let Some((root, _)) = target.filter(|(root, _)| root != &self.root) {
                if !Self::is_main_checkout(&root)? {
                    continue;
                }
                let Ok(repo) = Self::load(&root) else {
                    continue;
                };
                if ask_id(&hold.waits_on) {
                    let Ok(store) = Asks::open(&root) else {
                        continue;
                    };
                    let Some((status, _)) = store.lookup(&repo, &hold.waits_on) else {
                        continue;
                    };
                    Some(status)
                } else {
                    let Some(ticket) = repo.get(&hold.waits_on) else {
                        continue;
                    };
                    Some(ticket.status())
                }
            } else {
                None
            };
            let asks = (external.is_none() && ask_id(&hold.waits_on))
                .then(|| Asks::open(&self.root))
                .transpose()?;
            pending.push((id, hold, first.to, external, asks));
        }
        if !pending.is_empty() && Self::is_main_checkout(&self.root)? {
            Self::with_store(&self.root, |dir| {
                let current = Self::load_snapshot(&self.root, None, Some(dir))?;
                for (id, hold, first, external, asks) in pending {
                    if current.holds.records.get(id) != Some(hold) {
                        continue;
                    }
                    let local = if closed.is_some() {
                        Some(Status::Closed)
                    } else if let Some(store) = asks {
                        store
                            .lookup_locked(&current, &hold.waits_on)
                            .map(|(status, _)| status)
                    } else {
                        current.get(&hold.waits_on).map(crate::Ticket::status)
                    };
                    if external.is_some() && local.is_some() {
                        continue; // the same id now resolves to another checkout
                    }
                    let target = local.or(external);
                    let second = observe(first, current.evidence(id, hold, target));
                    if second.effects.contains(&Effect::Remove) {
                        remove_hold(dir, id)?;
                        active.remove(id);
                    }
                }
                Ok(())
            })?;
        }
        Ok(active)
    }
}
