//! Desktop launch and single-window coordination.
use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::Command,
};

pub const SUPPORTED: bool = cfg!(target_os = "linux");

fn bundle_ui(path: &Path, args: &[String]) -> bool {
    args.is_empty() && path.ends_with("Docket.app/Contents/MacOS/Docket")
}

/// Only the installed app defaults to the window. The CLI keeps its help page.
#[must_use]
pub fn defaults_to_ui(args: &[String]) -> bool {
    cfg!(target_os = "macos") && env::current_exe().is_ok_and(|path| bundle_ui(&path, args))
}

#[must_use]
pub fn install_hint() -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        Some(
            "Run scripts/mac/install.sh from the docket checkout to install Docket.app and the CLI.",
        )
    } else if !SUPPORTED {
        Some("The app launcher is available only on Linux.")
    } else {
        None
    }
}

fn absolute(path: &Path) -> io::Result<&str> {
    path.to_str()
        .filter(|s| path.is_absolute() && !s.contains(char::is_control))
        .ok_or_else(|| {
            io::Error::other("launcher requires absolute UTF-8 paths without control characters")
        })
}

fn entry(binary: &Path, home: &Path) -> io::Result<String> {
    // Exec quoting is decoded after desktop string escapes, not by a shell.
    let exec = absolute(binary)?
        .replace('\\', r"\\\\")
        .replace('"', r#"\\""#)
        .replace('$', r"\\$")
        .replace('`', r"\\`")
        .replace('%', "%%");
    let folder = absolute(home)?.replace('\\', r"\\");
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=Docket\nExec=\"{exec}\" ui\nPath={folder}\n\
         Icon=accessories-text-editor\nTerminal=false\nCategories=Development;ProjectManagement;\nX-Docket-Managed=true\n"
    ))
}

/// # Errors
/// Fails if paths cannot be represented or the entry cannot be installed.
pub fn install() -> io::Result<PathBuf> {
    if !SUPPORTED {
        return Err(io::Error::other("launcher installation is Linux only"));
    }
    let home = env::home_dir().ok_or_else(|| io::Error::other("no home directory"))?;
    let text = entry(&env::current_exe()?, &home)?;
    let dir = crate::data_dir()?.with_file_name("applications");
    fs::create_dir_all(&dir)?;
    let path = dir.join("docket.desktop");
    match fs::symlink_metadata(&path) {
        Ok(metadata) if !metadata.is_file() => {
            return Err(io::Error::other("docket.desktop is not a regular file"));
        }
        Ok(_) => {
            let previous = fs::read_to_string(&path)?;
            if previous == text {
                return Ok(path);
            }
            if !previous.lines().any(|line| line == "X-Docket-Managed=true") {
                return Err(io::Error::other(
                    "refusing to replace an unrelated docket.desktop",
                ));
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(text.as_bytes())?;
    temp.persist(&path)?;
    Ok(path)
}

/// Keep the directory locked while running, including before the socket binds.
/// # Errors
/// Fails if the runtime directory cannot be opened or locked.
pub fn claim() -> io::Result<Option<fs::File>> {
    let dir = crate::control::runtime()?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    let file = fs::File::open(dir)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(e)) => Err(e),
    }
}

#[cfg(any(test, target_os = "macos"))]
fn mac_focus(pid: u32, activate: impl FnOnce(u32) -> io::Result<Vec<u8>>) -> bool {
    pid != 0
        && i32::try_from(pid).is_ok()
        && activate(pid).is_ok_and(|front| front.trim_ascii() == pid.to_string().as_bytes())
}

/// Activate only the State responder, never launch by name or bundle ID.
#[cfg(target_os = "macos")]
#[must_use]
pub fn focus(pid: u32) -> bool {
    const ACTIVATE: &str = r"
        ObjC.import('AppKit');
        function run(args) {
            const pid = Number(args[0]);
            const app = $.NSRunningApplication.runningApplicationWithProcessIdentifier(pid);
            if (!app || !app.activateWithOptions(3)) return '';
            for (let i = 0; i < 20; i++) {
                if ($.NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier === pid)
                    return String(pid);
                $.NSThread.sleepForTimeInterval(0.05);
            }
            return '';
        }";
    mac_focus(pid, |target| {
        let out = Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", ACTIVATE, &target.to_string()])
            .output()?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(io::Error::other("macOS refused activation"))
        }
    })
}

