//! Owner review of research results (docket-u0h).
//!
//! Ticket files are unchanged: research is the `wayfinder:research` label, and
//! where a research ticket stands is folded from its review questions through
//! the machine below. Follow-up work drawn from research waits for Accept.
use super::{Action, Question, State as Status};
use crate::{Repository, RepositoryError, repository::io as io_error};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The existing label that marks a research ticket.
pub const RESEARCH: &str = "wayfinder:research";
/// Longest comment the window accepts, in bytes.
pub const COMMENT_LIMIT: usize = 4000;

docket_fsm::machine! {
    states { Building, Waiting, Revising, Accepted }
    events { Report, Accept, SendBack, Withdraw, Reopen }
    effects { CloseTicket, NotifyCoordinator, DeliverComments }
    refusals { AlreadyWaiting, AlreadyAccepted, NotWaiting, NotFinished }
    transitions {
        Building | Revising + Report => Waiting;
        Waiting + Accept => Accepted / [CloseTicket, NotifyCoordinator];
        Waiting + SendBack => Revising / [DeliverComments];
        Waiting + Withdraw => Building;
        Revising | Accepted + Reopen => Waiting;
    }
    refuse {
        Waiting + Report => AlreadyWaiting;
        Accepted + Report => AlreadyAccepted;
        Building | Revising | Accepted + Accept => NotWaiting;
        Building | Revising | Accepted + SendBack => NotWaiting;
        Building | Revising | Accepted + Withdraw => NotWaiting;
        Building | Waiting + Reopen => NotFinished;
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Accept,
    SendBack,
}

/// What follows Accept. Absent means plain Accept.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Next {
    File,
    Discuss,
    Park,
}

impl Next {
    pub const ALL: [Self; 3] = [Self::File, Self::Discuss, Self::Park];
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::File => "file tickets",
            Self::Discuss => "discuss",
            Self::Park => "park",
        }
    }
}

/// A comment on one section of a reported note. An empty `section` is the whole note.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Comment {
    pub note: String,
    pub section: String,
    pub text: String,
}

impl Comment {
    fn valid(&self, notes: &[String]) -> bool {
        notes.contains(&self.note)
            && !self.text.trim().is_empty()
            && self.text.len() <= COMMENT_LIMIT
            && self.section.len() <= 200
            && !self.section.contains(char::is_control)
    }
}

/// The owner's finished review, stored as the question's answer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    pub decision: Decision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Next>,
    pub comments: Vec<Comment>,
}

impl Verdict {
    /// Send back carries at least one comment; only Accept names what follows.
    pub(super) fn valid(&self, notes: &[String]) -> bool {
        let shape = match self.decision {
            Decision::Accept => true,
            Decision::SendBack => self.next.is_none() && !self.comments.is_empty(),
        };
        shape && self.comments.iter().all(|c| c.valid(notes))
    }
    #[must_use]
    pub const fn event(&self) -> Event {
        match self.decision {
            Decision::Accept => Event::Accept,
            Decision::SendBack => Event::SendBack,
        }
    }
}

/// Is this ticket research?
#[must_use]
pub fn research(ticket: &crate::Ticket) -> bool {
    ticket.labels.iter().any(|l| l == RESEARCH)
}

fn reviews<'a>(
    questions: impl IntoIterator<Item = &'a Question>,
    ticket: &str,
) -> Vec<&'a Question> {
    let mut rows: Vec<_> = questions
        .into_iter()
        .filter(|q| {
            q.header.kind == super::Kind::Review && q.header.ticket.as_deref() == Some(ticket)
        })
        .collect();
    rows.sort_by(|a, b| {
        (a.header.created.as_str(), a.header.id.as_str())
            .cmp(&(b.header.created.as_str(), b.header.id.as_str()))
    });
    rows
}

/// The latest review of `ticket`, open or finished.
#[must_use]
pub fn latest<'a>(
    questions: impl IntoIterator<Item = &'a Question>,
    ticket: &str,
) -> Option<&'a Question> {
    reviews(questions, ticket).pop()
}

/// The owner's verdict on a finished review question.
#[must_use]
pub fn verdict(q: &Question) -> Option<&Verdict> {
    match (&q.header.status, &q.header.answer) {
        (Status::Answered, Some(Action::Review(v))) => Some(v),
        _ => None,
    }
}

/// Fold the ticket's review questions through the machine.
/// Inconsistent records fail closed: results wait for the owner.
#[must_use]
pub fn stage<'a>(questions: impl IntoIterator<Item = &'a Question>, ticket: &str) -> State {
    let mut state = State::Building;
    for q in reviews(questions, ticket) {
        state = step(state, Event::Report).map_or(State::Waiting, |s| s.to);
        let event = match q.header.status {
            Status::Answered => verdict(q).map(Verdict::event),
            Status::Withdrawn => Some(Event::Withdraw),
            Status::Absent | Status::Open | Status::SetAside | Status::NeedsEvidence => None,
        };
        if let Some(event) = event {
            state = step(state, event).map_or(State::Waiting, |s| s.to);
        }
    }
    state
}

