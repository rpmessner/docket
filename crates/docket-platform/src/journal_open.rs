//! Where the local interaction log lives and how it is opened. The command line and the
//! window share it.
use std::{env, fs::OpenOptions, io, os::unix::fs::OpenOptionsExt, path::PathBuf};

/// Host state folder before any application's subdirectory is appended.
#[must_use]
pub fn state_home() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|h| h.join(".local/state")))
}

/// # Errors
/// Fails when no state directory is available.
pub fn journal_dir() -> io::Result<PathBuf> {
    Ok(state_home()
        .ok_or_else(|| io::Error::other("no state directory"))?
        .join("docket"))
}

/// Owner-only files that refuse to follow a symlink.
#[must_use]
pub fn journal_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed());
    options
}
