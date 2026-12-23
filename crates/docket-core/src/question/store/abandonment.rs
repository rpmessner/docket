//! Older Docket versions read only the `.md` question beside this sidecar.
use super::{Questions, valid_question_id};
use crate::doc::{BuildIdentity, read_loop_in};
use crate::question::{Action, Asker, Draft, Entry, Kind, Question};
use crate::repository::{Records, Repository, RepositoryError, invalid, io, read_record};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

const VERSION: u8 = 1;
const TITLE: &str = "Abandon this build?";

docket_fsm::machine! {
    states { Pending, Stale, Handled }
    events { BuildReplaced, RecordOutcome }
    effects { SaveOutcome }
    refusals { AlreadyHandled }
    transitions {
        Pending | Stale + BuildReplaced => Stale;
        Handled + BuildReplaced => Handled;
        Pending | Stale + RecordOutcome => Handled / [SaveOutcome];
    }
    refuse { Handled + RecordOutcome => AlreadyHandled; }
}

#[derive(Serialize)]
#[serde(remote = "State", rename_all = "snake_case")]
enum WireState {
    Pending,
    Stale,
    Handled,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum InstructionKind {
    Abandon,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    version: u8,
    kind: InstructionKind,
    ticket: String,
    created: String,
    build: BuildIdentity,
    reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    outcome: Option<Outcome>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Outcome {
    acceptance: String,
    detail: String,
}

#[derive(Debug, Serialize)]
pub struct Abandonment {
    id: String,
    kind: InstructionKind,
    ticket: String,
    build: BuildIdentity,
    reason: String,
    acceptance: String,
    #[serde(with = "WireState")]
    state: State,
}

fn ask(ticket: &str, build: &BuildIdentity, reason: &str) -> String {
    let brief = Path::new(&build.brief)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&build.brief);
    format!(
        "Accept to authorize retiring the build for {ticket} (brief {brief}, terminal {}). Writing a reply does not authorize retirement.\n\nReason: {reason}",
        build.terminal
    )
}

fn build(root: &Path, ticket: &str) -> Result<Option<BuildIdentity>, RepositoryError> {
    let record = match read_loop_in(root, ticket) {
        Ok(record) => record,
        Err(RepositoryError::Io { source, .. }) if source.kind() == ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(err) => return Err(err),
    };
    let Some(build) = record.abandonment_build(root, ticket) else {
        return Ok(None);
    };
    let brief = Path::new(&build.brief);
    match brief.symlink_metadata() {
        Ok(meta) if meta.is_file() => Ok(Some(build)),
        Ok(_) => Err(invalid(brief, "expected a regular build brief")),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(io(brief, err)),
    }
}

fn is_accept(entry: &Entry) -> bool {
    entry.action == Action::Accept && entry.head.is_none()
}

fn acceptance(question: &Question) -> Option<String> {
    let h = &question.header;
    let entry = question.history.last()?;
    (h.status.accepted(h.kind, h.answer.as_ref()) && is_accept(entry))
        .then(|| format!("{}#{}", entry.at, question.history.len()))
}

fn had_acceptance(question: &Question, token: &str) -> bool {
    let Some((at, count)) = token.rsplit_once('#') else {
        return false;
    };
    let Ok(count) = count.parse::<usize>() else {
        return false;
    };
    count
        .checked_sub(1)
        .and_then(|i| question.history.get(i))
        .is_some_and(|entry| entry.at == at && is_accept(entry))
}

impl Record {
    fn row(self, id: String, acceptance: String, state: State) -> Abandonment {
        Abandonment {
            id,
            kind: self.kind,
            ticket: self.ticket,
            build: self.build,
            reason: self.reason,
            acceptance,
            state,
        }
    }

    fn replay(&self) -> Result<State, Refused> {
        self.outcome.as_ref().map_or(Ok(State::Pending), |_| {
            step(State::Pending, Event::RecordOutcome).map(|next| next.to)
        })
    }
}

impl Questions {
    /// File a normal confirmation card and bind it to the current build in the protected store.
    /// # Errors
    /// Refuses a missing build, duplicate active question, blank reason, or failed publication.
    pub fn ask_abandonment(
        &self,
        ticket: &str,
        reason: &str,
        asked_by: Option<Asker>,
    ) -> Result<Question, RepositoryError> {
        if reason.trim().is_empty() {
            return Err(invalid(&self.root, "abandonment reason cannot be blank"));
        }
        Repository::with_write_lock(&self.root, || {
            let build = build(&self.root, ticket)?
                .ok_or_else(|| invalid(&self.root, format!("no build recorded for {ticket}")))?;
            self.check_unasked(ticket, &build)?;
            let q = self.prepare_draft(
                Draft {
                    ticket: Some(ticket.into()),
                    pull: None,
                    title: TITLE.into(),
                    kind: Kind::Confirm,
                    options: Vec::new(),
                    recommendation: None,
                    asked_by,
                    ask: ask(ticket, &build, reason),
                    evidence: vec![ticket.into()],
                },
                None,
                None,
            )?;
            let record = Record {
                version: VERSION,
                kind: InstructionKind::Abandon,
                ticket: ticket.into(),
                created: q.header.created.clone(),
                build,
                reason: reason.into(),
                outcome: None,
            };
            let source = Records::Questions.source(&self.root, &q.header.id)?;
            if source.try_exists().map_err(|err| io(&source, err))? {
                return Err(invalid(&source, "question already exists"));
            }
            self.save_abandonment(&q.header.id, &record, false)?;
            self.save(&q, None)?;
            Ok(q)
        })
    }