/// The open review question that holds `ticket` waiting, if any.
#[must_use]
pub fn waiting_review<'a>(
    questions: impl IntoIterator<Item = &'a Question>,
    ticket: &str,
) -> Option<&'a Question> {
    latest(questions, ticket).filter(|q| {
        matches!(
            q.header.status,
            Status::Open | Status::SetAside | Status::NeedsEvidence
        )
    })
}

/// Follow-up work drawn from research waits until the owner accepts its results.
#[must_use]
pub fn holds_follow_up(ticket: &crate::Ticket, state: State) -> bool {
    research(ticket) && ticket.status() != crate::Status::Closed && state != State::Accepted
}

/// Questions about reported results wait until the owner finishes the review.
#[must_use]
pub const fn holds_questions(state: State) -> bool {
    matches!(state, State::Waiting | State::Revising)
}

/// How a ticket is drawn from the research that holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// A child (or deeper descendant) of the research ticket.
    Child(String),
    /// Filed with `discovered_from` naming the research ticket.
    Source(String),
}

impl Drawn {
    #[must_use]
    pub fn research(&self) -> &str {
        match self {
            Self::Child(id) | Self::Source(id) => id,
        }
    }
}

/// The research ticket whose review `id` waits for, if any: its nearest
/// held ancestor, then the ticket named by its `discovered_from`.
#[must_use]
pub fn holder(repo: &Repository, questions: &[Question], id: &str) -> Option<Drawn> {
    let held = |rid: &str| {
        repo.get(rid)
            .is_some_and(|r| holds_follow_up(r, stage(questions, rid)))
    };
    let ticket = repo.get(id)?;
    let mut parent = ticket.parent.as_deref();
    let mut seen = 0_usize;
    while let Some(pid) = parent {
        if held(pid) {
            return Some(Drawn::Child(pid.to_owned()));
        }
        seen = seen.saturating_add(1);
        if seen > 64 {
            break;
        }
        parent = repo.get(pid).and_then(|p| p.parent.as_deref());
    }
    ticket
        .discovered_from
        .as_deref()
        .filter(|source| held(source))
        .map(|source| Drawn::Source(source.to_owned()))
}

fn first_line(id: &str, state: State) -> String {
    match state {
        State::Waiting => format!("{id} has results waiting for the owner's review."),
        State::Revising => {
            format!("{id} was sent back; its results come back for the owner's review.")
        }
        State::Building | State::Accepted => {
            format!("{id} is research the owner has not accepted yet.")
        }
    }
}

/// `docket new` or `update` naming held research in `discovered_from`.
#[must_use]
pub fn ticket_refusal(id: &str, state: State) -> String {
    format!(
        "nothing saved. {}\nFollow-up work drawn from a research ticket waits until the owner accepts its\nresults in the window (Results to review). Check with: docket show {id}",
        first_line(id, state)
    )
}

/// `docket question new` about results under review.
#[must_use]
pub fn question_refusal(id: &str, state: State) -> String {
    format!(
        "nothing saved. {}\nQuestions about research results wait until the owner accepts them. The review\nitself is the owner's question; do not ask a second one.",
        first_line(id, state)
    )
}

/// Briefs, design rounds and builds for work drawn from held research.
#[must_use]
pub fn drawn_refusal(id: &str, drawn: &Drawn, what: &str) -> String {
    match drawn {
        Drawn::Child(parent) => format!(
            "refused. {id} waits for its parent {parent}'s review.\n{what} for a research ticket's children start after the owner\naccepts {parent}'s results."
        ),
        Drawn::Source(source) => format!(
            "refused. {id} is drawn from {source}, which waits for the owner's review.\n{what} for follow-up work start after the owner accepts {source}'s results."
        ),
    }
}

/// Closing research without an accepted review.
#[must_use]
pub fn close_refusal(id: &str) -> String {
    format!(
        "nothing saved. {id} is research; it closes when the owner accepts its results in\nthe window (Results to review). Report them with: docket review report {id} --note <path>"
    )
}

/// Open research tickets that could hold `ticket`: ancestors, then its source.
fn candidates<'a>(repo: &'a Repository, ticket: &'a crate::Ticket) -> Vec<&'a crate::Ticket> {
    let mut found = Vec::new();
    let mut parent = ticket.parent.as_deref();
    while let Some(pid) = parent
        && found.len() < 64
    {
        let Some(p) = repo.get(pid) else { break };
        found.push(p);
        parent = p.parent.as_deref();
    }
    found.extend(ticket.discovered_from.as_deref().and_then(|s| repo.get(s)));
    found.retain(|t| research(t) && t.status() != crate::Status::Closed);
    found
}

// Never `Questions::open` here: it loads the repository, which waits on the
// common store lock a ticket write already holds.
fn rows(root: &Path, repo: &Repository) -> std::io::Result<Vec<Question>> {
    let Some(prefix) = repo.prefix() else {
        return Ok(Vec::new());
    };
    match super::Questions::with_prefix(root, prefix) {
        Some(store) => store.list().map_err(std::io::Error::other),
        // No docket.toml: questions are unavailable, so no review can exist.
        None => Ok(Vec::new()),
    }
}

