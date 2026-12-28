//! Decisions → Work approvals. The finder owns the actual ticket reader, including documents.
mod approved;
mod new;
pub(crate) mod pictures;
mod reader;
pub(crate) use new::ProposalSurface;
use new::Receipt;
mod pickup;
pub(crate) mod receipts;
pub(crate) mod slots;
mod view;
use crate::{
    Shell,
    graph::batch,
    model::{Health, cause},
};
use docket_core::{GoReceipt, Repository, Role};
use gpui::Context;
use std::{collections::BTreeSet, time::Instant};
pub(super) use view::epic;

pub(crate) fn named_map<'a>(
    repo: &'a Repository,
    account: Option<&docket_core::stalled::Accounted>,
) -> Option<&'a docket_core::Ticket> {
    match account {
        Some(docket_core::stalled::Accounted::Map { map: Some(id) }) => repo.get(id),
        _ => None,
    }
}

// Repository errors also feed the CLI and journal. Translate only for the window.
pub(super) fn approval_error(error: &docket_core::RepositoryError) -> String {
    if let Some(problem) = error.incomplete() {
        return problem.to_string().trim_end_matches('.').to_owned();
    }
    let docket_core::RepositoryError::Invalid { path, reason } = error else {
        return cause(error);
    };
    let message = match reason.trim_end_matches('.') {
        "Ready work changed. Review the Go list" => "Ready work changed. Review Work approvals",
        "Go mark changed. Review the ticket" => "Approval changed. Review the ticket",
        "Ticket changed. Review it before changing go" => {
            "Ticket changed. Review it before changing approval"
        }
        "Still in Backlog: no approved epic. Mark go to bring it back" => {
            "Still in Backlog: no approved epic. Choose Approve to bring it back"
        }
        "Undo would leave this ticket without Go. Mark go instead" => {
            "Undo would leave this ticket without approval. Choose Approve instead"
        }
        "Missing Go mark" => "Missing approval",
        _ => return cause(error),
    };
    format!("{}: {message}", crate::model::name(path))
}

pub(super) struct Wording {
    pub label: Option<String>,
    pub action: &'static str,
}

// Core has already resolved direct marks, nearest epic and Backlog precedence.
pub(super) fn wording(ticket: &docket_core::Ticket) -> Wording {
    decision_wording(ticket.decision())
}

pub(super) fn decision_wording(decision: &docket_core::Decision) -> Wording {
    use docket_core::{Approval, Decision};
    match decision {
        Decision::Go(Approval::Own { .. }) => Wording {
            label: Some("Approved".into()),
            action: "Remove Go",
        },
        Decision::Go(Approval::Inherited { go_from }) => Wording {
            label: Some(format!("Approved via {go_from}")),
            action: "Approve separately",
        },
        // A settings start is not a Go: no label, so nothing reads it as approved.
        Decision::Go(Approval::Settings { .. })
        | Decision::Undecided
        | Decision::Backlog { .. } => Wording {
            label: None,
            action: "Approve",
        },
    }
}

