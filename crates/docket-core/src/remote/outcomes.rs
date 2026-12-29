use super::{Pull, Request, digest};
use crate::{
    coordinator::{Config, Notices, Route},
    forge, herdr,
};
use docket_platform::checkout;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io, path::Path, time::Duration};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PullOutcome {
    pub url: String,
    pub op: String,
    pub closed_at: i64,
    pub version: Option<String>,
}

#[derive(Deserialize)]
struct ResultRow {
    #[serde(flatten)]
    pull: Pull,
    state: String,
    #[serde(rename = "closedAt")]
    closed_at: String,
}

fn github(root: &Path, command: std::process::Command) -> Result<Vec<u8>, &'static str> {
    forge::response(checkout::run(
        root,
        None,
        Duration::from_secs(8),
        forge::LIST_LIMIT,
        command,
    ))
}

fn origin(root: &Path) -> Result<forge::Repo, &'static str> {
    crate::Repository::code_remote(root)
        .ok_or("No GitHub remote")?
        .repo()
        .cloned()
        .ok_or("Not a GitHub checkout")
}

struct Routes {
    notices: Notices,
    fallback: Route,
}

impl Routes {
    fn new(root: &Path, config: &Config, snapshot: &io::Result<herdr::Snapshot>) -> Self {
        Self {
            notices: config.notices(root, snapshot),
            fallback: config.resolve_pull(root, snapshot),
        }
    }

    fn review(
        &self,
        repo: &forge::Repo,
        row: ResultRow,
    ) -> Result<(PullOutcome, &Route), &'static str> {
        let pull = row.pull;
        if pull.number == 0 || !repo.pull(pull.number).eq_ignore_ascii_case(&pull.url) {
            return Err("Unexpected GitHub pull URL");
        }
        let op = match row.state.as_str() {
            "MERGED" => "merged",
            "CLOSED" => "closed",
            _ => return Err("Not a pull outcome"),
        };
        let closed_at = row
            .closed_at
            .parse::<jiff::Timestamp>()
            .map_err(|_error| "Invalid closure time")?
            .as_second();
        let route = if self.notices.scoped() {
            self.notices.repair(&pull)
        } else {
            &self.fallback
        };
        let excluded = op == "merged"
            && self.notices.scoped()
            && (route.own_address().is_none() || route.address() == self.notices.repo.address());
        let version = if excluded || route.address().is_none() {
            None
        } else {
            Some(
                digest(&(&pull.url, op, &row.closed_at, &pull.oid, route))
                    .map_err(|_error| "Cannot version outcome")?,
            )
        };
        Ok((
            PullOutcome {
                url: pull.url,
                op: op.into(),
                closed_at,
                version,
            },
            route,
        ))
    }
}

/// # Errors
/// A failed GitHub read is not an empty baseline.
pub fn outcomes(
    root: &Path,
    config: &Config,
    snapshot: &io::Result<herdr::Snapshot>,
) -> Result<Vec<PullOutcome>, &'static str> {
    let repo = origin(root)?;
    let bytes = github(root, forge::recent_outcomes(&repo))?;
    let rows: Vec<ResultRow> =
        serde_json::from_slice(&bytes).map_err(|_error| "Invalid GitHub reply")?;
    let routes = Routes::new(root, config, snapshot);
    rows.into_iter()
        .map(|row| routes.review(&repo, row).map(|(result, _)| result))
        .collect()
}

/// Recent, confirmed merges for tickets named by the same association as review.
/// Projects without a forge remote have no merge evidence.
///
/// # Errors
/// Returns an error if configured GitHub outcomes cannot be read.
pub fn recent_merges(root: &Path) -> Result<BTreeMap<String, jiff::Timestamp>, &'static str> {
    let Some(repo) = crate::Repository::code_remote(root).and_then(|r| r.repo().cloned()) else {
        return Ok(BTreeMap::new());
    };
    let rows: Vec<ResultRow> =
        serde_json::from_slice(&github(root, forge::recent_outcomes(&repo))?)
            .map_err(|_error| "Invalid GitHub reply")?;
    let mut merged = BTreeMap::new();
    for row in rows.into_iter().filter(|row| row.state == "MERGED") {
        let p = row.pull;
        if p.number == 0 || !repo.pull(p.number).eq_ignore_ascii_case(&p.url) {
            return Err("Unexpected GitHub pull URL");
        }
        let at = row
            .closed_at
            .parse::<jiff::Timestamp>()
            .map_err(|_error| "Invalid closure time")?;
        for id in forge::review_tickets(&p.head, &p.body) {
            merged
                .entry(id)
                .and_modify(|old: &mut jiff::Timestamp| *old = (*old).max(at))
                .or_insert(at);
        }
    }
    Ok(merged)
}

fn configured(root: &Path) -> io::Result<Config> {
    let config = Config::read()?;
    if root.is_absolute()
        && (config
            .repos
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
            .any(|p| p == root)
            || config.watched_roots().iter().any(|p| p == root))
    {
        Ok(config)
    } else {
        Err(io::Error::other("Project changed"))
    }
}

pub(super) fn recheck(r: &Request, url: &str) -> io::Result<Route> {
    use io::Error;
    let root = Path::new(&r.project);
    let (slug, number) =
        forge::pull_identity(url).ok_or_else(|| Error::other("Invalid pull URL"))?;
    configured(root)?;
    let repo = origin(root).map_err(Error::other)?;
    if !slug.eq_ignore_ascii_case(repo.slug()) {
        return Err(Error::other("Project changed"));
    }
    let bytes = github(root, forge::pull_outcome(&repo, number)).map_err(Error::other)?;
    let row = serde_json::from_slice(&bytes)?;
    let routes = Routes::new(root, &configured(root)?, &herdr::snapshot());
    let (fresh, route) = routes.review(&repo, row).map_err(Error::other)?;
    if fresh.url != url || fresh.op != r.op || fresh.version.as_ref() != Some(&r.version) {
        return Err(Error::other("Pull or route changed"));
    }
    Ok(route.clone())
}
