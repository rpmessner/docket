use super::{Duration, Path, Pull};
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
    let Some(path) = p.url.strip_prefix("https://github.com/") else {
        return false;
    };
    let mut parts = path.split('/');
    let segment = |s: &str, dots: bool| {
        !s.is_empty()
            && !matches!(s, "." | "..")
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_') || (dots && c == '.'))
    };
    parts.next().is_some_and(|s| segment(s, false))
        && parts.next().is_some_and(|s| segment(s, true))
        && parts.next() == Some("pull")
        && p.number > 0
        && parts.next().is_some_and(|n| n == p.number.to_string())
        && parts.next().is_none()
}
pub(super) fn parse(bytes: &[u8]) -> Listing {
    let mut rows: Vec<Pull> = serde_json::from_slice(bytes).map_err(|_error| INVALID)?;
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

pub(super) fn fetch(root: &Path, path: Option<&OsStr>, timeout: Duration) -> Listing {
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
        .args([
            "pr",
            "list",
            "--state",
            "open",
            "--limit",
            &MAX_ROWS.to_string(),
            "--json",
            "number,title,url,headRefName,createdAt,isDraft,mergeable,statusCheckRollup",
        ])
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
        const LIMIT: u64 = 16 * 1024 * 1024;
        let out = drain(child.stdout.take().ok_or(FAILED)?, LIMIT).map_err(|_error| FAILED)?;
        let err = drain(child.stderr.take().ok_or(FAILED)?, 65536).map_err(|_error| FAILED)?;
        let remaining = || timeout.checked_sub(started.elapsed()).ok_or(TIMEOUT);
        let receive = |rx: mpsc::Receiver<io::Result<Vec<u8>>>| {
            rx.recv_timeout(remaining()?)
                .map_err(|_error| TIMEOUT)?
                .map_err(|_error| FAILED)
        };
        let bytes = receive(out)?;
        let errors = receive(err)?;
        if u64::try_from(bytes.len()).is_ok_and(|n| n >= LIMIT) {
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
            Some(0) => parse(&bytes),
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
