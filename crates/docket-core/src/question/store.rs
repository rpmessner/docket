pub mod abandonment;
mod design;
use super::{Action, Draft, Effect, Question, State};
use crate::{
    Repository, RepositoryError,
    config::document_root,
    repository::{Records, invalid, io},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct Questions {
    root: PathBuf,
    prefix: String,
}
#[derive(Debug)]
pub struct Change {
    pub question: Question,
    pub notification: Option<String>,
}

/// A record the window cannot interpret. The ticket is a display hint only.
#[derive(Debug)]
pub struct UnreadableQuestion {
    pub id: String,
    pub ticket: Option<String>,
}

#[derive(Debug)]
pub struct QuestionDisplay {
    pub questions: Vec<Question>,
    pub unreadable: Vec<UnreadableQuestion>,
}

fn sort_questions(questions: &mut [Question]) {
    questions.sort_by_key(|q| {
        (
            !matches!(q.header.status, State::Open | State::SetAside),
            q.header.created.clone(),
            q.header.id.clone(),
        )
    });
}

fn ticket_hint(text: &str, id: &str, prefix: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Hint {
        id: String,
        ticket: Option<String>,
    }
    let (header, _) = text.strip_prefix("---\n")?.split_once("\n---\n\n")?;
    let Ok(hint) = serde_json::from_str::<Hint>(header) else {
        return None;
    };
    (valid_question_id(id) && id.starts_with(prefix) && hint.id == id)
        .then_some(hint.ticket)
        .flatten()
        .filter(|ticket| crate::valid_id(ticket) && ticket.starts_with(prefix))
}

pub(super) fn valid_question_id(id: &str) -> bool {
    id.split_once("-q-").is_some_and(|(prefix, suffix)| {
        !prefix.contains('-')
            && crate::valid_id(&format!("{prefix}-1"))
            && suffix.len() == 16
            && suffix.bytes().all(|c| c.is_ascii_hexdigit())
    })
}

fn newest_answer<'a>(questions: impl Iterator<Item = &'a Question>) -> Option<&'a Question> {
    questions.max_by_key(|&q| {
        (
            q.header.answered.as_deref().map(|at| {
                at.parse::<jiff::Timestamp>()
                    .unwrap_or(jiff::Timestamp::MIN)
            }),
            &q.header.id,
        )
    })
}

fn repeat_answer(draft: &Draft, rows: &[Question]) -> Option<String> {
    use super::Kind;
    let checked = |kind: Kind| kind.allows_standing_answer() || kind == Kind::Confirm;
    if !checked(draft.kind) {
        return None;
    }
    let candidates = rows.iter().filter(|q| {
        checked(q.header.kind)
            && q.header.status == State::Answered
            && q.header.title.trim() == draft.title.trim()
            && q.ask.trim() == draft.ask.trim()
            && (!q.has_standing_answer() || draft.kind.allows_standing_answer())
    });
    let earlier = newest_answer(
        candidates
            .clone()
            .filter(|q| q.header.ticket == draft.ticket),
    );
    let standing = newest_answer(candidates.filter(|q| q.has_standing_answer()));
    let question = standing.or(earlier)?;
    let text = match question.header.answer.as_ref()? {
        Action::Accept => "accepted".to_owned(),
        Action::Write(text) => text.clone(),
        Action::Pick(items) => items.join(", "),
        Action::SetAside
        | Action::RequestEvidence
        | Action::AddEvidence(_)
        | Action::Reopen
        | Action::Withdraw
        | Action::Review(_) => return None,
    };
    let label = if question.has_standing_answer() {
        "Standing answer"
    } else {
        "Earlier answer"
    };
    let mut reason = format!("Question not filed. {label} ({}): ", question.header.id);
    for c in text.chars() {
        if c.is_control() && !matches!(c, '\n' | '\t') {
            reason.extend(c.escape_debug());
        } else {
            reason.push(c);
        }
    }
    if let Some(previous) = earlier.filter(|q| q.header.id != question.header.id) {
        reason.push_str("\nEarlier answer on this ticket: ");
        reason.push_str(&previous.header.id);
    }
    Some(reason)
}

