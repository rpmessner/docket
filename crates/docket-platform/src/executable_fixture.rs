use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

// A sibling test's fork can inherit a writer from the test process, keeping
// the inode busy even after that process closes and renames the script.
pub(super) fn install(path: &Path, body: &str) {
    let dir = tempfile::tempdir_in(path.parent().unwrap()).unwrap();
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
        .status()
        .unwrap();
    assert!(status.success(), "writing {}: {status}", path.display());
    fs::set_permissions(&staged, fs::Permissions::from_mode(0o700)).unwrap();
    fs::rename(staged, path).unwrap();
}
