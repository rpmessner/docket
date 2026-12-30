use super::{SAMPLE, Session, isolated, messages, reload, stub};
use std::{collections::BTreeMap, env, fs, io::Write};

fn scoped(s: &Session) {
    writeln!(
        fs::File::create(env::temp_dir().join("scoped")).unwrap(),
        "{}",
        s.dir.path().join("alpha").display()
    )
    .unwrap();
}

fn restart(s: &mut Session) {
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = None;
        shell.wakes.clear();
    });
    reload(s, None);
}

#[test]
fn mac_focus_is_independent_of_live_labels_and_wake() {
    if !isolated("scoped::mac_focus_is_independent_of_live_labels_and_wake") {
        return;
    }
    let mut s = Session::open();
    scoped(&s);
    let bin = env::temp_dir();
    let path = bin.as_os_str();
    assert!(crate::connection::app_running(path));
    fs::File::create(bin.join("app-down")).unwrap();
    assert!(!crate::connection::app_running(path));
    stub(s.dir.path(), "echo '[]'");
    reload(&mut s, None);
    let (store, id) = s.ask(None);
    s.hit("Questions");
    s.hit("Accept");
    s.draw();
    assert!(store.show(&id).unwrap().header.answer.is_some());
    let sent = messages();
    assert!(
        sent.contains(&format!("[docket question {id}] answered.")),
        "{sent}"
    );
    fs::File::create(bin.join("build")).unwrap();
    let snapshot = docket_core::herdr::snapshot().unwrap();
    assert!(docket_core::herdr::building_ids(&snapshot.builds).contains("test-1.1"));
    fs::remove_file(bin.join("app-down")).unwrap();
    assert!(crate::connection::app_running(path));
    restart(&mut s);
    assert_eq!(messages(), sent);
}