impl Questions {
    /// # Errors
    /// Requires the ticket repository's main checkout to have cut over to docket.
    pub fn open(cwd: &Path) -> Result<Self, RepositoryError> {
        Self::open_snapshot(cwd, None)
    }

    fn open_snapshot(cwd: &Path, loaded: Option<&Repository>) -> Result<Self, RepositoryError> {
        let root = document_root(cwd, None)?;
        if !root.join("docket.toml").is_file() {
            return Err(invalid(
                &root,
                "questions require docket.toml in the main checkout with the ticket prefix, e.g. prefix = \"app\"",
            ));
        }
        let prefix = match loaded.filter(|repo| {
            repo.root == root
                || repo
                    .root
                    .canonicalize()
                    .is_ok_and(|checkout| root.canonicalize().is_ok_and(|main| checkout == main))
        }) {
            Some(repo) => repo.prefix().map(str::to_owned),
            None => Repository::load(&root)?.prefix().map(str::to_owned),
        }
        .ok_or_else(|| invalid(&root, "missing prefix"))?;
        Ok(Self { root, prefix })
    }
    /// Read current questions using the caller's validated ticket snapshot.
    /// A different main checkout still needs its own validation.
    /// # Errors
    /// Refuses unreadable question records or an unconfigured store.
    pub fn list_for(repo: &Repository) -> Result<Vec<Question>, RepositoryError> {
        Self::open_snapshot(&repo.root, Some(repo))?.list()
    }

    /// Open with a prefix already read, for callers holding the ticket store lock:
    /// `Repository::load` would wait on that lock.
    pub(crate) fn with_prefix(cwd: &Path, prefix: &str) -> Option<Self> {
        let Ok(root) = document_root(cwd, None) else {
            return None;
        };
        root.join("docket.toml").is_file().then(|| Self {
            root,
            prefix: prefix.to_owned(),
        })
    }
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[must_use]
    pub fn watch_paths(&self) -> [PathBuf; 2] {
        Records::Questions.dirs(&self.root)
    }

    fn directory(&self) -> Result<PathBuf, RepositoryError> {
        Records::Questions.local(&self.root)
    }
    fn read(&self, id: &str) -> Result<(Question, String), RepositoryError> {
        if !valid_question_id(id) || !id.starts_with(&format!("{}-q-", self.prefix)) {
            return Err(invalid(&self.root, "invalid question id"));
        }
        self.read_file(id)
    }
    // IDs come from a validated argument or a single file stem in the store.
    fn read_file(&self, id: &str) -> Result<(Question, String), RepositoryError> {
        let (path, text) = self.read_text(id)?;
        Ok((Self::decode(&path, &self.prefix, &text)?, text))
    }

    fn read_text(&self, id: &str) -> Result<(PathBuf, String), RepositoryError> {
        let path = Records::Questions.source(&self.root, id)?;
        let text = crate::repository::read_record(&path).map_err(|error| {
            if let RepositoryError::Io { path, source } = &error
                && source.kind() == std::io::ErrorKind::NotFound
            {
                return io(
                    path,
                    crate::consumer_contract::RefusalCode::NotFound
                        .error(source.kind(), source.to_string()),
                );
            }
            error
        })?;
        Ok((path, text))
    }
    pub(crate) fn decode(
        path: &Path,
        prefix: &str,
        text: &str,
    ) -> Result<Question, RepositoryError> {
        let q = Question::decode(text).map_err(|e| io(path, e))?;
        // There were no legacy design records. Never trust one from Git,
        // including during migration into the shared store.
        if q.header.kind == super::Kind::Design
            && !path.parent().is_some_and(|dir| {
                dir.ends_with(
                    Path::new(".git")
                        .join(crate::store_paths::ROOT)
                        .join(crate::store_paths::QUESTIONS),
                )
            })
        {
            return Err(invalid(
                path,
                "design questions require the clone's shared store",
            ));
        }
        if !valid_question_id(&q.header.id)
            || path.file_stem() != Some(q.header.id.as_ref())
            || !q.header.id.starts_with(&format!("{prefix}-q-"))
            || q.header
                .ticket
                .as_ref()
                .is_some_and(|id| !id.starts_with(&format!("{prefix}-")))
        {
            return Err(invalid(path, "question id or ticket prefix mismatch"));
        }
        Ok(q)
    }
    /// # Errors
    /// Returns a missing or malformed record error rather than stale data.
    pub fn show(&self, id: &str) -> Result<Question, RepositoryError> {
        self.show_with_design(id).map(|(q, _)| q)
    }
    /// # Errors
    /// Refuses unreadable directories and malformed questions.
    pub fn list(&self) -> Result<Vec<Question>, RepositoryError> {
        let mut questions = Vec::new();
        for id in Records::Questions.joined(&self.root)? {
            questions.push(self.read_file(&id)?.0);
        }
        self.validate_chains(&questions, None)?;
        sort_questions(&mut questions);
        Ok(questions)
    }

