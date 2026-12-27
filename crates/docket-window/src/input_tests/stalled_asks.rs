//! The window's stalled list accounts a Backlog blocker's open ask as a wait, as `docket stalled` does.
use super::{COMPLETE, Model, Session};
use std::{fs, io::Write as _, path::Path, process::Command};

const GO: &str = "close_reason: null\ngo: {by: owner, at: '2026-12-13T01:02:03Z'}";

fn write(path: &Path, value: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(value.as_bytes())
        .unwrap();
}

fn repo(root: &Path, prefix: &str) {
    fs::create_dir_all(root.join("tickets")).unwrap();
    write(&root.join("docket.toml"), &format!("prefix = '{prefix}'\n"));
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
}

fn ticket(root: &Path, id: &str, edit: impl Fn(String) -> String) {
    write(
        &root.join(format!("tickets/{id}.md")),
        &edit(COMPLETE.replace("test-1", id)),
    );
}

fn step(root: &Path, ticket: &str) {
    docket_core::steps::Steps::open(root)
        .unwrap()
        .create(Some(ticket), "Check it", "Tell the coordinator", None, "t1")
        .unwrap();
}

/// A Go ticket in `alpha` blocked by a Backlog ticket, in `alpha` itself or in `beta`.
/// Returns the stalled ids the window lists.
fn stalled(foreign: bool, ask: bool) -> Vec<String> {
    let (mut shell, dir) = Session::fixture_shell();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    repo(&alpha, "ax");
    repo(&beta, "bx");
    let (blocker, home) = if foreign {
        ("bx-1", &beta)
    } else {
        ("ax-2", &alpha)
    };
    ticket(&alpha, "ax-1", |t| {
        t.replace("blocked_by: []", &format!("blocked_by: [{blocker}]"))
            .replace("close_reason: null", GO)
    });
    ticket(home, blocker, |t| {
        t.replace("status: open", "status: deferred")
    });
    if ask {
        step(home, blocker);
    }
    let config = dir.path().join("config.toml");
    write(
        &config,
        &format!("repos = [{alpha:?}, {beta:?}]\nnotifications = false\n"),
    );
    shell.model = Some(Model::read(&config));
    let model = shell.model.as_ref().unwrap();
    let repo = model
        .repos
        .iter()
        .filter_map(crate::model::Checkout::readable)
        .find(|r| r.root == alpha)
        .expect("alpha is readable");
    shell.stalled(repo).into_iter().map(|row| row.id).collect()
}

#[test]
fn a_backlog_blocker_in_another_repo_with_an_open_ask_is_not_stalled() {
    assert_eq!(stalled(true, false), ["ax-1"], "no ask: stalled");
    assert!(stalled(true, true).is_empty(), "open ask: waiting");
}

#[test]
fn a_backlog_blocker_in_the_same_repo_with_an_open_ask_is_not_stalled() {
    assert_eq!(stalled(false, false), ["ax-1"], "no ask: stalled");
    assert!(stalled(false, true).is_empty(), "open ask: waiting");
}