#[test]
fn missing_hc_keeps_local_answer_after_restart() {
    if !isolated("scoped::missing_hc_keeps_local_answer_after_restart") {
        return;
    }
    let mut s = Session::open();
    fs::remove_file(env::temp_dir().join("hc")).unwrap();
    assert_eq!(
        docket_core::herdr::snapshot().unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    let (store, id) = s.ask(None);
    s.hit("Questions");
    s.hit("Accept");
    s.app.run_until_parked();
    restart(&mut s);
    assert_eq!(s.state().machine, "Local");
    assert_eq!(
        store.show(&id).unwrap().header.answer,
        Some(docket_core::question::Action::Accept)
    );
    assert_eq!(messages(), "");
}

#[test]
fn answers() {
    use docket_wire::{Action, Reply, Request, Response};
    if !isolated("scoped::answers") {
        return;
    }
    let mut s = Session::open();
    scoped(&s);
    stub(s.dir.path(), "echo '[]'");
    for (address, title) in [
        ("t55", "Publish the timetable?"),
        ("t88", "Publish the fares?"),
    ] {
        if address == "t55" {
            fs::File::create(env::temp_dir().join("build")).unwrap();
        }
        let (_, id) = s.ask_named(
            Some(docket_core::question::Asker {
                address: address.into(),
                name: None,
            }),
            "test-1.1",
            title,
            "test-1.1",
            "Yes",
        );
        super::reload_override(&mut s);
        s.shell.update(&mut s.app, |shell, cx| {
            for action in [
                Action::Question(id.clone()),
                Action::Answer(id.clone(), Response::Write("private".into())),
            ] {
                let reply = shell.request(Request::Send(action)).0;
                assert!(matches!(reply, Reply::State(_)), "{reply:?}");
            }
            shell.deliver(cx);
        });
        s.app.run_until_parked();
    }
    let sent = messages();
    assert!(sent.contains("t55 [docket question"), "{sent}");
    assert!(sent.contains("t41 [docket question"), "{sent}");
    assert_eq!(sent.matches("private").count(), 1);
}

#[test]
fn step_after_move() {
    if isolated("scoped::step_after_move") {
        moved_step();
    }
}

#[test]
fn step_after_move_with_slow_client() {
    if !isolated("scoped::step_after_move_with_slow_client") {
        return;
    }
    let bin = env::temp_dir();
    fs::File::create(bin.join("slow-list")).unwrap();
    moved_step();
    assert!(bin.join("delayed").exists());
}

fn moved_step() {
    use docket_core::steps::{Action, Steps};
    let mut s = Session::open();
    scoped(&s);
    let _question = s.ask(None);
    let root = s.dir.path().join("alpha");
    let config = docket_platform::window_config().unwrap();
    assert!(config.starts_with(env::temp_dir()));
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    writeln!(fs::File::create(config).unwrap(), "repos = [{root:?}]").unwrap();
    let store = Steps::open(&root).unwrap();
    let done = || {
        let row = store
            .create(
                Some("test-1.1"),
                "Open the window.",
                "Check the layout.",
                None,
                "t55",
            )
            .unwrap();
        store
            .respond(&row, Action::Done(None), docket_core::Role::Owner)
            .unwrap()
            .1
            .unwrap()
            .attempt()
            .unwrap();
    };
    done();
    docket_core::Repository::write(&root, |repo| {
        let mut epic = repo.get("test-1").unwrap().clone();
        epic.id = "test-2".into();
        Ok(epic)
    })
    .unwrap();
    docket_core::Repository::write(&root, |repo| {
        let mut task = repo.get("test-1.1").unwrap().clone();
        task.parent = Some("test-2".into());
        Ok(task)
    })
    .unwrap();
    done();
    let folder = root.join("builds/test-1.1");
    fs::create_dir_all(&folder).unwrap();
    let record = include_str!("../../../../docket-core/src/doc/fixtures/round.txt")
        .replace("ex-42", "test-1.1")
        .replace("/work/example", root.to_str().unwrap())
        .replace("Coordinator: t1", "Coordinator: t41")
        .replace("Terminal: t3", "Terminal: t55");
    fs::File::create(folder.join("loop.md"))
        .unwrap()
        .write_all(record.as_bytes())
        .unwrap();
    fs::File::create(env::temp_dir().join("build")).unwrap();
    done();
    fs::File::create(folder.join("loop.md"))
        .unwrap()
        .write_all(
            record
                .replace(root.to_str().unwrap(), "/other/worktree")
                .as_bytes(),
        )
        .unwrap();
    done();
    fs::remove_file(env::temp_dir().join("build")).unwrap();
    done();
    let sent = messages();
    for (line, address) in sent.lines().zip(["t41", "t42", "t41", "t42", "t42"]) {
        assert!(line.contains(address), "{sent}");
    }
    assert_eq!(sent.lines().count(), 5);
}

fn pull(listing: &str) -> Session {
    let mut s = Session::open();
    scoped(&s);
    let _question = s.ask(None);
    stub(s.dir.path(), &format!("echo '{listing}'"));
    reload(&mut s, None);
    s.draw();
    s.hit("Pull requests");
    s.draw();
    s
}

fn hold_for_foreman(root: &std::path::Path, ticket: &str) {
    #[derive(serde::Serialize)]
    struct Run<'a> {
        ticket: &'a str,
        project: &'static str,
        root: &'a std::path::Path,
        state: &'static str,
        asks: BTreeMap<String, String>,
    }
    let run = Run {
        ticket,
        project: "test",
        root,
        state: "waiting",
        asks: BTreeMap::new(),
    };
    let ledger = BTreeMap::from([("runs", BTreeMap::from([("run-fixture", run)]))]);
    let data = docket_platform::data_dir().unwrap();
    fs::create_dir_all(&data).unwrap();
    let file = fs::File::create(data.join(docket_core::foreman::LEDGER_FILE)).unwrap();
    serde_json::to_writer(file, &ledger).unwrap();
}

#[test]
fn approval_for_a_foreman_run_does_not_wake_the_coordinator() {
    if !isolated("scoped::approval_for_a_foreman_run_does_not_wake_the_coordinator") {
        return;
    }
    let mut s = pull(SAMPLE);
    let root = s.dir.path().join("alpha");
    hold_for_foreman(&root, "test-1.1");
    s.hit("Approve");
    s.draw();
    assert_eq!(messages(), "");
    let url = "https://github.com/demo/alpha/pull/7";
    let head = "abcdef1234567890abcdef1234567890abcdef12";
    let store = docket_core::pull::receipt::Store::local(url, &root, false).unwrap();
    assert_eq!(
        store.check(head),
        docket_core::pull::receipt::Verdict::OwnerApproved
    );
}

