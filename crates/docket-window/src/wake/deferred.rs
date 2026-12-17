//! One-shot notices have no ready edge to rediscover after a restart.
use super::{
    DeliveryError, Receipts, Shell, Wake,
    store::{self, Outcome},
};
use docket_core::{Repository, Status, Triage, coordinator::Route};
use gpui::{AppContext, Context};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
enum Subject {
    Decision(String),
    Triage(String, Option<Triage>),
    Removed(String),
    Proposal(String),
    Closed(String, u64, Option<String>),
    Advisory(String, String, String, Option<String>),
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Record {
    subject: Subject,
    outcome: Outcome,
}

impl Subject {
    fn ticket(&self) -> Option<&str> {
        match self {
            Self::Decision(id) | Self::Triage(id, _) | Self::Removed(id) | Self::Proposal(id) => {
                Some(id)
            }
            Self::Closed(_, _, id) | Self::Advisory(_, _, _, id) => id.as_deref(),
        }
    }

    fn notice(&self, repo: &Repository) -> Option<Wake> {
        match self {
            Self::Decision(id) => repo
                .new_tickets()
                .iter()
                .any(|t| t.id == *id)
                .then(|| Wake::NewTickets(vec![id.clone()])),
            Self::Removed(id) => repo
                .get(id)?
                .own_go()
                .is_none()
                .then(|| Wake::RemovedGo(id.clone())),
            Self::Proposal(id) => docket_core::work_approval::incomplete(repo.get(id)?)
                .map(|p| Wake::Proposal(p.into())),
            Self::Triage(id, action) => {
                let ticket = repo.get(id)?;
                let current = match action {
                    Some(Triage::MarkGo) => ticket.own_go().is_some(),
                    Some(Triage::Park) => ticket.is_backlogged(),
                    Some(Triage::CloseFinished | Triage::CloseStale) => {
                        ticket.status() == Status::Closed
                    }
                    Some(Triage::BringBack | Triage::StillWanted) => {
                        !ticket.is_backlogged() && ticket.status() != Status::Closed
                    }
                    None => true,
                };
                current.then(|| Wake::Triage(id.clone(), *action))
            }
            Self::Closed(repo, number, _) => Some(Wake::Closed(repo.clone(), *number)),
            Self::Advisory(pull, head, check, _) => Some(Wake::Advisory {
                pull: pull.clone(),
                head: head.clone(),
                check: check.clone(),
            }),
        }
    }
}

fn subjects(notice: &Wake, ticket: Option<&str>) -> Vec<Subject> {
    vec![match notice {
        Wake::NewTickets(ids) => return ids.iter().cloned().map(Subject::Decision).collect(),
        Wake::Triage(id, action) => Subject::Triage(id.clone(), *action),
        Wake::RemovedGo(id) => Subject::Removed(id.clone()),
        Wake::Proposal(problem) => Subject::Proposal(problem.id.clone()),
        Wake::Closed(repo, n) => Subject::Closed(repo.clone(), *n, ticket.map(str::to_owned)),
        Wake::Advisory { pull, head, check } => Subject::Advisory(
            pull.clone(),
            head.clone(),
            check.clone(),
            ticket.map(str::to_owned),
        ),
        // Ready has its own receipts. A merger replacement is never owed a copy.
        Wake::Ready(_) | Wake::Merged(..) => return Vec::new(),
    }]
}

pub(super) fn attempt(
    root: &Path,
    notice: &Wake,
    address: Option<&str>,
    live: &Route,
    ticket: Option<&str>,
) -> Option<Result<(), DeliveryError>> {
    let result = Shell::attempt_wake(notice, address, live)?;
    if *live != Route::Parked
        && (live.address().is_none() || matches!(result, Err(DeliveryError::Refused(_))))
    {
        let items = subjects(notice, ticket);
        if !items.is_empty()
            && let Err(e) =
                store::update(root, |book| {
                    for subject in items {
                        if !book.other.iter().any(|r| {
                            r.subject == subject && !matches!(r.outcome, Outcome::Dropped(_))
                        }) {
                            book.other.push(Record {
                                subject,
                                outcome: Outcome::Waiting,
                            });
                        }
                    }
                })
        {
            return Some(Err(DeliveryError::Invalid(format!(
                "Could not save notice: {e}"
            ))));
        }
    }
    Some(result)
}

impl Record {
    // Compare the full record under the lock. Only the worker that reserved the
    // waiting subject may paste it. A crashed sender leaves an uncertain receipt.
    fn apply(
        &mut self,
        root: &Path,
        state: super::Receipt,
        event: super::Response,
    ) -> Result<bool, DeliveryError> {
        use super::Receipt;
        let Ok(step) = super::receipt::step(state, event) else {
            return Ok(false);
        };
        let outcome = match step.to {
            Receipt::Sending | Receipt::Uncertain => Some(Outcome::Uncertain),
            Receipt::Retired => Some(Outcome::Dropped("no longer applies".into())),
            Receipt::Retrying | Receipt::Failed | Receipt::Waiting => Some(Outcome::Waiting),
            Receipt::Delivered => None,
            Receipt::Baseline => return Ok(false),
        };
        store::update(root, |book| {
            let Some(i) = book.other.iter().position(|r| r == self) else {
                return false;
            };
            if let Some(next) = outcome {
                if let Some(item) = book.other.get_mut(i) {
                    self.outcome.clone_from(&next);
                    item.outcome = next;
                }
            } else {
                book.other.remove(i);
            }
            true
        })
        .map_err(|e| DeliveryError::Invalid(format!("Could not save notice: {e}")))
    }