    /// Read questions for the preview without reloading the project or settling pauses.
    /// # Errors
    /// Returns unreadable records, as in `read_for_display`.
    pub fn read_for_column_preview(repo: &Repository) -> Result<QuestionDisplay, RepositoryError> {
        let prefix = repo
            .prefix()
            .ok_or_else(|| invalid(&repo.root, "missing prefix"))?;
        match Self::with_prefix(&repo.root, prefix) {
            Some(store) => store.read_for_display(),
            None => Ok(QuestionDisplay {
                questions: Vec::new(),
                unreadable: Vec::new(),
            }),
        }
    }

    /// Read ordinary question cards for the window, retaining a diagnostic for each bad file.
    /// Never use a partial list as approval, review or design-chain evidence.
    /// # Errors
    /// Returns enumeration errors and, on a complete read, invalid design chains.
    pub fn read_for_display(&self) -> Result<QuestionDisplay, RepositoryError> {
        let mut questions = Vec::new();
        let mut unreadable = Vec::new();
        let prefix = format!("{}-", self.prefix);
        for id in Records::Questions.joined(&self.root)? {
            let ticket = if let Ok((path, text)) = self.read_text(&id) {
                if let Ok(question) = Self::decode(&path, &self.prefix, &text) {
                    questions.push(question);
                    continue;
                }
                ticket_hint(&text, &id, &prefix)
            } else {
                None
            };
            unreadable.push(UnreadableQuestion { id, ticket });
        }
        if unreadable.is_empty() {
            self.validate_chains(&questions, None)?;
        } else {
            questions.retain(|q| {
                !matches!(q.header.kind, super::Kind::Design | super::Kind::Review)
                    && q.header.pull.is_none()
                    && !q
                        .evidence
                        .iter()
                        .any(|item| crate::forge::mentions_pull(item))
            });
        }
        sort_questions(&mut questions);
        Ok(QuestionDisplay {
            questions,
            unreadable,
        })
    }
    /// # Errors
    /// Refuses unknown tickets, invalid drafts, lock conflicts or publication errors.
    /// Choice and multi drafts with options on design tickets need one distinct capture per option.
    pub fn create(&self, draft: Draft) -> Result<Question, RepositoryError> {
        if draft.kind == super::Kind::Review {
            return Err(invalid(
                &self.root,
                "ask for a review with: docket review report <id> --note <path>",
            ));
        }
        Repository::with_write_lock(&self.root, || self.insert(draft, None, None))
    }
    /// File the question unless the ticket already has an open one that asks the
    /// same thing, all under the checkout write lock. A new ask also releases
    /// the ticket's owner hold.
    /// # Errors
    /// Refuses the same drafts as `create` or store failures.
    pub fn file_or_reuse(
        &self,
        draft: Draft,
        design: Option<(super::DesignOptions, Option<String>)>,
        scope: crate::ask::Scope<'_>,
    ) -> Result<crate::ask::Outcome<Question>, RepositoryError> {
        self.file_with_key(draft, design, scope, None)
    }

    /// File once for a durable caller key, even if the question was already answered.
    /// # Errors
    /// Refuses conflicting asks, invalid drafts and failed writes.
    pub fn file_for_connection(
        &self,
        draft: Draft,
        design: Option<(super::DesignOptions, Option<String>)>,
        scope: crate::ask::Scope<'_>,
        key: (&str, &str),
    ) -> Result<crate::ask::Outcome<Question>, RepositoryError> {
        let material = format!(
            "docket-connect-question\0{}:{}{}",
            key.0.len(),
            key.0,
            key.1
        );
        let encoded = crate::pull::signed::crypto::sha256_hex(material.as_bytes());
        let suffix = encoded
            .get(..16)
            .ok_or_else(|| invalid(&self.root, "invalid question key"))?;
        self.file_with_key(
            draft,
            design,
            scope,
            Some(format!("{}-q-{suffix}", self.prefix)),
        )
    }