#[test]
fn approval_for_a_legacy_build_still_wakes_the_coordinator() {
    if !isolated("scoped::approval_for_a_legacy_build_still_wakes_the_coordinator") {
        return;
    }
    let mut s = pull(SAMPLE);
    hold_for_foreman(&s.dir.path().join("alpha"), "test-1.2");
    s.hit("Approve");
    s.draw();
    let sent = messages();
    assert!(sent.contains("t99 [docket pull] Approved."), "{sent}");
    assert!(
        sent.contains("t41 [docket pull] For information only"),
        "{sent}"
    );
}

#[test]
fn approval_and_merge() {
    if !isolated("scoped::approval_and_merge") {
        return;
    }
    let mut s = pull(SAMPLE);
    stub(
        s.dir.path(),
        r#"case "$2" in
list) echo '[]' ;;
view) echo '{"state":"MERGED"}' ;;
esac"#,
    );
    s.hit("Approve");
    s.draw();
    let sent = messages();
    assert!(sent.contains("t99 [docket pull] Approved."), "{sent}");
    assert!(
        sent.contains("t41 [docket pull] For information only"),
        "{sent}"
    );
    assert!(sent.contains("t41 [docket] alpha #7 is merged."), "{sent}");
    assert_eq!(sent.lines().count(), 3);
}

#[test]
fn coordinator_started_after_approval_gets_merge() {
    if !isolated("scoped::coordinator_started_after_approval_gets_merge") {
        return;
    }
    let mut s = pull(SAMPLE);
    let marker = env::temp_dir().join("scoped");
    fs::rename(&marker, env::temp_dir().join("root")).unwrap();
    s.hit("Approve");
    s.draw();
    assert!(
        messages().contains("t42 [docket pull] Approved."),
        "{}",
        messages()
    );
    fs::rename(env::temp_dir().join("root"), marker).unwrap();
    stub(
        s.dir.path(),
        r#"case "$2" in
list) echo '[]' ;;
view) echo '{"state":"MERGED"}' ;;
esac"#,
    );
    s.wait(120_000);
    s.shell.update(&mut s.app, crate::Shell::activate_pulls);
    s.draw();
    let sent = messages();
    assert!(sent.contains("t41 [docket] alpha #7 is merged."), "{sent}");
    assert_eq!(sent.lines().count(), 2);
}

#[test]
fn merged_after_exit_does_not_wake_merger() {
    if !isolated("scoped::merged_after_exit_does_not_wake_merger") {
        return;
    }
    let mut s = pull(SAMPLE);
    s.hit("Approve");
    s.draw();
    let sent = messages();
    assert_eq!(sent.lines().count(), 2);
    fs::File::create(env::temp_dir().join("ended-a")).unwrap();
    stub(
        s.dir.path(),
        r#"case "$2" in
list) echo '[]' ;;
view) echo '{"state":"MERGED"}' ;;
esac"#,
    );
    s.wait(120_000);
    s.shell.update(&mut s.app, crate::Shell::activate_pulls);
    s.draw();
    assert_eq!(messages(), sent);
}

#[test]
fn repair() {
    if !isolated("scoped::repair") {
        return;
    }
    let mut s = pull(&SAMPLE.replace("SUCCESS", "FAILURE"));
    s.hit("Send back for a fix");
    s.draw();
    assert!(
        messages().contains("t41 [docket] alpha #7 sent back"),
        "{}",
        messages()
    );
}

#[test]
fn advisory() {
    if !isolated("scoped::advisory") {
        return;
    }
    let mut s = Session::open();
    scoped(&s);
    writeln!(
        fs::File::create_new(s.dir.path().join("alpha/docket.toml")).unwrap(),
        "prefix = 'test'\nadvisory_checks = ['Tests']"
    )
    .unwrap();
    let listing = SAMPLE.replace("SUCCESS", "FAILURE");
    stub(s.dir.path(), &format!("echo '{listing}'"));
    reload(&mut s, None);
    assert!(
        messages().contains("t41 [docket] https://github.com/demo/alpha/pull/7"),
        "{}",
        messages()
    );
}

#[test]
fn unrelated_pull() {
    if !isolated("scoped::unrelated_pull") {
        return;
    }
    let mut s = pull(&SAMPLE.replace("test-1.1-index", "daily"));
    s.hit("Approve");
    s.draw();
    assert!(messages().contains("t99 [docket pull] Approved."));
    assert_eq!(messages().lines().count(), 1);
}