    fn replay(
        mut self,
        root: &Path,
        config: &docket_core::coordinator::Config,
        stale: bool,
    ) -> Result<Option<Wake>, DeliveryError> {
        use super::{Receipt, Response};
        let snapshot = docket_core::herdr::snapshot();
        let routes = config.notices(root, &snapshot);
        let pull = config.resolve_pull(root, &snapshot);
        let route = self
            .subject
            .ticket()
            .map_or(&pull, |id| routes.ticket(Some(id)));
        let repo = Repository::load(root).map_err(|e| DeliveryError::Invalid(e.to_string()))?;
        let Some(mut notice) = self.subject.notice(&repo).filter(|_| !stale) else {
            self.apply(root, Receipt::Waiting, Response::Retire)?;
            return Ok(None);
        };
        if route.address().is_none() || !self.apply(root, Receipt::Waiting, Response::Reachable)? {
            return Ok(None);
        }
        if let Wake::NewTickets(ids) = &mut notice {
            Repository::filter_decision_notice(root, ids, route.address());
            if ids.is_empty() {
                self.apply(root, Receipt::Sending, Response::Success)?;
                return Ok(None);
            }
        }
        let result = notice.attempt(route);
        self.apply(root, Receipt::Sending, super::response(&result, true))?;
        result.map(|()| Some(notice))
    }
}

impl Receipts {
    pub(crate) fn reserved_advisory(&self, key: &(String, String, String)) -> bool {
        self.saved.as_ref().is_some_and(|book| book.other.iter().any(|row| {
            matches!(&row.subject, Subject::Advisory(url, head, check, _) if url == &key.0 && head == &key.1 && check == &key.2) && !matches!(row.outcome, Outcome::Dropped(_))
        }))
    }

    pub(super) fn waiting_count(&self) -> usize {
        self.saved.as_ref().map_or(0, |b| {
            b.other
                .iter()
                .filter(|r| r.outcome == Outcome::Waiting)
                .count()
        })
    }

    pub(super) fn reload_other(&mut self, root: &Path) {
        if let Some(saved) = &mut self.saved
            && let Ok(book) = store::load(root)
        {
            saved.other = book.other;
        }
    }

    pub(super) fn resume(
        &self,
        repo: &Repository,
        model: &crate::model::Model,
        pulls: &crate::pulls::Feed,
        cx: &Context<Shell>,
    ) {
        let Some(book) = &self.saved else { return };
        for row in &book.other {
            if row.outcome != Outcome::Waiting {
                continue;
            }
            let root = &repo.root;
            let stale = match &row.subject {
                Subject::Advisory(url, head, check, _) if pulls.checked(root) => {
                    !pulls.current_advisory(root, url, head, check)
                }
                Subject::Closed(_, number, _) if pulls.checked(root) => pulls
                    .numbers()
                    .get(root)
                    .is_some_and(|ns| ns.contains(number)),
                Subject::Advisory(..) | Subject::Closed(..) => continue,
                Subject::Decision(_)
                | Subject::Triage(..)
                | Subject::Removed(_)
                | Subject::Proposal(_) => false,
            };
            let address = row.subject.ticket().map_or_else(
                || model.pull_coordinator(root),
                |id| model.ready_coordinator(repo, id),
            );
            if !stale && address.is_none() && row.subject.notice(repo).is_some() {
                continue;
            }
            let root = root.clone();
            let record = row.clone();
            let config = model.routing.clone();
            cx.spawn(async move |this, cx| {
                let checkout = root.clone();
                let result = cx
                    .background_spawn(async move { record.replay(&checkout, &config, stale) })
                    .await;
                drop(this.update(cx, |shell, cx| {
                    if let Some(receipts) = shell.wakes.get_mut(&root) {
                        receipts.reload_other(&root);
                    }
                    match result {
                        Ok(Some(Wake::Advisory { pull, head, check })) => {
                            shell.pulls.advisory_sent((pull, head, check));
                        }
                        Ok(Some(Wake::Proposal(problem))) => {
                            shell.proposal_replayed(&root, &problem, cx);
                        }
                        Err(error) => {
                            shell.wake_failed(&root, "pending notice".into(), error.reason());
                        }
                        _ => {}
                    }
                    cx.notify();
                }));
            })
            .detach();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wake::{Receipt, Response};

    #[test]
    fn only_one_reader_can_reserve_a_paste() {
        let repo = tempfile::tempdir().unwrap();
        let root = repo.path();
        std::fs::create_dir(root.join(".git")).unwrap();
        let mut first = Record {
            subject: Subject::Decision("test-1".into()),
            outcome: Outcome::Waiting,
        };
        store::update(root, |book| book.other.push(first.clone())).unwrap();
        let mut second = first.clone();
        let reserve = |r: &mut Record| {
            r.apply(root, Receipt::Waiting, Response::Reachable)
                .unwrap()
        };
        assert!(reserve(&mut first));
        assert!(!reserve(&mut second));
        assert!(
            first
                .apply(root, Receipt::Sending, Response::Ambiguous)
                .unwrap()
        );
        assert!(!reserve(&mut second));
        assert_eq!(
            store::load(root).unwrap().other[0].outcome,
            Outcome::Uncertain
        );
    }
}