    fn file_with_key(
        &self,
        draft: Draft,
        design: Option<(super::DesignOptions, Option<String>)>,
        scope: crate::ask::Scope<'_>,
        key: Option<String>,
    ) -> Result<crate::ask::Outcome<Question>, RepositoryError> {
        use crate::ask::{Decision, Existing, Outcome, Wanted, decide};
        if draft.kind == super::Kind::Review {
            return Err(invalid(
                &self.root,
                "ask for a review with: docket review report <id> --note <path>",
            ));
        }
        let Some(ticket) = draft.ticket.clone() else {
            return Err(invalid(&self.root, "missing --ticket"));
        };
        Repository::with_write_lock_waiting(&self.root, || {
            let repo = Repository::load(&self.root)?;
            let waits_on = repo.hold_waits_on(&ticket).map(str::to_owned);
            if let Some(id) = key.as_deref()
                && let Some(found) = self.list()?.into_iter().find(|q| q.header.id == id)
            {
                if found.header.ticket.as_deref() != Some(ticket.as_str())
                    || found.header.kind != draft.kind
                    || found.header.title.trim() != draft.title.trim()
                    || found.ask.trim() != draft.ask.trim()
                {
                    return Err(invalid(
                        &self.root,
                        "question key belongs to a different ask",
                    ));
                }
                if waits_on.as_deref() == Some("owner") {
                    Repository::release_locked(&self.root, &ticket)?;
                }
                return Ok(Outcome::Reused(found));
            }
            // The gates a fresh filing meets apply to a reused ask too.
            if let Some(found) = repo
                .get(&ticket)
                .filter(|_| ticket.starts_with(&format!("{}-", self.prefix)))
            {
                self.admit(found, &draft)?;
            }
            drop(repo);
            let steps = crate::steps::Steps::open(&self.root)?.list()?;
            let rows = self.list()?;
            let wanted = Wanted::Question {
                kind: draft.kind,
                title: &draft.title,
                ask: &draft.ask,
            };
            let mut decision = decide(&ticket, waits_on.as_deref(), &steps, &rows, &wanted, scope);
            // A successor is a new record by definition, never a reuse.
            if matches!(design, Some((_, Some(_))))
                && let Decision::Reuse { release, .. } = decision
            {
                decision = Decision::File { release };
            }
            match decision {
                Decision::Pull(url) => Ok(Outcome::Pull(url)),
                Decision::Conflict { kind, id } => Ok(Outcome::Conflict { kind, id }),
                Decision::Refused(reason) => Ok(Outcome::Refused(reason)),
                Decision::Reuse { existing, release } => {
                    let Existing::Question(id) = existing else {
                        return Err(invalid(&self.root, "matched a step for a question"));
                    };
                    if key.is_some() {
                        return Ok(Outcome::Conflict {
                            kind: "question",
                            id,
                        });
                    }
                    let found = rows.into_iter().find(|q| q.header.id == id);
                    if release {
                        Repository::release_locked(&self.root, &ticket)?;
                    }
                    found
                        .map(Outcome::Reused)
                        .ok_or_else(|| invalid(&self.root, "matched question vanished"))
                }
                Decision::File { release } => {
                    let q = self.insert_keyed(draft, None, design, key)?;
                    if release {
                        Repository::release_locked(&self.root, &ticket)?;
                    }
                    Ok(Outcome::Filed(q))
                }
            }
        })
    }
    /// Accept the displayed confirmation, including a legacy ticket question.
    /// # Errors
    /// Refuses a stale card, ambiguous pull request or failed publication.
    pub fn accept_pull(
        &self,
        card: &Question,
        url: &str,
        head: &str,
    ) -> Result<Question, RepositoryError> {
        Repository::with_write_lock(&self.root, || {
            if !card.can_accept_pull(url) {
                return Err(invalid(
                    &self.root,
                    "expected an open confirmation for one pull request",
                ));
            }
            self.publish_locked(
                &card.header.id,
                Action::Accept,
                Some(crate::Role::Owner),
                Some(card),
                Some(head),
                false,
            )
            .map(|change| change.question)
        })
    }

