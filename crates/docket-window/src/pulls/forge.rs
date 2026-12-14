mod image;
mod row;
use super::{Duration, Path};
use docket_core::forge::{Remote, Repo, pull_identity};
pub(super) use image::{endpoint, fetch_image};
pub(super) use row::Pull;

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
    let git = |args: &[&str]| {
        let Ok(output) = Command::new("git").current_dir(root).args(args).output() else {
            return None;
        };
        let Ok(text) = String::from_utf8(output.stdout) else {
            return None;
        };
        output.status.success().then(|| text.trim().to_owned())
    };
    let tracked = git(&["branch", "--show-current"])
        .filter(|branch| !branch.is_empty())
        .and_then(|branch| git(&["config", "--get", &format!("branch.{branch}.remote")]))
        .filter(|remote| remote != "." && !remote.is_empty());
    git(&[
        "remote",
        "get-url",
        "--",
        tracked.as_deref().unwrap_or("origin"),
    ])
    .map_or(Remote::Missing, |url| Remote::parse(&url))
}

pub(super) fn repository_name(url: &str) -> Option<&str> {
    pull_identity(url)?.0.split_once('/').map(|(_, name)| name)
}

use std::{
    ffi::OsStr,
    io::{self, Read},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Instant,
};

pub(super) type Listing = Result<Vec<Pull>, &'static str>;
pub(super) const MAX_ROWS: usize = 1000;
const INVALID: &str = "Invalid gh response";
const TIMEOUT: &str = "GitHub timed out";
const FAILED: &str = "GitHub unavailable or offline";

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

// Extract ticket mentions once, independently of the displayed Markdown.
fn mentions(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
        .filter_map(|word| {
            let (prefix, tail) = word.split_once('-')?;
            let code = tail.split('-').next()?.trim_end_matches('.');
            let id = format!("{prefix}-{}", code.strip_suffix(".md").unwrap_or(code));
            docket_core::valid_id(&id).then_some(id)
        })
        .collect()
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

fn drain(
    pipe: impl Read + Send + 'static,
    limit: u64,
) -> io::Result<mpsc::Receiver<io::Result<Vec<u8>>>> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new().spawn(move || {
        let mut bytes = Vec::new();
        let result = pipe.take(limit).read_to_end(&mut bytes).map(|_| bytes);
        drop(tx.send(result));
    })?;
    Ok(rx)
}

pub(super) fn fetch(repo: &Repo, root: &Path, path: Option<&OsStr>, timeout: Duration) -> Listing {
    run(
        root,
        path,
        timeout,
        16 * 1024 * 1024,
        &[
            "pr",
            "list",
            "--repo",
            &format!("github.com/{}", repo.slug()),
            "--state",
            "open",
            "--limit",
            &MAX_ROWS.to_string(),
            "--json",
            "number,title,url,headRefName,headRefOid,baseRefName,createdAt,isDraft,mergeable,statusCheckRollup,body,files",
        ],
    )
    .and_then(|bytes| parse(&bytes))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(super) enum Outcome {
    Open,
    Merged,
    Closed,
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

fn run(
    root: &Path,
    path: Option<&OsStr>,
    timeout: Duration,
    limit: u64,
    args: &[&str],
) -> Result<Vec<u8>, &'static str> {
    let started = Instant::now();
    let mut cmd = Command::new("gh");
    if let Some(path) = path {
        cmd.env("PATH", path);
    }
    let mut child = cmd
        .current_dir(root)
        .env_remove("GH_REPO")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                "gh not installed"
            } else {
                "Could not start gh"
            }
        })?;
    // Drain both pipes concurrently; neither a full pipe nor a descendant
    // retaining a descriptor may extend the deadline. Never forward stderr.
    let mut read = || {
        let out = drain(child.stdout.take().ok_or(FAILED)?, limit).map_err(|_error| FAILED)?;
        let err = drain(child.stderr.take().ok_or(FAILED)?, 65536).map_err(|_error| FAILED)?;
        let remaining = || timeout.checked_sub(started.elapsed()).ok_or(TIMEOUT);
        let receive = |rx: mpsc::Receiver<io::Result<Vec<u8>>>| {
            rx.recv_timeout(remaining()?)
                .map_err(|_error| TIMEOUT)?
                .map_err(|_error| FAILED)
        };
        let bytes = receive(out)?;
        let errors = receive(err)?;
        if u64::try_from(bytes.len()).is_ok_and(|n| n >= limit) {
            return Err("gh response too large");
        }
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|_error| FAILED)? {
                break status;
            }
            thread::sleep(remaining()?.min(Duration::from_millis(2)));
        };
        let reason = std::str::from_utf8(&errors).map_err(|_error| FAILED)?;
        match status.code() {
            Some(0) => Ok(bytes),
            Some(4) => Err("Sign in with gh auth login"),
            _ if reason.contains("no git remotes")
                || reason.contains("none of the git remotes")
                || reason.contains("not a git repository") =>
            {
                Err("No GitHub remote")
            }
            _ if reason.contains("401") || reason.contains("gh auth login") => {
                Err("Sign in with gh auth login")
            }
            _ => Err(FAILED),
        }
    };
    let result = read();
    if result.is_err() && matches!(child.try_wait(), Ok(None)) {
        drop(child.kill());
        drop(child.wait());
    }
    result
}
