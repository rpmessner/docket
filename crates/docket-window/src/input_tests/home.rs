use super::{COMPLETE, Session};
use docket_core::{
    Repository, Role,
    herdr::{Build, Turn},
};
use docket_wire::{Action, Reply, Request};
use gpui::{KeyDownEvent, Keystroke, Modifiers, MouseMoveEvent, PlatformInput};
use std::{collections::BTreeSet, fs::File, io::Write as _, path::Path};

fn write_ticket(root: &Path, id: &str, title: &str) {
    let ticket = COMPLETE.replace("test-1", id).replace("Read me", title);
    write_fixture(root, id, &ticket);
}

fn write_fixture(root: &Path, id: &str, text: &str) {
    File::create(root.join(format!("tickets/{id}.md")))
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn send(s: &mut Session, action: Action) {
    let reply = s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(action)).0
    });
    assert!(matches!(reply, Reply::State(_)), "{reply:?}");
    s.draw();
}

fn paints_selection(s: &mut Session, tab: &str) -> bool {
    let bounds = s.bounds(tab);
    let background = gpui::solid_background(gpui::rgb(s.window_theme().background));
    s.app
        .update_window(s.handle.into(), |_, window, _| {
            let bounds = bounds.scale(window.scale_factor());
            window
                .painted_quads()
                .iter()
                .any(|quad| quad.bounds == bounds && quad.background == background)
        })
        .unwrap()
}

#[test]
fn home_opens_first_and_keyboard_expands_the_full_lane() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    for place in 1..=6 {
        let id = format!("test-{place}");
        write_ticket(&root, &id, &format!("Queue card {place}"));
    }
    let mut repo = Repository::load(&root).unwrap();
    for place in 1..=6 {
        repo.edit_go(&format!("test-{place}"), true, Some(Role::Owner))
            .unwrap();
    }
    let mut model = crate::model::Model::default();
    model.add_repo(repo);
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1600., 900.);
    assert_eq!(s.state().tickets, "Home");
    assert!(paints_selection(&mut s, "Home"));
    assert!(!s.visible("Board"));
    for tab in ["List", "Graph", "Triage", "Backlog"] {
        assert!(!paints_selection(&mut s, tab), "Home highlights {tab}");
    }
    assert!(s.visible("Home On deck 6"));
    assert!(s.visible("Home number test-5"));
    assert!(!s.visible("Home number test-6"));
    s.hit("Show 1 more");
    s.draw();
    assert!(s.visible("Home number test-6"));
    s.dispatch(PlatformInput::KeyDown(KeyDownEvent {
        keystroke: Keystroke {
            key: "enter".into(),
            key_char: None,
            modifiers: Modifiers::default(),
        },
        is_held: false,
        prefer_character_input: false,
    }));
    s.draw();
    assert!(!s.visible("Home number test-6"));
    send(&mut s, Action::List);
    send(&mut s, Action::Board);
    assert_eq!(s.state().tickets, "Home");
    assert!(paints_selection(&mut s, "Home"));
    assert!(s.visible("Queue card 5"));
}

#[test]
fn home_copy_tooltip_stays_in_its_cards_lane() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    write_ticket(&root, "test-2", "Replace the pier lights");
    write_ticket(&root, "test-3", "Paint the loading rails");
    let mut model = crate::model::Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    shell.model = Some(model);
    shell.live = Some(["test-2".into()].into());
    shell.home.fixture_landed(
        root,
        std::collections::BTreeMap::new(),
        [("test-3".into(), jiff::Timestamp::now())].into(),
    );
    let mut s = Session::with_shell(shell, dir, 1600., 1000.);
    assert!(s.visible("Home Building 1"));
    assert!(s.visible("Home Finishing up 1"));
    let button = s.bounds("Copy number test-2");
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: button.center(),
        ..Default::default()
    }));
    s.draw();
    let card = s.bounds("Home card test-2");
    let tip = s.bounds("Tooltip Copy number");
    assert!(
        tip.left() >= card.left() && tip.right() <= card.right(),
        "Copy number tooltip {tip:?} spills outside its card's lane (card {card:?})"
    );
}

