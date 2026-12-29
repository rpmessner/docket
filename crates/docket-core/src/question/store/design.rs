use super::{Question, Questions, Repository, RepositoryError, invalid, io};
use crate::{
    forge,
    question::{DesignOptions, DesignVerdict, Kind, State, design::segment},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

impl Questions {
    pub(super) fn enough_option_captures(&self, ticket: &str, draft: &super::Draft) -> bool {
        use crate::evidence::{Source, valid_local_path};

        let source = Source::for_repo(&self.root);
        let captures: BTreeSet<_> = draft
            .evidence
            .iter()
            .filter(|item| match source {
                Source::Local => valid_local_path(item),
                Source::PrAssets => forge::design_asset(item).is_some_and(|(_, stem)| {
                    stem.split_once('/').is_some_and(|(id, path)| {
                        id == ticket
                            && path
                                .split_once('/')
                                .is_some_and(|(change, file)| segment(change) && segment(file))
                    })
                }),
            })
            .map(|item| source.canonical_key(item))
            .collect();
        captures.len() >= draft.options.len()
    }

    pub(crate) fn origin(root: &std::path::Path) -> Result<forge::Repo, RepositoryError> {
        let mut git = Repository::checkout_git(root);
        git.args(["remote", "get-url", "--all", "origin"]);
        let output = docket_platform::checkout::run(root, None, Duration::from_secs(3), 65536, git)
            .map_err(|e| io(root, e))?;
        let bad = || invalid(root, "design requires one GitHub origin");
        let urls = std::str::from_utf8(&output.stdout).map_err(|_err| bad())?;
        if !output.status.success() || urls.lines().count() != 1 {
            return Err(bad());
        }
        forge::design_origin(urls.trim()).ok_or_else(bad)
    }

    // Each (ticket, predecessor) has at most one successor. Walk from each
    // root, consuming every edge exactly once; leftover edges include cycles.
    pub(super) fn validate_chains(
        &self,
        rows: &[Question],
        proposal: Option<&Question>,
    ) -> Result<(), RepositoryError> {
        let mut edges = BTreeMap::new();
        let mut tickets = BTreeSet::new();
        let source = crate::evidence::Source::for_repo(&self.root);
        let saved = rows.iter().filter(|q| q.header.kind == Kind::Design);
        if source.is_local() {
            let not_local = |q: &Question| {
                !q.header
                    .design_options
                    .as_ref()
                    .is_some_and(DesignOptions::all_local)
            };
            if let Some(first) = saved
                .clone()
                .filter(|q| not_local(q))
                .min_by_key(|q| (&q.header.created, &q.header.id))
            {
                return Err(invalid(
                    &self.root,
                    format!(
                        "Saved design question {} uses pr-assets URLs. Turn on local_design_pictures only before a project's first design question.",
                        first.header.id
                    ),
                ));
            }
            if proposal.is_some_and(not_local) {
                return Err(invalid(
                    &self.root,
                    "design images must be local paths to PNGs inside the ticket checkout",
                ));
            }
        }
        let mut origin = None;
        for q in saved.chain(proposal) {
            let h = &q.header;
            if !source.is_local() {
                let home = match &origin {
                    Some(home) => home,
                    None => origin.insert(Self::origin(&self.root)?),
                };
                if !h
                    .design_options
                    .as_ref()
                    .is_some_and(|mapping| mapping.same_repo(home))
                {
                    return Err(invalid(&self.root, "design images must match origin"));
                }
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

    // Local holds already own the repository write lock. Validate the chain
    // without acquiring it again; a hold needs status, not approval.
    pub(crate) fn show_locked(&self, id: &str) -> Result<Question, RepositoryError> {
        let (q, _) = self.read(id)?;
        if q.header.kind == Kind::Design {
            self.current(&q)?;
        }
        Ok(q)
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
