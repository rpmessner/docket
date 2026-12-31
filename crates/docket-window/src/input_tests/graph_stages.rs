use super::*;
use docket_core::{
    Repository,
    column::{Actor, Change, Column, Event, Run},
};
use docket_wire::{Action, Reply};

const TICKET: &str = "test-1.1";
const REVIEW: &str = r#"- Stage log: {"at":"2026-12-19T10:00:00Z","kind":"stage","from":"build","to":"review","graph":"allowed"}
"#;

fn open(column: Column, log: Option<&str>) -> (Session, std::path::PathBuf, std::path::PathBuf) {
    let (mut shell, dir) = Session::fixture_shell();
    let repo = dir.path().join("alpha");
    let config = dir.path().join("config.toml");
    let path = repo.join("builds/test-1.1/loop.md");
    writeln!(fs::File::create_new(&config).unwrap(), "repos = [{repo:?}]").unwrap();
    let ticket = COMPLETE
        .replace("test-1", TICKET)
        .replace("parent: null", "parent: test-1");
    fs::File::create(repo.join("tickets/test-1.1.md"))
        .unwrap()
        .write_all(ticket.as_bytes())
        .unwrap();
    if let Some(log) = log {
        write!(
            fs::File::create_new(&path).unwrap(),
            "# Loop: {TICKET} (factory blueprint pilot)\n\n- 2026-12-19 Fixture\n{log}"
        )
        .unwrap();
    }
    start_card(&repo, TICKET);
    if column == Column::Review {
        let loaded = Repository::load(&repo).unwrap();
        Repository::move_column(
            &repo,
            TICKET,
            loaded.get(TICKET).unwrap().column_move(),
            Change {
                actor: Actor::Worker,
                cause: Event::HandOff,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
    }
    shell.model = Some(Model::read(&config));
    shell.live = Some([TICKET.to_owned()].into());
    let mut s = Session::with_shell(shell, dir, 658., 760.);
    send(&mut s, Action::Graph(None));
    assert!(s.visible(TICKET));
    (s, config, path)
}

fn send(s: &mut Session, action: Action) {
    let reply = s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(action)).0
    });
    assert!(matches!(reply, Reply::State(_)), "{reply:?}");
    s.draw();
}

fn hover_reason(s: &mut Session, status: &str, reason: &str) {
    let label = s.bounds(&format!("Graph node {TICKET} {status}"));
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: label.center(),
        ..Default::default()
    }));
    s.draw();
    s.wait(1000);
    s.bounds(&format!("Tooltip {reason}"));
}

#[test]
fn building_node_follows_the_latest_logged_move() {
    let (mut s, config, path) = open(Column::Review, Some(REVIEW));
    assert!(s.visible("Graph node test-1.1 Review"));
    assert!(!s.visible("Graph node test-1.1 In progress"));
    hover_reason(&mut s, "Review", "In review");
    let watch = s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_ref().unwrap().watch.clone().unwrap()
    });
    let mut file = fs::OpenOptions::new().append(true).open(path).unwrap();
    writeln!(file, r#"- Stage log: {{"at":"2026-12-19T10:20:00Z","kind":"stage","from":"review","to":"try-it","graph":"allowed"}}"#).unwrap();
    writeln!(file, r#"- Stage log: {{"at":"2026-12-19T10:21:00Z","kind":"event","event":"note","stage":"try-it"}}"#).unwrap();
    drop(file);
    s.app.allow_parking();
    let wake = s
        .app
        .foreground_executor()
        .block_with_timeout(Duration::from_secs(3), watch.changed());
    assert!(
        matches!(wake, Ok(Ok(()))),
        "loop-only append did not wake the file watcher"
    );
    s.app.forbid_parking();
    s.shell.update(&mut s.app, |shell, cx| {
        assert!(shell.install(Model::read(&config), std::time::Instant::now(), cx));
    });
    s.draw();
    hover_reason(&mut s, "Review", "At Try it");
    assert!(!s.visible("node test-1.1 Off graph"));
}

#[test]
fn off_graph_move_marks_the_building_node() {
    let (mut s, _, _) = open(
        Column::InProgress,
        Some(concat!(
            r#"- Stage log: {"at":"2026-12-19T10:10:00Z","kind":"stage","from":"try-it","to":"correct","graph":"off-graph"}
"#,
            r#"- Stage log: {"at":"2026-12-19T10:11:00Z","kind":"event","event":"note","stage":"correct"}
"#,
        )),
    );
    assert!(s.visible("Graph node test-1.1 In progress"));
    hover_reason(&mut s, "In progress", "Fixing");
    assert!(s.visible("node test-1.1 Off graph"));
}

#[test]
fn graph_reason_can_be_read_without_a_pointer() {
    let (mut s, _, _) = open(Column::Review, Some(REVIEW));
    for _ in 0..30 {
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
            .unwrap();
        s.draw();
        if s.visible("Tooltip In review") {
            return;
        }
    }
    panic!("tab order never revealed the In review reason");
}

#[test]
fn a_building_node_without_a_log_still_shows_its_saved_column() {
    let (mut s, _, _) = open(Column::InProgress, None);
    assert!(s.visible("Graph node test-1.1 In progress"));
    assert!(!s.visible("node test-1.1 Off graph"));
}

#[test]
fn epic_map_counts_the_off_graph_build_as_part_of_its_stage() {
    let (mut s, config, _) = open(
        Column::InProgress,
        Some(
            r#"- Stage log: {"at":"2026-12-19T10:10:00Z","kind":"stage","from":"try-it","to":"correct","graph":"off-graph"}
"#,
        ),
    );
    let staged = s.dir.path().join("alpha/tickets/test-1.1.md");
    let fallback = staged.with_file_name("test-1.2.md");
    let text = fs::read_to_string(&staged).unwrap();
    fs::File::create_new(fallback)
        .unwrap()
        .write_all(text.replace(TICKET, "test-1.2").as_bytes())
        .unwrap();
    start_card(&s.dir.path().join("alpha"), "test-1.2");
    s.shell.update(&mut s.app, |shell, cx| {
        shell.live = Some([TICKET.to_owned(), "test-1.2".into()].into());
        assert!(shell.install(Model::read(&config), std::time::Instant::now(), cx));
    });
    send(&mut s, Action::EpicMap(None));
    let counts = "tile test-1 1 Correct · 1 Building";
    let subset = "tile test-1 1 off graph";
    assert!(s.visible(counts));
    assert!(s.visible(subset));
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Tickets);
    assert!(s.state().all_projects);
    assert!(s.visible(counts));
    assert!(s.visible(subset));
}