#[test]
fn narrow_home_lists_only_approved_available_work_while_herdr_is_down() {
    let (mut shell, dir) = Session::fixture_shell();
    let mut model = crate::model::Model::default();
    model.limits.global = Some(4);
    for (project, title) in [("beta", "Check the pier"), ("alpha", "Check the harbor")] {
        let root = dir.path().join(project);
        write_ticket(&root, "test-2", title);
        write_ticket(&root, "test-3", "Not approved");
        let blocked = COMPLETE
            .replace("test-1", "test-4")
            .replace("Read me", "Blocked work")
            .replace("blocked_by: []", "blocked_by: [test-3]");
        write_fixture(&root, "test-4", &blocked);
        let mut repo = Repository::load(&root).unwrap();
        for id in ["test-2", "test-4"] {
            repo.edit_go(id, true, Some(Role::Owner)).unwrap();
        }
        model.add_repo(repo);
    }
    shell.model = Some(model);
    shell.live = None;
    shell.slots = Some(crate::SlotReading::Loading);
    let mut s = Session::with_shell(shell, dir, 790., 692.);
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Home);
    assert!(s.state().all_projects);
    assert!(s.visible("Home On deck 2"));
    assert!(s.bounds("Check the pier").top() < s.bounds("Check the harbor").top());
    assert!(!s.visible("Home card test-3"));
    assert!(!s.visible("Home card test-4"));
}

#[test]
fn graph_menu_keeps_focus_and_the_home_epic_survives_the_handoff() {
    let mut s = Session::sized(1198., 900.);
    s.hit("Read me");
    assert!(s.visible("Home filtered to test-1"));
    s.hit("Graph");
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
    send(&mut s, Action::EpicMap(None));
    s.hit("Epic status: All");
    assert!(s.visible("Cross-blocked"));
    s.list_key("escape");
    assert!(!s.visible("Cross-blocked"));
    assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
    s.list_key("enter");
    assert!(s.visible("Cross-blocked"));
    for value in ["active", "cross-blocked", "idle", "finished"] {
        s.list_key("down");
        s.list_key("enter");
        assert_eq!(s.state().graph_filter.as_deref(), Some(value));
        assert!(!s.visible("All"));
        s.list_key("enter");
        assert!(s.visible("All"));
    }
    s.hit("All");
    assert_eq!(s.state().graph_filter.as_deref(), Some("all"));
    assert!(!s.visible("Cross-blocked"));
}

#[test]
fn all_projects_read_details_keep_keyboard_focus_when_toggled() {
    let (mut shell, dir) = Session::fixture_shell();
    shell.live = None;
    let reason = "Can't see which builds are running. Herdr isn't answering, so Building and On deck may be wrong.";
    let mut s = Session::with_shell(shell, dir, 1276., 692.);
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Home);
    assert!(!s.visible(reason));

    s.hit("Details");
    assert!(s.visible(reason));
    super::kit::key(&mut s, "enter");
    assert!(!s.visible(reason));
    super::kit::key(&mut s, "tab");
    super::kit::key(&mut s, "shift-tab");
    super::kit::key(&mut s, "space");
    assert!(s.visible(reason));
}

#[test]
fn all_projects_try_again_recovers_pull_warnings_without_herdr() {
    use crate::pulls::tests::stub;

    let (mut shell, dir) = Session::fixture_shell();
    shell.live = None;
    stub(dir.path(), "exit 4");
    let mut s = Session::with_shell(shell, dir, 1276., 692.);
    s.shell.update(&mut s.app, crate::Shell::start_pulls);
    s.app.run_until_parked();
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Home);
    s.hit("Details");
    let pulls = "Can't read pull requests. Approvals and merges may be out of date.";
    let herdr = "Can't see which builds are running. Herdr isn't answering, so Building and On deck may be wrong.";
    assert!(s.visible(pulls));

    stub(s.dir.path(), "echo '[]'");
    s.hit("Try again");
    s.app.run_until_parked();
    s.draw();
    assert!(!s.visible(pulls));
    assert!(s.visible(herdr));
}

#[test]
fn home_names_standalone_work_that_is_not_in_a_lane() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    write_ticket(&root, "test-2", "Check the harbor gauges");
    let mut model = crate::model::Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1600., 1000.);
    send(&mut s, Action::Home);
    assert!(s.visible("Home work test-2 Needs your approval"));
    s.hit("Home work test-2 Needs your approval");
    assert_eq!(s.state().selection.as_deref(), Some("test-2"));
}