docket_fsm::machine! {
    states { Idle, Writing, Done, Failed, Locked }
    events { Start, Saved, Cleared, Error }
    effects { Persist, Offer, Release, Explain }
    refusals { Busy, NoWrite, Building }
    transitions {
        Idle | Done | Failed + Start => Writing / [Persist];
        Writing + Saved => Done / [Offer];
        Writing + Cleared => Idle / [Release];
        Writing + Error => Failed / [Explain];
    }
    refuse {
        Writing + Start => Busy;
        Locked + Start => Building;
        Idle | Done | Failed | Locked + Saved => NoWrite;
        Idle | Done | Failed | Locked + Cleared => NoWrite;
        Idle | Done | Failed | Locked + Error => NoWrite;
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Source<'a> {
    Local(&'a Repository),
    Far(&'a docket_core::remote::Work),
}

#[derive(Clone, Default)]
pub(crate) enum Preview {
    #[default]
    Off,
    Hover,
    Confirm(BTreeSet<String>),
}

#[derive(Default)]
pub(super) struct Panel {
    pub(super) scroll: gpui::ScrollHandle,
    pictures: Option<pictures::Local>,
    preview: Preview,
    disclosure: approved::Disclosure,
    proposal: Option<String>,
    receipts: std::collections::VecDeque<receipts::Saved>,
    serial: u64,
    pub(super) menu: Option<String>,
    reader_feedback: Option<String>,
    undone_request: Option<(std::path::PathBuf, docket_core::owner_request::Request)>,
    error: Option<String>,
    backlog_root: Option<std::path::PathBuf>,
}
impl Panel {
    pub(super) fn reload<'a>(&mut self, repo: impl FnOnce() -> Option<&'a Repository>) {
        self.preview = Preview::Off;
        if self.proposal.is_some() {
            self.reconcile_proposal(repo());
        }
    }
    fn state(&self) -> State {
        if self.error.is_some() {
            State::Failed
        } else if !self.receipts.is_empty() {
            State::Done
        } else {
            State::Idle
        }
    }
}

#[derive(Clone)]
enum Action {
    Approve(String),
    Epic(String, BTreeSet<String>),
    Keep(String),
    Mark(String),
    All(BTreeSet<String>),
    Remove(String),
    Park(String),
    UndoRequest(docket_core::owner_request::Request),
    Undo(u64),
}

impl Shell {
    pub(super) fn go_count(&self, index: usize) -> usize {
        self.model
            .as_ref()
            .and_then(|m| m.repos.get(index)?.readable())
            .map_or(0, |repo| {
                repo.waiting_go(self.live.as_ref())
                    .len()
                    .saturating_add(repo.new_tickets().len())
            })
    }

    fn routed_go(
        &mut self,
        far: Option<&crate::machines::Work>,
        action: &Action,
        cx: &mut Context<Self>,
    ) {
        use docket_core::remote::Args;
        if let Some(target) = far {
            let (op, args) = match action {
                Action::Mark(_) | Action::Approve(_) => ("mark_go", Args::Empty {}),
                Action::All(ids) | Action::Epic(_, ids) => (
                    "batch_go",
                    Args::Batch {
                        scope: if matches!(action, Action::All(_)) {
                            "ready"
                        } else {
                            "epic"
                        }
                        .into(),
                        ids: ids.iter().cloned().collect(),
                    },
                ),
                Action::Remove(_) => ("clear_go", Args::Empty {}),
                Action::Park(_) => ("park_ticket", Args::Empty {}),
                Action::Keep(_) | Action::UndoRequest(_) | Action::Undo(_) => return,
            };
            target.send(self, op, args, cx);
        } else if self.machines.selected.is_none() {
            self.go_action(action, cx);
        }
    }
    fn go_action(&mut self, action: &Action, cx: &mut Context<Self>) {
        if matches!(action, Action::Undo(_))
            && self.desk.layout.reading()
            && self.go.reader_feedback.is_some()
        {
            if let Some(index) = self.ticket_index() {
                let feedback = self.go.reader_feedback.clone();
                self.go_action_at(index, action, cx);
                if self.go.error.is_some() {
                    self.go.reader_feedback = feedback;
                }
            }
        } else if let Some(index) = self.decision_index() {
            self.go_action_at(index, action, cx);
        }
    }

    fn go_action_at(&mut self, index: usize, action: &Action, cx: &mut Context<Self>) {
        use docket_core::question::delivery::Wake;
        let Some(root) = self
            .model
            .as_ref()
            .and_then(|m| m.repos.get(index))
            .map(|r| r.root.clone())
        else {
            return;
        };
        let saved = if let Action::Undo(key) = action {
            let Some(saved) = self
                .go
                .receipts
                .iter()
                .find(|r| r.key == *key && r.root == root)
            else {
                return;
            };
            Some(&saved.receipt)
        } else {
            None
        };
        self.go.reader_feedback = None;
        let notice = match (action, saved) {
            (Action::Remove(id), _) => Some(Wake::RemovedGo(id.clone())),
            (
                Action::UndoRequest(docket_core::owner_request::Request { id, .. })
                | Action::Park(id),
                _,
            ) => Some(Wake::Triage(id.clone(), Some(docket_core::Triage::Park))),
            (Action::Undo(_), Some(Receipt::Withdrawn(id, _, _))) => {
                Some(Wake::Triage(id.clone(), None))
            }
            _ => None,
        };
        let state = match action {
            Action::Remove(id) | Action::Park(id) => self
                .model
                .as_ref()
                .and_then(|m| m.repos.get(index)?.readable()?.get(id))
                .map_or(State::Locked, |ticket| self.withdrawal_state(ticket)),
            Action::UndoRequest(_)
            | Action::Approve(_)
            | Action::Epic(..)
            | Action::Keep(_)
            | Action::Mark(..)
            | Action::All(_)
            | Action::Undo(_) => self.go.state(),
        };
        let Ok(start) = step(state, Event::Start) else {
            return;
        };
        if !start.effects.contains(&Effect::Persist) {
            return;
        }
        self.go.backlog_root = None;
        self.go.preview = Preview::Off;
        let result = self.persist_go(index, action);
        if matches!(result, Ok(Some(_))) {
            self.score_after_go(index);
        }
        let event = match &result {
            Ok(Some(_)) => Event::Saved,
            Ok(None) => Event::Cleared,
            Err(_) => Event::Error,
        };
        let Ok(end) = step(start.to, event) else {
            return;
        };
        self.go.error = None;
        for effect in end.effects {
            match effect {
                Effect::Explain => self.go.error = result.as_ref().err().cloned(),
                Effect::Offer | Effect::Release => {
                    if let Some(wake) = notice
                        && let Some(model) = &self.model
                        && let Some(checkout) = model.repos.get(index)
                    {
                        Self::wake(&checkout.root, model.coordinator(&checkout.root), wake, cx);
                    }
                    if index == self.repo {
                        self.go.reconcile_proposal(
                            self.model
                                .as_ref()
                                .and_then(|m| m.repos.get(index)?.readable()),
                        );
                    }
                    self.last_batch = Some(Instant::now());
                    if let Ok(Some(receipt)) = result {
                        self.go.remember(root, receipt);
                    }
                    self.graph.invalidate();
                    self.refresh_drawer();
                    break;
                }
                Effect::Persist => {}
            }
        }
        cx.notify();
    }
    fn undo_request(
        repo: &mut Repository,
        request: &docket_core::owner_request::Request,
        live: Option<&BTreeSet<String>>,
    ) -> Result<(), String> {
        if repo
            .get(&request.id)
            .and_then(docket_core::Ticket::owner_request)
            != Some(request)
        {
            return Err("Approval changed. Review the ticket.".into());
        }
        repo.withdraw_approval(&request.id, true, live, Role::Owner)
            .map_err(|e| approval_error(&e))?;
        Ok(())
    }

    fn score_after_go(&self, index: usize) {
        if let Some(checkout) = self.model.as_ref().and_then(|m| m.repos.get(index)) {
            crate::jev::after_go(&checkout.root);
        }
    }

    fn persist_go(&mut self, index: usize, action: &Action) -> Result<Option<Receipt>, String> {
        let checkout = self
            .model
            .as_mut()
            .and_then(|m| m.repos.get_mut(index))
            .ok_or("Repository unavailable.")?;
        let Health::Readable(repo) = &mut checkout.health else {
            return Err("Repository unavailable.".into());
        };
        Repository::discover(&repo.root).map_err(|e| cause(&e))?;
        let owner = Some(Role::Owner);
        let failed = |e| format!("Not saved. {}. Try again.", approval_error(&e));
        let saved = self
            .go
            .receipts
            .iter()
            .find(|r| matches!(action,Action::Undo(key) if r.key==*key && r.root==repo.root));
        let state = if saved.is_some() {
            batch::State::Offered
        } else {
            batch::State::Idle
        };
        let event = if matches!(action, Action::Undo(_)) {
            batch::Event::Undo
        } else {
            batch::Event::Mark
        };
        let change = batch::step(state, event).map_err(|_expired| "Undo expired.")?;
        for effect in change.effects {
            match effect {
                batch::Effect::Clear => {
                    saved
                        .ok_or("Undo expired.")?
                        .receipt
                        .undo(repo, self.live.as_ref())
                        .map_err(failed)?;
                }
                batch::Effect::Write => {
                    let ids = match action {
                        Action::UndoRequest(request) => {
                            Self::undo_request(repo, request, self.live.as_ref())?;
                            self.go.undone_request = Some((repo.root.clone(), request.clone()));
                            return Ok(None);
                        }
                        Action::Remove(id) | Action::Park(id) => {
                            let park = matches!(action, Action::Park(_));
                            let saved = repo
                                .withdraw_approval(id, park, self.live.as_ref(), Role::Owner)
                                .map_err(failed)?;
                            let message = if let Some(source) = repo.go_source(id) {
                                format!(
                                    "Removed your Go. Still approved through epic {}.",
                                    source.id
                                )
                            } else if !park {
                                format!("Removed Go and moved {id} to Backlog.")
                            } else {
                                format!("Moved {id} to Backlog and removed Go.")
                            };
                            return Ok(Some(Receipt::Withdrawn(
                                id.clone(),
                                message,
                                Box::new(saved),
                            )));
                        }
                        Action::Epic(id, children) => {
                            return repo
                                .approve_new_epic(id, children, owner)
                                .map(|saved| Some(Receipt::Approved(id.clone(), saved)))
                                .map_err(failed);
                        }
                        Action::Approve(id) => {
                            return Receipt::approve(repo, id).map(Some).map_err(failed);
                        }
                        Action::Keep(id) => {
                            return repo
                                .keep_backlog(id, owner)
                                .map(|saved| Some(Receipt::Kept(id.clone(), saved)))
                                .map_err(failed);
                        }
                        Action::Mark(id) => &BTreeSet::from([id.clone()]),
                        Action::All(ids) => ids,
                        Action::Undo(_) => {
                            return Err("Select a ticket first.".into());
                        }
                    };
                    return repo
                        .mark_waiting(ids, self.live.as_ref(), owner)
                        .map(|saved| Some(Receipt::Batch(saved)))
                        .map_err(failed);
                }
                batch::Effect::Forget => {
                    if let Action::Undo(key) = action {
                        self.go.receipts.retain(|r| r.key != *key);
                    }
                    return Ok(None);
                }
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_completed_write_offers_undo() {
        for row in TABLE {
            for &from in row.from {
                let change = step(from, row.event);
                assert_eq!(
                    change.is_ok(),
                    from != State::Locked
                        && (from == State::Writing) != (row.event == Event::Start)
                );
                assert_eq!(
                    change.is_ok_and(|s| s.effects.contains(&Effect::Offer)),
                    from == State::Writing && row.event == Event::Saved
                );
            }
        }
    }
}
