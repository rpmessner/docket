//! Relaunch the docket window as the installed build: wait for this window to
//! exit, then start `<binary> ui`. Stages, verifies and installs nothing.
use std::{
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
};

const WAIT_THEN_START: &str = r#"i=0; while kill -0 "$1" 2>/dev/null && [ "$i" -lt 100 ]; do sleep 0.1; i=$((i+1)); done; exec "$2" ui"#;

/// Fails before anything closes if `binary` cannot run.
///
/// # Errors
/// Returns why `binary` could not be run or the relaunch could not start.
pub fn relaunch_installed_window(pid: u32, binary: &Path) -> Result<(), String> {
    let check = Command::new(binary)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Cannot run {}: {e}", binary.display()))?;
    if !check.success() {
        return Err(format!("{} --version failed", binary.display()));
    }
    Command::new("sh")
        .arg("-c")
        .arg(WAIT_THEN_START)
        .arg("docket-relaunch")
        .arg(pid.to_string())
        .arg(binary)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
        .map_err(|e| format!("Cannot start the relaunch: {e}"))
}
