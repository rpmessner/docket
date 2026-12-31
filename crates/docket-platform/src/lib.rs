//! Host services shared by the command line and the optional desktop window.
#[cfg(feature = "client")]
mod bounded;
#[cfg(feature = "client")]
pub mod checkout;
#[cfg(feature = "window")]
mod chrome;
#[cfg(all(test, feature = "client"))]
mod executable_fixture;
#[cfg(feature = "client")]
pub mod gate_processes;
#[cfg(feature = "client")]
pub mod herdr;
#[cfg(feature = "client")]
pub mod https;
#[cfg(feature = "install")]
pub mod install;
#[cfg(feature = "client")]
pub mod op;
#[cfg(feature = "client")]
pub mod owner_boundary;
#[cfg(feature = "client")]
pub mod terminal;
#[cfg(feature = "window")]
pub use chrome::*;
mod file_stamp;
pub use file_stamp::FileStamp;
#[cfg(feature = "client")]
pub mod control;
#[cfg(feature = "window")]
mod desktop;
#[cfg(feature = "client")]
mod journal_open;
#[cfg(feature = "client")]
pub use journal_open::{journal_dir, journal_options, state_home};
#[cfg(feature = "window")]
pub mod graph_input;
#[cfg(feature = "client")]
pub mod launcher;
#[cfg(any(
    all(feature = "client", not(feature = "window"), unix),
    all(feature = "window", target_os = "macos")
))]
mod protected_reads;
#[cfg(all(feature = "window", test, target_os = "linux"))]
pub mod protected_reads;
#[cfg(feature = "client")]
pub mod window_process;
#[cfg(feature = "window")]
pub mod window_relaunch;
#[cfg(feature = "client")]
pub mod write_lock;
#[cfg(any(
    all(feature = "client", not(feature = "window"), unix),
    all(feature = "window", target_os = "macos")
))]
pub use protected_reads::{metadata_beneath, open_beneath};

/// # Errors
/// Refuse document reads without a protected opener.
#[cfg(all(feature = "client", not(feature = "window"), not(unix)))]
pub fn open_beneath(_: &std::path::Path, _: &std::path::Path) -> io::Result<std::fs::File> {
    Err(io::ErrorKind::Unsupported.into())
}
#[cfg(feature = "window")]
mod notification;
#[cfg(feature = "window")]
pub use notification::{Notification, notify};
#[cfg(all(feature = "window", test, not(target_os = "macos")))]
pub mod mac_watch;
#[cfg(all(feature = "window", target_os = "macos"))]
mod mac_watch;
#[cfg(all(feature = "window", target_os = "macos"))]
pub use mac_watch::Watch;
#[cfg(all(feature = "window", not(target_os = "linux")))]
mod unavailable;
#[cfg(all(test, feature = "window", target_os = "linux"))]
pub mod unavailable;
#[cfg(all(feature = "window", target_os = "linux"))]
mod watch;
#[cfg(feature = "window")]
pub use desktop::*;
#[cfg(all(feature = "window", not(any(target_os = "linux", target_os = "macos"))))]
pub use unavailable::{Watch, open_beneath};
#[cfg(all(feature = "window", not(target_os = "linux")))]
pub use unavailable::{primary_text, select_text};
#[cfg(all(feature = "window", target_os = "linux"))]
pub use watch::Watch;

use std::{env, io, path::PathBuf};

/// # Errors
/// Rejects escapes, links and inaccessible evidence.
#[cfg(all(feature = "window", not(target_os = "macos")))]
pub fn metadata_beneath(root: &Path, path: &Path) -> io::Result<fs::Metadata> {
    open_beneath(root, path)?.metadata()
}

/// # Errors
/// Fails when no config directory is available.
pub fn window_config() -> io::Result<PathBuf> {
    Ok(env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|h| h.join(".config")))
        .ok_or_else(|| io::Error::other("no user config directory"))?
        .join("docket/config.toml"))
}

/// Durable user records shared by the window and CLI.
/// # Errors
/// Fails when no user data directory is available.
pub fn data_dir() -> io::Result<PathBuf> {
    Ok(env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|home| home.join(".local/share")))
        .ok_or_else(|| io::Error::other("no user data directory"))?
        .join("docket"))
}

mod updater;
pub use updater::{run_updater_relaunch, updater_dir};

#[must_use]
pub fn expand_home(path: PathBuf) -> PathBuf {
    if let Ok(relative) = path.strip_prefix("~")
        && let Some(home) = env::home_dir()
    {
        return home.join(relative);
    }
    path
}

/// The shared project registry and its machine-local overlay, in merge order.
pub const REGISTRY_FILES: [&str; 2] = ["projects.toml", "projects.local.toml"];

/// Docket's project registry: `DOCKET_CONFIG_DIR`, else the folder holding the window config.
#[must_use]
pub fn registry_dir() -> Option<PathBuf> {
    env::var_os("DOCKET_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| match window_config() {
            Ok(mut dir) => dir.pop().then_some(dir),
            Err(_) => None,
        })
}

/// Source for `docket registry adopt`: `FOREMAN_CONFIG_DIR` or `~/.config/foreman`.
#[must_use]
pub fn foreman_registry_source_dir() -> Option<PathBuf> {
    env::var_os("FOREMAN_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".config/foreman")))
}

#[cfg(feature = "client")]
use std::{fs, os::unix::fs::OpenOptionsExt, path::Path};

/// Today's date in the system time zone, formatted as `YYYY-MM-DD`.
#[cfg(feature = "client")]
#[must_use]
pub fn local_date() -> String {
    jiff::Zoned::now().date().to_string()
}

/// # Errors
/// Fails if the destination exists or cannot be written.
#[cfg(feature = "client")]
pub fn save_capture(path: &Path, png: &[u8]) -> io::Result<()> {
    use io::Write;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)?
        .write_all(png)
}

/// # Errors
/// Fails if the lock file is a symlink or cannot be opened with private permissions.
#[cfg(feature = "client")]
pub fn open_private_lock(path: &Path) -> io::Result<fs::File> {
    if path
        .symlink_metadata()
        .is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return Err(io::Error::other("refusing symlinked lock file"));
    }
    fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(path)
}

/// # Errors
/// Fails if the temporary file cannot be created, synced, or persisted atomically.
#[cfg(feature = "client")]
pub fn write_private_atomic(dir: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    use io::Write;
    use std::os::unix::fs::PermissionsExt;
    let mut temp = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o600))
        .tempfile_in(dir)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|e| e.error)?;
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}

#[cfg(feature = "client")]
#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn local_date_has_iso_calendar_format() {
        let date = super::local_date();
        assert!(matches!(
            date.as_bytes(),
            [year @ .., b'-', m1, m2, b'-', d1, d2] if year.len() == 4
                && year.iter().chain([m1, m2, d1, d2]).all(u8::is_ascii_digit)
        ));
    }

    #[test]
    fn offscreen_fixture_files_are_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("offscreen-fixture.png");
        super::save_capture(&path, b"fixture").unwrap();
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }
}
