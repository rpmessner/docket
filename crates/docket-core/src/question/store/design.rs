use super::{Question, Questions, Repository, RepositoryError, invalid, io};
use crate::{
    forge::Remote,
    question::{DesignOptions, DesignVerdict, Kind, State},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

impl Questions {
    fn origin_home(&self) -> Result<String, RepositoryError> {
        let mut git = Repository::checkout_git(&self.root);
        git.args(["remote", "get-url", "--all", "origin"]);
        let output =
            docket_platform::checkout::run(&self.root, None, Duration::from_secs(3), 65536, git)
                .map_err(|e| io(&self.root, e))?;
        let bad = || invalid(&self.root, "design requires one GitHub origin");
        let urls = std::str::from_utf8(&output.stdout).map_err(|_err| bad())?;
        if !output.status.success() || urls.lines().count() != 1 {
            return Err(bad());
        }
        let origin = urls.trim().trim_end_matches('/');
        let Remote::Hosted(repo) = Remote::parse(origin) else {
            return Err(bad());
        };
        let base = origin.strip_suffix(".git").unwrap_or(origin);
        if base != repo.home()
            && base != format!("git@github.com:{}", repo.slug())
            && base != format!("ssh://git@github.com/{}", repo.slug())
        {
            return Err(bad());
        }
        Ok(repo.home())
    }

    // Each (ticket, predecessor) has at most one successor. Walk from each
    // root, consuming every edge exactly once; leftover edges include cycles.
    pub(super) fn validate_chains(&self, rows: &[Question]) -> Result<(), RepositoryError> {
        let mut edges = BTreeMap::new();
        let mut tickets = BTreeSet::new();
        let mut origin = None;
        for q in rows.iter().filter(|q| q.header.kind == Kind::Design) {
            let h = &q.header;
            let home = match &origin {
                Some(home) => home,
                None => origin.insert(self.origin_home()?),
            };
            if !h
                .design_options
                .as_ref()
                .is_some_and(|mapping| mapping.same_repo(home))
            {
                return Err(invalid(&self.root, "design images must match origin"));
            }
            let ticket = h.ticket.as_deref();
            tickets.insert(ticket);
            if edges.insert((ticket, h.supersedes.as_deref()), h).is_some() {
                return Err(invalid(&self.root, "duplicate first design or fork"));
            }
        }
        for ticket in tickets {
            let mut predecessor = None;
            while let Some(h) = edges.remove(&(ticket, predecessor)) {
                predecessor = Some(h.id.as_str());
                if !matches!(h.status, State::Answered | State::Withdrawn)
                    && edges.contains_key(&(ticket, predecessor))
                {
                    return Err(invalid(
                        &self.root,
                        "withdraw unanswered design before replacing it",
                    ));
                }
            }
        }
        if !edges.is_empty() {
            return Err(invalid(&self.root, "broken design chain"));
        }
        Ok(())
    }

    pub(super) fn current(&self, q: &Question) -> Result<bool, RepositoryError> {
        let rows = self.list()?;
        if !rows.contains(q) {
            return Err(invalid(&self.root, "design changed; refresh"));
        }
        Ok(!rows
            .iter()
            .any(|row| row.header.supersedes.as_ref() == Some(&q.header.id)))
    }

    /// Read the current verdict, never a stored assertion of approval.
    /// # Errors
    /// Refuses unreadable records, lock conflicts and invalid proposal chains.
    pub fn show_with_design(
        &self,
        id: &str,
    ) -> Result<(Question, Option<DesignVerdict>), RepositoryError> {
        let (q, _) = self.read(id)?;
        if q.header.kind != Kind::Design {
            return Ok((q, None));
        }
        Repository::with_write_lock(&self.root, || {
            let verdict = q
                .verdict(self.current(&q)?)
                .map_err(|e| io(&self.root, e))?;
            Ok((q, Some(verdict)))
        })
    }

    /// # Errors
    /// Rejects non-design drafts, invalid images, stale predecessors and publication errors.
    pub fn create_design(
        &self,
        draft: super::Draft,
        options: DesignOptions,
        supersedes: Option<String>,
    ) -> Result<Question, RepositoryError> {
        if draft.kind != Kind::Design {
            return Err(invalid(&self.root, "expected design question"));
        }
        Repository::with_write_lock(&self.root, || {
            self.insert(draft, None, Some((options, supersedes)))
        })
    }
}
