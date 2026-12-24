//! Local delivery receipts, not owner steering. Never store an address or a paste.
use super::{Entry, Receipt, Receipts, Response};
use docket_core::owner_ops::notice_book::Ready;
pub(super) use docket_core::owner_ops::notice_book::{Book, Outcome, load, update};
use docket_core::{Repository, Status};
use std::path::Path;

// A batch must still be covered by the same approvals when the worker runs.
// A mismatch refuses the entire paste; collect_ready splits it on refresh.
pub(super) fn confirmed(
    root: &Path,
    ids: &[String],
    snapshot: &docket_core::herdr::Snapshot,
) -> bool {
    let (Ok(book), Ok(repo)) = (load(root), Repository::load(root)) else {
        return false;
    };
    let live = snapshot.building_ids_for(&repo);
    let ready = repo.ready_go_with_live(None, None, Some(&live));
    ids.iter().all(|id| {
        !repo.unreadable_hold(id)
            && ready.iter().any(|t| t.id == *id)
            && book.ready.get(id).is_some_and(|record| {
                record.outcome == Outcome::Uncertain && record.current(&repo, id)
            })
    })
}

impl Receipts {
    pub(super) fn restore(
        &mut self,
        repo: &Repository,
        queue: &std::collections::BTreeSet<String>,
        model: &crate::model::Model,
    ) -> bool {
        if self.saved.is_some() {
            return true;
        }
        let book = match load(&repo.root) {
            Ok(book) => book,
            Err(e) => {
                self.problem = Some(e.to_string());
                return false;
            }
        };
        for (id, ready) in &book.ready {
            if !queue.contains(id)
                || Ready::new(repo, id).is_none_or(|now| now.mark != ready.mark)
                || matches!(ready.outcome, Outcome::Dropped(_)) && ready.current(repo, id)
            {
                continue;
            }
            // A live startup still takes the normal destination baseline. Offline,
            // do not manufacture a fresh pending notice from a confirmed paste.
            if ready.outcome == Outcome::Delivered && model.ready_coordinator(repo, id).is_some() {
                continue;
            }
            let Some(ticket) = repo.get(id) else { continue };
            let mut entry = Entry::new(ticket.status(), &std::sync::Arc::default(), true, false);
            if !ready.current(repo, id) || ready.outcome == Outcome::Delivered {
                entry.apply(Response::Retire);
            } else if ready.outcome == Outcome::Uncertain {
                entry.apply(Response::Reachable);
                entry.apply(Response::Ambiguous);
                entry.reason = Some("delivery not confirmed before restart".into());
            }
            self.ids.insert(id.clone(), entry);
        }
        self.observe_capped(&repo.root, &book);
        self.saved = Some(book);
        self.problem = None;
        true
    }

    pub(super) fn save(&mut self, repo: &Repository) -> bool {
        let Some(before) = &self.saved else {
            return false;
        };
        let mut after = before.clone();
        for (id, ready) in &mut after.ready {
            if ready.outcome == Outcome::Delivered && self.ids.contains_key(id) {
                continue;
            }
            if !matches!(ready.outcome, Outcome::Dropped(_))
                && self
                    .ids
                    .get(id)
                    .is_none_or(|entry| entry.state == Receipt::Retired)
            {
                let reason = if repo
                    .get(id)
                    .is_some_and(|t| t.status() == Status::InProgress)
                {
                    "ticket already claimed"
                } else {
                    "ticket no longer ready"
                };
                ready.outcome = Outcome::Dropped(reason.into());
            }
        }
        for (id, entry) in &self.ids {
            let outcome = match entry.state {
                Receipt::Sending | Receipt::Resending | Receipt::Uncertain => Outcome::Uncertain,
                Receipt::Waiting | Receipt::Retrying | Receipt::Failed => Outcome::Waiting,
                Receipt::Delivered => Outcome::Delivered,
                Receipt::Retired | Receipt::Baseline => continue,
            };
            if let Some(mut ready) = Ready::new(repo, id) {
                ready.outcome = outcome;
                after.ready.insert(id.clone(), ready);
            }
        }
        if &after == before {
            return true;
        }
        match update(&repo.root, |book| {
            if book.ready != before.ready {
                return false;
            }
            book.ready.clone_from(&after.ready);
            true
        }) {
            Ok(true) => {
                self.saved = Some(after);
                self.problem = None;
                true
            }
            result => {
                self.problem = result.err().map(|e| e.to_string());
                self.saved = None;
                self.ids.clear();
                false
            }
        }
    }
}
