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
        let path = Records::Questions.source(&self.root, id)?;
        let text = crate::repository::read_record(&path)?;
        Ok((Self::decode(&path, &self.prefix, &text)?, text))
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
        self.validate_chains(&questions)?;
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
        Repository::with_write_lock(&self.root, || self.insert(draft, None, None))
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
        if let Some(id) = &draft.ticket
            && (!id.starts_with(&format!("{}-", self.prefix))
                || Repository::load(&self.root)?.get(id).is_none())
        {
            return Err(invalid(&self.root, "unknown question ticket"));
        }
        let dir = self.directory()?;
        let random = getrandom::u64().map_err(|e| invalid(&dir, e.to_string()))?;
        let id = format!("{}-q-{random:016x}", self.prefix);
        let mut q = Question::create(id, draft).map_err(|e| io(&dir, e))?;
        if let Some((options, supersedes)) = design {
            q.header.design_options = Some(options);
            q.header.supersedes = supersedes;
            let mut rows = self.list()?;
            rows.push(q.clone());
            self.validate_chains(&rows)?;
        }
        if let Some(head) = head {
            q.apply(Action::Accept, Some(crate::Role::Owner))
                .map_err(|e| io(&dir, e))?;
            q.bind_head(head).map_err(|e| io(&dir, e))?;
        }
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
            self.publish_locked(id, action, role, expected, None)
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
            let mut change = self.prepare(question, action, Some(crate::Role::Owner))?;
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
    ) -> Result<Change, RepositoryError> {
        let (question, original) = self.read(id)?;
        if expected.is_some_and(|card| card != &question) {
            return Err(invalid(
                &self.root,
                "question changed; read it again before responding",
            ));
        }
        let mut change = self.prepare(question, action, role)?;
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
    ) -> Result<Change, RepositoryError> {
        if question.header.kind == super::Kind::Design && !self.current(&question)? {
            return Err(invalid(&self.root, "superseded design is read-only"));
        }
        let id = question.header.id.clone();
        let path = self.directory()?.join(format!("{id}.md"));
        let next = question.apply(action, role).map_err(|e| io(&path, e))?;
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
