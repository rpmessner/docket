//! Host services shared by the command line and the optional desktop window.
#[cfg(feature = "client")]
pub mod control;
#[cfg(feature = "window")]
mod desktop;
#[cfg(feature = "window")]
mod notification;
#[cfg(feature = "window")]
pub use notification::{Notification, notify};
#[cfg(feature = "window")]
mod watch;
#[cfg(feature = "window")]
pub use desktop::*;
#[cfg(feature = "window")]
pub use watch::Watch;

use std::{env, path::PathBuf};

#[must_use]
pub fn expand_home(path: PathBuf) -> PathBuf {
    if let Ok(relative) = path.strip_prefix("~")
        && let Some(home) = env::home_dir()
    {
        return home.join(relative);
    }
    path
}

#[must_use]
pub fn registry_dir() -> Option<PathBuf> {
    env::var_os("FOREMAN_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".config/foreman")))
}

#[cfg(feature = "client")]
use std::{fs, io, os::unix::fs::OpenOptionsExt, path::Path, process::Command};

/// # Errors
/// Returns a launch error, or no date if the local clock command failed.
#[cfg(feature = "client")]
pub fn local_date() -> io::Result<Option<Vec<u8>>> {
    let date = Command::new("date").arg("+%F").output()?;
    Ok(date.status.success().then_some(date.stdout))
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
