use super::{Action, Draft, Effect, Question, State};
use crate::{
    Repository, RepositoryError,
    config::document_root,
    repository::{invalid, io},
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

pub(super) fn valid_question_id(id: &str) -> bool {
    id.split_once("-q-").is_some_and(|(prefix, suffix)| {
        !prefix.contains('-')
            && crate::valid_id(&format!("{prefix}-1"))
            && suffix.len() == 16
            && suffix.bytes().all(|c| c.is_ascii_hexdigit())
    })
}

impl Questions {
    /// # Errors
    /// Requires the ticket repository's main checkout to have cut over to docket.
    pub fn open(cwd: &Path) -> Result<Self, RepositoryError> {
        let root = document_root(cwd, None)?;
        if !root.join("docket.toml").is_file() {
            return Err(invalid(
                &root,
                "questions require docket.toml in the main checkout with the ticket prefix, e.g. prefix = \"app\"",
            ));
        }
        let prefix = Repository::load(&root)?
            .prefix()
            .ok_or_else(|| invalid(&root, "missing prefix"))?
            .to_owned();
        Ok(Self { root, prefix })
    }
    fn directory(&self) -> Result<PathBuf, RepositoryError> {
        let dir = self.root.join("questions");
        if dir.is_symlink() {
            return Err(invalid(&dir, "refusing symlinked questions directory"));
        }
        Ok(dir)
    }
    fn path(&self, id: &str) -> Result<PathBuf, RepositoryError> {
        if !valid_question_id(id) || !id.starts_with(&format!("{}-q-", self.prefix)) {
            return Err(invalid(&self.root, "invalid question id"));
        }
        Ok(self.directory()?.join(format!("{id}.md")))
    }
    fn read(&self, id: &str) -> Result<(Question, String), RepositoryError> {
        let path = self.path(id)?;
        if !fs::symlink_metadata(&path)
            .map_err(|e| io(&path, e))?
            .is_file()
        {
            return Err(invalid(&path, "expected regular question file"));
        }
        let text = fs::read_to_string(&path).map_err(|e| io(&path, e))?;
        let q = Question::decode(&text).map_err(|e| io(&path, e))?;
        if q.header.id != id || !q.header.ticket.starts_with(&format!("{}-", self.prefix)) {
            return Err(invalid(&path, "question id or ticket prefix mismatch"));
        }
        Ok((q, text))
    }
    /// # Errors
    /// Returns a missing or malformed record error rather than stale data.
    pub fn show(&self, id: &str) -> Result<Question, RepositoryError> {
        self.read(id).map(|(q, _)| q)
    }
    /// # Errors
    /// Refuses unreadable directories and malformed questions.
    pub fn list(&self) -> Result<Vec<Question>, RepositoryError> {
        let dir = self.directory()?;
        let mut questions = Vec::new();
        if !dir.try_exists().map_err(|e| io(&dir, e))? {
            return Ok(questions);
        }
        for file in fs::read_dir(&dir).map_err(|e| io(&dir, e))? {
            let path = file.map_err(|e| io(&dir, e))?.path();
            if path.extension().is_some_and(|s| s == "md") {
                let id = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or_else(|| invalid(&path, "invalid question name"))?;
                questions.push(self.show(id)?);
            }
        }
        questions.sort_by_key(|q| {
            (
                !matches!(q.header.status, State::Open | State::SetAside),
                q.header.created.clone(),
                q.header.id.clone(),
            )
        });
        Ok(questions)
    }
    /// # Errors
    /// Refuses unknown tickets, invalid drafts, lock conflicts or publication errors.
    pub fn create(&self, draft: Draft) -> Result<Question, RepositoryError> {
        Repository::with_write_lock(&self.root, || self.insert(draft, false))
    }
    /// Create a task in the checkout that owns the confirmation.
    /// # Errors
    /// Refuses an invalid or unwritable task.
    pub fn new_pull_ticket(&self, title: String, url: &str) -> Result<String, RepositoryError> {
        Repository::write(&self.root, |repo| {
            let mut ticket = repo.new_task(title, None)?;
            ticket.body.push_str(url);
            Ok(ticket)
        })
        .map(|ticket| ticket.id)
    }

    /// Accept the displayed confirmation only while its ticket is still open.
    /// # Errors
    /// Refuses a stale card, inactive ticket or failed publication.
    pub fn accept_pull(&self, card: &Question, url: &str) -> Result<Question, RepositoryError> {
        Repository::with_write_lock(&self.root, || {
            let repo = Repository::load(&self.root)?;
            if !card.open_confirmation(url)
                || card
                    .evidence
                    .iter()
                    .any(|item| item != url && item.contains("/pull/"))
                || repo.open_ticket(&card.header.ticket).is_none()
            {
                return Err(invalid(
                    &self.root,
                    "no open pull confirmation on an active ticket",
                ));
            }
            self.publish_locked(
                &card.header.id,
                Action::Accept,
                Some(crate::Role::Owner),
                Some(card),
            )
            .map(|change| change.question)
        })
    }

    /// Publish a new merge confirmation already answered by the owner in the window.
    /// # Errors
    /// Refuses stale selections, invalid tickets and publication failures. Existing
    /// confirmations must instead go through `respond` with the displayed card.
    pub fn approve_pull(&self, ticket: String, url: String) -> Result<Question, RepositoryError> {
        Repository::with_write_lock(&self.root, || {
            if self
                .list()?
                .iter()
                .any(|q| q.approves(&url) || q.open_confirmation(&url))
            {
                return Err(invalid(
                    &self.root,
                    "confirmation changed; refresh before approving",
                ));
            }
            self.insert(
                Draft {
                    ticket,
                    title: "Merge PR?".into(),
                    kind: super::Kind::Confirm,
                    options: Vec::new(),
                    recommendation: Some("yes".into()),
                    asked_by: None,
                    ask: "Merge this pull request?".into(),
                    evidence: vec![url],
                },
                true,
            )
        })
    }
    fn insert(&self, draft: Draft, accept: bool) -> Result<Question, RepositoryError> {
        let repo = Repository::load(&self.root)?;
        if repo.get(&draft.ticket).is_none()
            || (accept && repo.open_ticket(&draft.ticket).is_none())
            || !draft.ticket.starts_with(&format!("{}-", self.prefix))
        {
            return Err(invalid(&self.root, "unknown question ticket"));
        }
        let dir = self.directory()?;
        let random = getrandom::u64().map_err(|e| invalid(&dir, e.to_string()))?;
        let id = format!("{}-q-{random:016x}", self.prefix);
        let mut q = Question::create(id, draft).map_err(|e| io(&dir, e))?;
        if accept {
            q.apply(Action::Accept, Some(crate::Role::Owner))
                .map_err(|e| io(&dir, e))?;
        }
        fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
        self.save(&q, None)?;
        Ok(q)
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
        self.publish(id, action, role, None)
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
        )
    }
    fn publish(
        &self,
        id: &str,
        action: Action,
        role: Option<crate::Role>,
        expected: Option<&Question>,
    ) -> Result<Change, RepositoryError> {
        Repository::with_write_lock(&self.root, || {
            self.publish_locked(id, action, role, expected)
        })
    }
    fn publish_locked(
        &self,
        id: &str,
        action: Action,
        role: Option<crate::Role>,
        expected: Option<&Question>,
    ) -> Result<Change, RepositoryError> {
        let (mut question, original) = self.read(id)?;
        if expected.is_some_and(|card| card != &question) {
            return Err(invalid(
                &self.root,
                "question changed; read it again before responding",
            ));
        }
        let path = self.path(id)?;
        let next = question.apply(action, role).map_err(|e| io(&path, e))?;
        let mut notification = None;
        for effect in next.effects {
            match effect {
                Effect::RecordAnswer | Effect::ClearAnswer => {}
                Effect::Publish => self.save(&question, Some(&original))?,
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
        let path = self.path(&q.header.id)?;
        let text = q.encode().map_err(|e| io(&path, e))?;
        if Question::decode(&text).map_err(|e| io(&path, e))? != *q {
            return Err(invalid(&path, "question failed round trip"));
        }
        Repository::publish(
            &path,
            &text,
            original.is_some(),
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
