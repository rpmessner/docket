//! One-shot notices have no ready edge to rediscover after a restart.
use super::{
    DeliveryError, Receipts, Shell, Wake,
    round::{Effect, Event},
    store::{self, Outcome},
};
use docket_core::{Repository, Status, Triage, coordinator::Route};
use gpui::{AppContext, Context};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, sync::Arc, time::Duration};

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
enum Subject {
    Decision(String),
    Triage(String, Option<Triage>),
    Removed(String),
    Proposal(String),
    Closed(String, u64, Option<String>),
    SentBack(String, String, Option<String>),
    Advisory(String, String, String, Option<String>),
    // The pull, its head, and whether it was a watched pull (routed by the pull route).
    Approval(String, String, bool),
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Record {
    subject: Subject,
    outcome: Outcome,
    // Resends after an uncertain approval paste; absent in books written before the cap.
    #[serde(default)]
    resends: u8,
}

// An uncertain approval is resent on refresh this many times, then reported undelivered.
const MAX_RESENDS: u8 = 3;

impl Subject {
    fn ticket(&self) -> Option<&str> {
        match self {
            Self::Decision(id) | Self::Triage(id, _) | Self::Removed(id) | Self::Proposal(id) => {
                Some(id)
            }
            Self::Closed(_, _, id) | Self::SentBack(_, _, id) | Self::Advisory(_, _, _, id) => {
                id.as_deref()
            }
            Self::Approval(..) => None,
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
            Self::SentBack(pull, head, _) => {
                let Ok(Some(record)) = docket_core::pull::sent_back::read(pull, head) else {
                    return None;
                };
                (!matches!(
                    record.delivery,
                    docket_core::pull::sent_back::Delivery::Sent(_)
                ))
                .then(|| Wake::SentBack(Box::new(record)))
            }
            Self::Advisory(pull, head, check, _) => Some(Wake::Advisory {
                pull: pull.clone(),
                head: head.clone(),
                check: check.clone(),
            }),
            Self::Approval(pull, _, _) => Some(Wake::Approved(pull.clone())),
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
        Wake::SentBack(record) => Subject::SentBack(
            record.pull.clone(),
            record.head.clone(),
            ticket.map(str::to_owned),
        ),
        Wake::Advisory { pull, head, check } => Subject::Advisory(
            pull.clone(),
            head.clone(),
            check.clone(),
            ticket.map(str::to_owned),
        ),
        // Ready has its own receipts. A merger replacement is never owed a copy.
        // Unparked is best-effort only. An accepted review is recorded in its
        // question; the notice is best-effort. Grants are sent by the slot read, not here.
        Wake::Ready(_)
        | Wake::Granted { .. }
        | Wake::Merged(..)
        | Wake::Unparked(_)
        | Wake::Approved(_)
        | Wake::ResultsAccepted { .. } => {
            return Vec::new();
        }
    }]
}

pub(super) fn queue_sent_back(
    root: &Path,
    pull: String,
    head: String,
    ticket: Option<String>,
) -> bool {
    let subject = Subject::SentBack(pull, head, ticket);
    store::update(root, |book| {
        if !book
            .other
            .iter()
            .any(|r| r.subject == subject && !matches!(r.outcome, Outcome::Dropped(_)))
        {
            book.other.push(Record {
                subject,
                outcome: Outcome::Waiting,
                resends: 0,
            });
            return true;
        }
        false
    })
    .unwrap_or(false)
}

fn is_approval(row: &Record, url: &str, head: &str, watched: bool) -> bool {
    matches!(&row.subject, Subject::Approval(u, h, w) if u == url && h == head && *w == watched)
}

/// Keep a failed approval until a paste is confirmed. Refused and uncertain sends
/// wait for the next refresh; an uncertain send gives up after `MAX_RESENDS`.
/// Returns true when that cap is reached. A confirmed paste drops any kept copy,
/// and a clean approval never touches local state.
pub(super) fn record_approval(
    root: &Path,
    url: &str,
    head: &str,
    watched: bool,
    result: &Result<(), DeliveryError>,
) -> io::Result<bool> {
    let book = store::load(root)?;
    let prior = book
        .other
        .iter()
        .find(|r| is_approval(r, url, head, watched))
        .map(|r| r.resends);
    let (next, resends, exhausted) = match result {
        Ok(()) => (None, 0, false),
        Err(DeliveryError::Refused(_)) => (Some(Outcome::Waiting), prior.unwrap_or(0), false),
        Err(DeliveryError::Uncertain(_)) => match prior.unwrap_or(0) {
            resends if resends < MAX_RESENDS => {
                (Some(Outcome::Waiting), resends.saturating_add(1), false)
            }
            resends => (Some(Outcome::Uncertain), resends, true),
        },
        Err(DeliveryError::Invalid(reason)) => (
            Some(Outcome::Dropped(reason.clone())),
            prior.unwrap_or(0),
            false,
        ),
    };
    let stored = prior.is_some();
    match next {
        None if !stored => {}
        None => store::update(root, |book| {
            book.other.retain(|r| !is_approval(r, url, head, watched));
        })?,
        Some(outcome) => store::update(root, |book| {
            if let Some(row) = book
                .other
                .iter_mut()
                .find(|r| is_approval(r, url, head, watched))
            {
                row.outcome = outcome;
                row.resends = resends;
            } else {
                book.other.push(Record {
                    subject: Subject::Approval(url.to_owned(), head.to_owned(), watched),
                    outcome,
                    resends,
                });
            }
        })?,
    }
    Ok(exhausted)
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
                                resends: 0,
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
        route: &Route,
        stale: bool,
    ) -> Result<Option<Wake>, DeliveryError> {
        use super::{Receipt, Response};
        let repo = Repository::load(root).map_err(|e| DeliveryError::Invalid(e.to_string()))?;
        let Some(mut notice) = self.subject.notice(&repo).filter(|_| !stale) else {
            self.apply(root, Receipt::Waiting, Response::Retire)?;
            return Ok(None);
        };
        if route.address().is_none() {
            return Err(DeliveryError::Refused(route.to_string()));
        }
        if !self.apply(root, Receipt::Waiting, Response::Reachable)? {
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
        let result = if let Subject::Approval(url, head, watched) = &self.subject {
            {
                let exhausted = record_approval(root, url, head, *watched, &result)
                    .map_err(|e| DeliveryError::Invalid(format!("Could not save notice: {e}")))?;
                match result {
                    Err(DeliveryError::Uncertain(reason)) if exhausted => {
                        Err(DeliveryError::Uncertain(format!(
                            "undelivered after {MAX_RESENDS} resends: {reason}"
                        )))
                    }
                    other => other,
                }
            }
        } else {
            result
        };
        if result.is_ok()
            && let Wake::SentBack(record) = &mut notice
            && let Some(address) = route.address()
        {
            let previous = record.as_ref().clone();
            record.delivery = docket_core::pull::sent_back::Delivery::Sent(address.to_owned());
            if let Ok(attempt) =
                docket_core::pull::sent_back::Attempt::publish(root, record, Some(&previous))
            {
                let _saved = attempt.save(record);
            }
        }
        result.map(|()| Some(notice))
    }
}

// One worker per checkout. Share the routing observation, but still check the
// current ticket and reserve each record immediately before its own paste.
fn replay_round(
    root: &Path,
    config: &docket_core::coordinator::Config,
    records: Vec<(Record, bool)>,
) -> Vec<Result<Option<Wake>, DeliveryError>> {
    let snapshot = docket_core::herdr::snapshot();
    if let Err(error) = &snapshot {
        return vec![Err(DeliveryError::Refused(error.to_string()))];
    }
    let routes = config.notices(root, &snapshot);
    let pull = config.resolve_pull(root, &snapshot);
    records
        .into_iter()
        .map(|(record, stale)| {
            // An unwatched approval goes to the repo coordinator, like its first paste.
            let route = if matches!(record.subject, Subject::Approval(_, _, false)) {
                &routes.repo
            } else {
                record
                    .subject
                    .ticket()
                    .map_or(&pull, |id| routes.ticket(Some(id)))
            };
            record.replay(root, route, stale)
        })
        .collect()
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
        if let Ok(book) = store::load(root) {
            if let Some(saved) = &mut self.saved {
                saved.other = book.other;
            } else {
                self.saved = Some(book);
            }
        }
    }
}

