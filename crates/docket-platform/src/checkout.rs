//! Remote discovery and bounded command output for checkout readers.
use std::{
    ffi::OsStr,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

/// Find an executable on the installed tools' PATH, ignoring directories relative to the checkout.
#[must_use]
pub fn installed_command(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}

pub(crate) fn is_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use rustix::fs::{Access, AtFlags, CWD, accessat};
        accessat(CWD, path, Access::EXEC_OK, AtFlags::EACCESS).is_ok()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    true
}

#[cfg(any(test, target_os = "macos"))]
fn mac_command(program: &str, inherited: Option<&OsStr>, brew: [&Path; 2]) -> Command {
    let mut cmd = Command::new(program);
    let path = inherited.unwrap_or_else(|| OsStr::new("/usr/bin:/bin:/usr/sbin:/sbin"));
    let mut dirs = Vec::new();
    for dir in std::env::split_paths(path).chain(brew.map(Path::to_owned)) {
        if !dir.as_os_str().is_empty() && !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    if let Ok(path) = std::env::join_paths(dirs) {
        cmd.env("PATH", path);
    }
    cmd
}

/// Keep desktop tool discovery local to Git and gh children of the forge reader.
#[must_use]
pub fn forge_command(program: &str) -> Command {
    #[cfg(target_os = "macos")]
    {
        mac_command(
            program,
            std::env::var_os("PATH").as_deref(),
            [Path::new("/opt/homebrew/bin"), Path::new("/usr/local/bin")],
        )
    }
    #[cfg(not(target_os = "macos"))]
    Command::new(program)
}

#[must_use]
pub fn remote_url(root: &Path) -> Option<String> {
    remote_url_using(root, || forge_command("git"))
}

/// Resolve the tracked remote or origin with the caller's Git environment.
pub fn remote_url_using(root: &Path, command: impl Fn() -> Command) -> Option<String> {
    let git = |args: &[&str]| {
        let Ok(output) = command().current_dir(root).args(args).output() else {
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

/// Path to an empty input or discarded output for a subprocess configuration.
#[cfg(unix)]
pub const NULL_DEVICE: &str = "/dev/null";
#[cfg(not(unix))]
pub const NULL_DEVICE: &str = "NUL";

/// Create a subprocess's state directory. New directories are accessible only to the OS user.
/// # Errors
/// Returns failure to create the directory or any missing ancestors.
pub fn create_private_dir_all(path: &Path) -> io::Result<()> {
    let mut dir = std::fs::DirBuilder::new();
    dir.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        dir.mode(0o700);
    }
    dir.create(path)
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
            thread::sleep(remaining()?.min(Duration::from_micros(200)));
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
    use crate::executable_fixture;

    #[test]
    fn dock_finds_gh_outside_the_inherited_path() {
        let dock = tempfile::tempdir().unwrap();
        let brew = tempfile::tempdir().unwrap();
        executable_fixture::install(&brew.path().join("gh"), "echo '[]'").expect("install fake gh");
        let cmd = mac_command(
            "gh",
            Some(dock.path().as_os_str()),
            [brew.path(), dock.path()],
        );
        let output = run(dock.path(), None, Duration::from_secs(5), 1024, cmd).unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, b"[]\n");
    }

    #[test]
    fn dock_missing_git_has_no_remote_but_brew_git_reads_the_tracked_one() {
        let dock = tempfile::tempdir().unwrap();
        let brew = tempfile::tempdir().unwrap();
        let read = || {
            remote_url_using(dock.path(), || {
                mac_command(
                    "git",
                    Some(dock.path().as_os_str()),
                    [dock.path(), brew.path()],
                )
            })
        };
        assert_eq!(read(), None);
        executable_fixture::install(
            &brew.path().join("git"),
            r#"case "$*" in
    'branch --show-current') echo feature;;
    'config --get branch.feature.remote') echo upstream;;
    'remote get-url -- upstream') echo git@github.com:demo/app.git;;
    *) exit 1;;
esac"#,
        )
        .expect("install fake git");
        assert_eq!(read().as_deref(), Some("git@github.com:demo/app.git"));
    }

    #[test]
    fn mac_search_preserves_precedence_and_defaults_only_when_unset() {
        let brew = [Path::new("/opt/homebrew/bin"), Path::new("/usr/local/bin")];
        for (path, expected) in [
            (
                None,
                "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin",
            ),
            (
                Some("/usr/local/bin:/bin:/bin"),
                "/usr/local/bin:/bin:/opt/homebrew/bin",
            ),
        ] {
            let command = mac_command("gh", path.map(OsStr::new), brew);
            assert_eq!(
                command.get_envs().find(|(key, _)| *key == "PATH"),
                Some((OsStr::new("PATH"), Some(OsStr::new(expected))))
            );
        }
    }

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
