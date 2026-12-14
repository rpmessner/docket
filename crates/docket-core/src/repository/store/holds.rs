use super::{
    Repository, RepositoryError, Status, directory, invalid, io, read, remove, save, valid_id,
};
use crate::{TicketType, graph, pickup::Hold};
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
            self.holds.insert(id.to_owned(), hold);
        }
        Ok(())
    }

    pub(crate) fn unknown_holds(&self) -> impl Iterator<Item = &String> {
        self.holds.keys().filter(|id| self.get(id).is_none())
    }

    pub(super) fn approval(&self, id: &str) -> Option<&str> {
        let ticket = self.get(id)?;
        if ticket.ticket_type == TicketType::Epic
            || graph::state(self, ticket, Some(&BTreeSet::new())) != graph::State::Ready
        {
            return None;
        }
        Some(&self.go_source(id)?.go.as_ref()?.at)
    }

    // Never lock another store while holding our exclusive lock. An absent or
    // unreadable target is not evidence that the awaited ticket closed.
    fn target(&self, id: &str, roots: &[PathBuf]) -> Option<Status> {
        if let Some(ticket) = self.get(id) {
            return Some(ticket.status);
        }
        roots
            .iter()
            .map(|r| docket_platform::expand_home(r.clone()))
            .find_map(|root| {
                if root == self.root || !root.join("tickets").join(format!("{id}.md")).is_file() {
                    return None;
                }
                let Ok(repo) = Self::load(&root) else {
                    return None;
                };
                Some(repo.get(id)?.status)
            })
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
            && !matches!(self.target(waits_on,roots),Some(status) if status != Status::Closed)
        {
            return Err(invalid(
                &self.root,
                "expected an open ticket in a configured repo",
            ));
        }
        Self::with_store(&self.root, |dir| {
            let current = Self::load_snapshot(&self.root, None, Some(dir))?;
            let approved_at = current
                .approval(id)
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
        Self::with_store(&self.root, |dir| {
            let holds = dir.join("hold");
            directory(&holds)?;
            remove(&holds.join(id))
        })
    }

    /// Only a main checkout can expire shared steering. Recheck the exact
    /// statement under lock so a replacement hold cannot be deleted.
    /// # Errors
    /// Returns store access failures when retiring expired holds.
    pub fn active_holds(
        &self,
        roots: &[PathBuf],
    ) -> Result<BTreeMap<String, Hold>, RepositoryError> {
        let mut active = BTreeMap::new();
        let mut expired = Vec::new();
        for (id, hold) in &self.holds {
            if self.get(id).is_none() {
                continue;
            }
            let closed = valid_id(&hold.waits_on)
                && self.target(&hold.waits_on, roots) == Some(Status::Closed);
            if closed || self.approval(id) != Some(&hold.approved_at) {
                expired.push((id, hold, closed));
            } else {
                active.insert(id.clone(), hold.clone());
            }
        }
        if !expired.is_empty() && Self::is_main_checkout(&self.root)? {
            Self::with_store(&self.root, |dir| {
                let current = Self::load_snapshot(&self.root, None, Some(dir))?;
                for (id, hold, closed) in expired {
                    if current.holds.get(id) == Some(hold)
                        && current.get(id).is_some()
                        && (closed || current.approval(id) != Some(&hold.approved_at))
                    {
                        remove(&dir.join("hold").join(id))?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(active)
    }
}
