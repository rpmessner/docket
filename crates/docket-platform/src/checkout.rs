//! Remote discovery and bounded command output for checkout readers.
use std::{
    ffi::OsStr,
    io::{self, Read},
    path::Path,
    process::{Command, Output, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[must_use]
pub fn remote_url(root: &Path) -> Option<String> {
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

fn receive(
    rx: &mpsc::Receiver<io::Result<Vec<u8>>>,
    timeout: Duration,
    elapsed: Duration,
) -> io::Result<Vec<u8>> {
    use io::ErrorKind::TimedOut;
    // At expiry recv_timeout still takes a queued result, but never waits.
    let remaining = timeout.saturating_sub(elapsed);
    rx.recv_timeout(remaining).map_err(|_error| TimedOut)?
}

/// # Errors
/// Returns launch and pipe errors, `TimedOut` or `FileTooLarge`.
pub fn run(
    root: &Path,
    path: Option<&OsStr>,
    timeout: Duration,
    limit: u64,
    mut cmd: Command,
) -> io::Result<Output> {
    use io::ErrorKind::{FileTooLarge, Other, TimedOut};
    let started = Instant::now();
    if let Some(path) = path {
        cmd.env("PATH", path);
    }
    let mut child = cmd
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Drain both pipes concurrently; neither a full pipe nor a descendant
    // retaining a descriptor may extend the deadline.
    let mut read = || {
        let out = drain(child.stdout.take().ok_or(Other)?, limit)?;
        let err = drain(child.stderr.take().ok_or(Other)?, 65536)?;
        let remaining = || timeout.checked_sub(started.elapsed()).ok_or(TimedOut);
        let stdout = receive(&out, timeout, started.elapsed())?;
        let stderr = receive(&err, timeout, started.elapsed())?;
        if u64::try_from(stdout.len()).is_ok_and(|n| n >= limit) {
            return Err(FileTooLarge.into());
        }
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            thread::sleep(remaining()?.min(Duration::from_millis(2)));
        };
        Ok(Output {
            status,
            stdout,
            stderr,
        })
    };
    let result = read();
    if result.is_err() && matches!(child.try_wait(), Ok(None)) {
        drop(child.kill());
        drop(child.wait());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_pipe_times_out_at_the_deadline() {
        let (_sender, rx) = mpsc::channel();
        let budget = Duration::from_secs(12);
        let error = receive(&rx, budget, budget).expect_err("pipe still open");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    }

    #[test]
    fn queued_pipe_result_survives_an_expired_deadline() {
        let (tx, rx) = mpsc::channel();
        tx.send(Ok(b"sign in".to_vec())).expect("queue stderr");
        drop(tx);
        let result = receive(&rx, Duration::from_secs(12), Duration::from_secs(13));
        assert_eq!(result.expect("completed stderr"), b"sign in");
    }
}