    /// Read accepted typed instructions. Open questions and written replies are not instructions.
    /// # Errors
    /// Refuses unreadable questions, sidecars, or current build records.
    pub fn abandonments(&self, ticket: Option<&str>) -> Result<Vec<Abandonment>, RepositoryError> {
        let mut rows = Vec::new();
        for q in self.list()? {
            if ticket.is_some_and(|id| q.header.ticket.as_deref() != Some(id)) {
                continue;
            }
            let Some(record) = self.abandonment_record(&q)? else {
                continue;
            };
            let state = record
                .replay()
                .map_err(|reason| self.outcome_error(reason))?;
            if let Some(outcome) = &record.outcome {
                let token = outcome.acceptance.clone();
                rows.push(record.row(q.header.id, token, state));
            } else if let Some(token) = acceptance(&q) {
                let current = build(&self.root, &record.ticket)?;
                let state = if current.as_ref() == Some(&record.build) {
                    state
                } else {
                    step(state, Event::BuildReplaced)
                        .map_err(|reason| self.outcome_error(reason))?
                        .to
                };
                rows.push(record.row(q.header.id, token, state));
            }
        }
        Ok(rows)
    }

    /// Record an outcome once after the runner verifies what happened.
    /// # Errors
    /// Refuses an absent, revoked or different acceptance, duplicate outcome, or failed write.
    pub fn record_abandonment_outcome(
        &self,
        id: &str,
        token: &str,
        detail: &str,
    ) -> Result<Abandonment, RepositoryError> {
        if detail.trim().is_empty() {
            return Err(invalid(&self.root, "outcome detail cannot be blank"));
        }
        Repository::with_write_lock(&self.root, || {
            let (q, _) = self.read(id)?;
            let mut record = self.abandonment_record(&q)?.ok_or_else(|| {
                invalid(&self.root, format!("{id} is not an abandonment question"))
            })?;
            let state = record
                .replay()
                .map_err(|reason| self.outcome_error(reason))?;
            let next =
                step(state, Event::RecordOutcome).map_err(|reason| self.outcome_error(reason))?;
            let current = acceptance(&q)
                .filter(|current| current == token)
                .ok_or_else(|| invalid(&self.root, "acceptance changed or was revoked"))?;
            if next.effects.contains(&Effect::SaveOutcome) {
                record.outcome = Some(Outcome {
                    acceptance: current.clone(),
                    detail: detail.into(),
                });
                self.save_abandonment(id, &record, true)?;
            }
            Ok(record.row(q.header.id, current, next.to))
        })
    }

    fn outcome_error(&self, reason: Refused) -> RepositoryError {
        match reason {
            Refused::AlreadyHandled => invalid(&self.root, "abandonment already handled"),
        }
    }

    pub(super) fn check_abandonment_accept(
        &self,
        question: &Question,
        from_card: bool,
    ) -> Result<(), RepositoryError> {
        if !from_card && self.abandonment_record(question)?.is_some() {
            return Err(invalid(
                &self.root,
                "accept abandonment from the displayed question card",
            ));
        }
        Ok(())
    }

    fn check_unasked(&self, ticket: &str, build: &BuildIdentity) -> Result<(), RepositoryError> {
        use crate::question::State as QuestionState;
        for q in self.list()? {
            if q.header.ticket.as_deref() == Some(ticket)
                && q.header.status != QuestionState::Withdrawn
                && (q.header.status != QuestionState::Answered || acceptance(&q).is_some())
                && self
                    .abandonment_record(&q)?
                    .is_some_and(|prior| &prior.build == build)
            {
                return Err(invalid(
                    &self.root,
                    format!(
                        "this build already has an abandonment question: {}",
                        q.header.id
                    ),
                ));
            }
        }
        Ok(())
    }

    fn abandonment_path(&self, id: &str) -> Result<PathBuf, RepositoryError> {
        if !valid_question_id(id) || !id.starts_with(&format!("{}-q-", self.prefix)) {
            return Err(invalid(&self.root, "invalid question id"));
        }
        Ok(self.directory()?.join(format!("{id}.abandonment.json")))
    }

    fn save_abandonment(
        &self,
        id: &str,
        record: &Record,
        replace: bool,
    ) -> Result<(), RepositoryError> {
        let path = self.abandonment_path(id)?;
        let dir = self.directory()?;
        fs::create_dir_all(&dir).map_err(|err| io(&dir, err))?;
        let text = serde_json::to_string(record).map_err(|err| invalid(&path, err.to_string()))?;
        Repository::publish(&path, &text, replace, "read-only abandonment", || Ok(()))
    }

    fn abandonment_record(&self, q: &Question) -> Result<Option<Record>, RepositoryError> {
        let path = self.abandonment_path(&q.header.id)?;
        let text = match read_record(&path) {
            Ok(text) => text,
            Err(RepositoryError::Io { source, .. }) if source.kind() == ErrorKind::NotFound => {
                return Ok(None);
            }
            Err(err) => return Err(err),
        };
        let record: Record =
            serde_json::from_str(&text).map_err(|err| invalid(&path, err.to_string()))?;
        let source = Records::Questions.source(&self.root, &q.header.id)?;
        if source != self.directory()?.join(format!("{}.md", q.header.id))
            || record.version != VERSION
            || q.header.kind != Kind::Confirm
            || q.header.ticket.as_deref() != Some(&record.ticket)
            || q.header.created != record.created
            || q.header.title != TITLE
            || q.ask != ask(&record.ticket, &record.build, &record.reason)
            || record.reason.trim().is_empty()
            || record.outcome.as_ref().is_some_and(|outcome| {
                outcome.detail.trim().is_empty() || !had_acceptance(q, &outcome.acceptance)
            })
        {
            return Err(invalid(
                &path,
                "abandonment does not match its confirmation card",
            ));
        }
        Ok(Some(record))
    }
}
