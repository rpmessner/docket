use super::{
    fixture::{BINARY, Check, Id, Repo, descendants},
    read::OLD_OWNER,
};
use crate::fixture_io::write;
use serde::Deserialize;
use serde::de::IgnoredAny;
use std::{collections::BTreeMap, fs};

#[derive(Deserialize)]
struct Column {
    column: String,
}

#[derive(Deserialize)]
struct State {
    state: String,
}

#[derive(Deserialize)]
struct Status {
    status: String,
}

fn clear_wait(repo: &Repo) -> String {
    repo.read::<Column>(&["column", "clear", "test-1"]).column
}

#[test]
fn saved_wait_survives_a_ticket_file_sync() {
    let repo = Repo::new();
    let dependency = ("blocked_by", "[test-2]");
    repo.put("test-1", &[dependency]);
    repo.put("test-2", &[]);
    let wait = repo.card("test-1", "ready");
    let ticket = repo.root.join("tickets/test-1.md");
    repo.ok(&[
        "column",
        "wait",
        "test-1",
        "--reason",
        "Wait",
        "--waits-on",
        "test-2",
    ]);
    let saved = fs::read(&wait).unwrap();
    let original = fs::read(&ticket).unwrap();
    for change in [
        Some(("status", "in_progress")),
        None,
        Some(("title", "Edited upstream")),
    ] {
        if let Some(change) = change {
            repo.put("test-1", &[dependency, change]);
            assert_eq!(repo.ids(&["ready"]), Vec::<String>::new());
        } else {
            fs::remove_file(&ticket).unwrap();
            let out = repo.run(&["ready"]);
            assert_eq!(out.code, Some(2), "{out}");
            assert!(
                out.stderr.contains("column record has no matching ticket"),
                "{out}"
            );
        }
        assert_eq!(fs::read(&wait).unwrap(), saved);
    }
    write(ticket, original);
    repo.ok(&["close", "test-2", "--reason", "Done"]);
    assert_eq!(clear_wait(&repo), "ready");
    assert_eq!(repo.ids(&["ready"]), ["test-1"]);
}

#[test]
fn step_outcomes_from_a_linked_checkout_allow_the_main_wait_to_clear() {
    let mut repo = Repo::new();
    repo.put("test-1", &[]);
    repo.config("prefix = \"test\"\n");
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "base"]);
    repo.terminal_id = Some("t8");
    let linked = repo.worktree("other");
    let path = repo.card("test-1", "ready");
    for (verb, extra) in [
        ("done", &[][..]),
        ("cannot-do", &["--reason", "Unavailable"][..]),
    ] {
        let step: Id = repo.read(&[
            "step",
            "create",
            "Try the display",
            "--then",
            "Verify",
            "--ticket",
            "test-1",
        ]);
        let id = step.id.as_str();
        repo.ok(&[
            "column",
            "wait",
            "test-1",
            "--reason",
            "Try it",
            "--waits-on",
            id,
        ]);
        let saved = fs::read(&path).unwrap();
        assert_eq!(
            repo.read_at::<State>(&linked, &["step", "show", id]).state,
            "open"
        );
        let out = repo.run(&["column", "clear", "test-1"]);
        assert_ne!(out.code, Some(0), "{out}");
        let outcome: State = repo.read_at(
            &linked,
            &[&["step", verb, id, "--owner"][..], extra].concat(),
        );
        assert_eq!(fs::read(&path).unwrap(), saved);
        assert_eq!(outcome.state, verb.replace('-', "_"));
        assert_eq!(
            repo.read::<State>(&["step", "show", id]).state,
            outcome.state
        );
        assert_eq!(clear_wait(&repo), "ready");
    }
}

#[test]
fn linked_board_edits_require_main() {
    let repo = Repo::new();
    repo.put("test-1", &[]);
    repo.put("test-2", &[("status", "deferred")]);
    repo.card("test-1", "ready");
    repo.git(&["add", "tickets"]);
    repo.git(&["commit", "-qm", "base"]);
    let linked = repo.scratch_path("linked");
    repo.git(&[
        "worktree",
        "add",
        "-q",
        "--detach",
        linked.to_str().unwrap(),
    ]);
    let snapshot = || {
        let roots = [
            repo.root.join("tickets"),
            linked.join("tickets"),
            repo.root.join(".git/docket"),
        ];
        roots
            .into_iter()
            .filter(|root| root.exists())
            .flat_map(|root| {
                let mut paths = descendants(&root);
                paths.push(root);
                paths
            })
            .map(|path| {
                let bytes = path.is_file().then(|| fs::read(&path).unwrap());
                (path, bytes)
            })
            .collect::<BTreeMap<_, _>>()
    };
    let refused = |args: &[&str]| {
        let before = snapshot();
        let out = repo.run_at(&linked.join("tickets"), args);
        assert_eq!(out.code, Some(2), "{out}");
        assert!(out.stderr.contains("main checkout"), "{out}");
        assert_eq!(snapshot(), before);
    };
    repo.ok(&["ready"]); // Save first-load migration before snapshotting.
    let wait = ["column", "wait", "test-1", "--reason", "don't ship $yet"];
    refused(&wait);
    refused(&["close", "test-1", "--reason", "Done"]);
    assert_eq!(repo.read::<Column>(&wait).column, "blocked");
    assert_eq!(clear_wait(&repo), "ready");
    assert_eq!(
        repo.read::<Status>(&["close", "test-1", "--reason", "Done"])
            .status,
        "closed"
    );
    refused(&["reopen", "test-2"]);
}

