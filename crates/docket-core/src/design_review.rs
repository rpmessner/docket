//! Evidence for marked pull requests. A review is derived, never a receipt.
mod body;
#[cfg(test)]
mod tests;
mod verify;
use crate::{
    Repository, RepositoryError, evidence, forge,
    question::{Action, Kind, Questions, State},
};
use body::Body;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

/// PR bodies are UTF-8; measure bytes, not characters, before parsing Markdown.
pub const PULL_BODY_LIMIT: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
struct Pick {
    identity: String,
    answered: Option<String>,
    changes: Vec<String>,
    new_changes: BTreeSet<String>,
    proposal_images: Vec<String>,
}

/// Marked tickets, including ones without a current owner pick.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Designs {
    marked: BTreeMap<String, Option<Pick>>,
    wording: BTreeMap<String, (String, Option<String>)>,
    known: BTreeSet<String>,
    specified: BTreeMap<String, String>,
    origin: Option<forge::Repo>,
    source: evidence::Source,
    root: Option<PathBuf>,
    unreadable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub key: String,
    pub description: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub key: String,
    pub side: &'static str,
    pub url: String,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Gap {
    pub subject: String,
    pub item: &'static str,
    pub reason: String,
}
impl std::fmt::Display for Gap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if !self.subject.is_empty() {
            write!(f, "{}: ", self.subject)?;
        }
        write!(f, "{} {}", self.reason, self.item)
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Review {
    pub source: evidence::Source,
    pub tickets: Vec<String>,
    pub unreadable: bool,
    pub changes: Vec<Change>,
    pub gaps: Vec<Gap>,
    pub images: Vec<Capture>,
    // Retain the exact approval inputs for the pre-publication comparison.
    identities: Vec<(String, Option<String>)>,
}

fn branch_ids(branch: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for word in branch.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
    {
        let mut parts = word.split('-').peekable();
        while let Some(prefix) = parts.next() {
            if let Some(code) = parts.peek() {
                let id = format!("{prefix}-{code}");
                if crate::valid_id(&id) {
                    ids.insert(id);
                }
            }
        }
    }
    ids
}

impl Designs {
    #[must_use]
    pub const fn source(&self) -> evidence::Source {
        self.source
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.marked.is_empty() && self.specified.is_empty()
    }

    fn requires_review(&self, id: &str) -> bool {
        self.marked.contains_key(id) || self.specified.contains_key(id)
    }

    /// Whether any reviewed ticket had its look chosen from pictures.
    fn picked(&self, review: &Review) -> bool {
        review.tickets.is_empty()
            || review
                .tickets
                .iter()
                .any(|id| !self.specified.contains_key(id))
    }

    /// Load main-checkout labels. A question read failure affects only marked pulls.
    /// # Errors
    /// Fails closed on unreadable tickets or an invalid checkout.
    pub fn load(root: &Path) -> Result<Self, RepositoryError> {
        let main = Repository::main_checkout(&Repository::discover(root)?)?;
        let repo = Repository::load(&main)?;
        let mut designs = Self {
            source: evidence::Source::for_repo(&main),
            root: Some(main.clone()),
            ..Self::default()
        };
        for t in repo.list(None, None) {
            designs.known.insert(t.id.clone());
            if t.labels.iter().any(|l| l == "design") {
                designs.marked.insert(t.id.clone(), None);
            } else if let Some(crate::work_approval::Visual::Specified(quote)) =
                crate::work_approval::check(t).visual
            {
                designs.specified.insert(t.id.clone(), quote);
            }
        }
        // An unavailable origin must block specified evidence, not unrelated pulls.
        if designs.source == evidence::Source::PrAssets
            && !designs.specified.is_empty()
            && let Ok(origin) = Questions::origin(&main)
        {
            designs.origin = Some(origin);
        }
        if !designs.marked.is_empty() && designs.read_picks(&main).is_err() {
            designs.unreadable = true;
        }
        Ok(designs)
    }

