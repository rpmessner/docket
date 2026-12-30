use super::{BTreeMap, OsString, PathBuf, io};
use std::time::Duration;

#[derive(Debug)]
pub struct WindowProcess;

fn unavailable() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "ui relaunch requires a Linux Hyprland session",
    )
}

/// # Errors
/// Always unavailable on this platform.
pub fn relaunch_runtime() -> io::Result<PathBuf> {
    Err(unavailable())
}

impl WindowProcess {
    /// # Errors
    /// Always unavailable on this platform.
    pub fn open(_pid: u32) -> io::Result<Self> {
        Err(unavailable())
    }

    /// # Errors
    /// Always unavailable on this platform.
    pub fn environment(&self) -> io::Result<BTreeMap<OsString, OsString>> {
        Err(unavailable())
    }

    /// # Errors
    /// Always unavailable on this platform.
    pub fn detached(&self) -> io::Result<bool> {
        Err(unavailable())
    }

    /// # Errors
    /// Always unavailable on this platform.
    pub fn stop(&self) -> io::Result<()> {
        Err(unavailable())
    }

    /// # Errors
    /// Always unavailable on this platform.
    pub fn wait(&self, _limit: Duration) -> io::Result<bool> {
        Err(unavailable())
    }
}