#[test]
fn linked_store_shares_limits_but_board_moves_travel_with_tickets() {
    #[derive(Debug, Deserialize)]
    struct Row {
        id: String,
        title: String,
    }
    let repo = Repo::new();
    repo.put("test-1", &[]);
    repo.card("test-1", "ready");
    repo.ok(&["ready"]);
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "base"]);
    let linked = repo.worktree("other");
    let local = repo.run(&["ready"]);
    let other = repo.run_at(&linked, &["ready"]);
    let (_local, _other) = (local.json::<IgnoredAny>(), other.json::<IgnoredAny>());
    assert_eq!(other.stdout, local.stdout);
    repo.ok_at(&linked, &["build-limit", "--repo", "2", "--owner"]);
    assert_eq!(
        fs::read_to_string(repo.root.join(".git/docket/build-limit"))
            .unwrap()
            .trim(),
        "2"
    );
    for path in [&linked, &repo.root] {
        assert_eq!(repo.git_at(path, &["status", "--porcelain"]), "");
    }
    repo.ok_at(&linked, &["update", "test-1", "--title", "Merged"]);
    repo.git_at(&linked, &["commit", "-qam", "change"]);
    repo.git(&["merge", "--ff-only", "other"]);
    let [row]: [Row; 1] = repo.read(&["ready"]);
    assert_eq!((row.id.as_str(), row.title.as_str()), ("test-1", "Merged"));
    repo.ok(&["column", "wait", "test-1", "--reason", "Split it"]);
    assert_eq!(repo.ids(&["ready"]), Vec::<String>::new());
    assert_eq!(repo.ids_at(&linked, &["ready"]), Vec::<String>::new());
    let saved: Column =
        serde_json::from_slice(&fs::read(linked.join("tickets/test-1.column.json")).unwrap())
            .unwrap();
    assert_eq!(saved.column, "ready");
    repo.git(&["add", "tickets/test-1.column.json"]);
    repo.git(&["commit", "-qm", "Wait on the board"]);
    let clone = repo.scratch_path("clone");
    repo.git(&["clone", "-q", ".", clone.to_str().unwrap()]);
    assert_eq!(repo.ids_at(&clone, &["ready"]), Vec::<String>::new());
    assert!(!clone.join(".git/docket/build-limit").exists());
}

#[test]
fn linked_checkout_predates_scheduled_ticket() {
    let repo = Repo::new();
    repo.put("test-1", &[]);
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "base"]);
    let linked = repo.worktree("older");
    repo.put("test-2", &[]);
    repo.card("test-2", "ready");
    assert!(repo.read_at::<Check>(&linked, &["check"]).valid);
    assert_eq!(repo.ids_at(&linked, &["ready"]), Vec::<String>::new());
    assert_eq!(repo.ids(&["ready"]), ["test-2"]);
    repo.ok_at(&linked, &["update", "test-1", "--title", "Change"]);
    let hooks = repo.root.join(".git/hooks");
    fs::create_dir_all(&hooks).unwrap();
    repo.script(
        ".git/hooks/pre-commit",
        "exec \"$DOCKET_BIN\" check > /dev/null\n",
    );
    let out = repo.run_command(repo.git_command(&linked).env("DOCKET_BIN", BINARY).args([
        "-c",
        &format!("core.hooksPath={}", hooks.display()),
        "commit",
        "-qam",
        "change",
    ]));
    assert_eq!(out.code, Some(0), "{out}");
    assert_eq!(repo.ids_at(&linked, &["ready"]), Vec::<String>::new());
    assert_eq!(repo.ids(&["ready"]), ["test-2"]);
}

#[test]
fn obsolete_not_now_is_ignored() {
    let repo = Repo::new();
    repo.ok(&["build-limit", "1", "--owner"]);
    repo.put("test-1", &[("status", "deferred")]);
    let entry = repo.root.join(".git/docket/not-now/test-2");
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    let mark = "0".repeat(64);
    write(&entry, &mark);
    let report: Check = repo.read(&["check"]);
    assert!(report.valid);
    assert_eq!(report.warnings, Vec::<String>::new());
    assert_eq!(fs::read_to_string(entry).unwrap(), mark);
}

#[test]
fn an_inline_legacy_mark_does_not_schedule_the_card() {
    let repo = Repo::new();
    let mark = format!(
        "{{by: {}, at: 2026-12-13T01:02:03Z}}",
        OLD_OWNER.trim_start_matches("--")
    );
    repo.put("test-1", &[("go", &mark)]);
    let ticket = repo.root.join("tickets/test-1.md");
    let original = fs::read(&ticket).unwrap();
    let out = repo.run(&["check"]);
    assert_eq!(out.code, Some(0), "{out}");
    assert_eq!(fs::read(&ticket).unwrap(), original);
    assert_eq!(repo.ids(&["ready"]), Vec::<String>::new());
    let migration = repo.root.join("tickets/.board-cutover.json");
    let saved = fs::read(&migration).unwrap();
    assert_eq!(repo.ids(&["ready"]), Vec::<String>::new());
    assert_eq!(fs::read(migration).unwrap(), saved);
    assert_eq!(fs::read(ticket).unwrap(), original);
    assert!(!repo.root.join(".git/docket/go/test-1").exists());
}