impl store::Book {
    fn candidates(
        &self,
        repo: &Repository,
        model: &crate::model::Model,
        pulls: &crate::pulls::Feed,
    ) -> Vec<(Record, bool)> {
        let mut records = Vec::new();
        let root = &repo.root;
        for row in &self.other {
            if row.outcome != Outcome::Waiting {
                continue;
            }
            let stale = match &row.subject {
                Subject::Advisory(url, head, check, _) if pulls.checked(root) => {
                    !pulls.current_advisory(root, url, head, check)
                }
                Subject::Closed(_, number, _) if pulls.checked(root) => pulls
                    .numbers()
                    .get(root)
                    .is_some_and(|ns| ns.contains(number)),
                Subject::SentBack(url, head, _) if pulls.checked(root) => {
                    !pulls.has_open_head(root, url, head)
                }
                Subject::Advisory(..) | Subject::Closed(..) | Subject::SentBack(..) => continue,
                Subject::Decision(_)
                | Subject::Triage(..)
                | Subject::Removed(_)
                | Subject::Proposal(_)
                | Subject::Approval(..) => false,
            };
            let address = row.subject.ticket().map_or_else(
                || model.pull_coordinator(root),
                |id| model.ready_coordinator(repo, id),
            );
            if !stale && address.is_none() && row.subject.notice(repo).is_some() {
                continue;
            }
            records.push((row.clone(), stale));
        }
        records
    }
}

