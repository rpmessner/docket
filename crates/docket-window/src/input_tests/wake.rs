use super::{Model, Session, fs};
use crate::pulls::tests::{SAMPLE, stub};
use std::io::Write;
use std::{env, path::Path, process::Command, time::Instant};

// Run against a recording hc without touching the parent test runner's PATH.
fn isolated(test: &str) -> bool {
    if env::var_os("DOCKET_WAKE_TEST").is_some() {
        let first = env::split_paths(&env::var_os("PATH").expect("path"))
            .next()
            .expect("bin");
        assert_eq!(first, env::temp_dir());
        assert!(first.join("hc").is_file());
        return true;
    }
    let bin = tempfile::tempdir().expect("bin");
    stub(
        bin.path(),
        r#"case "$1" in
ls) echo '{"terminals":[]}' ;;
get) echo '{"address":"t99","name":"lead","status":{"app":"pi","state":"'"${STATUS:-working}"'"},"foreground":{"name":"pi"},"state":"live"}' ;;
send) echo "$*" >> "$TMPDIR/messages"; test ! -f "$TMPDIR/fail" || exit 1; echo '{}' ;;
esac"#,
    );
    fs::rename(bin.path().join("gh"), bin.path().join("hc")).expect("hc");
    let output = Command::new(env::current_exe().expect("runner"))
        .args(["--exact", &format!("input_tests::wake::{test}")])
        .env("DOCKET_WAKE_TEST", "1")
        .env("STATUS", if test == "pulls" { "done" } else { "working" })
        .env("TMPDIR", bin.path())
        .env(
            "PATH",
            env::join_paths([bin.path(), Path::new("/usr/bin")]).expect("path"),
        )
        .output()
        .expect("run");
    assert!(output.status.success(), "{output:?}");
    assert!(
        std::str::from_utf8(&output.stdout)
            .expect("test output")
            .contains("1 passed")
    );
    false
}
fn messages() -> String {
    let path = env::temp_dir().join("messages");
    if path.exists() {
        fs::read_to_string(path).expect("messages")
    } else {
        String::new()
    }
}
fn reload(s: &mut Session, coordinator: Option<&str>) {
    let mut model = Model {
        coordinator: coordinator.map(str::to_owned),
        ..Model::default()
    };
    model.add_repo(docket_core::Repository::load(&s.dir.path().join("alpha")).expect("repo"));
    install(s, model);
}
fn reload_override(s: &mut Session) {
    let root = s.dir.path().join("alpha");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "repos = ['{0}']\ncoordinator = 't11'\n[coordinators]\n'{0}' = 't99'",
        root.display()
    )
    .expect("write config");
    install(s, Model::read(config.path()));
}
fn install(s: &mut Session, model: Model) {
    s.shell.update(&mut s.app, |shell, cx| {
        shell.pulls.path = Some(s.dir.path().into());
        assert!(shell.install(model, Instant::now(), cx));
    });
    s.draw();
}
#[test]
fn pulls() {
    if !isolated("pulls") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    reload_override(&mut s);
    let refresh = |s: &mut Session, body: &str| {
        stub(s.dir.path(), body);
        s.wait(120_000);
        s.shell.update(&mut s.app, crate::Shell::activate_pulls);
        s.draw();
    };
    refresh(&mut s, "exit 1");
    assert_eq!(messages(), "");
    let gone = r#"case "$2" in
list) echo '[]' ;;
view) echo "$*" >> "$TMPDIR/checks"; echo '{"state":"MERGED"}' ;;
esac"#;
    refresh(&mut s, gone);
    refresh(&mut s, gone);
    assert_eq!(messages(), "send --json t99 [docket] alpha #7 merged\n");
    refresh(
        &mut s,
        &format!(
            "echo '{}'",
            SAMPLE
                .replace("/7\"", "/8\"")
                .replace("number\":7", "number\":8")
        ),
    );
    refresh(&mut s, &gone.replace("MERGED", "CLOSED"));
    assert_eq!(
        messages(),
        "send --json t99 [docket] alpha #7 merged\nsend --json t99 [docket] alpha #8 closed without merge\n"
    );
    assert_eq!(
        fs::read_to_string(env::temp_dir().join("checks"))
            .expect("checks")
            .lines()
            .count(),
        2
    );
}
#[test]
fn epic() {
    if !isolated("epic") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .expect("git")
            .success()
    );
    let mut repo = docket_core::Repository::load(&root).expect("repo");
    repo.edit_go("test-1", true, Some(docket_core::Role::Owner))
        .expect("approve epic");
    s.shell.update(&mut s.app, |shell, _| shell.model = None);
    reload_override(&mut s);
    assert_eq!(messages(), "");
    for id in ["test-1.2", "test-1.3"] {
        docket_core::Repository::write(&root, |repo| {
            let mut ticket = repo.get("test-1.1").expect("child").clone();
            ticket.id = id.into();
            Ok(ticket)
        })
        .expect("add child");
    }
    reload_override(&mut s);
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.2 test-1.3\n"
    );
}

fn batch_records(s: &mut Session) -> Vec<String> {
    s.records()
        .into_iter()
        .filter_map(|r| {
            use docket_wire::{BatchScope, Detail};
            if let Detail::BatchGo {
                scope: BatchScope::Epic,
                ..
            } = &r.detail
            {
                assert_eq!(r.epic.as_deref(), Some("test-1"));
            }
            matches!(r.detail, Detail::BatchGo { .. } | Detail::BatchUndo { .. })
                .then(|| serde_json::to_string(&r.detail).expect("detail"))
        })
        .collect()
}

