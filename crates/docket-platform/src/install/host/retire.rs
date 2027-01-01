//! Retire the legacy automatic updater before a manual install. Do not touch
//! unrelated schedules or call the live service manager for a scratch HOME.
use nix::unistd::{User, getuid};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    time::Duration,
};
use wait_timeout::ChildExt;

const LABEL: &str = "org.docketapp.docket-updater";
const SERVICE: &str = "docket-updater.service";
const ENABLED: [&str; 3] = [
    "docket-updater.timer",
    "docket-updater-login.service",
    "docket-updater-watch.service",
];

pub(super) fn updates(home: &Path, updater: &Path, macos: bool) -> io::Result<()> {
    // Always clear status, even when withdrawing a service fails. Revoking
    // consent first prevents an in-flight update from activating a generation.
    let revoke = discard_record(updater, "enrollment.json");
    let live = matches!(User::from_uid(getuid()), Ok(Some(user)) if
        home.canonicalize().is_ok_and(|home| user.dir.canonicalize().is_ok_and(|dir| dir == home)));
    let withdraw = if macos {
        mac(home, live)
    } else {
        linux(home, live)
    };
    let clear = discard_record(updater, "schedule-status.json");
    revoke.and(withdraw).and(clear)
}

fn discard_record(root: &Path, name: &str) -> io::Result<()> {
    let path = root.join(name);
    match path.symlink_metadata() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        result => result?,
    };
    let lock = super::private_dir(root)?;
    lock.lock()?;
    remove(&path)
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn managed_regular(path: &Path) -> io::Result<bool> {
    match path.symlink_metadata() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        result => Ok(result?.is_file()),
    }
}

fn require_direct(directory: &Path) -> io::Result<()> {
    if directory.canonicalize()? != directory {
        return Err(io::Error::other(format!(
            "redirected schedule directory: {}",
            directory.display()
        )));
    }
    Ok(())
}

fn managed_unit(path: &Path) -> io::Result<bool> {
    if !managed_regular(path)? {
        return Ok(false);
    }
    match fs::read_to_string(path) {
        Ok(unit) => Ok(unit
            .strip_prefix("# managed by docket updater schedule")
            .is_some_and(|body| body.starts_with(['\n', '\r']))),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Ok(false),
        Err(error) => Err(error),
    }
}

fn linux(home: &Path, live: bool) -> io::Result<()> {
    let dir = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".config"))
        .join("systemd/user");
    let mut enabled = Vec::new();
    let mut files = Vec::new();
    for unit in ENABLED.into_iter().chain([SERVICE]) {
        let path = dir.join(unit);
        if managed_unit(&path)? {
            if unit != SERVICE {
                enabled.push(unit);
            }
            files.push(path);
        }
    }
    if files.is_empty() {
        return Ok(());
    }
    require_direct(&dir)?;
    if live {
        if !enabled.is_empty() {
            run(Command::new("systemctl")
                .args(["--user", "disable", "--now"])
                .args(enabled))?;
        }
        if files.iter().any(|path| path.ends_with(SERVICE)) {
            run(Command::new("systemctl").args(["--user", "stop", SERVICE]))?;
        }
    }
    for file in &files {
        remove(file)?;
    }
    if live {
        run(Command::new("systemctl").args(["--user", "daemon-reload"]))?;
    }
    Ok(())
}

fn mac(home: &Path, live: bool) -> io::Result<()> {
    let dir = home.join("Library/LaunchAgents");
    let plist = dir.join(format!("{LABEL}.plist"));
    if !managed_regular(&plist)? || !super::mac::plist_equals(&plist, "Label", "string", LABEL) {
        return Ok(());
    }
    require_direct(&dir)?;
    if live {
        let domain = format!("gui/{}", getuid().as_raw());
        let mut bootout = Command::new("launchctl");
        bootout.args(["bootout", &domain]).arg(&plist);
        let status = bounded(&mut bootout)?;
        if !status.success() {
            // An on-disk LaunchAgent need not be loaded in this session.
            let probe =
                bounded(Command::new("launchctl").args(["print", &format!("{domain}/{LABEL}")]))?;
            if !matches!(probe.code(), Some(3 | 113)) {
                super::check(&bootout, status)?;
            }
        }
    }
    remove(&plist)
}

fn run(command: &mut Command) -> io::Result<()> {
    let status = bounded(command)?;
    super::check(command, status)
}

fn bounded(command: &mut Command) -> io::Result<ExitStatus> {
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(status) = child.wait_timeout(Duration::from_secs(15))? {
        return Ok(status);
    }
    let killed = child.kill();
    child.wait()?;
    killed?;
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        format!("{command:?} timed out"),
    ))
}