impl Receipts {
    pub(super) fn resume(
        &mut self,
        repo: &Repository,
        model: &crate::model::Model,
        pulls: &crate::pulls::Feed,
        delays: &'static [u64],
        cx: &Context<Shell>,
    ) {
        if self.saved.is_none() {
            return;
        }
        // A refused approval is saved straight to disk; the loaded book would miss it.
        self.reload_other(&repo.root);
        let Some(book) = &self.saved else { return };
        let records = book.candidates(repo, model, pulls);
        if records.is_empty() || self.replay.apply(Event::Refresh) != Some(Effect::Start) {
            return;
        }
        let token = Arc::clone(&self.replay.token);
        let root = repo.root.clone();
        let config = model.routing.clone();
        cx.spawn(async move |this, cx| {
            let checkout = root.clone();
            let results = cx
                .background_spawn(async move { replay_round(&checkout, &config, records) })
                .await;
            let retry = results.iter().any(|result| {
                matches!(
                    result,
                    Err(DeliveryError::Refused(_) | DeliveryError::Invalid(_))
                )
            });
            let Ok(true) = this.update(cx, |shell, cx| {
                let mut schedule = false;
                if let Some(receipts) = shell.wakes.get_mut(&root)
                    && Arc::ptr_eq(&token, &receipts.replay.token)
                {
                    receipts.reload_other(&root);
                    let event = if retry && !delays.is_empty() {
                        Event::Retry
                    } else {
                        Event::Finish
                    };
                    schedule = receipts.replay.apply(event) == Some(Effect::Schedule);
                }
                for result in results {
                    match result {
                        Ok(Some(Wake::Advisory { pull, head, check })) => {
                            shell.pulls.advisory_sent((pull, head, check));
                        }
                        Ok(Some(Wake::Proposal(problem))) => {
                            shell.proposal_replayed(&root, &problem, cx);
                        }
                        Ok(Some(Wake::SentBack(record))) => {
                            shell.pulls.finish_fix(*record, true);
                        }
                        // Only a real paste returns Approved, so only a real send is journaled.
                        Ok(Some(Wake::Approved(pull))) => {
                            if let Some(log) = &shell.journal {
                                log.record(
                                    "window",
                                    Some(crate::model::name(&root)),
                                    None,
                                    docket_wire::Detail::NoticeSent {
                                        subject: format!("pull {pull}"),
                                    },
                                );
                            }
                        }
                        Err(error) => {
                            shell.wake_failed(&root, "pending notice".into(), error.reason());
                        }
                        _ => {}
                    }
                }
                cx.notify();
                schedule
            }) else {
                return;
            };
            let Some((&delay, remaining)) = delays.split_first() else {
                return;
            };
            cx.background_executor()
                .timer(Duration::from_secs(delay))
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Some(receipts) = shell.wakes.get_mut(&root)
                    && Arc::ptr_eq(&token, &receipts.replay.token)
                {
                    receipts.replay.apply(Event::Due);
                } else {
                    return;
                }
                if let Some(model) = &shell.model
                    && !shell.silent(model, &root)
                    && let Some(repo) = model
                        .repos
                        .iter()
                        .find(|r| r.root == root)
                        .and_then(crate::model::Checkout::readable)
                    && let Some(receipts) = shell.wakes.get_mut(&root)
                {
                    receipts.resume(repo, model, &shell.pulls, remaining, cx);
                }
            }));
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wake::{Receipt, Response};

