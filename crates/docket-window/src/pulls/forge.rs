mod image;
mod row;
use super::{Duration, Path};
use docket_core::forge;
pub(super) use docket_core::forge::MAX_ROWS;
use docket_core::forge::{Remote, Repo, mentions, pull_identity};
use docket_platform::checkout;
pub(super) use image::{endpoint, fetch_image, immutable};
pub(super) use row::Pull;
use std::ffi::OsStr;

pub(super) const HOST: &str = "GitHub";

pub(super) fn heading(remote: &Remote) -> (String, Option<String>) {
    match remote {
        Remote::Missing => ("No remote".into(), None),
        Remote::Unsupported(host) => (format!("{host} is not supported yet ({HOST} only)"), None),
        Remote::Hosted(repo) => (format!("{} on {HOST} ↗", repo.slug()), Some(repo.pulls())),
    }
}

/// Called by the background model reader, independently of host availability.
pub(crate) fn checkout(root: &Path) -> Remote {
    checkout::remote_url(root).map_or(Remote::Missing, |url| Remote::parse(&url))
}

pub(super) fn repository_name(url: &str) -> Option<&str> {
    pull_identity(url)?.0.split_once('/').map(|(_, name)| name)
}

pub(super) type Listing = Result<Vec<Pull>, &'static str>;
const INVALID: &str = "Invalid gh response";

// Match the URL form recognized by the merge hook, including the displayed number.
fn identity(p: &Pull) -> bool {
    pull_identity(&p.url).is_some_and(|(_, n)| n == p.number)
}
#[derive(serde::Deserialize)]
struct Response {
    #[serde(flatten)]
    pull: Pull,
    body: String,
    files: Vec<File>,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    path: String,
    change_type: String,
}

impl Response {
    fn into_pull(self) -> Pull {
        let mut pull = self.pull;
        let mut added = std::collections::BTreeSet::new();
        let files = self
            .files
            .iter()
            .filter(|f| {
                matches!(
                    f.change_type.as_str(),
                    "ADDED" | "MODIFIED" | "RENAMED" | "COPIED"
                )
            })
            .filter_map(|f| {
                let id = f.path.strip_prefix("tickets/")?.strip_suffix(".md")?;
                if !docket_core::valid_id(id) {
                    return None;
                }
                if f.change_type == "ADDED" {
                    added.insert(id.to_owned());
                }
                Some(id.to_owned())
            })
            .collect();
        let ordered = [
            mentions(&pull.head_ref_name),
            mentions(&pull.title),
            mentions(&self.body),
            files,
        ];
        pull.screenshots = super::images::screenshot_count(&self.body);
        pull.body = self.body.into();
        pull.sources = super::Sources { ordered, added }.into();
        pull
    }
}
pub(super) fn parse(bytes: &[u8]) -> Listing {
    let responses: Vec<Response> = serde_json::from_slice(bytes).map_err(|_error| INVALID)?;
    let mut rows: Vec<Pull> = responses.into_iter().map(Response::into_pull).collect();
    let mut seen = std::collections::BTreeSet::new();
    if rows
        .iter()
        .any(|p| !identity(p) || !seen.insert(p.number) || p.age().is_none())
    {
        return Err(INVALID);
    }
    rows.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(rows)
}

pub(super) fn fetch(repo: &Repo, root: &Path, path: Option<&OsStr>, timeout: Duration) -> Listing {
    list(repo, root, path, timeout, None)
}

pub(super) const LIMITED: &str = "GitHub rate limit reached.";

fn graphql_reset(root: &Path, path: Option<&OsStr>) -> Option<i64> {
    #[derive(serde::Deserialize)]
    struct Quota {
        resources: Resources,
    }
    #[derive(serde::Deserialize)]
    struct Resources {
        graphql: Graphql,
    }
    #[derive(serde::Deserialize)]
    struct Graphql {
        remaining: u64,
        reset: i64,
    }
    let Ok(bytes) = run(
        root,
        path,
        Duration::from_secs(5),
        65_536,
        &["api", "rate_limit"],
    ) else {
        return None;
    };
    let Ok(quota) = serde_json::from_slice::<Quota>(&bytes) else {
        return None;
    };
    let graphql = quota.resources.graphql;
    (graphql.remaining == 0).then_some(graphql.reset)
}

pub(super) fn list(
    repo: &Repo,
    root: &Path,
    path: Option<&OsStr>,
    timeout: Duration,
    limit: Option<(&super::throttle::RateLimit, bool)>,
) -> Listing {
    let attempt = match limit {
        Some((limit, manual)) => Some((limit, limit.begin(manual).ok_or(LIMITED)?)),
        None => None,
    };
    let output = checkout::run(
        root,
        path,
        timeout,
        forge::LIST_LIMIT,
        forge::open_pulls(repo),
    );
    if let Some((limit, generation)) = attempt
        && let Ok(reply) = &output
        && !reply.status.success()
        && limit.observe(generation, &reply.stderr, || graphql_reset(root, path))
    {
        return Err(LIMITED);
    }
    forge::response(output)
        .and_then(|bytes| parse(&bytes))
        .map(|mut rows| {
            if let Some((limit, generation)) = attempt {
                limit.success(generation);
            }
            let names = forge::advisory_checks(root);
            for pull in &mut rows {
                pull.classify(&names);
            }
            rows
        })
}

fn run(
    root: &Path,
    path: Option<&OsStr>,
    timeout: Duration,
    limit: u64,
    args: &[&str],
) -> Result<Vec<u8>, &'static str> {
    forge::response(checkout::run(
        root,
        path,
        timeout,
        limit,
        forge::command(args),
    ))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(super) enum Outcome {
    Open,
    Merged,
    Closed,
}

pub(super) fn ahead(
    root: &Path,
    path: Option<&OsStr>,
    url: &str,
    from: &str,
    to: &str,
) -> Option<u64> {
    let (slug, _) = pull_identity(url)?;
    let endpoint = format!("repos/{slug}/compare/{from}...{to}?per_page=1");
    let Ok(bytes) = run(
        root,
        path,
        Duration::from_secs(5),
        64,
        &[
            "api",
            "--hostname",
            "github.com",
            &endpoint,
            "--jq",
            ".ahead_by",
        ],
    ) else {
        return None;
    };
    let Ok(count) = serde_json::from_slice(&bytes) else {
        return None;
    };
    Some(count)
}

pub(super) fn outcome(
    root: &Path,
    path: Option<&OsStr>,
    url: &str,
) -> Result<Outcome, &'static str> {
    #[derive(serde::Deserialize)]
    struct View {
        state: Outcome,
    }
    let bytes = run(
        root,
        path,
        Duration::from_secs(12),
        1024 * 1024,
        &["pr", "view", url, "--json", "state"],
    )?;
    serde_json::from_slice::<View>(&bytes)
        .map(|v| v.state)
        .map_err(|_e| INVALID)
}
