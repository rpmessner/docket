use super::{Session, example_step, studio};
use std::{fs, io::Write, path::PathBuf};

const BODY: &str = "Restore the reading position when switching projects.";
const NOTE: &str = "- 2026-12-16 Jo: Verified with two projects.";

fn check(s: &mut Session, text: &str, prefix: &str) {
    s.check_selectable(text, prefix);
    s.app.update(|cx| {
        cx.set_global(docket_platform::KeyMap::Command);
        docket_platform::copy_text(cx, "unchanged");
    });
    s.list_key("cmd-c");
    assert_eq!(s.clipboard().as_deref(), Some(prefix));
}

fn tickets(far: bool) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let path = root.join("tickets/test-1.1.md");
    let ticket = fs::read_to_string(&path).unwrap();
    let (header, _) = ticket.split_once("Hello.").unwrap();
    let mut file = tempfile::NamedTempFile::new_in(&root).unwrap();
    writeln!(file, "{header}{BODY}\n\n## Notes\n\n{NOTE}").unwrap();
    file.persist(path).unwrap();
    let repo = docket_core::Repository::load(&root).unwrap();
    if far {
        shell.machines.selected = Some("work_mac".into());
        shell.machines.limit_fixture(&repo);
    } else {
        let mut model = crate::Model::default();
        model.add_repo(repo);
        shell.model = Some(model);
    }
    let mut s = Session::with_shell(shell, dir, 1198., 820.);
    s.hit("List");
    s
}

fn decisions() -> Session {
    let mut s = Session::sized(1198., 920.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.restart_answers(s.dir.path());
        shell.machines.fixture("list", vec![]);
    });
    s.draw();
    s.hit("work_mac");
    s
}

#[test]
fn reader() {
    let mut s = tickets(true);
    s.hit("Open project-a test-1.1");
    check(&mut s, BODY, "Restore the reading position");
    if let Some(dir) = std::env::var_os("DOCKET_SELECTION_SHOTS") {
        let dir = PathBuf::from(dir);
        studio::capture(&mut s, &dir.join("after.png"));
        let mut local = tickets(false);
        local.hit("test-1.1");
        local.check_selectable(BODY, "Restore the reading position");
        studio::capture(&mut local, &dir.join("local.png"));
    }
}

#[test]
fn note() {
    let mut s = tickets(true);
    s.hit("Open project-a test-1.1");
    check(&mut s, &format!("{NOTE}\n"), "- 2026-12-16 Jo: Verified");
}

#[test]
fn list_row_drag_does_not_open() {
    let mut s = tickets(true);
    check(&mut s, "test-1.1", "test-1.1");
    assert!(!s.visible("Back to list"));
    s.hit("Open project-a test-1.1");
    assert!(s.visible("Back to list"));
}

#[test]
fn question() {
    let mut s = Session::sized(1198., 920.);
    let (store, id) = s.ask(None);
    let mut q = store.show(&id).unwrap();
    q.ask = "Restore the last project?".into();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.selected = Some("work_mac".into());
        shell.machines.fixture("connected", vec![q]);
    });
    s.draw();
    check(&mut s, "Restore the last project?", "Restore the last");
}

#[test]
fn pull_request() {
    let mut s = decisions();
    s.shell
        .update(&mut s.app, |shell, _| shell.machines.pull_fixture(false));
    s.draw();
    s.hit("Pull requests");
    check(
        &mut s,
        "Restore the last selection when the window opens.",
        "Restore the last selection",
    );
}

#[test]
fn step() {
    let mut s = decisions();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.step_fixture(Some(&example_step()), None);
    });
    s.draw();
    s.hit("Your steps");
    s.hit("Project picker");
    s.hit("Choose alpha");
    check(&mut s, "Check the exported file", "Check the exported");
}
