//! Manual installation into user-owned Cargo and application directories.
use std::{io, path::Path, process::ExitCode};

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod host;

/// Check the candidate's consumers before altering schedules or destinations.
///
/// # Errors
/// Refuses unsupported hosts, failed preflight, or unmanaged install destinations.
/// Returns an error if publishing the macOS app and CLI fails.
pub fn run(
    cli_only: bool,
    preflight: impl FnOnce(&Path) -> io::Result<()>,
    record_install: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<ExitCode> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        host::run(cli_only, preflight, record_install)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        drop((cli_only, preflight, record_install));
        Err(io::Error::other("Docket installer requires Linux or macOS"))
    }
}