/// Refuse a ticket edit that would start follow-up work before the owner's review.
/// Runs inside the ticket write lock; question writes take the same lock.
/// # Errors
/// The refusal text, or unreadable questions when research is involved.
pub(crate) fn check_write(
    root: &Path,
    repo: &Repository,
    previous: Option<&crate::Ticket>,
    ticket: &crate::Ticket,
) -> std::io::Result<()> {
    use crate::Status::{Closed, InProgress};
    let sourced = ticket
        .discovered_from
        .as_deref()
        .filter(|s| previous.is_none_or(|p| p.discovered_from.as_deref() != Some(*s)))
        .and_then(|s| repo.get(s))
        .filter(|s| research(s) && s.status() != Closed);
    let closing = research(ticket)
        && ticket.status() == Closed
        && previous.is_some_and(|p| p.status() != Closed);
    let starting = ticket.status() == InProgress
        && previous.is_some_and(|p| p.status() != InProgress)
        && !candidates(repo, ticket).is_empty();
    if sourced.is_none() && !closing && !starting {
        return Ok(());
    }
    let rows = rows(root, repo)?;
    if let Some(source) = sourced {
        let state = stage(&rows, &source.id);
        if holds_follow_up(source, state) {
            return Err(std::io::Error::other(ticket_refusal(&source.id, state)));
        }
    }
    if closing && stage(&rows, &ticket.id) != State::Accepted {
        return Err(std::io::Error::other(close_refusal(&ticket.id)));
    }
    if starting && let Some(drawn) = holder(repo, &rows, &ticket.id) {
        return Err(std::io::Error::other(drawn_refusal(
            &ticket.id, &drawn, "Builds",
        )));
    }
    Ok(())
}

/// The research a document for `id` waits on, read from the main checkout.
/// Repositories without docket documents have no reviews.
/// # Errors
/// Unreadable tickets or questions when research is involved.
pub fn document_holder(cwd: &Path, id: &str) -> Result<Option<Drawn>, RepositoryError> {
    let prefix = id.split_once('-').map(|(prefix, _)| prefix);
    let Ok(root) = crate::config::document_root(cwd, prefix) else {
        return Ok(None);
    };
    let root = root.as_path();
    let repo = Repository::load(root)?;
    let Some(ticket) = repo.get(id) else {
        return Ok(None);
    };
    if candidates(&repo, ticket).is_empty() {
        return Ok(None);
    }
    let rows = rows(root, &repo).map_err(|e| io_error(root, e))?;
    Ok(holder(&repo, &rows, id))
}

/// Reported notes that are not readable files in the main checkout.
#[must_use]
pub fn unreadable(root: &Path, notes: &[String]) -> Vec<String> {
    notes
        .iter()
        .filter(|n| is_note(n))
        .filter(|n| {
            let path = root.join(n);
            fs::symlink_metadata(&path).map_or(true, |m| !m.is_file())
                || fs::File::open(&path).is_err()
        })
        .cloned()
        .collect()
}

/// Evidence that names a note file rather than a URL or ticket.
#[must_use]
pub fn is_note(item: &str) -> bool {
    !item.contains("://")
        && !crate::valid_id(item)
        && super::local_evidence(item)
        && !Path::new(item).is_absolute()
        && !Path::new(item)
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
}

/// Draft comments, local to this clone until the review is finished.
#[derive(Debug)]
pub struct Drafts {
    dir: PathBuf,
}

impl Drafts {
    /// # Errors
    /// The checkout has no Git common directory.
    pub fn open(root: &Path) -> Result<Self, RepositoryError> {
        let dir = Repository::common_dir(root)?
            .join(crate::store_paths::ROOT)
            .join(crate::store_paths::REVIEW);
        Ok(Self { dir })
    }
    fn path(&self, question: &str) -> Result<PathBuf, RepositoryError> {
        if !super::store::valid_question_id(question) {
            return Err(crate::repository::invalid(&self.dir, "invalid question id"));
        }
        Ok(self.dir.join(format!("{question}.json")))
    }
    /// # Errors
    /// Unreadable or malformed drafts.
    pub fn load(&self, question: &str) -> Result<Vec<Comment>, RepositoryError> {
        let path = self.path(question)?;
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| io_error(&path, e.into())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(io_error(&path, e)),
        }
    }
    /// Replace the drafts; an empty list removes the file.
    /// # Errors
    /// Failed writes.
    pub fn save(&self, question: &str, comments: &[Comment]) -> Result<(), RepositoryError> {
        let path = self.path(question)?;
        if comments.is_empty() {
            return match fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io_error(&path, e)),
                _ => Ok(()),
            };
        }
        fs::create_dir_all(&self.dir).map_err(|e| io_error(&self.dir, e))?;
        let text = serde_json::to_string_pretty(comments).map_err(|e| io_error(&path, e.into()))?;
        let mut temp =
            tempfile::NamedTempFile::new_in(&self.dir).map_err(|e| io_error(&self.dir, e))?;
        std::io::Write::write_all(&mut temp, text.as_bytes())
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|e| io_error(&path, e))?;
        temp.persist(&path).map_err(|e| io_error(&path, e.error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