#[test]
fn home_agrees_on_the_epic_ticket_and_counts_distinct_blocked_work() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let write = |id: &str, title: &str, parent: &str, kind: &str, blocked_by: &str| {
        let text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("parent: null", &format!("parent: {parent}"))
            .replace("type: task", &format!("type: {kind}"))
            .replace("blocked_by: []", &format!("blocked_by: [{blocked_by}]"));
        write_fixture(&root, id, &text);
    };
    write("test-2", "Pier checks", "test-1", "epic", "");
    write("test-9", "Approve dock access", "null", "task", "");
    for (id, title, parent) in [
        ("test-1.1", "Check north gauge", "test-1"),
        ("test-1.2", "Check south gauge", "test-1"),
        ("test-2.1", "Check east gauge", "test-2"),
        ("test-2.2", "Check west gauge", "test-2"),
        ("test-3", "Audit berth markers", "null"),
    ] {
        write(id, title, parent, "task", "test-9");
    }
    let mut repo = Repository::load(&root).unwrap();
    for id in ["test-1", "test-2", "test-3"] {
        repo.edit_go(id, true, Some(Role::Owner)).unwrap();
    }
    let mut model = crate::model::Model::default();
    model.add_repo(repo);
    shell.model = Some(model);
    shell.live = Some(BTreeSet::new());
    let mut s = Session::with_shell(shell, dir, 1600., 1220.);
    send(&mut s, Action::Home);
    assert!(s.visible("Home On deck 2"));
    assert!(s.visible("Home fact test-1 Not in line yet"));
    assert!(s.visible("Home epic ticket test-1 On deck · Not in line yet"));
    assert!(s.visible("Home epic child work test-1 Held · 4 waiting for: Approve dock access"));
    assert!(s.visible("Home epic child work test-2 Held · 2 waiting for: Approve dock access"));
    assert!(s.visible("Home work test-3 Blocked"));
    assert!(s.visible("Home Blocked 5"));
    s.hit("▸ 5 held");
    for id in ["test-1.1", "test-1.2", "test-2.1", "test-2.2", "test-3"] {
        assert!(
            s.visible(&format!("Home held ticket {id}")),
            "missing blocked ticket: {id}"
        );
    }
    assert!(!s.visible("Home held ticket test-1"));
    assert!(!s.visible("Home held ticket test-2"));

    s.hit("Read me");
    assert!(s.visible("Back to Home"));
    assert!(s.visible("Home Blocked 4"));
    assert!(s.visible("Home epic child work test-2 Held · 2 waiting for: Approve dock access"));
    s.hit("▸ 4 held");
    for id in ["test-1.1", "test-1.2", "test-2.1", "test-2.2"] {
        assert!(s.visible(&format!("Home held ticket {id}")));
    }
    assert!(!s.visible("Home held ticket test-3"));

    s.hit("More actions for test-2");
    assert!(s.visible("Move to Backlog test-2"));
    super::kit::key(&mut s, "escape");
    assert!(s.visible("Home filtered to test-1"));
    s.hit("Pier checks");
    assert!(s.visible("Home filtered to test-2"));
    assert!(s.visible("Home Blocked 2"));
}

#[test]
fn all_projects_epic_round_trip_keeps_its_project_and_unfiltered_scroll() {
    let (mut shell, dir) = Session::fixture_shell();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    let mut model = crate::model::Model::default();
    let epic = COMPLETE
        .replace("type: task", "type: epic")
        .replace("Read me", "Winter crossings");
    write_fixture(&beta, "test-1", &epic);
    for n in 2..=27 {
        write_ticket(&alpha, &format!("test-{n}"), &format!("Unrelated work {n}"));
    }
    let beta_child = COMPLETE
        .replace("test-1", "test-1.1")
        .replace("parent: null", "parent: test-1")
        .replace("Read me", "Chart the route");
    write_fixture(&beta, "test-1.1", &beta_child);
    let beta_repo = Repository::load(&beta).unwrap();
    for mut repo in [Repository::load(&alpha).unwrap(), beta_repo] {
        repo.edit_go("test-1.1", true, Some(Role::Owner)).unwrap();
        model.add_repo(Repository::load(&repo.root).unwrap());
    }
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1600., 900.);
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Home);
    let top = s.bounds("Winter crossings").top();
    s.scroll_at(600., -2000.);
    s.draw();
    let scrolled = s.bounds("Winter crossings").top();
    assert!(
        scrolled < top && scrolled < gpui::px(840.),
        "{top:?} -> {scrolled:?}"
    );
    s.hit("Winter crossings");
    assert!(s.visible("Home filtered to test-1"));
    assert!(s.visible("Home On deck 1"));
    s.hit("Graph");
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
    assert!(s.visible("Graph text Winter crossings"));
    s.hit("Home");
    assert!(s.visible("Home filtered to test-1"));
    assert!(s.state().all_projects);
    super::kit::key(&mut s, "escape");
    assert_eq!(s.bounds("Winter crossings").top(), scrolled);
    s.hit("Winter crossings");
    s.hit("Back to Home");
    assert_eq!(s.bounds("Winter crossings").top(), scrolled);
}

