//! One secret read through 1Password's `op` CLI, inside a deadline. The secret
//! leaves on `op`'s stdout only: its stderr is dropped, so nothing it prints
//! can echo the secret into docket's output.
use crate::bounded::wait_within;
use std::{
    ffi::OsStr,
    io::{self, Read},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Read the secret at `reference` (an `op://vault/item/field` reference) with
/// `op read`, within `deadline` counting `op`'s own time. Uses the desktop app
/// integration: no account or session flags.
/// # Errors
/// Refuses a reference that is not one `op://` line; returns `op`'s failure
/// (locked, missing item, not installed) or `TimedOut` once the deadline passes.
pub fn read_secret(reference: &str, deadline: Duration) -> io::Result<String> {
    read_with(OsStr::new("op"), reference, deadline)
}

fn read_with(program: &OsStr, reference: &str, deadline: Duration) -> io::Result<String> {
    let started = Instant::now();
    if !reference.starts_with("op://") || reference.chars().any(char::is_control) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected one op:// reference",
        ));
    }
    let mut child = Command::new(program)
        .args(["read", "--no-newline", reference])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("no stdout"))?;
    let reader = thread::spawn(move || {
        let mut out = Vec::new();
        stdout.read_to_end(&mut out).map(|_| out)
    });
    let status = wait_within(&mut child, deadline, started)?;
    // The pipe closes once op exits, so the join cannot block.
    let out = reader
        .join()
        .map_err(|_panic| io::Error::other("stdout reader failed"))??;
    if !status.success() {
        return Err(io::Error::other("op read failed"));
    }
    String::from_utf8(out)
        .map_err(|_utf8| io::Error::new(io::ErrorKind::InvalidData, "secret is not UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write, os::unix::fs::PermissionsExt, path::Path};

    const REF: &str = "op://Test/Jev/key";

    fn script(dir: &Path, body: &str) -> std::path::PathBuf {
        let path = dir.join("fake-op");
        fs::File::create(&path)
            .unwrap()
            .write_all(format!("#!/bin/sh\n{body}\n").as_bytes())
            .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    #[test]
    fn reads_the_secret_from_stdout_with_no_newline_flag() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(
            dir.path(),
            &format!(
                "printf '%s\\n' \"$@\" > {0}/argv\nprintf 'k3y-value\\n'",
                dir.path().display()
            ),
        );
        let secret = read_with(fake.as_os_str(), REF, Duration::from_secs(5)).unwrap();
        assert_eq!(secret, "k3y-value\n");
        let argv = fs::read_to_string(dir.path().join("argv")).unwrap();
        assert_eq!(argv, format!("read\n--no-newline\n{REF}\n"));
    }

    #[test]
    fn a_failed_read_is_an_error_that_drops_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(dir.path(), "printf 'leaked-secret' >&2\nexit 1");
        let error = read_with(fake.as_os_str(), REF, Duration::from_secs(5)).unwrap_err();
        assert!(!error.to_string().contains("leaked-secret"));
    }

    #[test]
    fn a_slow_op_times_out_at_the_deadline() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(dir.path(), "exec sleep 10");
        let started = Instant::now();
        let error = read_with(fake.as_os_str(), REF, Duration::from_millis(300)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_missing_op_is_an_error() {
        assert!(read_with(OsStr::new("/nonexistent/op"), REF, Duration::from_secs(1)).is_err());
    }

    #[test]
    fn refuses_anything_but_one_op_reference() {
        for reference in ["", "key", "https://x/y", "op://a\nb"] {
            let error = read_with(
                OsStr::new("/nonexistent"),
                reference,
                Duration::from_secs(1),
            )
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{reference:?}");
        }
    }
}
