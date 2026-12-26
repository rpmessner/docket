use super::{
    GoReceipt, Repository, RepositoryError, Triage, TriageReceipt, invalid, io as failure,
};
use crate::{
    capacity::Limits,
    graph, herdr,
    remote::{self, Approvals, Args, Limit, Notice, Outcome, Request},
    work_approval,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, io, path::Path};

type Ids = BTreeSet<String>;

// Private to the far receipt book. Never accept restoration data on the wire.
#[derive(Serialize, Deserialize)]
pub(crate) struct WorkUndo {
    project: String,
    target: String,
    edit: Edit,
}
#[derive(Serialize, Deserialize)]
enum Edit {
    Batch(GoReceipt),
    Triage(TriageReceipt),
}

fn changed() -> Outcome {
    Outcome::Changed {
        reason: "The selection changed. Review it again.".into(),
    }
}
fn refused(reason: &str) -> Outcome {
    Outcome::Refused {
        reason: reason.into(),
    }
}
fn confirmed(version: String) -> Outcome {
    Outcome::Confirmed {
        version,
        at: remote::now(),
        notice: Notice::None,
        address: None,
    }
}

pub(crate) fn global_limit(r: &Request) -> Outcome {
    let Args::Limit { limit } = r.args else {
        return refused("Expected a limit or null");
    };
    if r.target != "limit" {
        return refused("Unknown limit");
    }
    let result = docket_platform::window_config().and_then(|path| {
        let (limits, saved) = Limits::set_checked(&path, limit, |old| {
            Ok(Limit::new("", old)?.version == r.version)
        })?;
        Ok(if saved {
            confirmed(Limit::new("", limits.global)?.version)
        } else {
            changed()
        })
    });
    result.unwrap_or_else(|_error: io::Error| refused("Cannot save the global limit"))
}

impl Repository {
    // Include the whole graph: changing a parent or sibling can alter a grant,
    // the ready preview or the set of children that would return to Backlog.
    fn work_version(&self, live: Option<&Ids>) -> io::Result<String> {
        let states: Vec<_> = self
            .tickets
            .values()
            .map(|t| {
                (
                    t.decision(),
                    graph::state(self, t, live),
                    live.is_some_and(|ids| ids.contains(&t.id)),
                )
            })
            .collect();
        remote::digest(&(
            &self.root,
            &self.hashes,
            &self.kept,
            &self.conflicts,
            states,
            live.is_some(),
        ))
    }

    fn approval_preview(&self, live: Option<&Ids>) -> Ids {
        self.waiting_go(live)
            .into_iter()
            .filter(|t| {
                graph::state(self, t, live) == graph::State::Ready
                    && work_approval::check(t).gaps.is_empty()
            })
            .map(|t| t.id.clone())
            .collect()
    }

    /// Reviewed work and limit tokens for the selected far checkout.
    /// # Errors
    /// Returns an error if the snapshot cannot be hashed.
    pub fn remote_approvals(
        &self,
        live: Option<&Ids>,
        builds: Option<&[String]>,
        limits: Option<&Limits>,
    ) -> io::Result<Approvals> {
        let project = self.root.to_str().ok_or(io::ErrorKind::InvalidData)?;
        let global = limits.map(|l| Limit::new("", l.global)).transpose()?;
        let capacity = limits.map(|l| {
            let mut counts = l.capacity(self.prefix(), self.repo_limit, builds);
            counts.ids = None;
            counts
        });
        Ok(Approvals {
            pickup: None,
            notifications: None,
            capacity,
            prefix: self.prefix().map(str::to_owned),
            version: self.work_version(live)?,
            ready: self.approval_preview(live),
            proposals: self
                .tickets
                .values()
                .filter(|t| self.needs_decision(t))
                .map(|t| (t.id.clone(), self.preview_new_epic(&t.id).0))
                .collect(),
            live: live.map(|ids| {
                ids.iter()
                    .filter(|id| self.get(id).is_some())
                    .cloned()
                    .collect()
            }),
            repo: Limit::new(project, self.repo_limit)?,
            global,
        })
    }

    pub(crate) fn remote_work(r: &Request, undo: Option<&WorkUndo>) -> (Outcome, Option<WorkUndo>) {
        let root = Path::new(&r.project);
        let result = Self::with_store(root, |store| {
            let mut repo = Self::load_snapshot(root, None, Some(store))?;
            if let ("set_limit", "limit", Args::Limit { limit }) =
                (r.op.as_str(), r.target.as_str(), &r.args)
            {
                let token = |value| Limit::new(&r.project, value).map_err(|e| failure(root, e));
                if token(repo.repo_limit)?.version != r.version {
                    return Ok((changed(), None));
                }
                let version = token(*limit)?.version;
                Self::limit_locked(store, *limit)?;
                return Ok((confirmed(version), None));
            }
            let Ok(live) = herdr::live_tickets_for(&repo) else {
                return Ok((refused("Build state unknown. Retry."), None));
            };
            if repo
                .work_version(Some(&live))
                .map_err(|e| failure(root, e))?
                != r.version
            {
                return Ok((changed(), None));
            }
            let edit = repo.apply_work(store, r, &live, undo)?;
            let Ok(version) = Self::load_snapshot(root, None, Some(store)).and_then(|after| {
                after
                    .work_version(Some(&live))
                    .map_err(|e| failure(root, e))
            }) else {
                return Ok((Outcome::Pending, None));
            };
            Ok((
                confirmed(version),
                edit.map(|edit| WorkUndo {
                    project: r.project.clone(),
                    target: r.target.clone(),
                    edit,
                }),
            ))
        });
        match result {
            Ok(saved) => saved,
            Err(RepositoryError::Invalid { reason, .. })
                if reason.starts_with("Rollback failed") =>
            {
                (Outcome::Pending, None)
            }
            Err(RepositoryError::Invalid { reason, .. }) => (refused(&reason), None),
            Err(RepositoryError::Parse { .. }) => (refused("Cannot read the project"), None),
            Err(error @ RepositoryError::Io { .. }) => {
                // Proposal checks run before publication. Other I/O can fail after
                // publication or during rollback and must not invite a retry.
                let outcome = error
                    .incomplete()
                    .map_or(Outcome::Pending, |gap| refused(gap.owner_reason()));
                (outcome, None)
            }
        }
    }