    #[test]
    fn approval_is_kept_on_failure_and_dropped_on_delivery() {
        let repo = tempfile::tempdir().unwrap();
        let root = repo.path();
        std::fs::create_dir(root.join(".git")).unwrap();
        let (url, head) = ("https://github.com/o/r/pull/7", "abc123");
        let refused = Err(DeliveryError::Refused("terminal busy".into()));
        record_approval(root, url, head, true, &refused).unwrap();
        record_approval(root, url, head, true, &refused).unwrap();
        assert_eq!(store::load(root).unwrap().other.len(), 1);
        assert_eq!(
            store::load(root).unwrap().other[0].outcome,
            Outcome::Waiting
        );
        let uncertain = Err(DeliveryError::Uncertain("timed out".into()));
        record_approval(root, url, head, true, &uncertain).unwrap();
        assert_eq!(
            store::load(root).unwrap().other[0].outcome,
            Outcome::Waiting
        );
        assert_eq!(store::load(root).unwrap().other[0].resends, 1);
        for _ in 0..2 {
            record_approval(root, url, head, true, &uncertain).unwrap();
        }
        assert!(record_approval(root, url, head, true, &uncertain).unwrap());
        assert_eq!(
            store::load(root).unwrap().other[0].outcome,
            Outcome::Uncertain
        );
        assert_eq!(store::load(root).unwrap().other[0].resends, 3);
        record_approval(root, url, head, true, &Ok(())).unwrap();
        assert!(store::load(root).unwrap().other.is_empty());
        // A fresh approval after a confirmed one starts its resend count again.
        assert!(!record_approval(root, url, head, true, &uncertain).unwrap());
        assert_eq!(store::load(root).unwrap().other[0].resends, 1);
    }

    #[test]
    fn clean_approval_writes_no_local_state() {
        let repo = tempfile::tempdir().unwrap();
        let root = repo.path();
        std::fs::create_dir(root.join(".git")).unwrap();
        record_approval(root, "https://github.com/o/r/pull/7", "abc", true, &Ok(())).unwrap();
        assert!(
            !root
                .join(".git")
                .join(docket_core::store_paths::ROOT)
                .exists()
        );
    }

    #[test]
    fn only_one_reader_can_reserve_a_paste() {
        let repo = tempfile::tempdir().unwrap();
        let root = repo.path();
        std::fs::create_dir(root.join(".git")).unwrap();
        let mut first = Record {
            subject: Subject::Decision("test-1".into()),
            outcome: Outcome::Waiting,
            resends: 0,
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
