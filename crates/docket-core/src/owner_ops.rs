//! Local owner operations shared by owner-facing clients. The caller must already
//! be in the trusted owner context; these functions do not authenticate a human.
use crate::{
    RepositoryError,
    coordinator::{Config, Route},
    question::{Action, Asker, Question, Questions, State, delivery},
};
use crate::{
    Role,
    question::delivery::DeliveryError,
    steps::{self, OwnerStep, Steps},
};
use std::path::{Path, PathBuf};

pub mod notice_book;
pub mod pull;
pub mod pull_listing;
pub mod pull_notice;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy)]
pub enum StepOutcome<'a> {
    Done(Option<&'a str>),
    CannotDo(&'a str),
}

#[derive(Debug)]
pub enum StepError {
    EmptyReason,
    EmptyResult,
    Save(RepositoryError),
}

impl StepOutcome<'_> {
    /// # Errors
    /// Refuses an explicitly submitted blank reason or result.
    pub fn validate(self) -> Result<(), StepError> {
        match self {
            Self::CannotDo(text) if text.trim().is_empty() => Err(StepError::EmptyReason),
            Self::Done(Some(text)) if text.trim().is_empty() => Err(StepError::EmptyResult),
            Self::Done(_) | Self::CannotDo(_) => Ok(()),
        }
    }
}

/// Publish the outcome against the exact step snapshot; the notice may run only after the write.
/// # Errors
/// Refuses stale snapshots, invalid outcomes and publication failures.
pub fn respond_step(
    root: &Path,
    seen: &OwnerStep,
    outcome: StepOutcome<'_>,
) -> Result<(OwnerStep, Option<steps::Notice>), StepError> {
    outcome.validate()?;
    let action = match outcome {
        StepOutcome::Done(result) => steps::Action::Done(result),
        StepOutcome::CannotDo(reason) => steps::Action::CannotDo(reason),
    };
    Steps::open(root)
        .and_then(|store| store.respond(seen, action, Role::Owner))
        .map_err(StepError::Save)
}

/// A saved step's notice or an explicit retry of its recorded delivery.
#[derive(Debug)]
pub enum StepNoticeAttempt {
    First(steps::Notice),
    Resend(steps::Delivery),
}

impl StepNoticeAttempt {
    pub fn run(self, root: &Path) -> (Option<steps::Delivery>, Result<(), DeliveryError>) {
        let notice = match self {
            Self::First(notice) => Ok(notice),
            Self::Resend(saved) => Steps::open(root).and_then(|s| s.resend(&saved)),
        };
        match notice.and_then(|n| n.attempt_recorded()) {
            Ok((saved, result)) => (Some(saved), result),
            Err(e) => (None, Err(DeliveryError::Uncertain(e.to_string()))),
        }
    }
}

#[derive(Debug)]
pub enum QuestionError {
    EmptyAnswer,
    Save(RepositoryError),
}

#[derive(Clone, Copy, Debug)]
pub enum QuestionRepeat {
    Once,
    Always,
}

#[derive(Debug)]
pub struct QuestionResponse {
    pub question: Question,
    pub notice: Option<QuestionNotice>,
}

/// # Errors
/// Refuses a blank written answer.
pub fn validate_question(action: &Action) -> Result<(), QuestionError> {
    if matches!(action, Action::Write(text) if text.trim().is_empty()) {
        return Err(QuestionError::EmptyAnswer);
    }
    Ok(())
}

/// Save a response against the entire question snapshot the owner saw. For
/// design picks the client must also enforce its picture-viewing gate.
/// # Errors
/// Refuses blank answers, stale snapshots, invalid responses and publication failures.
pub fn respond_question(
    root: &Path,
    seen: &Question,
    action: Action,
    repeat: QuestionRepeat,
    parked: bool,
) -> Result<QuestionResponse, QuestionError> {
    validate_question(&action)?;
    let change = Questions::open(root)
        .and_then(|store| match repeat {
            QuestionRepeat::Once => store.respond(seen, action),
            QuestionRepeat::Always => store.respond_always(seen, action),
        })
        .map_err(QuestionError::Save)?;
    let notice = change
        .notification
        .filter(|_| !parked)
        .map(|message| QuestionNotice::new(&change.question, root, message));
    Ok(QuestionResponse {
        question: change.question,
        notice,
    })
}

/// Ready to notify after publication. Delivery never changes the saved answer.
#[derive(Clone, Debug)]
pub struct QuestionNotice {
    pub root: PathBuf,
    pub revision: usize,
    id: String,
    ticket: Option<String>,
    asker: Option<Asker>,
    status: State,
    message: String,
}

impl QuestionNotice {
    #[must_use]
    pub fn new(question: &Question, root: &Path, message: String) -> Self {
        Self {
            root: root.to_owned(),
            revision: question.history.len(),
            id: question.header.id.clone(),
            ticket: question.header.ticket.clone(),
            asker: question.header.asked_by.clone(),
            status: question.header.status,
            message,
        }
    }

    pub fn deliver(&self, config: Option<&Config>) -> (String, Result<(), String>) {
        self.deliver_using(config, delivery::answer)
    }

    pub fn deliver_using(
        &self,
        config: Option<&Config>,
        send: impl FnOnce(
            Option<&Asker>,
            Option<&Route>,
            &str,
            State,
            &str,
        ) -> (String, Result<(), String>),
    ) -> (String, Result<(), String>) {
        let routes = config.map(|c| c.notices(&self.root, &crate::herdr::snapshot()));
        send(
            self.asker.as_ref(),
            routes.as_ref().map(|r| r.ticket(self.ticket.as_deref())),
            &self.id,
            self.status,
            &self.message,
        )
    }
}
