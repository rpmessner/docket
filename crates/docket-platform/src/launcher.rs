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

/// The stable path for a running docket binary. `current_exe` resolves the
/// updater's selector, so a managed build maps back to the stable CLI path.
/// Never pin a launch to one build.
fn stable_binary(binary: &Path, home: &Path) -> PathBuf {
    let managed = binary
        .strip_prefix(home.join(".local/share/docket/updater"))
        .is_ok_and(|path| {
            path.starts_with("current")
                || (path.components().count() == 3
                    && path.as_os_str().as_encoded_bytes().starts_with(b"build-")
                    && path.ends_with("bin/docket"))
        });
    if managed {
        home.join(".cargo/bin/docket")
    } else {
        binary.to_owned()
    }
}

/// The installed docket to relaunch the window with, resolved as the menu entry
/// is. An in-place reinstall leaves Linux's exe link reading `<path> (deleted)`;
/// that path then holds the new build.
fn installed_binary(exe: &Path, home: &Path) -> PathBuf {
    let exe = exe
        .to_str()
        .and_then(|s| s.strip_suffix(" (deleted)"))
        .map_or_else(|| exe.to_owned(), PathBuf::from);
    stable_binary(&exe, home)
}

/// # Errors
/// Fails if the running executable or the home directory cannot be found.
pub fn relaunch_binary() -> io::Result<PathBuf> {
    let home = env::home_dir().ok_or_else(|| io::Error::other("no home directory"))?;
    Ok(installed_binary(&env::current_exe()?, &home))
}

fn entry(binary: &Path, home: &Path) -> io::Result<String> {
    // Exec quoting is decoded after desktop string escapes, not by a shell.
    let exec = absolute(&stable_binary(binary, home))?
        .replace('\\', r"\\\\")
        .replace('"', r#"\\""#)
        .replace('$', r"\\$")
        .replace('`', r"\\`")
        .replace('%', "%%");
    let folder = absolute(home)?.replace('\\', r"\\");
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=Docket\nExec=\"{exec}\" ui\nPath={folder}\n\
         Icon=org.docketapp.Docket\nTerminal=false\nCategories=Development;ProjectManagement;\nX-Docket-Managed=true\n"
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
    install_at(&crate::data_dir()?, &text)
}

fn install_at(data: &Path, text: &str) -> io::Result<PathBuf> {
    let dir = data.with_file_name("applications");
    fs::create_dir_all(&dir)?;
    let path = dir.join("docket.desktop");
    let unchanged = match fs::symlink_metadata(&path) {
        Ok(metadata) if !metadata.is_file() => {
            return Err(io::Error::other("docket.desktop is not a regular file"));
        }
        Ok(_) => {
            let previous = fs::read_to_string(&path)?;
            if !previous.lines().any(|line| line == "X-Docket-Managed=true") {
                return Err(io::Error::other(
                    "refusing to replace an unrelated docket.desktop",
                ));
            }
            previous == text
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e),
    };
    install_icons(&data.with_file_name("icons").join("hicolor"))?;
    if !unchanged {
        replace(&dir, &path, text.as_bytes())?;
    }
    Ok(path)
}

fn replace(dir: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(bytes)?;
    temp.persist(path)?;
    Ok(())
}

fn install_icons(theme: &Path) -> io::Result<()> {
    let icons: &[(&str, &[u8])] = &[
        ("16x16", include_bytes!("../icons/docket-16.png")),
        ("32x32", include_bytes!("../icons/docket-32.png")),
        ("48x48", include_bytes!("../icons/docket-48.png")),
        ("64x64", include_bytes!("../icons/docket-64.png")),
        ("128x128", include_bytes!("../icons/docket-128.png")),
        ("256x256", include_bytes!("../icons/docket-256.png")),
        ("512x512", include_bytes!("../icons/docket-512.png")),
        ("1024x1024", include_bytes!("../icons/docket-1024.png")),
        ("scalable", include_bytes!("../icons/docket.svg")),
    ];
    let mut changed = false;
    for &(size, bytes) in icons {
        let dir = theme.join(size).join("apps");
        let extension = if size == "scalable" { "svg" } else { "png" };
        let path = dir.join(format!("org.docketapp.Docket.{extension}"));
        fs::create_dir_all(&dir)?;
        match fs::symlink_metadata(&path) {
            Ok(meta) if !meta.is_file() => {
                return Err(io::Error::other("icon is not a regular file"));
            }
            Ok(_) if fs::read(&path)? == bytes => continue,
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        replace(&dir, &path, bytes)?;
        changed = true;
    }
    if changed {
        // Theme readers use the top-level directory mtime to invalidate caches.
        fs::File::open(theme)?.set_modified(std::time::SystemTime::now())?;
    }
    Ok(())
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
    fn reinstall_repairs_missing_icons_even_when_the_entry_matches() {
        let home = tempfile::tempdir().expect("scratch home");
        let data = home.path().join(".local/share/docket");
        let text = super::entry(Path::new("/opt/docket"), home.path()).expect("desktop entry");
        let entry = super::install_at(&data, &text).expect("install");
        assert_eq!(
            std::fs::read_to_string(entry).expect("installed entry"),
            text
        );
        let theme = data.with_file_name("icons").join("hicolor");
        let png = theme.join("32x32/apps/org.docketapp.Docket.png");
        std::fs::remove_file(&png).expect("remove icon");
        super::install_at(&data, &text).expect("reinstall");
        assert_eq!(
            std::fs::read(png).expect("restored icon"),
            include_bytes!("../icons/docket-32.png")
        );
        assert!(
            theme
                .join("scalable/apps/org.docketapp.Docket.svg")
                .is_file()
        );
    }

    #[test]
    fn managed_menu_survives_a_generation_change() {
        let home = Path::new("/home/viewer");
        let binary = home.join(".local/share/docket/updater/build-123/bin/docket");
        let text = super::entry(&binary, home).expect("desktop entry");
        assert!(text.contains("Exec=\"/home/viewer/.cargo/bin/docket\" ui"));
    }

    #[test]
    fn relaunch_follows_an_in_place_reinstall_and_the_managed_link() {
        let home = Path::new("/home/viewer");
        assert_eq!(
            super::installed_binary(Path::new("/home/viewer/.cargo/bin/docket (deleted)"), home),
            Path::new("/home/viewer/.cargo/bin/docket")
        );
        assert_eq!(
            super::installed_binary(
                &home.join(".local/share/docket/updater/build-123/bin/docket"),
                home
            ),
            home.join(".cargo/bin/docket")
        );
        assert_eq!(
            super::installed_binary(Path::new("/opt/docket"), home),
            Path::new("/opt/docket")
        );
    }

    #[test]
    fn menu_opens_the_installed_binary_from_home() {
        let text = super::entry(Path::new("/opt/my tools/docket"), Path::new("/home/test"))
            .expect("absolute paths");
        assert_eq!(
            text,
            "[Desktop Entry]\nType=Application\nName=Docket\nExec=\"/opt/my tools/docket\" ui\nPath=/home/test\nIcon=org.docketapp.Docket\nTerminal=false\nCategories=Development;ProjectManagement;\nX-Docket-Managed=true\n"
        );
    }
}