    fn read_picks(&mut self, main: &Path) -> Result<(), RepositoryError> {
        let rows = Questions::open(main)?.list()?;
        let previous: BTreeSet<_> = rows
            .iter()
            .filter_map(|q| q.header.supersedes.as_ref())
            .collect();
        let pictured: BTreeSet<_> = rows
            .iter()
            .filter(|q| q.header.kind == Kind::Design)
            .filter_map(|q| q.header.ticket.as_ref())
            .collect();
        for q in &rows {
            let h = &q.header;
            // Text answers are owner-only transitions; legacy text history has no role field.
            if let Some(id) = &h.ticket
                && self.marked.contains_key(id)
                && !pictured.contains(id)
                && !previous.contains(&h.id)
                && h.kind == Kind::Text
                && h.status == State::Answered
                && let Some(Action::Write(text)) = &h.answer
            {
                self.wording
                    .insert(id.clone(), (format!("{} {text}", h.id), h.answered.clone()));
            }
            if h.kind != Kind::Design || previous.contains(&h.id) {
                continue;
            }
            let Some(slot) = h.ticket.as_ref().and_then(|id| self.marked.get_mut(id)) else {
                continue;
            };
            let verdict = q
                .verdict(true)
                .map_err(|e| crate::repository::io(main, e))?;
            if let Some(option) = verdict.approved_option
                && let Some(options) = &h.design_options
                && let Some(changes) = options.changes(&option)
            {
                let changes: Vec<_> = changes.map(|(name, _)| name.to_owned()).collect();
                let named_sides = options.named_sides();
                let new_changes = changes
                    .iter()
                    .filter(|name| named_sides && options.shared_before(name).is_none())
                    .cloned()
                    .collect();
                *slot = Some(Pick {
                    identity: format!("{} {} {option}", h.id, verdict.proposal),
                    answered: h.answered.clone(),
                    changes,
                    new_changes,
                    proposal_images: q.evidence.clone(),
                });
            }
        }
        Ok(())
    }

    /// Only the Summary ticket declarations and exact branch IDs identify work.
    #[must_use]
    pub fn check(&self, source: &str, branch: &str, slug: &str, base: &str, head: &str) -> Review {
        let Ok(body) = Body::parse(source) else {
            return Review::oversized(self.source);
        };
        let mut result = self.review(&body, branch_ids(branch), slug, base, head);
        if result
            .tickets
            .iter()
            .any(|id| self.specified.contains_key(id))
            && !result.unreadable
        {
            result.check_rows(&body, self.picked(&result));
        }
        result
    }

    fn review(
        &self,
        body: &Body,
        mut ids: BTreeSet<String>,
        slug: &str,
        base: &str,
        head: &str,
    ) -> Review {
        let mut result = Review {
            source: self.source,
            ..Review::default()
        };
        let listed: BTreeSet<_> = body.tickets.iter().flatten().cloned().collect();
        ids.extend(listed.iter().cloned());
        let marked: Vec<_> = ids.iter().filter(|id| self.requires_review(id)).collect();
        let specified = ids
            .iter()
            .filter(|id| self.specified.contains_key(*id))
            .count();
        // The ticket already says the owner described the look, so the pull
        // need not repeat it. A claim no ticket backs is still a gap.
        if body.specified > specified {
            result.gap("", "Design", "unexpected Specified");
        }
        if marked.is_empty() {
            if body.specified > 0 {
                result.tickets.extend(ids);
            }
            return result;
        }
        if self.unreadable && marked.len() > specified {
            result.unreadable = true;
            result.tickets = marked.into_iter().cloned().collect();
            result.gap("", "Design", "cannot read");
            return result;
        }
        for id in listed
            .difference(&self.known)
            .filter(|id| crate::valid_id(id))
        {
            result.gap(id, "Tickets", "unknown ticket in");
        }
        for id in ids
            .intersection(&self.known)
            .filter(|id| !self.requires_review(id) && !listed.contains(*id))
        {
            result.gap(id, "Tickets", "missing");
        }
        if body.ambiguous {
            result.gap("", "Summary or Evidence section", "duplicate");
        }
        if body.designs.keys().any(|id| !ids.contains(id)) {
            result.gap("", "Design", "unlisted ticket in");
        }
        let tickets_ok = matches!(body.tickets.as_slice(), [line]
            if line.len() == listed.len() && line.iter().all(|id| crate::valid_id(id)));
        let mut seen = BTreeSet::new();
        let needs_captures = marked.iter().any(|id| !self.wording.contains_key(*id));
        for id in marked {
            result.tickets.push(id.clone());
            if !listed.contains(id) {
                result.gap(id, "Tickets", "missing");
            } else if !tickets_ok {
                result.gap(id, "Tickets", "duplicate or invalid");
            }
            if let Some(quote) = self.specified.get(id) {
                result.identities.push((quote.clone(), None));
                if self.source == evidence::Source::PrAssets
                    && self
                        .origin
                        .as_ref()
                        .is_none_or(|repo| !repo.slug().eq_ignore_ascii_case(slug))
                {
                    result.gap(id, "Design", "missing or mismatched GitHub origin for");
                }
                if body.designs.contains_key(id) {
                    result.gap(id, "Design", "unexpected");
                }
                result.specified_changes(body, id, slug, &mut seen);
                continue;
            }
            self.check_approval(&mut result, body, id, slug, &mut seen);
        }
        if body
            .changes
            .keys()
            .any(|key| !result.changes.iter().any(|change| &change.key == key))
        {
            result.gap("", "Visual change", "unapproved name in");
        }
        if needs_captures {
            result.check_captures(body, base, head);
        }
        result
    }

