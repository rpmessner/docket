#![cfg(unix)]

use super::*;
use std::{io::Write as _, os::unix::fs::PermissionsExt as _};

fn launcher(home: &Path, help: &str) -> PathBuf {
    let path = home.join("coordinator-start");
    let script = format!("#!/bin/sh\ntest \"$*\" = --help || exit 2\nprintf '%s\\n' '{help}'\n");
    // Write in the child so sibling test processes cannot inherit a write handle.
    assert!(
        Command::new("/bin/sh")
            .args(["-c", r#"printf '%s' "$1" > "$2""#, "fixture", &script])
            .arg(&path)
            .status()
            .expect("write fake launcher")
            .success()
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).expect("make executable");
    path.canonicalize().expect("resolve fixture launcher")
}

fn save_declaration(home: &Path, data: &[u8]) {
    let path = LauncherDeclaration::path_in(home).expect("launcher declaration path");
    fs::create_dir_all(path.parent().expect("declaration folder")).expect("create folder");
    fs::File::create(path)
        .expect("create declaration")
        .write_all(data)
        .expect("write declaration");
}

fn supported(home: &Path, launcher: &Path) -> Option<PathBuf> {
    LaunchSupport::read(home)?.matching_executable(launcher)
}

#[test]
fn absent_declaration_uses_launcher_help() {
    let home = tempfile::tempdir().unwrap();
    for help in [
        "  --issue TICKET  start an issue chat",
        "usage: coordinator-start [-h] [--issue TICKET]",
    ] {
        let path = launcher(home.path(), help);
        assert_eq!(supported(home.path(), &path), Some(path));
    }
}

#[test]
fn absent_declaration_does_not_enable_an_older_launcher() {
    let home = tempfile::tempdir().unwrap();
    let path = launcher(
        home.path(),
        "  --issue-list  list issues without --issue support",
    );
    assert_eq!(supported(home.path(), &path), None);
}

#[test]
fn full_declaration_takes_precedence_over_help() {
    #[derive(serde::Serialize)]
    struct Declaration<'a> {
        version: u64,
        issue_chat: bool,
        executable: &'a Path,
    }
    let home = tempfile::tempdir().unwrap();
    let path = launcher(home.path(), "  --global  start a global coordinator");
    let data = serde_json::to_vec(&Declaration {
        version: 1,
        issue_chat: true,
        executable: &path,
    })
    .expect("serialize declaration");
    save_declaration(home.path(), &data);
    assert_eq!(supported(home.path(), &path), Some(path));

    let other = tempfile::tempdir().unwrap();
    let other = launcher(other.path(), "  --issue TICKET");
    assert_eq!(supported(home.path(), &other), None);
}

#[test]
fn present_declaration_does_not_fall_back_to_help() {
    let home = tempfile::tempdir().unwrap();
    let path = launcher(home.path(), "  --issue TICKET");
    for data in ["invalid json", r#"{"version":1}"#] {
        save_declaration(home.path(), data.as_bytes());
        assert_eq!(supported(home.path(), &path), None);
    }
}