fn preview_all(s: &mut Session) {
    let position = s.shell.update(&mut s.app, |shell, _| {
        *shell
            .graph
            .graph_targets
            .get("All epics · Mark 2 go")
            .expect("batch button")
    });
    s.dispatch(super::PlatformInput::MouseMove(super::MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
    assert_eq!(batch_records(s), Vec::<String>::new());
}

#[test]
fn graph_batch() {
    if !isolated("graph_batch") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    for (id, source) in [("test-2", "test-1"), ("test-2.1", "test-1.1")] {
        docket_core::Repository::write(&root, |repo| {
            let mut ticket = repo.get(source).expect("template").clone();
            ticket.id = id.into();
            ticket.parent = ticket.parent.map(|_| "test-2".into());
            Ok(ticket)
        })
        .expect("fixture");
    }
    reload_override(&mut s);
    s.hit("Pull requests");
    s.graph();
    assert_eq!(s.state().decisions, "Pulls");
    preview_all(&mut s);
    let lock = root.join(".git/.foreman-write-lock");
    fs::create_dir(&lock).expect("lock");
    s.list_key("tab");
    s.list_key("enter");
    assert!(s.shell.update(&mut s.app, |shell, _| {
        shell
            .graph
            .batch_error()
            .is_some_and(|e| e.contains("locked"))
    }));
    fs::remove_dir(lock).expect("unlock");
    s.click_graph("All epics · Mark 2 go");
    assert_eq!(
        s.shell.update(&mut s.app, |shell, _| shell
            .repo()
            .expect("repo")
            .ready_go(None, None)
            .len()),
        2
    );
    reload_override(&mut s);
    reload_override(&mut s);
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.1 test-2.1\n"
    );
    let lock = root.join(".git/.foreman-write-lock");
    fs::create_dir(&lock).expect("lock");
    s.click_graph("Undo");
    fs::remove_dir(lock).expect("unlock");
    s.click_graph("Undo");
    reload_override(&mut s);
    assert_eq!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .ready_go(None, None)
            .len(),
        0
    );
    s.click_graph("This epic · Mark 1 go");
    assert_eq!(
        batch_records(&mut s),
        [
            r#"{"kind":"batch_go","scope":"epic","count":0,"ids":[],"reason":"Another write has locked this repo"}"#,
            r#"{"kind":"batch_go","scope":"all","count":2,"ids":["test-1.1","test-2.1"]}"#,
            r#"{"kind":"batch_undo","count":0,"ids":[],"reason":"Another write has locked this repo"}"#,
            r#"{"kind":"batch_undo","count":2,"ids":["test-1.1","test-2.1"]}"#,
            r#"{"kind":"batch_go","scope":"epic","count":1,"ids":["test-1.1"]}"#,
        ]
    );
    let can_undo = |s: &mut Session| {
        s.shell.update(&mut s.app, |shell, _| {
            shell.graph.graph_targets.contains_key("Undo")
        })
    };
    assert!(can_undo(&mut s));
    let lock = root.join(".git/.foreman-write-lock");
    fs::create_dir(&lock).expect("lock");
    s.click_graph("All epics · Mark 1 go");
    assert!(!can_undo(&mut s), "next mark attempt retires previous undo");
    fs::remove_dir(lock).expect("unlock");
    assert_eq!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .ready_go(None, None)
            .len(),
        1
    );
    s.click_graph("All epics · Mark 1 go");
    assert!(can_undo(&mut s));
    s.wait(8100);
    s.draw();
    assert!(!can_undo(&mut s));
}

#[test]
fn stale_claim_go() {
    if !isolated("stale_claim_go") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").expect("ticket").clone();
        ticket.status = docket_core::Status::InProgress;
        Ok(ticket)
    })
    .expect("claim");
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(docket_core::herdr::live_tickets().expect("listing"));
    });
    reload(&mut s, Some("t99"));
    s.click(440., 205.);
    s.draw();
    s.click(860., 85.);
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .go_source("test-1.1")
            .is_some()
    );
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.1\n"
    );
}

#[test]
fn queue() {
    if !isolated("queue") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .expect("git")
            .success()
    );
    reload(&mut s, Some("t99"));
    s.hit("test-1.1");
    s.draw();
    s.hit("Mark go");
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    let line = "send --json --if working t99 [docket] ready: test-1.1\n";
    assert_eq!(messages(), line);
    fs::File::create_new(root.join("tickets/test-2.md"))
        .expect("fixture")
        .write_all(
            include_str!("../../../docket-core/tests/fixtures/canonical.ticket")
                .replace("test-1", "test-2")
                .as_bytes(),
        )
        .expect("blocker");
    let block = |blocked: bool| {
        docket_core::Repository::write(&root, |repo| {
            let mut ticket = repo.get("test-1.1").expect("ticket").clone();
            ticket.blocked_by = if blocked {
                vec!["test-2".into()]
            } else {
                vec![]
            };
            Ok(ticket)
        })
        .expect("dependency");
    };
    for target in [Some("t99"), None, Some("t99")] {
        block(true);
        reload(&mut s, target);
        block(false);
        reload(&mut s, target);
        reload(&mut s, target);
        if target.is_none() {
            fs::File::create_new(env::temp_dir().join("fail")).expect("fail");
        }
    }
    assert_eq!(messages(), line.repeat(3));
    let failures: Vec<_> = s
        .records()
        .into_iter()
        .filter_map(|r| {
            if let docket_wire::Detail::WakeFailed { reason, .. } = r.detail {
                Some(reason)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(failures.len(), 2);
    assert_eq!(
        failures.first().expect("no address"),
        "no coordinator configured"
    );
}
