//! Replay undelivered notices by subject, not by destination.
use crate::{Shell, model};
use docket_core::question::delivery::{DeliveryError, Wake};
use gpui::{AppContext, Context};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

mod deferred;
pub(super) mod receipt;
mod round;
mod store;
use receipt::{Event as Response, State as Receipt};

pub(super) type Ledger = BTreeMap<PathBuf, Receipts>;

#[derive(Clone)]
pub(super) struct PullSubject {
    pub ticket: Option<String>,
    // Both approval and merge were observed without scoped routes.
    pub legacy_merge: bool,
}
impl PullSubject {
    pub(super) fn new(ticket: Option<String>) -> Self {
        Self {
            ticket,
            legacy_merge: false,
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Receipts {
    saved: Option<store::Book>,
    capped: Vec<docket_core::owner_ops::notice_book::Subject>,
    replay: round::Replay,
    problem: Option<String>,
}

fn subjects(notice: &Wake) -> String {
    match notice {
        Wake::Advisory { pull, .. } | Wake::Approved(pull) => pull.clone(),
        Wake::SentBack(record) => record.pull.clone(),
        Wake::Triage(id, _) | Wake::RemovedGo(id) => id.clone(),
        Wake::Proposal(problem) => problem.id.clone(),
        Wake::Ready(ids) | Wake::NewTickets(ids) => ids.join(" "),
        Wake::Merged(_, n) | Wake::Closed(_, n) => format!("#{n}"),
        Wake::Unparked(project) => project.clone(),
        Wake::Granted { ticket, .. } | Wake::ResultsAccepted { ticket, .. } => ticket.clone(),
    }
}

pub(super) const BACKOFF: &[u64] = &[1, 2, 4];
pub(super) fn response(result: &Result<(), DeliveryError>, retry: bool) -> Response {
    match result {
        Ok(()) => Response::Success,
        Err(DeliveryError::Refused(_)) if retry => Response::Refused,
        Err(DeliveryError::Uncertain(_)) => Response::Ambiguous,
        Err(_) => Response::Failure,
    }
}

pub(super) fn queue_sent_back(
    root: &Path,
    pull: String,
    head: String,
    ticket: Option<String>,
) -> bool {
    deferred::queue_sent_back(root, pull, head, ticket)
}

pub(super) fn left_listing(still_listed: bool) -> bool {
    !still_listed
}

impl Shell {
    pub(super) fn delivery_trouble(&self, root: &Path) -> bool {
        self.answer_deliveries(root).next().is_some()
    }

    pub(super) fn window_warning(&self, root: &Path) -> Option<String> {
        let model = self.model.as_ref()?;
        let mut warnings = Vec::new();
        let receipts = self.wakes.get(root);
        let name = model::name(root);
        let answers = self.answer_deliveries(root).count();
        if self.undelivered(root).iter().any(|a| a.timed_out) {
            warnings.extend(self.answer_warning(root, self.narrow_window()));
        } else if answers != 0 {
            warnings.push(if answers == 1 {
                "1 answer was not delivered.\nChoose Resend on the Review desk.".to_owned()
            } else {
                format!("{answers} answers were not delivered.\nChoose Resend on the Review desk.")
            });
        }
        if let Some(checkout) = model.repos.iter().find(|r| r.root == root)
            && self.approval_deliveries(checkout).next().is_some()
        {
            let desk = if checkout.watched() {
                "the All projects Review desk"
            } else {
                "the Review desk"
            };
            warnings.push(format!(
                "An approval notice was not confirmed.\nChoose Resend on {desk}."
            ));
        }
        let pending = receipts.map_or(0, Receipts::waiting_count);
        if let Some(reason) = receipts.and_then(|r| r.problem.as_ref()) {
            warnings.push(format!("Could not save notices for {name}: {reason}"));
        } else if pending > 0 {
            warnings.push(format!(
                "Notices waiting to be sent to the coordinator for {name}: {pending}."
            ));
        }
        (!warnings.is_empty()).then(|| warnings.join("\n\n"))
    }

    pub(super) fn window_coordinator_choice(root: &Path) -> String {
        let name = model::name(root);
        format!("A coordinator has not been chosen for {name}.")
    }

    pub(super) fn coordinator_warning(&self, root: &Path) -> Option<String> {
        let model = self.model.as_ref()?;
        let name = model::name(root);
        if let Some(reason) = self.wakes.get(root).and_then(|r| r.problem.as_ref()) {
            return Some(format!("Could not save notices for {name}: {reason}"));
        }
        let link = model.routes.get(root)?;
        let route = &link.route;
        let pending = self.wakes.get(root).map_or(0, Receipts::waiting_count);
        if pending > 0 {
            return Some(format!(
                "Coordinator notices waiting for {name}: {pending}."
            ));
        }
        if route.address().is_some() {
            return self.answer_warning(root, false);
        }
        if let Some(timed) = self.timed_warning(root, false) {
            return Some(timed);
        }
        let waiting = docket_core::coordinator::Route::waiting(0, self.failed_answers(root))?;
        if link.state(false) == docket_core::coordinator::link::State::Choose {
            return Some(crate::connection::choice(&name, link, "Questions"));
        }
        Some(format!("{route} for {name}. {waiting}."))
    }

    fn answer_warning(&self, root: &Path, terse: bool) -> Option<String> {
        let mut answers = self.undelivered(root);
        match answers.len() {
            0 => None,
            1 => {
                let one = answers.remove(0);
                Some(if one.timed_out && terse {
                    format!("“{}” → {}?", one.title, one.target)
                } else if one.timed_out {
                    format!("“{}” may not have reached {}", one.title, one.target)
                } else {
                    format!(
                        "Answer “{}” not delivered to {}. Choose Resend in Questions.",
                        one.title, one.target
                    )
                })
            }
            n => Some(format!(
                "Answers waiting for {}: {n}. Choose Resend in Questions.",
                model::name(root)
            )),
        }
    }

    fn timed_warning(&self, root: &Path, terse: bool) -> Option<String> {
        self.undelivered(root)
            .iter()
            .any(|a| a.timed_out)
            .then(|| self.answer_warning(root, terse))
            .flatten()
    }

    pub(super) fn answer_names(&self, root: &Path, name: &str) -> bool {
        let answers = self.undelivered(root);
        let [one] = answers.as_slice() else {
            return false;
        };
        one.target == name
            || one.target.starts_with(&format!("{name} ("))
            || one.target.ends_with(&format!("({name})"))
    }

    pub(super) fn resume_sent_back(&mut self, root: &Path, cx: &Context<Self>) {
        let Some(model) = &self.model else { return };
        let Some(repo) = model
            .repos
            .iter()
            .find(|r| r.root == root)
            .and_then(model::Checkout::readable)
        else {
            return;
        };
        let silent = self.silent(model, root);
        let receipts = self.wakes.entry(root.to_path_buf()).or_default();
        receipts.reload_other(root);
        if !silent {
            receipts.resume(repo, model, &self.pulls, BACKOFF, cx);
        }
    }

    pub(super) fn refresh_notices(&mut self, cx: &Context<Self>) {
        let Some(model) = &self.model else { return };
        self.wakes
            .retain(|root, _| model.repos.iter().any(|r| &r.root == root));
        let roots: Vec<_> = model.repos.iter().map(|r| r.root.clone()).collect();
        for root in roots {
            self.resume_sent_back(&root, cx);
        }
    }

    fn silent(&self, model: &model::Model, root: &Path) -> bool {
        model
            .routes
            .get(root)
            .is_some_and(|link| self.starting(link))
    }

    pub(super) fn wake(root: &Path, address: Option<&str>, notice: Wake, cx: &Context<Self>) {
        Self::dispatch(root, address, notice, None, cx);
    }

    pub(super) fn wake_pull(
        root: &Path,
        address: Option<&str>,
        notice: Wake,
        subject: PullSubject,
        cx: &Context<Self>,
    ) {
        Self::dispatch(root, address, notice, Some(subject), cx);
    }

    fn attempt_wake(
        notice: &Wake,
        address: Option<&str>,
        live: &docket_core::coordinator::Route,
    ) -> Option<Result<(), DeliveryError>> {
        Some(match live.address() {
            _ if *live == docket_core::coordinator::Route::Parked => {
                // This is not a confirmed advisory delivery.
                if matches!(notice, Wake::Advisory { .. }) {
                    return None;
                }
                Ok(())
            }
            current if matches!(notice, Wake::Merged(..)) && current != address => Ok(()),
            Some(_) => notice.attempt(live),
            _ if address.is_some() => Err(DeliveryError::Refused(
                "Coordinator changed or unavailable".into(),
            )),
            _ => Err(DeliveryError::Invalid("no reachable coordinator".into())),
        })
    }

    fn send_wake(
        config: &docket_core::coordinator::Config,
        checkout: &Path,
        notice: &Wake,
        address: Option<&str>,
        subject: Option<&PullSubject>,
    ) -> Option<Result<(), DeliveryError>> {
        let ticket = subject.and_then(|s| s.ticket.as_deref());
        let snapshot = docket_core::herdr::snapshot();
        let routes = config.notices(checkout, &snapshot);
        let live = match notice {
            Wake::Merged(..) if !routes.scoped() => {
                if !subject?.legacy_merge {
                    return None;
                }
                return Self::attempt_wake(
                    notice,
                    address,
                    &config.resolve_pull(checkout, &snapshot),
                );
            }
            Wake::Closed(..) | Wake::Advisory { .. } | Wake::SentBack(_) if ticket.is_none() => {
                return deferred::attempt(
                    checkout,
                    notice,
                    address,
                    &config.resolve_pull(checkout, &snapshot),
                    None,
                );
            }
            Wake::Merged(..) => {
                let route = routes.ticket(ticket);
                // The approval recipient merges and takes over retirement if needed.
                let target = route.own_address()?;
                if Some(target) == address || Some(target) == routes.repo.address() {
                    return None;
                }
                return Self::attempt_wake(notice, Some(target), route);
            }
            Wake::Closed(..) | Wake::Advisory { .. } | Wake::SentBack(_) => routes.ticket(ticket),
            Wake::ResultsAccepted { ticket: id, .. } => routes.ticket(Some(id)),
            // Approvals are replayed from the store; grants are sent by the slot read.
            Wake::Approved(_)
            | Wake::Granted { .. }
            | Wake::NewTickets(_)
            | Wake::Ready(_)
            | Wake::Triage(..)
            | Wake::RemovedGo(_)
            | Wake::Proposal(_)
            | Wake::Unparked(_) => return None,
        };
        deferred::attempt(checkout, notice, address, live, ticket)
    }

    fn dispatch(
        root: &Path,
        address: Option<&str>,
        notice: Wake,
        subject: Option<PullSubject>,
        cx: &Context<Self>,
    ) {
        let address = address.map(str::to_owned);
        let ids = subjects(&notice);
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let Ok(Some(config)) =
                this.update(cx, |s, _| s.model.as_ref().map(|m| m.routing.clone()))
            else {
                return;
            };
            let checkout = root.clone();
            let Some((notice, result)) = cx
                .background_spawn(async move {
                    let result = Self::send_wake(
                        &config,
                        &checkout,
                        &notice,
                        address.as_deref(),
                        subject.as_ref(),
                    )?;
                    Some((notice, result))
                })
                .await
            else {
                return;
            };
            drop(this.update(cx, |shell, cx| match result {
                Err(error) => {
                    shell
                        .wakes
                        .entry(root.clone())
                        .or_default()
                        .reload_other(&root);
                    shell.wake_failed(&root, ids, error.reason());
                    cx.notify();
                }
                Ok(()) => {
                    if let Wake::Advisory { pull, head, check } = notice {
                        shell.pulls.advisory_sent((pull, head, check));
                        cx.notify();
                    }
                }
            }));
        })
        .detach();
    }

    pub(super) fn wake_failed(&self, root: &Path, ids: String, reason: String) {
        if let Some(log) = &self.journal {
            log.record(
                "window",
                Some(model::name(root)),
                None,
                docket_wire::Detail::WakeFailed { ids, reason },
            );
        }
    }
}
