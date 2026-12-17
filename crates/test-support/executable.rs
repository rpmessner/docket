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

/// On macOS the first launch alone can exceed the snapshot deadline. Exit
/// before the fixture records a call or consumes any of its scripted replies.
pub(super) fn install_hc(path: &Path, body: &str, mode: u32) {
    let script = format!("#!/bin/sh\n[ \"$1\" != --warm-up ] || exit 0\n{body}");
    install(path, &script, mode);
    let status = Command::new(path)
        .env_clear()
        .arg("--warm-up")
        .status()
        .unwrap();
    assert!(status.success(), "warming {}: {status}", path.display());
}
