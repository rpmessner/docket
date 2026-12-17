#![cfg(test)]

use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

/// Only the child opens the script for writing. A parallel test can otherwise
/// fork with that descriptor and keep the inode busy even after close + rename.
pub(super) fn install(path: &Path, script: &str, mode: u32) {
    let dir = tempfile::tempdir_in(path.parent().unwrap()).unwrap();
    let staged = dir.path().join("script");
    let status = Command::new("/bin/sh")
        .env_clear()
        .args(["-c", r#"printf '%s' "$1" > "$2""#, "fixture", script])
        .arg(&staged)
        .status()
        .unwrap();
    assert!(status.success(), "writing {}: {status}", path.display());
    fs::File::open(&staged).unwrap().sync_all().unwrap();
    fs::set_permissions(&staged, fs::Permissions::from_mode(mode)).unwrap();
    fs::rename(staged, path).unwrap();
}
