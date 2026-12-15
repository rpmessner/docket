//! Evidence for marked pull requests. A review is derived, never a receipt.
mod body;
#[cfg(test)]
mod tests;
mod verify;
use crate::{
    Repository, RepositoryError, forge,
    question::{Kind, Questions},
};
use body::Body;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Debug, PartialEq, Eq)]
struct Pick {
    identity: String,
    answered: Option<String>,
    changes: Vec<String>,
    proposal_images: Vec<String>,
}

/// Marked tickets, including ones without a current owner pick.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Designs {
    marked: BTreeMap<String, Option<Pick>>,
    known: BTreeSet<String>,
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
    pub fn is_empty(&self) -> bool {
        self.marked.is_empty()
    }

    /// Load main-checkout labels. A question read failure affects only marked pulls.
    /// # Errors
    /// Fails closed on unreadable tickets or an invalid checkout.
    pub fn load(root: &Path) -> Result<Self, RepositoryError> {
        let main = Repository::main_checkout(&Repository::discover(root)?)?;
        let repo = Repository::load(&main)?;
        let mut designs = Self::default();
        for t in repo.list(None, None) {
            designs.known.insert(t.id.clone());
            if t.labels.iter().any(|l| l == "design") {
                designs.marked.insert(t.id.clone(), None);
            }
        }
        if !designs.is_empty() && designs.read_picks(&main).is_err() {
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
        for q in &rows {
            let h = &q.header;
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
                && let Some(changes) = h.design_options.as_ref().and_then(|o| o.changes(&option))
            {
                *slot = Some(Pick {
                    identity: format!("{} {} {option}", h.id, verdict.proposal),
                    answered: h.answered.clone(),
                    changes: changes.map(|(name, _)| name.to_owned()).collect(),
                    proposal_images: q.evidence.clone(),
                });
            }
        }
        Ok(())
    }

    /// Only the Summary ticket declarations and exact branch IDs identify work.
    #[must_use]
    pub fn check(&self, source: &str, branch: &str, slug: &str, base: &str, head: &str) -> Review {
        if self.is_empty() {
            return Review::default();
        }
        self.review(&Body::parse(source), branch_ids(branch), slug, base, head)
    }

    fn review(
        &self,
        body: &Body,
        mut ids: BTreeSet<String>,
        slug: &str,
        base: &str,
        head: &str,
    ) -> Review {
        let mut result = Review::default();
        let listed: BTreeSet<_> = body.tickets.iter().flatten().cloned().collect();
        ids.extend(listed.iter().cloned());
        let marked: Vec<_> = ids
            .iter()
            .filter_map(|id| Some((id, self.marked.get(id)?)))
            .collect();
        if marked.is_empty() {
            return result;
        }
        if self.unreadable {
            result.unreadable = true;
            result.tickets = marked.into_iter().map(|(id, _)| id.clone()).collect();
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
            .filter(|id| !self.marked.contains_key(*id) && !listed.contains(*id))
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
        for (id, pick) in marked {
            result.tickets.push(id.clone());
            if !listed.contains(id) {
                result.gap(id, "Tickets", "missing");
            } else if !tickets_ok {
                result.gap(id, "Tickets", "duplicate or invalid");
            }
            let Some(pick) = pick else {
                result.gap(id, "Design", "missing current approval for");
                continue;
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
                result.change(body, id, name, slug, pick, &mut seen);
            }
        }
        if body
            .changes
            .keys()
            .any(|key| !result.changes.iter().any(|change| &change.key == key))
        {
            result.gap("", "Visual change", "unapproved name in");
        }
        if body.captures.is_empty() {
            result.gap("", "Captured", "missing");
        } else if !crate::pull::valid_head(base)
            || !crate::pull::valid_head(head)
            || !matches!(body.captures.as_slice(), [s] if s == &format!("{base} {head}"))
        {
            result.gap("", "Captured", "stale or duplicate");
        }
        if result.images.len() > 16 {
            result.gap("", "screenshots", "more than 16");
        }
        result
    }
}
// GitHub ignores case in the repository slug. The pinned path is case-sensitive.
fn asset_key(url: &str) -> &str {
    url.split_once("/blob/").map_or(url, |(_, path)| path)
}

impl Review {
    fn gap(&mut self, subject: &str, item: &'static str, reason: &str) {
        self.gaps.push(Gap {
            subject: subject.into(),
            item,
            reason: reason.into(),
        });
    }
    fn change(
        &mut self,
        body: &Body,
        id: &str,
        name: &str,
        slug: &str,
        pick: &Pick,
        seen: &mut BTreeSet<String>,
    ) {
        let key = format!("{id}/{name}");
        let description = body.changes.get(&key).and_then(|v| match v.as_slice() {
            [text] if !text.is_empty() => Some(text.clone()),
            _ => None,
        });
        if description.is_none() {
            let why = if body.changes.get(&key).is_some_and(|v| v.len() > 1) {
                "duplicate"
            } else {
                "missing"
            };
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
                let reason = match cell.images.as_slice() {
                    [] => "missing",
                    [url]
                        if !crate::question::design::image(url, id, name)
                            || !forge::design_asset(url)
                                .is_some_and(|(repo, _)| repo.eq_ignore_ascii_case(slug)) =>
                    {
                        "invalid"
                    }
                    [url]
                        if pick
                            .proposal_images
                            .iter()
                            .any(|proposal| asset_key(proposal) == asset_key(url)) =>
                    {
                        "proposal image reused for"
                    }
                    [url] if !seen.insert(asset_key(url).to_owned()) => "duplicate",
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