/// Hyprland's Lua dispatcher accepts a PID selector; never target by title.
#[cfg(not(target_os = "macos"))]
#[must_use]
pub fn focus(pid: u32) -> bool {
    SUPPORTED
        && env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
        && Command::new("hyprctl")
            .args(["dispatch", &format!("hl.dsp.focus({{window='pid:{pid}'}})")])
            .output()
            .is_ok_and(|out| {
                out.status.success() && out.stdout.trim_ascii() == b"ok" && out.stderr.is_empty()
            })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn focus_requires_confirmation_from_the_requested_process() {
        assert!(super::mac_focus(42, |pid| Ok(
            format!("{pid}\n").into_bytes()
        )));
        assert!(!super::mac_focus(42, |_| Ok(b"43".to_vec())));
        assert!(!super::mac_focus(42, |_| Err(std::io::Error::other(
            "refused"
        ))));
        assert!(!super::mac_focus(0, |pid| Ok(pid.to_string().into_bytes())));
    }

    #[test]
    fn only_bundle_startup_defaults_to_ui() {
        let app = Path::new("/Apps/Docket.app/Contents/MacOS/Docket");
        assert!(super::bundle_ui(app, &[]));
        assert!(!super::bundle_ui(app, &["--help".into()]));
        assert!(!super::bundle_ui(app, &["show".into()]));
        assert!(!super::bundle_ui(Path::new("/bin/docket"), &[]));
    }

    #[test]
    fn claim_before_bind_and_recover_after_kill() {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::fs::PermissionsExt;
        use std::process::{Command, Stdio};
        const CHILD: &str = "DOCKET_CLAIM_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let barrier = std::sync::Barrier::new(2);
            let claims = std::thread::scope(|scope| {
                let race = || {
                    barrier.wait();
                    super::claim().expect("claim")
                };
                let other = scope.spawn(race);
                [race(), other.join().expect("competitor")]
            });
            assert_eq!(claims.iter().flatten().count(), 1);
            writeln!(std::io::stdout().lock(), "claim acquired").expect("signal parent");
            std::io::stdin()
                .read_line(&mut String::new())
                .expect("wait");
            drop(claims);
            return;
        }
        let root = tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir()
            .expect("runtime");
        let mut child = Command::new(std::env::current_exe().expect("test binary"))
            .args(["claim_before_bind_and_recover_after_kill", "--nocapture"])
            .env(CHILD, "1")
            .env("XDG_RUNTIME_DIR", root.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("owner");
        let output = BufReader::new(child.stdout.take().expect("stdout"));
        assert!(
            output
                .lines()
                .any(|s| s.expect("line").contains("claim acquired"))
        );
        let dir = std::fs::File::open(root.path().join("docket")).expect("directory");
        assert!(matches!(
            dir.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        child.kill().expect("kill");
        child.wait().expect("reap");
        dir.try_lock().expect("no stale claim");
    }

    #[test]
    fn menu_opens_the_installed_binary_from_home() {
        let text = super::entry(Path::new("/opt/my tools/docket"), Path::new("/home/test"))
            .expect("absolute paths");
        assert_eq!(
            text,
            "[Desktop Entry]\nType=Application\nName=Docket\nExec=\"/opt/my tools/docket\" ui\nPath=/home/test\nIcon=accessories-text-editor\nTerminal=false\nCategories=Development;ProjectManagement;\nX-Docket-Managed=true\n"
        );
    }
}
