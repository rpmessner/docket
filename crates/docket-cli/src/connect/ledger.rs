use super::{
    actions, delivery_id, refusal,
    run::{self, Effect, Event, State},
};
use docket_core::{
    Repository, foreman::LEDGER_FILE, question::delivery::ForemanOfferProblem, slots::reading::Live,
};
use docket_wire::connect::{
    DeliveryRefusalReason, FinishOutcome, FromDocket, FromForeman, OpenRun, RefusalCode, Request,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Default, Serialize, Deserialize)]
struct Records {
    runs: BTreeMap<String, Run>,
    received: BTreeMap<String, Receipt>,
    outbox: Vec<FromDocket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hello_refusal: Option<DeliveryRefusal>,
}

pub(crate) struct Ledger {
    file: PathBuf,
    records: Records,
    /// The last forge read of each merge ask still waiting, by run and ask.
    merge_reads: BTreeMap<(String, String), MergeRead>,
}

struct MergeRead {
    at: Instant,
    seen: actions::Local,
}

impl MergeRead {
    /// Read again when docket itself saw something change, such as the owner's
    /// Approve. Otherwise only catch up with changes made on GitHub.
    fn due(&self, now: actions::Local) -> bool {
        const CATCH_UP: Duration = Duration::from_secs(300);
        const APPROVED: Duration = Duration::from_secs(60);
        self.seen != now || self.at.elapsed() >= if now.approved { APPROVED } else { CATCH_UP }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Run {
    pub(super) id: String,
    pub(super) ticket: String,
    pub(super) project: String,
    pub(super) root: PathBuf,
    pub(super) grant: usize,
    #[serde(with = "run::StateName")]
    state: State,
    stage: Vec<String>,
    note: String,
    waiting: Option<String>,
    asks: BTreeMap<String, Filed>,
    finished: Option<Finished>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    refusals: Vec<DeliveryRefusal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Finished {
    outcome: FinishOutcome,
    at: Timestamp,
    summary: String,
    commit: Option<String>,
    #[serde(default)]
    owner_stopped: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ended_by: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct RunView {
    pub(crate) run: String,
    #[serde(with = "run::StateName")]
    pub(crate) state: State,
    pub(crate) stage: Vec<String>,
    pub(crate) note: String,
    pub(crate) connected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    refusal: Option<DeliveryRefusal>,
}

impl RunView {
    pub(crate) const fn is_open(&self) -> bool {
        self.state.open().is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeliveryRefusal {
    id: Option<String>,
    reason: DeliveryRefusalReason,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) enum Filed {
    Question(String),
    Records,
    Merge {
        pull: String,
        commit: String,
        approved: bool,
    },
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    frame: FromForeman,
    reply: FromDocket,
}

pub(super) struct Refused {
    pub(super) code: RefusalCode,
    pub(super) message: String,
}

impl Refused {
    pub(super) fn new(code: RefusalCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl Ledger {
    pub(crate) fn read() -> io::Result<Self> {
        Self::read_in(&docket_platform::data_dir()?)
    }

    pub(crate) fn read_in(data: &Path) -> io::Result<Self> {
        let file = data.join(LEDGER_FILE);
        let records = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Records::default(),
            Err(error) => return Err(error),
        };
        Ok(Self {
            file,
            records,
            merge_reads: BTreeMap::new(),
        })
    }

    fn save(&self) -> io::Result<()> {
        let bytes = serde_json::to_vec(&self.records)?;
        let dir = self.file.parent().ok_or(io::ErrorKind::InvalidInput)?;
        docket_platform::write_private_atomic(dir, &self.file, &bytes)
    }

    pub(super) fn end_disconnected(
        &mut self,
        main: &Path,
        ticket: &str,
        by: &str,
        reason: &str,
    ) -> io::Result<String> {
        let mut matches = self.records.runs.values_mut().filter(|run| {
            run.ticket == ticket
                && run.state.open().is_some()
                && Repository::main_checkout(&run.root).is_ok_and(|root| root == main)
        });
        let run = matches.next().ok_or_else(|| {
            io::Error::other(format!(
                "No open Foreman run for {ticket} in this checkout."
            ))
        })?;
        if matches.next().is_some() {
            return Err(io::Error::other(format!(
                "More than one open Foreman run for {ticket}."
            )));
        }
        let step = run::step(run.state, Event::EndDisconnected)
            .map_err(|_out_of_date| io::Error::other("The Foreman run is no longer open."))?;
        run.state = step.to;
        run.waiting = None;
        run.finished = Some(Finished {
            outcome: FinishOutcome::Stopped,
            at: Timestamp::now(),
            summary: reason.to_owned(),
            commit: None,
            owner_stopped: false,
            ended_by: Some(by.to_owned()),
        });
        let id = run.id.clone();
        self.drop_pending(&id);
        self.save()?;
        Ok(id)
    }

    pub(crate) fn active(&self) -> impl Iterator<Item = (&str, &str)> {
        self.records
            .runs
            .values()
            .filter(|run| run.state.open().is_some())
            .map(|run| (run.ticket.as_str(), run.project.as_str()))
    }

    pub(crate) fn consumed(&self) -> BTreeMap<String, usize> {
        let mut grants = BTreeMap::<String, usize>::new();
        for run in self.records.runs.values() {
            let grant = grants.entry(run.ticket.clone()).or_default();
            *grant = (*grant).max(run.grant);
        }
        grants
    }

    pub(super) fn view(&self, repo: &Repository, ticket: &str) -> Option<RunView> {
        let mut matching = self
            .records
            .runs
            .values()
            .filter(|run| run.ticket == ticket)
            .peekable();
        matching.peek()?;
        let Ok(main) = Repository::main_checkout(&repo.root) else {
            return None;
        };
        let run = matching
            .filter(|run| Repository::main_checkout(&run.root).is_ok_and(|root| root == main))
            .max_by_key(|run| {
                (
                    run.state.open().is_some(),
                    run.finished.as_ref().map(|finish| finish.at),
                )
            })?;
        let refusal = if run.state.open().is_some() {
            self.records
                .hello_refusal
                .as_ref()
                .or_else(|| run.refusals.last())
        } else {
            Some(run.refusals.last()?)
        };
        Some(RunView {
            run: run.id.clone(),
            state: run.state,
            stage: run.stage.clone(),
            note: run.note.clone(),
            connected: false,
            refusal: refusal.cloned(),
        })
    }

    pub(crate) fn resumable(&self) -> impl Iterator<Item = &str> {
        self.records.runs.values().filter_map(|run| {
            run.finished
                .as_ref()
                .filter(|finish| finish.owner_stopped)?;
            Some(run.ticket.as_str())
        })
    }

    pub(crate) fn manual_handoffs(&self) -> BTreeMap<&str, Timestamp> {
        let mut ended = BTreeMap::<&str, Timestamp>::new();
        for run in self.records.runs.values() {
            if let Some(finish) = &run.finished
                && finish.ended_by.is_some()
            {
                let at = ended.entry(&run.ticket).or_insert(finish.at);
                *at = (*at).max(finish.at);
            }
        }
        ended
    }

    pub(crate) fn stopped_since(&self, ticket: &str) -> Option<Timestamp> {
        self.records
            .runs
            .values()
            .filter(|run| run.ticket == ticket)
            .filter_map(|run| {
                let last = run.finished.as_ref()?;
                (last.ended_by.is_none()
                    && (last.outcome == FinishOutcome::Failed
                        || last.outcome == FinishOutcome::Stopped && !last.owner_stopped))
                    .then_some(last.at)
            })
            .max()
    }

    pub(super) fn open_runs(&self) -> Vec<OpenRun> {
        self.records
            .runs
            .values()
            .filter_map(|run| {
                Some(OpenRun {
                    run: run.id.clone(),
                    ticket: run.ticket.clone(),
                    state: run.state.open()?,
                })
            })
            .collect()
    }

    pub(super) fn notify_disconnect(&self) {
        for run in self
            .records
            .runs
            .values()
            .filter(|run| run.state.open().is_some() && run.stage.is_empty())
        {
            actions::notify_offer(run, ForemanOfferProblem::Disconnected);
        }
    }

    pub(super) fn pending(&self) -> &[FromDocket] {
        &self.records.outbox
    }

    pub(super) fn retry_on_reconnect(&self, message: &FromDocket) -> bool {
        let FromDocket::Answer { id, run, .. } = message else {
            return false;
        };
        self.records.runs.get(run).is_some_and(|run| {
            run.refusals
                .iter()
                .any(|refused| refused.id.as_ref() == Some(id))
        })
    }

    pub(super) fn begin_connection(&mut self) -> io::Result<()> {
        if self.records.hello_refusal.take().is_some() {
            self.save()?;
        }
        Ok(())
    }

    pub(super) fn refuse_hello(&mut self, reason: DeliveryRefusalReason) -> io::Result<()> {
        self.records.hello_refusal = Some(DeliveryRefusal { id: None, reason });
        self.save()
    }

    pub(super) fn refuse_delivery(
        &mut self,
        id: &str,
        reason: DeliveryRefusalReason,
    ) -> io::Result<()> {
        let Some(index) = self
            .records
            .outbox
            .iter()
            .position(|frame| delivery_id(frame) == Some(id))
        else {
            return Ok(());
        };
        let (run_id, event) = match self.records.outbox.get(index) {
            Some(FromDocket::Start { run, .. }) => (run, Event::RefuseStart),
            Some(FromDocket::Answer { run, .. }) => (run, Event::RefuseAnswer),
            Some(FromDocket::Stop { run, .. }) => (run, Event::RefuseStop),
            Some(
                FromDocket::Hello { .. } | FromDocket::Ack { .. } | FromDocket::Refusal { .. },
            )
            | None => return Ok(()),
        };
        let Some(run) = self.records.runs.get_mut(run_id) else {
            return Ok(());
        };
        let Ok(step) = run::step(run.state, event) else {
            return Ok(());
        };
        let declined = step.effects.contains(&Effect::Settle);
        if declined {
            actions::board_failure(
                run,
                "Foreman refused the launch. Check the connection before retrying.",
            )
            .map_err(io::Error::other)?;
            run.finished = Some(Finished {
                outcome: FinishOutcome::Failed,
                at: Timestamp::now(),
                summary: format!("Foreman refused the start frame: {reason:?}."),
                commit: None,
                owner_stopped: false,
                ended_by: None,
            });
        }
        run.state = step.to;
        run.refusals
            .retain(|refused| refused.id.as_deref() != Some(id));
        run.refusals.push(DeliveryRefusal {
            id: Some(id.to_owned()),
            reason,
        });
        let declined = declined.then(|| run_id.clone());
        if step.effects.contains(&Effect::DropDelivery) {
            self.records.outbox.remove(index);
        }
        self.save()?;
        if let Some(run) = declined.and_then(|id| self.records.runs.get(&id)) {
            actions::notify_offer(run, ForemanOfferProblem::Refused);
        }
        Ok(())
    }

    pub(super) fn receive(&mut self, frame: FromForeman) -> io::Result<Vec<FromDocket>> {
        let (id, run_id) = match &frame {
            FromForeman::Hello { .. } => {
                return Ok(vec![refusal(
                    None,
                    RefusalCode::OutOfDate,
                    "Already connected.",
                )]);
            }
            FromForeman::Ack { id } => {
                self.ack(id)?;
                return Ok(Vec::new());
            }
            FromForeman::Refusal { .. } => return Ok(Vec::new()),
            FromForeman::Progress { id, run, .. }
            | FromForeman::Ask { id, run, .. }
            | FromForeman::Finish { id, run, .. } => (id, run),
        };
        if id.is_empty() {
            return Ok(vec![refusal(
                Some(id.clone()),
                RefusalCode::Invalid,
                "A message ID cannot be empty.",
            )]);
        }
        if let Some(receipt) = self.records.received.get(id) {
            return Ok(vec![if receipt.frame == frame {
                receipt.reply.clone()
            } else {
                refusal(
                    Some(id.clone()),
                    RefusalCode::Invalid,
                    "This message ID already names a different frame.",
                )
            }]);
        }
        let was_offered = self
            .records
            .runs
            .get(run_id)
            .is_some_and(|run| run.state == State::Offered);
        let applied = self
            .records
            .runs
            .get_mut(run_id)
            .ok_or_else(|| Refused::new(RefusalCode::UnknownRun, "No such run."))
            .and_then(|run| run.apply(&frame));
        let (reply, answer) = match applied {
            Ok(answer) => (FromDocket::Ack { id: id.clone() }, answer),
            Err(error) => {
                let reply = refusal(Some(id.clone()), error.code, error.message);
                if error.code == RefusalCode::Unavailable {
                    return Ok(vec![reply]);
                }
                (reply, None)
            }
        };
        let declined = was_offered
            && self
                .records
                .runs
                .get(run_id)
                .is_some_and(|run| run.state == State::Finished);
        let declined = declined.then(|| run_id.clone());
        if let Some(run) = self.records.runs.get(run_id)
            && run.state == State::Finished
        {
            self.drop_pending(run_id);
        }
        self.records.received.insert(
            id.clone(),
            Receipt {
                frame,
                reply: reply.clone(),
            },
        );
        let mut send = vec![reply];
        if let Some(answer) = answer {
            self.records.outbox.push(answer.clone());
            send.push(answer);
        }
        self.save()?;
        if let Some(run) = declined.and_then(|id| self.records.runs.get(&id)) {
            actions::notify_offer(run, ForemanOfferProblem::Refused);
        }
        Ok(send)
    }

    fn drop_pending(&mut self, run_id: &str) {
        self.records.outbox.retain(|message| {
            !matches!(message,
                FromDocket::Start { run, .. } | FromDocket::Answer { run, .. } | FromDocket::Stop { run, .. }
                    if run == run_id)
        });
    }

    fn ack(&mut self, id: &str) -> io::Result<()> {
        let Some(index) = self
            .records
            .outbox
            .iter()
            .position(|frame| delivery_id(frame) == Some(id))
        else {
            return Ok(());
        };
        if let Some(FromDocket::Answer { run, ask, .. }) = self.records.outbox.get(index)
            && let Some(run) = self.records.runs.get_mut(run)
            && run.waiting.as_ref() == Some(ask)
            && let Ok(step) = run::step(run.state, Event::AnswerDelivered)
        {
            if let Some(Filed::Question(id)) = run.asks.get(ask) {
                actions::board_answer(run, id).map_err(io::Error::other)?;
            }
            if step.effects.contains(&Effect::ClearAsk) {
                run.waiting = None;
            }
            run.state = step.to;
        }
        self.records.outbox.remove(index);
        self.save()
    }

    pub(super) fn poll(&mut self, refresh: bool) -> io::Result<Vec<FromDocket>> {
        self.owner_events(refresh)?;
        if refresh {
            actions::schedule(self)
        } else {
            Ok(Vec::new())
        }
    }

    fn owner_events(&mut self, refresh: bool) -> io::Result<()> {
        let mut changed = false;
        for run in self
            .records
            .runs
            .values_mut()
            .filter(|run| run.state.open().is_some())
        {
            if let Some(reason) = actions::stop_reason(run)
                && let Ok(step) = run::step(run.state, Event::Stop)
            {
                run.state = step.to;
                if step.effects.contains(&Effect::SendStop) {
                    self.records.outbox.retain(|message| {
                        !matches!(message,
                        FromDocket::Answer { run: id, .. } if *id == run.id)
                    });
                    self.records.outbox.push(FromDocket::Stop {
                        id: format!("{}/stop", run.id),
                        run: run.id.clone(),
                        reason,
                    });
                }
                changed = true;
            }
            let Some(ask) = run.waiting.clone().filter(|_| run.state == State::Waiting) else {
                continue;
            };
            let id = format!("{}/answer/{ask}", run.id);
            if self.records.outbox.iter().any(|message| {
                matches!(message,
                FromDocket::Answer { id: pending, .. } if *pending == id)
            }) {
                continue;
            }
            let Some(filed) = run.asks.get(&ask) else {
                continue;
            };
            let mut read_forge = false;
            if refresh && let Filed::Merge { pull, commit, .. } = filed {
                let key = (run.id.clone(), ask.clone());
                let seen = actions::local(run, pull, commit);
                read_forge = self.merge_reads.get(&key).is_none_or(|last| last.due(seen));
                if read_forge {
                    let at = Instant::now();
                    self.merge_reads.insert(key, MergeRead { at, seen });
                }
            }
            if let Some(answer) = actions::answer(run, filed, read_forge) {
                if answer.covers_pin()
                    && let Some(Filed::Merge { approved, .. }) = run.asks.get_mut(&ask)
                {
                    *approved = true;
                }
                self.records.outbox.push(run.answer(&ask, answer));
                changed = true;
            }
        }
        if changed {
            self.save()?;
        }
        Ok(())
    }

    /// Called under the same machine lock as legacy slot redemption, after
    /// the rank and its collision evidence have been saved.
    pub(super) fn offer(
        &mut self,
        repo: &Repository,
        grant: &Live,
        diagnostics: &mut Vec<FromDocket>,
    ) -> io::Result<bool> {
        if grant.job == docket_core::slots::JobKind::Resume
            && !self.resumable().any(|ticket| ticket == grant.ticket)
        {
            diagnostics.push(refusal(
                None,
                RefusalCode::NotAllowed,
                format!(
                    "{}: this resume belongs to the legacy build, not Foreman.",
                    grant.ticket
                ),
            ));
            return Ok(false);
        }
        let Some(ticket) = repo.get(&grant.ticket) else {
            return Ok(false);
        };
        if self.active().any(|(id, _)| id == grant.ticket) {
            return Ok(false);
        }
        let (checkout, base_commit) = match actions::checkout(repo, grant) {
            Ok(pin) => pin,
            Err(error) => {
                diagnostics.push(refusal(
                    None,
                    RefusalCode::Unavailable,
                    format!(
                        "{}: cannot pin the checkout's work branch: {error}",
                        grant.ticket
                    ),
                ));
                return Ok(false);
            }
        };
        let mut random = [0; 16];
        getrandom::fill(&mut random).map_err(io::Error::other)?;
        let random = u128::from_ne_bytes(random);
        let id = format!("run-{random:032x}");
        self.records.outbox.push(FromDocket::Start {
            id: format!("{id}/start"),
            run: id.clone(),
            ticket: ticket.id.clone(),
            title: ticket.title.clone(),
            body: ticket.body.clone(),
            project: grant.project.clone(),
            checkout,
            base_commit,
        });
        self.records.runs.insert(
            id.clone(),
            Run {
                id,
                ticket: ticket.id.clone(),
                project: grant.project.clone(),
                root: repo.root.clone(),
                grant: grant.id,
                state: State::Offered,
                stage: Vec::new(),
                note: String::new(),
                waiting: None,
                asks: BTreeMap::new(),
                finished: None,
                refusals: Vec::new(),
            },
        );
        self.save()?;
        Ok(true)
    }
}

impl Run {
    pub(super) fn has_started(&self) -> bool {
        !self.stage.is_empty()
    }

    fn apply(&mut self, frame: &FromForeman) -> Result<Option<FromDocket>, Refused> {
        let event = match frame {
            FromForeman::Progress { .. } => Event::Progress,
            FromForeman::Ask { .. } => Event::Ask,
            FromForeman::Finish {
                outcome: FinishOutcome::Stopped | FinishOutcome::Failed,
                ..
            } => Event::Abort,
            FromForeman::Finish {
                outcome: FinishOutcome::Done | FinishOutcome::Merged,
                ..
            } => Event::Finish,
            FromForeman::Hello { .. } | FromForeman::Ack { .. } | FromForeman::Refusal { .. } => {
                return Err(Refused::new(RefusalCode::Invalid, "Not a run message."));
            }
        };
        let step = run::step(self.state, event).map_err(|_out_of_date| {
            Refused::new(
                RefusalCode::OutOfDate,
                "That message cannot be applied in this run state.",
            )
        })?;
        if let FromForeman::Progress { stage, .. } = frame {
            valid_stage(stage)?;
        }
        let mut answer = None;
        for effect in step.effects {
            match (effect, frame) {
                (Effect::Claim, FromForeman::Progress { .. }) => actions::claim(self)?,
                (Effect::RecordStage, FromForeman::Progress { stage, note, .. }) => {
                    self.stage.clone_from(stage);
                    self.note.clone_from(note);
                }
                (Effect::FileAsk, FromForeman::Ask { ask, request, .. }) => {
                    answer = self.file_ask(ask, request)?;
                }
                (
                    Effect::Settle,
                    FromForeman::Finish {
                        outcome,
                        summary,
                        commit,
                        after_merge,
                        ..
                    },
                ) => {
                    actions::finish(
                        self,
                        *outcome,
                        summary,
                        commit.as_deref(),
                        after_merge,
                        self.asks.values(),
                    )?;
                    self.finished = Some(Finished {
                        outcome: *outcome,
                        at: Timestamp::now(),
                        summary: summary.clone(),
                        commit: commit.clone(),
                        owner_stopped: self.state == State::Stopping,
                        ended_by: None,
                    });
                    self.waiting = None;
                }
                _ => return Err(Refused::new(RefusalCode::Invalid, "Unexpected run effect.")),
            }
        }
        self.state = step.to;
        Ok(answer)
    }

    fn file_ask(&mut self, ask: &str, request: &Request) -> Result<Option<FromDocket>, Refused> {
        if ask.is_empty() || self.asks.contains_key(ask) {
            return Err(Refused::new(
                RefusalCode::Invalid,
                "Use a new nonempty ask ID.",
            ));
        }
        let (filed, answer) = actions::file(self, ask, request)?;
        self.asks.insert(ask.to_owned(), filed);
        self.waiting = Some(ask.to_owned());
        Ok(answer.map(|answer| self.answer(ask, answer)))
    }

    fn answer(&self, ask: &str, answer: actions::Answer) -> FromDocket {
        FromDocket::Answer {
            id: format!("{}/answer/{ask}", self.id),
            run: self.id.clone(),
            ask: ask.to_owned(),
            outcome: answer.outcome,
            text: answer.text,
            option: answer.option,
            commit: answer.commit,
        }
    }
}

fn valid_stage(stage: &[String]) -> Result<(), Refused> {
    if stage.is_empty() || stage.iter().any(|part| part.trim().is_empty()) {
        return Err(Refused::new(
            RefusalCode::Invalid,
            "A stage needs a nonempty path.",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{MergeRead, actions::Local};
    use docket_core::column::Column;
    use std::time::{Duration, Instant};

    #[test]
    fn a_waiting_merge_is_read_again_only_for_a_change_or_a_slow_catch_up() {
        let waiting = Local {
            approved: false,
            column: Some(Column::Blocked),
        };
        let approved = Local {
            approved: true,
            ..waiting
        };
        let merged = Local {
            column: Some(Column::Review),
            ..waiting
        };
        let read = |seconds, seen| MergeRead {
            at: Instant::now()
                .checked_sub(Duration::from_secs(seconds))
                .expect("earlier"),
            seen,
        };
        assert!(!read(200, waiting).due(waiting));
        assert!(read(300, waiting).due(waiting));
        assert!(read(1, waiting).due(approved));
        assert!(read(1, waiting).due(merged));
        // A failed read after Approve is retried, but not every round.
        assert!(!read(30, approved).due(approved));
        assert!(read(60, approved).due(approved));
    }
}
