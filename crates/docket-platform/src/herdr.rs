//! Dock launches and non-login SSH shells may lack the per-user Herdr links.
use std::{
    env,
    ffi::{OsStr, OsString},
    io,
    path::{Path, PathBuf},
    process::Command,
};

/// A search path only for Herdr children requiring passive status probes.
/// Linux SSH reads need the same search path, not the macOS app probes.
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