#[test]
fn home_nests_finished_epics_and_opens_the_existing_close_confirmation() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    Repository::write(&root, |repo| {
        let mut child =
            super::proposed_task(repo, "Archive the chart".into(), Some("test-1".into()))?;
        child.id = "test-2".into();
        child.ticket_type = docket_core::TicketType::Epic;
        Ok(child)
    })
    .unwrap();
    Repository::load(&root)
        .unwrap()
        .edit_go("test-2", true, Some(Role::Owner))
        .unwrap();
    Repository::write(&root, |repo| {
        let mut task = super::proposed_task(repo, "Check the index".into(), Some("test-2".into()))?;
        task.transition(docket_core::status::Event::Close, &task.created.clone());
        task.close_reason = Some("Verified".into());
        Ok(task)
    })
    .unwrap();
    let repo = Repository::load(&root).unwrap();
    assert_eq!(repo.epic_counts("test-2"), Some((1, 1)));
    assert_eq!(repo.finished_epic("test-2"), Some(1));
    let mut model = crate::model::Model::default();
    model.add_repo(repo);
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1600., 1000.);
    send(&mut s, Action::Home);
    assert!(
        s.bounds("Home epic test-1 0/2 Not started").top()
            < s.bounds("Home epic test-2 1/1 All done").top()
    );
    assert!(s.bounds("Read me").left() < s.bounds("Archive the chart").left());
    s.hit("More actions for test-1");
    assert!(s.visible("Move to Backlog test-1"));
    assert!(!s.visible("Close epic test-1"));
    s.hit("More actions for test-1");
    s.row_action("test-2", "Close epic");
    assert!(s.visible("close confirmation test-2"));
    s.hit("test-2 Cancel");
    assert!(!s.visible("close confirmation test-2"));
    assert!(
        Repository::load(&root)
            .unwrap()
            .open_ticket("test-2")
            .is_some()
    );
}

#[test]
fn home_shows_merge_until_close_then_the_latest_five_landed() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let today = jiff::Zoned::now().date().to_string();
    for n in 2..=8 {
        write_ticket(&root, &format!("test-{n}"), &format!("Map change {n}"));
    }
    let close = |n| {
        let id = format!("test-{n}");
        Repository::write(&root, |repo| {
            let mut row = repo.get(&id).unwrap().clone();
            row.transition(docket_core::status::Event::Close, &today);
            row.close_reason = Some("Verified".into());
            Ok(row)
        })
        .unwrap();
    };
    for n in 2..=7 {
        close(n);
    }
    let mut model = crate::model::Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    shell.model = Some(model);
    shell.home.fixture_landed(
        root.clone(),
        (2..=7).map(|n| (format!("test-{n}"), (0, n))).collect(),
        [("test-8".into(), jiff::Timestamp::now())].into(),
    );
    let mut s = Session::with_shell(shell, dir, 1600., 1000.);
    send(&mut s, Action::Home);
    assert!(s.visible("Home Finishing up 1"));
    assert!(s.visible("Home fact test-8 Merged, not closed"));
    assert!(s.visible("Landed Today 6"));
    assert!(!s.visible("Landed test-8"));
    assert!(!s.visible("Landed test-2"));
    s.hit("Show 1 more ↓");
    assert!(s.visible("Landed test-2"));
    s.hit("Show fewer ↑");
    assert!(!s.visible("Landed test-2"));
    close(8);
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = crate::model::Model::default();
        model.add_repo(Repository::load(&root).unwrap());
        assert!(shell.install(model, std::time::Instant::now(), cx));
        shell.home.fixture_landed(
            root.clone(),
            (2..=8).map(|n| (format!("test-{n}"), (0, n))).collect(),
            std::collections::BTreeMap::new(),
        );
    });
    s.draw();
    assert!(s.visible("Home Finishing up 0"));
    assert!(s.visible("Landed Today 7"));
    assert!(s.visible("Landed test-8"));
    assert!(s.bounds("Landed test-8").top() < s.bounds("Landed test-7").top());
}

#[test]
fn all_projects_stuck_chip_returns_to_home_without_narrowing_scope() {
    let (mut shell, dir) = Session::fixture_shell();
    let mut model = crate::model::Model::default();
    let roots: Vec<_> = ["alpha", "beta"]
        .into_iter()
        .map(|name| dir.path().join(name))
        .collect();
    for (root, name) in roots.iter().zip(["alpha", "beta"]) {
        let id = format!("{name}-2");
        write_ticket(root, &id, &format!("{name} failed build"));
        model.add_repo(Repository::load(root).unwrap());
        shell.terminals.insert(
            id,
            Build {
                terminal: format!("t{name}"),
                turn: Turn::Error,
                gate: None,
                usage_limit: None,
            },
        );
    }
    shell.live = Some(BTreeSet::new());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1600., 900.);
    assert!(s.visible("1 stuck"));
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Home);
    assert!(s.visible("Home Stuck 2"));
    assert!(s.visible("Home number alpha-2"));
    assert!(s.visible("Home number beta-2"));
    send(&mut s, Action::List);
    s.hit("2 stuck");
    assert!(s.state().all_projects);
    assert_eq!(s.state().screen, "Home");
    assert!(s.visible("2 stuck"));
    assert!(s.visible("Home number alpha-2"));
    assert!(s.visible("Home number beta-2"));
}
