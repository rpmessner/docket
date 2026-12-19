//! Relaunch the docket window as the installed build: close this window once it
//! has exited, then start `docket ui`. Stages, verifies and installs nothing.
use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

const WAIT_THEN_START: &str = r#"i=0; while kill -0 "$1" 2>/dev/null && [ "$i" -lt 100 ]; do sleep 0.1; i=$((i+1)); done; exec docket ui"#;

/// Fails before anything closes if the installed `docket` cannot run.
///
/// # Errors
/// Returns why the installed `docket` could not be run or the relaunch could not start.
pub fn relaunch_installed_window(pid: u32) -> Result<(), String> {
    let check = Command::new("docket")
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Cannot run docket: {e}"))?;
    if !check.success() {
        return Err("Cannot run docket --version".into());
    }
    Command::new("sh")
        .arg("-c")
        .arg(WAIT_THEN_START)
        .arg("docket-relaunch")
        .arg(pid.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
        .map_err(|e| format!("Cannot start the relaunch: {e}"))
}