    fn apply_work(
        &mut self,
        store: &Path,
        r: &Request,
        live: &Ids,
        undo: Option<&WorkUndo>,
    ) -> Result<Option<Edit>, RepositoryError> {
        let id = r.target.as_str();
        let bad = || invalid(store, "Review the ticket and selection first.");
        if live.contains(id) {
            return Err(invalid(store, "Build active. Wait for it to finish."));
        }
        if let Some(saved) = undo {
            if saved.project != r.project || saved.target != id {
                return Err(bad());
            }
            match &saved.edit {
                Edit::Batch(batch) => {
                    let ids: Ids = batch.ids().cloned().collect();
                    if !live.is_disjoint(&ids) {
                        return Err(bad());
                    }
                    self.batch_locked(store, &ids, Some(live), Some(batch), false)?;
                }
                Edit::Triage(receipt) => receipt.undo_locked(&self.root, store)?,
            }
            return Ok(None);
        }
        if let ("batch_go", Args::Batch { scope, ids }) = (r.op.as_str(), &r.args) {
            let selected: Ids = ids.iter().cloned().collect();
            if selected.len() != ids.len() || !live.is_disjoint(&selected) {
                return Err(bad());
            }
            match scope.as_str() {
                "epic" => {
                    return self
                        .epic_locked(store, id, &selected)
                        .map(|saved| Some(Edit::Triage(saved)));
                }
                "ready" if id == "ready" && self.approval_preview(Some(live)) == selected => (),
                // batch_locked checks every selected ID against unmarked_ready.
                "selected" if id == "selected" => (),
                _ => return Err(bad()),
            }
            return self
                .batch_locked(store, &selected, Some(live), None, scope == "ready")
                .map(|saved| Some(Edit::Batch(saved)));
        }
        let ticket = self.get(id).ok_or_else(bad)?;
        if ticket.status() == crate::Status::Closed {
            return Err(invalid(store, "Ticket already closed."));
        }
        if r.op == "close_stale"
            && self.tickets.values().any(|child| {
                child.parent.as_deref() == Some(id) && child.status() != crate::Status::Closed
            })
        {
            return Err(invalid(store, "Close open children first."));
        }
        let (action, reason) = match (r.op.as_str(), &r.args) {
            ("mark_go", Args::Empty {})
                if ticket.is_backlogged() && !self.conflicts.contains(id) =>
            {
                (Triage::MarkGo, "")
            }
            ("mark_go", Args::Empty {})
                if matches!(
                    ticket.decision(),
                    crate::Decision::Go(
                        crate::Approval::Inherited { .. } | crate::Approval::Settings { .. }
                    )
                ) && !self.conflicts.contains(id) =>
            {
                self.edit_go_locked(store, id, true, Some(crate::Role::Owner))?;
                return Ok(None);
            }
            ("mark_go", Args::Empty {}) => {
                return self
                    .batch_locked(store, &Ids::from([id.to_owned()]), Some(live), None, true)
                    .map(|saved| Some(Edit::Batch(saved)));
            }
            ("clear_go", Args::Empty {}) => {
                self.withdraw_locked(store, id, false, Some(live), "")?;
                return Ok(None);
            }
            ("park_ticket", _) if ticket.is_backlogged() => {
                return Err(invalid(store, "Already in Backlog."));
            }
            ("park_ticket", Args::Empty {}) => (Triage::Park, ""),
            ("park_ticket", Args::Reason { reason }) if !reason.contains(['\n', '\r']) => {
                (Triage::Park, reason.trim())
            }
            ("bring_back", Args::Empty {}) if ticket.is_backlogged() => (Triage::BringBack, ""),
            ("still_wanted", Args::Empty {}) => (Triage::StillWanted, ""),
            ("close_stale", Args::Empty {}) if self.finished_epic(id).is_none() => {
                (Triage::CloseStale, "")
            }
            _ => return Err(bad()),
        };
        if action == Triage::Park && self.go_source(id).is_some() {
            self.withdraw_locked(store, id, true, Some(live), reason)?;
            return Ok(None);
        }
        Self::triage_locked(&self.root, store, id, action, reason, |current| {
            current.get(id) == Some(ticket)
        })
        .map(|(_, saved)| Some(Edit::Triage(saved)))
    }
}
