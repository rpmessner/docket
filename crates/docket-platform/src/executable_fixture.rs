use std::{fs, io, os::unix::fs::PermissionsExt, path::Path, process::Command};

// A sibling test's fork can inherit a writer from the test process, keeping
// the inode busy even after that process closes and renames the script.
pub(super) fn install(path: &Path, body: &str) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "fixture path has no parent"))?;
    let dir = tempfile::tempdir_in(parent)?;
    let staged = dir.path().join("script");
    let status = Command::new("/bin/sh")
        .env_clear()
        .args([
            "-c",
            r#"printf '%s\n' '#!/bin/sh' "$1" > "$2""#,
            "fixture",
            body,
        ])
        .arg(&staged)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "writing {}: {status}",
            path.display()
        )));
    }
    fs::set_permissions(&staged, fs::Permissions::from_mode(0o700))?;
    fs::rename(staged, path)
}
