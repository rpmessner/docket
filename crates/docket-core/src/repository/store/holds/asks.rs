use super::{Repository, RepositoryError, Status, invalid};
use crate::{
    question::{Question, Questions, State},
    steps::{self, Steps},
};
use std::path::Path;

// Open handles before taking the store lock (open loads the repository).
// Read records against the locked snapshot, never recursively load it.
pub(super) struct Asks {
    questions: Option<Questions>,
    steps: Steps,
}

impl Asks {
    pub(super) fn open(root: &Path) -> Result<Self, RepositoryError> {
        let main = Repository::main_checkout(root)?;
        let questions = main
            .join("docket.toml")
            .is_file()
            .then(|| Questions::open(root))
            .transpose()?;
        Ok(Self {
            questions,
            steps: Steps::open(root)?,
        })
    }

    pub(super) fn lookup(&self, repo: &Repository, id: &str) -> Option<(Status, String)> {
        self.lookup_with(repo, id, Questions::show)
    }

    pub(super) fn lookup_locked(&self, repo: &Repository, id: &str) -> Option<(Status, String)> {
        self.lookup_with(repo, id, Questions::show_locked)
    }

    fn lookup_with(
        &self,
        repo: &Repository,
        id: &str,
        show: fn(&Questions, &str) -> Result<Question, RepositoryError>,
    ) -> Option<(Status, String)> {
        if id.split_once('-')?.1.starts_with("q-") {
            let Ok(q) = show(self.questions.as_ref()?, id) else {
                return None;
            };
            let status = match q.header.status {
                State::Answered | State::Withdrawn => Status::Closed,
                State::Open => Status::Open,
                State::Absent | State::SetAside | State::NeedsEvidence => return None,
            };
            Some((status, q.header.title))
        } else {
            let Ok(records) = self.steps.records(repo) else {
                return None;
            };
            let step = records.into_iter().find(|s| s.id == id)?;
            let status = if step.state == steps::State::Open {
                Status::Open
            } else {
                Status::Closed
            };
            Some((status, step.instruction))
        }
    }

    pub(super) fn open_ids(
        &self,
        repo: &Repository,
    ) -> Result<Vec<(String, String)>, RepositoryError> {
        let mut ids = Vec::new();
        if let Some(questions) = &self.questions {
            for q in questions.list()? {
                if q.header.status == State::Open
                    && let Some(ticket) = q.header.ticket
                {
                    ids.push((ticket, q.header.id));
                }
            }
        }
        for step in self.steps.records(repo)? {
            if step.state == steps::State::Open
                && let Some(ticket) = step.ticket
            {
                ids.push((ticket, step.id));
            }
        }
        Ok(ids)
    }

    pub(super) fn check_owner(
        &self,
        repo: &Repository,
        id: &str,
        reason: &str,
    ) -> Result<(), RepositoryError> {
        if let Some((_, ask)) = self
            .open_ids(repo)?
            .into_iter()
            .find(|(ticket, _)| ticket == id)
        {
            return Err(invalid(
                &repo.root,
                format!("{id} is already accounted for by {ask}. No owner hold is needed."),
            ));
        }
        let first = reason
            .trim_start()
            .split(|c: char| !c.is_alphabetic())
            .next()
            .unwrap_or_default();
        if matches!(
            first.to_ascii_lowercase().as_str(),
            "waits" | "waiting" | "blocked" | "pending"
        ) {
            return Err(invalid(
                &repo.root,
                "The owner sees --reason as an instruction. Say what to do and what to expect.",
            ));
        }
        Ok(())
    }
}
