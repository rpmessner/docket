//! Dock launches and non-login SSH shells may lack the per-user Herdr links.
use std::{
    env,
    ffi::{OsStr, OsString},
    io,
    path::{Path, PathBuf},
    process::Command,
};

mod client;
pub use client::Client;

/// Bring an existing terminal forward in the desktop app.
#[must_use]
pub fn focus_command(address: &str) -> Command {
    let mut command = Command::new("herdr-app");
    command.args(["do", "agent.focus", "--terminal", address]);
    command
}

/// Search path for the macOS desktop app probes and launchers.
/// # Errors
/// Returns an error if a search directory cannot be encoded in PATH.
pub fn desktop_path() -> io::Result<Option<OsString>> {
    if !cfg!(target_os = "macos") {
        return Ok(None);
    }
    client_path()
}

/// Search path for hc and the far coordinator launcher only.
/// # Errors
/// Returns an error if a search directory cannot be encoded in PATH.
pub fn client_path() -> io::Result<Option<OsString>> {
    if !cfg!(any(target_os = "linux", target_os = "macos")) {
        return Ok(None);
    }
    search_path(
        env::var_os("PATH").as_deref(),
        env::var_os("HOME").as_deref().map(Path::new),
    )
    .map(Some)
}

/// Resolve a launcher using the same PATH as the launcher command, without running it.
#[must_use]
pub fn resolve_launcher(program: &Path, search_path: &OsStr) -> Option<PathBuf> {
    let candidate = if program.parent().is_some_and(|p| !p.as_os_str().is_empty()) {
        is_executable(program).then(|| program.to_owned())?
    } else {
        env::split_paths(search_path)
            .map(|dir| dir.join(program))
            .find(|path| is_executable(path))?
    };
    let Ok(resolved) = candidate.canonicalize() else {
        return None;
    };
    Some(resolved)
}

fn is_executable(path: &Path) -> bool {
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

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn probe_socket(path: &Path) -> io::Result<()> {
    use rustix::net::{AddressFamily, SocketAddrUnix, SocketType};
    let addr = SocketAddrUnix::new(path)?;
    #[cfg(target_os = "linux")]
    let socket = rustix::net::socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        rustix::net::SocketFlags::CLOEXEC | rustix::net::SocketFlags::NONBLOCK,
        None,
    )?;
    #[cfg(target_os = "macos")]
    let socket = {
        let socket = rustix::net::socket(AddressFamily::UNIX, SocketType::STREAM, None)?;
        rustix::io::fcntl_setfd(&socket, rustix::io::FdFlags::CLOEXEC)?;
        rustix::io::ioctl_fionbio(&socket, true)?;
        socket
    };
    Ok(rustix::net::connect(&socket, &addr)?)
}

/// Start a recording client without any inherited Herdr socket or session.
#[must_use]
pub fn recording_command(script: &Path, fixture_root: &Path) -> Command {
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|dir| {
            dir.canonicalize()
                .is_ok_and(|dir| dir.starts_with(fixture_root))
        });
    let mut hc = Command::new(script);
    hc.env(
        "XDG_RUNTIME_DIR",
        runtime.as_deref().unwrap_or(fixture_root),
    )
    .env_remove("HC_SOCKET")
    .env_remove("HC_SESSION")
    .env_remove("HC_TERMINAL_SOCKET");
    hc
}

fn search_path(inherited: Option<&OsStr>, home: Option<&Path>) -> io::Result<OsString> {
    let inherited = inherited.unwrap_or_else(|| OsStr::new("/usr/bin:/bin:/usr/sbin:/sbin"));
    let local = home
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(".local/bin"));
    let mut dirs = Vec::new();
    for dir in env::split_paths(inherited)
        .chain(local)
        .chain(["/opt/homebrew/bin".into(), "/usr/local/bin".into()])
    {
        if !dir.as_os_str().is_empty() && !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    env::join_paths(dirs).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn launcher_search_skips_non_executable_path_entry() {
        use std::fs::{self, File, Permissions};
        use std::os::unix::fs::PermissionsExt;

        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let program = Path::new("coordinator-start");
        let unusable = first.path().join(program);
        let launcher = second.path().join(program);
        for (path, mode) in [(&unusable, 0o600), (&launcher, 0o700)] {
            File::create_new(path).unwrap();
            fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
        }
        let path = env::join_paths([first.path(), second.path()]).unwrap();
        assert_eq!(
            resolve_launcher(program, &path),
            Some(launcher.canonicalize().unwrap())
        );
    }

    #[test]
    fn shell_precedes_local_and_brew_without_empty_entries() {
        let path = search_path(
            Some(OsStr::new("/custom::/usr/bin")),
            Some(Path::new("/Users/me")),
        )
        .unwrap();
        assert_eq!(
            path,
            "/custom:/usr/bin:/Users/me/.local/bin:/opt/homebrew/bin:/usr/local/bin"
        );
        assert_eq!(
            search_path(None, None).unwrap(),
            "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin"
        );
    }
}
