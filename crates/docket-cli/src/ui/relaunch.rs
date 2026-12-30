//! Foreman's desktop install handoff. Keep the old window until the new one answers.
use docket_core::{Repository, coordinator::Config};
use docket_platform::{
    control, open_private_lock,
    window_process::{Desktop, PID_FILE, WindowProcess, relaunch_runtime},
    write_lock::WriteLock,
};
use docket_wire::{Reply, Request, WindowState};
use std::{
    collections::BTreeSet,
    env,
    ffi::{OsStr, OsString},
    fs, io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

const WAIT_LOCK: Duration = Duration::from_secs(20);
const WAIT_WINDOW: Duration = Duration::from_secs(10);
const PROBE: Duration = Duration::from_millis(350);
const TICK: Duration = Duration::from_millis(75);

pub(super) fn run(sha: &str) -> io::Result<()> {
    let runtime = relaunch_runtime()?;
    crate::install_receipt::check_source_sha(sha)?;
    let (old_pid, socket) = control::discover_at(runtime.clone(), super::selected_pid()?)?
        .ok_or_else(|| io::Error::other("no running Docket window in the owner's login runtime"))?;
    let old = WindowProcess::open(old_pid)?;
    socket.verify_peer(old_pid)?;
    drop(socket);
    let handoff = open_private_lock(&runtime.join("relaunch.lock"))?;
    handoff.try_lock().map_err(io::Error::from)?;
    let desktop = Desktop::read(&old)?;
    await_clear(&write_locks(&desktop)?)?;
    live_state(&runtime, old_pid)?
        .ok_or_else(|| io::Error::other("the old window closed before relaunch"))?;
    let workspace = desktop.workspace(old_pid)?.ok_or_else(|| {
        io::Error::other("the verified Docket window is not mapped in its Hyprland session")
    })?;

    let mut candidate = Candidate::new(&runtime)?;
    desktop.launch(&workspace, &env::current_exe()?, &candidate.pid_file)?;
    let new_pid = wait_for(WAIT_WINDOW, "replacement window did not start", || {
        candidate.pid()
    })?;
    let new = candidate.pin(new_pid)?;
    if new_pid == old_pid || !new.detached()? {
        return Err(io::Error::other(
            "replacement did not leave the installer's process group and session",
        ));
    }
    wait_for(
        WAIT_WINDOW,
        "replacement window did not report its state on the Docket workspace",
        || {
            let state = live_state(&runtime, new_pid)?;
            verify_sha(state.as_deref(), sha)?;
            if state.is_some() && desktop.workspace(new_pid)?.as_ref() == Some(&workspace) {
                return Ok(Some(()));
            }
            Ok(None)
        },
    )?;
    crate::install_receipt::publish_relaunch(&desktop.data, sha, || {
        // Re-read the registered projects. Take their write locks rather than
        // leaving a gap in which an answer could start saving before SIGTERM.
        let locks = write_locks(&desktop)?;
        let guards = wait_for(
            WAIT_LOCK,
            "a project write lock is still held; the old window was not stopped",
            || reserve(&locks),
        )?;
        let state = live_state(&runtime, new_pid)?;
        require_sha(state.as_deref(), sha)?;
        old.stop()?;
        if !old.wait(WAIT_WINDOW)? {
            return Err(io::Error::other("the old window did not exit"));
        }
        candidate.keep = true;
        for guard in guards {
            guard.release()?;
        }
        let state = live_state(&runtime, new_pid)?;
        require_sha(state.as_deref(), sha)
    })
}

fn write_locks(desktop: &Desktop) -> io::Result<Vec<PathBuf>> {
    Config::read_at(&desktop.config)?
        .repos
        .into_iter()
        .map(|path| {
            let path = desktop.home.join(path.strip_prefix("~").unwrap_or(&path));
            Repository::write_lock_path(&path).map_err(io::Error::other)
        })
        .collect::<io::Result<BTreeSet<_>>>()
        .map(|paths| paths.into_iter().collect())
}

fn state(pid: u32, socket: control::Connection) -> io::Result<Box<WindowState>> {
    socket.verify_peer(pid)?;
    match docket_wire::exchange(&socket.with_read_cap(PROBE), &Request::State)?.0 {
        Reply::State(state) if state.pid == pid => Ok(state),
        Reply::Error(message) => Err(io::Error::other(message)),
        Reply::State(_) | Reply::Shot(_) | Reply::Events(_) => Err(io::Error::other(
            "could not verify the Docket window PID through ui state",
        )),
    }
}

fn live_state(runtime: &Path, pid: u32) -> io::Result<Option<Box<WindowState>>> {
    control::discover_at(runtime.to_owned(), Some(pid))?
        .map(|(_, socket)| state(pid, socket))
        .transpose()
}

fn verify_sha(state: Option<&WindowState>, sha: &str) -> io::Result<()> {
    if let Some(state) = state
        && state.source_sha.as_deref() != Some(sha)
    {
        return Err(io::Error::other(format!(
            "replacement window reported source_sha {:?}; expected {sha}",
            state.source_sha
        )));
    }
    Ok(())
}

fn require_sha(state: Option<&WindowState>, sha: &str) -> io::Result<()> {
    verify_sha(
        Some(state.ok_or_else(|| io::Error::other("replacement window stopped answering"))?),
        sha,
    )
}

fn wait_for<T>(
    limit: Duration,
    reason: &str,
    mut probe: impl FnMut() -> io::Result<Option<T>>,
) -> io::Result<T> {
    let started = Instant::now();
    loop {
        if let Some(value) = probe()? {
            return Ok(value);
        }
        if started.elapsed() >= limit {
            return Err(io::Error::new(io::ErrorKind::TimedOut, reason));
        }
        thread::sleep(TICK);
    }
}

fn blocked(locks: &[PathBuf]) -> io::Result<bool> {
    for path in locks {
        match fs::symlink_metadata(path) {
            Ok(_) => return Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(io::Error::other(format!("{}: {error}", path.display()))),
        }
    }
    Ok(false)
}

fn await_clear(locks: &[PathBuf]) -> io::Result<()> {
    wait_for(
        WAIT_LOCK,
        "a project write lock is still held; the old window was not stopped",
        || Ok((!blocked(locks)?).then_some(())),
    )
}

fn reserve(paths: &[PathBuf]) -> io::Result<Option<Vec<WriteLock>>> {
    if blocked(paths)? {
        return Ok(None);
    }
    let mut guards = Vec::new();
    for path in paths {
        match WriteLock::acquire(path) {
            Ok(lock) => guards.push(lock),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(None),
            Err(error) => return Err(io::Error::other(format!("{}: {error}", path.display()))),
        }
    }
    Ok(Some(guards))
}

struct Candidate {
    _scratch: tempfile::TempDir,
    pid_file: PathBuf,
    keep: bool,
}

impl Candidate {
    fn new(runtime: &Path) -> io::Result<Self> {
        let scratch = tempfile::tempdir_in(runtime)?;
        Ok(Self {
            pid_file: scratch.path().join("pid"),
            _scratch: scratch,
            keep: false,
        })
    }

    fn pid(&self) -> io::Result<Option<u32>> {
        match fs::read_to_string(&self.pid_file) {
            Ok(text) if text.ends_with('\n') => {
                text.trim().parse().map(Some).map_err(io::Error::other)
            }
            Ok(_) => Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn pin(&self, pid: u32) -> io::Result<WindowProcess> {
        let process = WindowProcess::open(pid)?;
        if process
            .environment()?
            .get(OsStr::new(PID_FILE))
            .map(OsString::as_os_str)
            != Some(self.pid_file.as_os_str())
        {
            return Err(io::Error::other(
                "replacement process does not belong to this relaunch",
            ));
        }
        Ok(process)
    }
}

impl Drop for Candidate {
    fn drop(&mut self) {
        if !self.keep
            && let Ok(Some(pid)) = self.pid()
            && let Ok(process) = self.pin(pid)
        {
            drop(process.stop());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_leaves_existing_locks_alone_and_excludes_new_writers() {
        let dir = tempfile::tempdir().expect("scratch locks");
        let paths = [dir.path().join("first"), dir.path().join("second")];
        fs::create_dir(&paths[1]).expect("legacy writer");
        assert!(reserve(&paths).expect("probe").is_none());
        assert!(!paths[0].try_exists().expect("first lock"));
        assert!(paths[1].is_dir());
        fs::remove_dir(&paths[1]).expect("writer finished");

        let guards = reserve(&paths).expect("reserve").expect("both locks");
        for path in &paths {
            let error =
                WriteLock::acquire(path).expect_err("no writer can enter the stop interval");
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        }
        drop(guards);
        assert!(!blocked(&paths).expect("locks released"));
    }

    #[test]
    fn a_replacement_must_report_the_installed_sha() {
        let wrong = WindowState {
            source_sha: Some("old".into()),
            ..WindowState::default()
        };
        let right = WindowState {
            source_sha: Some("new".into()),
            ..WindowState::default()
        };
        assert!(require_sha(None, "new").is_err());
        assert!(require_sha(Some(&wrong), "new").is_err());
        require_sha(Some(&right), "new").expect("installed SHA");
    }
}
