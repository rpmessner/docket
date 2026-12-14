//! Resolve open work after an edit, before publishing a loss of approval.
use super::{Repository, RepositoryError, invalid, io};
use crate::{Decision, Status, Ticket, print, status};
use std::{collections::BTreeMap, path::PathBuf};

docket_fsm::machine! {
    states { Go, Backlog, Unmarked }
    events { Approved, NoApproval, Deferred }
    effects { Park, StayParked }
    refusals {}
    transitions {
        Go | Backlog | Unmarked + Approved => Go / [];
        Go | Unmarked + NoApproval => Backlog / [Park];
        Backlog + NoApproval => Backlog / [StayParked];
        Go | Backlog | Unmarked + Deferred => Backlog / [];
    }
    refuse {}
}

impl Ticket {
    pub(super) fn park(&mut self, reason: &str) {
        self.add_note("docket", &format!("Backlog: {reason}"));
        self.transition(status::Event::Defer, &status::today());
    }
}

impl Repository {
    /// Include the edited row and previously approved descendants, never unrelated
    /// legacy rows. The explicit migration instead supplies every unmarked row.
    pub(in crate::repository) fn affected(&self, edited: Option<&str>) -> BTreeMap<String, State> {
        let mut rows: BTreeMap<_, _> = self
            .tickets
            .values()
            .filter(|t| matches!(t.decision(), Decision::Go(_)))
            .map(|t| (t.id.clone(), State::Go))
            .collect();
        if let Some(id) = edited {
            let state = if self.get(id).is_some_and(Ticket::is_backlogged) {
                State::Backlog
            } else {
                State::Unmarked
            };
            rows.entry(id.to_owned()).or_insert(state);
        }
        rows
    }

    pub(super) fn edit_reason(&self, ticket: &Ticket) -> String {
        let id = &ticket.id;
        match self.get(id) {
            None => "Created without an approved epic".to_owned(),
            Some(old) if old.parent != ticket.parent => {
                format!("No approved epic after moving {id}")
            }
            Some(_) if ticket.status() == Status::Closed => format!("Epic {id} closed"),
            Some(_) if ticket.is_backlogged() => format!("Epic {id} parked"),
            Some(_) => format!("No Go mark or approved epic after editing {id}"),
        }
    }

    pub(in crate::repository) fn reconcile(
        &mut self,
        before: BTreeMap<String, State>,
        reason: &str,
    ) -> Vec<String> {
        // Recompute first: another marked ancestor can take over.
        self.resolve_inheritance();
        let mut parked = Vec::new();
        for (id, from) in before {
            let Some(ticket) = self.tickets.get_mut(&id) else {
                continue;
            };
            if ticket.status() == Status::Closed {
                continue;
            }
            let event = match ticket.decision() {
                Decision::Backlog { .. } => Event::Deferred,
                Decision::Go(_) => Event::Approved,
                Decision::Undecided => Event::NoApproval,
            };
            let Ok(next) = step(from, event);
            for effect in next.effects {
                ticket.park(match effect {
                    Effect::Park => reason,
                    Effect::StayParked => {
                        "Still in Backlog: no approved epic. Mark go to bring it back."
                    }
                });
                parked.push(id.clone());
            }
        }
        parked
    }

    /// Stage the entire cascade before revoking the source. Even on interrupted
    /// publication, a child is either still approved or already in Backlog.
    pub(in crate::repository) fn save_parking(
        &self,
        ids: &[String],
        sources: &BTreeMap<PathBuf, String>,
    ) -> Result<(), RepositoryError> {
        let mut staged = Vec::new();
        for id in ids {
            let path = self.root.join("tickets").join(format!("{id}.md"));
            let ticket = self
                .get(id)
                .ok_or_else(|| invalid(&path, "missing ticket"))?;
            let text = print(ticket).map_err(|e| invalid(&path, e.to_string()))?;
            let temp = Self::stage(&path, &text, true, "read-only ticket")?;
            staged.push((path, temp));
        }
        for (path, temp) in staged {
            let current = std::fs::read_to_string(&path).map_err(|e| io(&path, e))?;
            if sources.get(&path) != Some(&current) {
                return Err(invalid(&path, "ticket changed since read"));
            }
            temp.persist(&path).map_err(|e| io(&path, e.error))?;
        }
        Ok(())
    }

    /// Park all legacy open tickets without direct or inherited approval.
    /// # Errors
    /// Returns an error if the snapshot cannot be read or published.
    pub fn park_unmarked(root: &std::path::Path) -> Result<Vec<String>, RepositoryError> {
        Self::with_store(root, |store| {
            let mut sources = BTreeMap::new();
            let mut repo = Self::load_snapshot(root, Some(&mut sources), Some(store))?;
            let rows = repo
                .tickets
                .values()
                .filter(|t| t.unmarked())
                .map(|t| (t.id.clone(), State::Unmarked))
                .collect();
            let parked = repo.reconcile(rows, "No Go mark or approved epic (park-unmarked)");
            repo.save_parking(&parked, &sources)?;
            Ok(parked)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, State, TABLE, step};
    #[test]
    fn unmarked_is_only_an_input() {
        for from in [State::Go, State::Backlog, State::Unmarked] {
            for event in [Event::Approved, Event::NoApproval, Event::Deferred] {
                let result = step(from, event);
                assert!(
                    TABLE
                        .iter()
                        .any(|r| r.from.contains(&from) && r.event == event && r.result == result)
                );
                let Ok(next) = result;
                assert_eq!(
                    next.to,
                    if event == Event::Approved {
                        State::Go
                    } else {
                        State::Backlog
                    }
                );
                assert_eq!(next.effects.is_empty(), event != Event::NoApproval);
            }
        }
    }
}
