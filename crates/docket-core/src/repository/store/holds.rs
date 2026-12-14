use super::{
    Repository, RepositoryError, Status, directory, invalid, io, read, remove, save, valid_id,
};
use crate::{
    TicketType, graph,
    pickup::{
        Hold,
        retention::{Effect, Event, State, observe},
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

impl Hold {
    fn valid(&self, id: &str) -> bool {
        line(&self.reason)
            && line(&self.by)
            && self.waits_on != id
            && (matches!(self.waits_on.as_str(), "owner" | "rescope") || valid_id(&self.waits_on))
            && [&self.at, &self.approved_at]
                .iter()
                .all(|s| s.ends_with('Z') && s.parse::<jiff::Timestamp>().is_ok())
    }
}

impl Repository {
    pub(super) fn read_holds(&mut self, dir: &Path) -> Result<(), RepositoryError> {
        if !directory(dir)? {
            return Ok(());
        }
        for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
            let path = entry.map_err(|e| io(dir, e))?.path();
            let id = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if id.starts_with(".tmp") {
                continue;
            }
            let hold: Hold =
                serde_json::from_str(&read(&path)?).map_err(|e| invalid(&path, e.to_string()))?;
            if !valid_id(id) || !hold.valid(id) {
                return Err(invalid(&path, "invalid hold"));
            }
            self.holds.records.insert(id.to_owned(), hold);
        }
        Ok(())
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
        if valid_id(waits_on)
            && !matches!(self.target(waits_on,roots),Some((_, status)) if status != Status::Closed)
        {
            return Err(invalid(
                &self.root,
                "expected an open ticket in a configured repo",
            ));
        }
        Self::with_store(&self.root, |dir| {
            let current = Self::load_snapshot(&self.root, None, Some(dir))?;
            let approved_at = current
                .ready_approval(id)
                .ok_or_else(|| invalid(dir, "hold requires a ready approved ticket"))?;
            let hold = Hold {
                reason: reason.trim().into(),
                waits_on: waits_on.into(),
                by: by.into(),
                at: jiff::Timestamp::now().to_string(),
                approved_at: approved_at.into(),
            };
            if !hold.valid(id) {
                return Err(invalid(
                    dir,
                    "give a one-line reason, session address and valid wait target",
                ));
            }
            let path = dir.join("hold").join(id);
            save(
                &path,
                &serde_json::to_string(&hold).map_err(|e| invalid(&path, e.to_string()))?,
            )?;
            Ok(hold)
        })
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
        let holds = dir.join("hold");
        directory(&holds)?;
        if observe(State::First, event)
            .effects
            .contains(&Effect::Remove)
        {
            remove(&holds.join(id))?;
        }
        Ok(())
    }

    // Readiness is an admission check, not evidence of revocation. A direct
    // mark can shadow the epic mark this hold was originally made against.
    fn evidence(&self, id: &str, hold: &Hold, target: Option<Status>) -> Event {
        let Some(ticket) = self.get(id) else {
            return Event::Keep;
        };
        if valid_id(&hold.waits_on) && target.is_none() {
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

    /// Observe current holds without retiring expired records in the store.
    #[must_use]
    pub fn observed_holds(&self, roots: &[PathBuf]) -> BTreeMap<String, Hold> {
        self.holds
            .records
            .iter()
            .filter(|(id, hold)| {
                let target = valid_id(&hold.waits_on)
                    .then(|| self.target(&hold.waits_on, roots))
                    .flatten();
                self.go_source(id).is_some()
                    && self.evidence(id, hold, target.map(|(_, status)| status)) == Event::Keep
            })
            .map(|(id, hold)| (id.clone(), hold.clone()))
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
        let mut active = BTreeMap::new();
        let mut pending = Vec::new();
        for (id, hold) in &self.holds.records {
            if self.go_source(id).is_some() {
                active.insert(id.clone(), hold.clone());
            }
            let target = valid_id(&hold.waits_on)
                .then(|| self.target(&hold.waits_on, roots))
                .flatten();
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
                let Some(ticket) = repo.get(&hold.waits_on) else {
                    continue;
                };
                Some(ticket.status())
            } else {
                None
            };
            pending.push((id, hold, first.to, external));
        }
        if !pending.is_empty() && Self::is_main_checkout(&self.root)? {
            Self::with_store(&self.root, |dir| {
                let current = Self::load_snapshot(&self.root, None, Some(dir))?;
                for (id, hold, first, external) in pending {
                    if current.holds.records.get(id) != Some(hold) {
                        continue;
                    }
                    let local = current.get(&hold.waits_on).map(crate::Ticket::status);
                    if external.is_some() && local.is_some() {
                        continue; // the same id now resolves to another checkout
                    }
                    let target = local.or(external);
                    let second = observe(first, current.evidence(id, hold, target));
                    if second.effects.contains(&Effect::Remove) {
                        remove(&dir.join("hold").join(id))?;
                        active.remove(id);
                    }
                }
                Ok(())
            })?;
        }
        Ok(active)
    }
}