    /// Publish a new merge confirmation accepted by the owner in the window.
    /// # Errors
    /// Refuses duplicates, invalid URLs and publication failures. Existing
    /// confirmations must instead go through `accept_pull` with the displayed card.
    pub fn approve_pull(&self, url: String, head: &str) -> Result<Question, RepositoryError> {
        Repository::with_write_lock(&self.root, || {
            if self
                .list()?
                .iter()
                .any(|q| q.approves(&url, head, false) || q.open_confirmation(&url))
            {
                return Err(invalid(
                    &self.root,
                    "confirmation changed; refresh before approving",
                ));
            }
            self.insert(
                Draft {
                    ticket: None,
                    pull: Some(url),
                    title: "Merge PR?".into(),
                    kind: super::Kind::Confirm,
                    options: Vec::new(),
                    recommendation: Some("yes".into()),
                    asked_by: None,
                    ask: "Merge this pull request?".into(),
                    evidence: Vec::new(),
                },
                Some(head),
                None,
            )
        })
    }
    fn insert(
        &self,
        draft: Draft,
        head: Option<&str>,
        design: Option<(super::DesignOptions, Option<String>)>,
    ) -> Result<Question, RepositoryError> {
        self.insert_keyed(draft, head, design, None)
    }
    fn insert_keyed(
        &self,
        draft: Draft,
        head: Option<&str>,
        design: Option<(super::DesignOptions, Option<String>)>,
        key: Option<String>,
    ) -> Result<Question, RepositoryError> {
        let q = self.prepare_keyed(draft, head, design, key)?;
        self.save(&q, None)?;
        Ok(q)
    }
    fn prepare_draft(
        &self,
        draft: Draft,
        head: Option<&str>,
        design: Option<(super::DesignOptions, Option<String>)>,
    ) -> Result<Question, RepositoryError> {
        self.prepare_keyed(draft, head, design, None)
    }
    fn prepare_keyed(
        &self,
        draft: Draft,
        head: Option<&str>,
        design: Option<(super::DesignOptions, Option<String>)>,
        key: Option<String>,
    ) -> Result<Question, RepositoryError> {
        if let Some(id) = &draft.ticket {
            let repo = Repository::load(&self.root)?;
            let Some(ticket) = repo
                .get(id)
                .filter(|_| id.starts_with(&format!("{}-", self.prefix)))
            else {
                return Err(invalid(&self.root, "unknown question ticket"));
            };
            // Checked under the write lock that every question write takes.
            self.admit(ticket, &draft)?;
        }
        let dir = self.directory()?;
        let id = if let Some(key) = key {
            key
        } else {
            let random = getrandom::u64().map_err(|e| invalid(&dir, e.to_string()))?;
            format!("{}-q-{random:016x}", self.prefix)
        };
        let mut q = Question::create(id, draft).map_err(|e| io(&dir, e))?;
        if let Some((options, supersedes)) = design {
            q.header.design_options = Some(options);
            q.header.supersedes = supersedes;
            let rows = self.list()?;
            self.validate_chains(&rows, Some(&q))?;
        }
        if let Some(head) = head {
            q.apply(Action::Accept, Some(crate::Role::Owner))
                .map_err(|e| io(&dir, e))?;
            q.bind_head(head).map_err(|e| io(&dir, e))?;
        }
        Ok(q)
    }
    /// A research ticket's results are the owner's question: no second question
    /// while they wait, and only `report` asks for a review.
    fn admit(&self, ticket: &crate::Ticket, draft: &Draft) -> Result<(), RepositoryError> {
        use super::review;
        let rows = self.list()?;
        let state = review::stage(&rows, &ticket.id);
        if draft.kind != super::Kind::Review {
            if review::holds_questions(state) {
                return Err(invalid(
                    &self.root,
                    review::question_refusal(&ticket.id, state),
                ));
            }
            if let Some(reason) = repeat_answer(draft, &rows) {
                return Err(invalid(&self.root, reason));
            }
            if matches!(draft.kind, super::Kind::Choice | super::Kind::Multi)
                && !draft.options.is_empty()
                && ticket.labels.iter().any(|label| label == "design")
                && !self.enough_option_captures(&ticket.id, draft)
            {
                return Err(invalid(
                    &self.root,
                    "Ask with --kind design and a capture for each option. A rough mockup is enough for a structure question.",
                ));
            }
            return Ok(());
        }
        if !review::research(ticket) {
            return Err(invalid(
                &self.root,
                format!(
                    "nothing saved. {} is not research; mark it {} first.",
                    ticket.id,
                    review::RESEARCH
                ),
            ));
        }
        if ticket.status() == crate::Status::Closed {
            return Err(invalid(
                &self.root,
                format!("nothing saved. {} is closed.", ticket.id),
            ));
        }
        match review::step(state, review::Event::Report) {
            Ok(_) => Ok(()),
            Err(review::Refused::AlreadyWaiting) => Err(invalid(
                &self.root,
                format!(
                    "nothing saved. {} already has results waiting for the owner's review.",
                    ticket.id
                ),
            )),
            Err(_) => Err(invalid(
                &self.root,
                format!(
                    "nothing saved. The owner already accepted {}'s results.",
                    ticket.id
                ),
            )),
        }
    }
    /// Ask the owner to review a research build's notes.
    /// # Errors
    /// Refuses tickets that are not open research, a review already waiting or accepted,
    /// and evidence that does not name note files.
    pub fn report(
        &self,
        ticket: &str,
        title: String,
        ask: String,
        notes: Vec<String>,
        asked_by: Option<super::Asker>,
    ) -> Result<Question, RepositoryError> {
        if notes.is_empty() || !notes.iter().all(|n| super::review::is_note(n)) {
            return Err(invalid(
                &self.root,
                "expected --note with a note path relative to the checkout, e.g. notes/research/topic.md",
            ));
        }
        let draft = Draft {
            ticket: Some(ticket.to_owned()),
            pull: None,
            title,
            kind: super::Kind::Review,
            options: Vec::new(),
            recommendation: None,
            asked_by,
            ask,
            evidence: notes,
        };
        Repository::with_write_lock(&self.root, || self.insert(draft, None, None))
    }
    /// Only the window or an explicit CLI flag asserts the owner role.
    /// The caller may deliver the returned notification to `header.asked_by`.
    /// # Errors
    /// Refuses invalid transitions, bad input, concurrent edits and failed writes.
    pub fn change(
        &self,
        id: &str,
        action: Action,
        role: Option<crate::Role>,
    ) -> Result<Change, RepositoryError> {
        self.publish(id, action, role, None, false)
    }
    /// Mark a text or choice answer as standing when recording it.
    /// # Errors
    /// Refuses non-owner responses, non-standing kinds and failed writes.
    pub fn change_always(
        &self,
        id: &str,
        action: Action,
        role: Option<crate::Role>,
    ) -> Result<Change, RepositoryError> {
        self.publish(id, action, role, None, true)
    }
    /// Apply a window response only to the exact card the owner saw.
    /// # Errors
    /// Also refuses a stale card, including one reopened in a different window.
    pub fn respond(&self, card: &Question, action: Action) -> Result<Change, RepositoryError> {
        self.publish(
            &card.header.id,
            action,
            Some(crate::Role::Owner),
            Some(card),
            false,
        )
    }
    /// Mark a text or choice answer as standing on the exact card the owner saw.
    /// # Errors
    /// Refuses stale cards, non-standing kinds and failed writes.
    pub fn respond_always(
        &self,
        card: &Question,
        action: Action,
    ) -> Result<Change, RepositoryError> {
        self.publish(
            &card.header.id,
            action,
            Some(crate::Role::Owner),
            Some(card),
            true,
        )
    }
    fn publish(
        &self,
        id: &str,
        action: Action,
        role: Option<crate::Role>,
        expected: Option<&Question>,
        always: bool,
    ) -> Result<Change, RepositoryError> {
        Repository::with_write_lock(&self.root, || {
            self.publish_locked(id, action, role, expected, None, always)
        })
    }
    pub(crate) fn remote_change(
        &self,
        request: &crate::remote::Request,
        action: Option<Action>,
        mut prepare: impl FnMut(&Change) -> std::io::Result<()>,
    ) -> Result<Option<Change>, RepositoryError> {
        use crate::remote::version;
        Repository::with_write_lock(&self.root, || {
            let (question, original) = self.read(&request.target)?;
            if version(&question).map_err(|e| io(&self.root, e))? != request.version {
                return Ok(None);
            }
            let Some(action) = action else {
                return Ok(Some(Change {
                    question,
                    notification: None,
                }));
            };
            let mut change = self.prepare(question, action, Some(crate::Role::Owner), false)?;
            if let Some(entry) = change.question.history.last_mut() {
                entry.remote_id = Some(request.id.clone());
            }
            prepare(&change).map_err(|e| io(&self.root, e))?;
            self.save(&change.question, Some(&original))?;
            Ok(Some(change))
        })
    }
    fn publish_locked(
        &self,
        id: &str,
        action: Action,
        role: Option<crate::Role>,
        expected: Option<&Question>,
        head: Option<&str>,
        always: bool,
    ) -> Result<Change, RepositoryError> {
        let (question, original) = self.read(id)?;
        if expected.is_some_and(|card| card != &question) {
            return Err(invalid(
                &self.root,
                "question changed; read it again before responding",
            ));
        }
        if action == Action::Accept && role == Some(crate::Role::Owner) {
            self.check_abandonment_accept(&question, expected.is_some() && head.is_none())?;
        }
        let mut change = self.prepare(question, action, role, always)?;
        if let Some(head) = head {
            change
                .question
                .bind_head(head)
                .map_err(|e| io(&self.root, e))?;
        }
        self.save(&change.question, Some(&original))?;
        Ok(change)
    }
    fn prepare(
        &self,
        mut question: Question,
        action: Action,
        role: Option<crate::Role>,
        always: bool,
    ) -> Result<Change, RepositoryError> {
        if question.header.kind == super::Kind::Design && !self.current(&question)? {
            return Err(invalid(&self.root, "superseded design is read-only"));
        }
        if let Action::Review(verdict) = &action
            && verdict.decision == super::review::Decision::Accept
            && !super::review::unreadable(&self.root, &question.evidence).is_empty()
        {
            return Err(invalid(&self.root, "Accept needs a readable note."));
        }
        let id = question.header.id.clone();
        let path = self.directory()?.join(format!("{id}.md"));
        let next = question
            .apply_with_scope(action, role, always)
            .map_err(|e| io(&path, e))?;
        if !next.effects.contains(&Effect::Publish) {
            return Err(invalid(&path, "question transition does not publish"));
        }
        let mut notification = None;
        for effect in next.effects {
            match effect {
                Effect::RecordAnswer | Effect::ClearAnswer | Effect::Publish => {}
                Effect::Notify => {
                    let answer = question
                        .header
                        .answer
                        .as_ref()
                        .map(serde_json::to_string)
                        .transpose()
                        .map_err(|e| invalid(&path, e.to_string()))?
                        .unwrap_or_default();
                    let status = if question.header.status == State::Open {
                        "reopened"
                    } else {
                        question.header.status.as_str()
                    };
                    notification = Some(
                        format!("[docket question {id}] {status} {answer}")
                            .trim_end()
                            .to_owned(),
                    );
                }
            }
        }
        Ok(Change {
            question,
            notification,
        })
    }
    fn save(&self, q: &Question, original: Option<&str>) -> Result<(), RepositoryError> {
        let dir = self.directory()?;
        let path = dir.join(format!("{}.md", q.header.id));
        let text = q.encode().map_err(|e| io(&path, e))?;
        if Question::decode(&text).map_err(|e| io(&path, e))? != *q {
            return Err(invalid(&path, "question failed round trip"));
        }
        fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
        let source = Records::Questions.source(&self.root, &q.header.id)?;
        if original.is_none() && source.try_exists().map_err(|e| io(&source, e))? {
            return Err(invalid(&source, "question already exists"));
        }
        Repository::publish(
            &path,
            &text,
            original.is_some() && source == path,
            "read-only question",
            || {
                if let Some(old) = original
                    && self.read(&q.header.id)?.1 != old
                {
                    return Err(invalid(&path, "question changed since read"));
                }
                Ok(())
            },
        )
    }
}
