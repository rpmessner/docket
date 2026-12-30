//! The window's Stuck list distinguishes failed builds from saved dependency waits.
use super::{COMPLETE, Model, Session, start_card};
use docket_core::{
    Repository,
    column::{Actor, Change, Column, Event, Run},
    herdr::{Build, Turn},
};
use std::{collections::BTreeSet, fs, io::Write as _, path::Path, process::Command};

const DEPENDENT: &str = "ax-1";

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

fn assert_saved_dependency_wait(foreign: bool) {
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
    ticket(&alpha, DEPENDENT, |t| {
        t.replace("blocked_by: []", &format!("blocked_by: [{blocker}]"))
    });
    ticket(home, blocker, |t| t);
    start_card(&alpha, DEPENDENT);
    shell.live = Some(BTreeSet::new());
    shell.terminals.insert(
        DEPENDENT.into(),
        Build {
            terminal: "t1".into(),
            turn: Turn::Error,
            gate: None,
            usage_limit: None,
        },
    );
    let config = dir.path().join("config.toml");
    write(
        &config,
        &format!("repos = [{alpha:?}, {beta:?}]\nnotifications = false\n"),
    );
    shell.model = Some(Model::read(&config));
    assert_eq!(stalled(&shell, &alpha), [DEPENDENT], "failed with no wait");

    let step = docket_core::steps::Steps::open(home)
        .unwrap()
        .create(
            Some(blocker),
            "Check it",
            "Tell the coordinator",
            None,
            "t2",
        )
        .unwrap();
    shell.model = Some(Model::read(&config));
    assert_eq!(stalled(&shell, &alpha), [DEPENDENT], "unlinked Step");

    let loaded = Repository::load(&alpha).unwrap();
    let running = loaded.get(DEPENDENT).unwrap().column_move().unwrap();
    let waiting = Repository::move_wait_column(
        &alpha,
        DEPENDENT,
        running,
        Change {
            actor: Actor::Coordinator,
            cause: Event::Wait,
            run: Run::Idle,
            public_reason: Some("Wait for the dependency"),
            at: jiff::Timestamp::now(),
        },
        blocker,
    )
    .unwrap();
    assert_eq!(waiting.column(), Column::Blocked);
    assert_eq!(waiting.wait_target(), Some(blocker));
    shell.model = Some(Model::read(&config));
    assert!(
        shell.model.as_ref().unwrap().steps[home]
            .iter()
            .any(|row| { row.id == step.id && row.state == docket_core::steps::State::Open })
    );
    assert_eq!(
        Repository::load(home)
            .unwrap()
            .get(blocker)
            .unwrap()
            .column(),
        Column::Backlog
    );
    assert!(stalled(&shell, &alpha).is_empty(), "saved dependency wait");
}

fn stalled(shell: &crate::Shell, root: &Path) -> Vec<String> {
    let repo = shell
        .model
        .as_ref()
        .unwrap()
        .repos
        .iter()
        .filter_map(crate::model::Checkout::readable)
        .find(|r| r.root == root)
        .expect("fixture checkout is readable");
    shell.stalled(repo).into_iter().map(|row| row.id).collect()
}

#[test]
fn a_saved_wait_on_a_foreign_backlog_blocker_with_an_open_step_is_not_stuck() {
    assert_saved_dependency_wait(true);
}

#[test]
fn a_saved_wait_on_a_local_backlog_blocker_with_an_open_step_is_not_stuck() {
    assert_saved_dependency_wait(false);
}