    fn check_approval(
        &self,
        result: &mut Review,
        body: &Body,
        id: &str,
        slug: &str,
        seen: &mut BTreeSet<String>,
    ) {
        if let Some(answer) = self.wording.get(id) {
            result.identities.push(answer.clone());
            if body.designs.contains_key(id) {
                result.gap(id, "Design", "unexpected");
            }
            return;
        }
        let Some(Some(pick)) = self.marked.get(id) else {
            result.gap(id, "Design", "missing current approval for");
            return;
        };
        result
            .identities
            .push((pick.identity.clone(), pick.answered.clone()));
        if let Some(entries) = body.designs.get(id) {
            if !matches!(entries.as_slice(), [v] if v == &pick.identity) {
                result.gap(id, "Design", "stale or duplicate");
            }
        } else {
            result.gap(id, "Design", "missing");
        }
        for name in &pick.changes {
            result.change(body, id, name, slug, Some(pick), seen);
        }
    }
}
impl Review {
    fn oversized(source: evidence::Source) -> Self {
        let mut result = Self {
            source,
            ..Self::default()
        };
        result.gap("", "PR body", "64 KiB size limit exceeded for");
        result
    }

    fn gap(&mut self, subject: &str, item: &'static str, reason: &str) {
        self.gaps.push(Gap {
            subject: subject.into(),
            item,
            reason: reason.into(),
        });
    }

    fn check_captures(&mut self, body: &Body, base: &str, head: &str) {
        if body.captures.is_empty() {
            self.gap("", "Captured", "missing");
        } else if !crate::pull::valid_head(base)
            || !crate::pull::valid_head(head)
            || !matches!(body.captures.as_slice(), [s] if s == &format!("{base} {head}"))
        {
            self.gap("", "Captured", "stale or duplicate");
        }
    }

    fn check_rows(&mut self, body: &Body, picked: bool) {
        for key in body.rows.keys() {
            // When the owner described the look rather than picking pictures, a
            // row naming no ticket ("List") is an extra picture, not a claim.
            if !picked && !key.contains('/') {
                continue;
            }
            if !self.changes.iter().any(|change| &change.key == key) {
                self.gap(key, "Evidence", "unapproved name in");
            }
        }
    }

    fn specified_changes(
        &mut self,
        body: &Body,
        id: &str,
        slug: &str,
        seen: &mut BTreeSet<String>,
    ) {
        let prefix = format!("{id}/");
        // The picture table names the changes; a description line is optional.
        let names: BTreeSet<_> = body
            .changes
            .keys()
            .chain(body.rows.keys())
            .filter_map(|key| key.strip_prefix(&prefix))
            .filter(|name| crate::question::design::segment(name))
            .collect();
        if names.is_empty() {
            self.gap(id, "Visual change", "missing");
        }
        for name in names {
            self.change(body, id, name, slug, None, seen);
        }
    }

    fn change(
        &mut self,
        body: &Body,
        id: &str,
        name: &str,
        slug: &str,
        pick: Option<&Pick>,
        seen: &mut BTreeSet<String>,
    ) {
        let key = format!("{id}/{name}");
        let description = body.changes.get(&key).and_then(|v| match v.as_slice() {
            [text] if !text.is_empty() => Some(text.clone()),
            _ => None,
        });
        let repeated = body.changes.get(&key).is_some_and(|v| v.len() > 1);
        if description.is_none() && (pick.is_some() || repeated) {
            let why = if repeated { "duplicate" } else { "missing" };
            self.gap(&key, "Visual change", why);
        }
        self.changes.push(Change {
            key: key.clone(),
            description,
        });
        let Some(rows) = body.rows.get(&key) else {
            for side in ["Before", "After"] {
                self.gap(&key, side, "missing");
            }
            return;
        };
        for (index, row) in rows.iter().enumerate() {
            for (side, cell) in ["Before", "After"].into_iter().zip(row) {
                let source = self.source;
                let reason = match cell.images.as_slice() {
                    [] if side == "Before"
                        && cell.marked_new
                        && pick.is_some_and(|pick| pick.new_changes.contains(name)) =>
                    {
                        continue;
                    }
                    [] => "missing",
                    [url] if !source.valid_review_image(url, id, name, slug) => "invalid",
                    [url]
                        if pick.is_some_and(|pick| {
                            pick.proposal_images.iter().any(|proposal| {
                                source.canonical_key(proposal) == source.canonical_key(url)
                            })
                        }) =>
                    {
                        "proposal image reused for"
                    }
                    [url] if !seen.insert(source.canonical_key(url).to_owned()) => "duplicate",
                    [url] => {
                        self.images.push(Capture {
                            key: key.clone(),
                            side,
                            url: url.clone(),
                        });
                        continue;
                    }
                    _ => "ambiguous",
                };
                if rows.len() > 1 {
                    self.gap(
                        &key,
                        side,
                        &format!("row {}: {reason}", index.saturating_add(1)),
                    );
                } else {
                    self.gap(&key, side, reason);
                }
            }
        }
    }
}
