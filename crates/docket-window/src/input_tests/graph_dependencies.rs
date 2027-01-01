use super::*;

fn harbor() -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("Harbor");
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    let write = |path, text: &str| {
        fs::File::create_new(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    for (id, title, blockers) in [
        (1, "Make the pier map easier to read", "[]"),
        (2, "Replace the faded signs along the pier", "[harb-1.1]"),
        (
            3,
            "Share the updated visitor route with the ferry desk",
            "[harb-1.1]",
        ),
        (4, "Print the new harbor guide", "[harb-1.2, harb-1.3]"),
        (5, "Show tide times next to departures", "[]"),
        (6, "Turn on the weekend departure display", "[harb-1.5]"),
        (7, "Announce the weekend sailings", "[harb-1.6]"),
        (8, "Open the visitor desk", "[harb-1.4, harb-1.7]"),
        (9, "Paint the railings", "[]"),
        (10, "Check the tide gauge", "[]"),
        (11, "Improve the ferry benches", "[]"),
        (12, "Replace the missing buoy", "[]"),
        (13, "Put up the weather board", "[]"),
        (14, "Update the gate hours", "[]"),
    ] {
        let id = format!("harb-1.{id}");
        let text = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", title)
            .replace("parent: null", "parent: harb-1")
            .replace("blocked_by: []", &format!("blocked_by: {blockers}"));
        write(tickets.join(format!("{id}.md")), &text);
    }
    write(
        tickets.join("harb-1.md"),
        &COMPLETE
            .replace("test-1", "harb-1")
            .replace("Read me", "Visitor services")
            .replace("type: task", "type: epic"),
    );
    write(root.join("docket.toml"), "prefix = 'harb'\n");
    let question = docket_core::question::Questions::open(&root)
        .unwrap()
        .create(docket_core::question::Draft {
            ticket: Some("harb-1.6".into()),
            pull: None,
            kind: docket_core::question::Kind::Confirm,
            title: "Which display should be updated first?".into(),
            ask: "Which display should be updated first?".into(),
            recommendation: None,
            options: Vec::new(),
            evidence: Vec::new(),
            asked_by: None,
        })
        .unwrap();
    schedule_card(&root, "harb-1.1");
    start_card(&root, "harb-1.5");
    for (id, blocker) in [(2, 1), (3, 1), (4, 2), (7, 6), (8, 4)] {
        block_card(
            &root,
            &format!("harb-1.{id}"),
            "Waiting on a ticket",
            &format!("harb-1.{blocker}"),
        );
    }
    block_card(
        &root,
        "harb-1.6",
        "Which display should be updated first?",
        &question.header.id,
    );
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    model.questions.entry(root).or_default().push(question);
    model.add_repo(docket_core::Repository::load(&dir.path().join("beta")).unwrap());
    shell.model = Some(model);
    Session::with_shell(shell, dir, 972., 595.)
}

#[test]
fn unlinked_cards_are_counted_instead_of_drawn() {
    let mut s = harbor();
    s.graph();
    assert!(!s.visible("harb-1.9"), "unlinked card is drawn");
    assert!(s.visible("6 more cards aren’t waiting on anything and aren’t holding anything up"));
    s.hit("Show on board");
    assert_eq!(s.state().screen, "Home");
}

#[test]
fn holds_up_counts_the_whole_chain_without_counting_the_join_twice() {
    let mut s = harbor();
    s.graph();
    assert!(s.visible("harb-1.1 holds up 4"));
    assert!(s.visible("harb-1.5 holds up 3"));
}

#[test]
fn holds_up_does_not_count_a_done_card() {
    use docket_core::column::{Actor, Change, Event, Run};
    let mut s = harbor();
    let root = s.dir.path().join("Harbor");
    let repo = docket_core::Repository::load(&root).unwrap();
    let ticket = repo.get("harb-1.3").unwrap();
    docket_core::Repository::move_column(
        &root,
        &ticket.id,
        ticket.column_move(),
        Change {
            actor: Actor::Owner,
            cause: Event::CloseWithoutDelivery,
            run: Run::Idle,
            public_reason: Some("The visitor route is posted"),
            at: jiff::Timestamp::now(),
        },
    )
    .unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().repos[0] =
            docket_core::Repository::load(&root).unwrap().into();
    });
    s.graph();
    assert!(s.visible("Graph node harb-1.3 Done"));
    assert!(s.visible("harb-1.1 holds up 3"));
}

#[test]
fn clicking_a_card_lights_its_chain_without_lighting_other_ancestors_of_the_join() {
    let mut s = harbor();
    s.graph();
    if let Some(out) = std::env::var_os("DOCKET_GRAPH_HARBOR_SHOTS") {
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        s.draw();
        s.save_offscreen_fixture(out, "harbor-graph");
    }
    s.hit("harb-1.6");
    assert_chain(&mut s);
    if let Some(out) = std::env::var_os("DOCKET_GRAPH_HARBOR_SHOTS") {
        s.save_offscreen_fixture(out, "harbor-graph-picked");
    }
}

#[test]
fn keyboard_can_pick_and_light_the_same_chain() {
    let mut s = harbor();
    s.graph();
    let focused = |s: &mut Session| {
        let focus = s
            .shell
            .update(&mut s.app, |shell, _| shell.graph.focus.clone().unwrap());
        s.app
            .update_window(s.handle.into(), |_, w, _| focus.is_focused(w))
            .unwrap()
    };
    for _ in 0..32 {
        kit::key(&mut s, "tab");
        if focused(&mut s) {
            break;
        }
    }
    assert!(focused(&mut s), "Tab never reaches the graph");
    for _ in 0..6 {
        kit::key(&mut s, "right");
    }
    assert_chain(&mut s);
    kit::key(&mut s, "enter");
    assert_eq!(s.state().ticket_selection.as_deref(), Some("harb-1.6"));
}

fn assert_chain(s: &mut Session) {
    s.draw();
    assert!(s.visible("harb-1.6 picked"));
    for id in [5, 7, 8] {
        assert!(s.visible(&format!("harb-1.{id} lit")), "{id} was not lit");
    }
    for id in [1, 2, 3, 4] {
        assert!(
            s.visible(&format!("harb-1.{id} faded")),
            "{id} did not fade"
        );
    }
}

#[test]
fn graph_round_trip_keeps_epic_all_in_a_single_project() {
    let mut s = harbor();
    let project = s.state().repo;
    assert_eq!(s.state().epic, None);
    s.graph();
    assert_eq!(s.state().epic, None);
    s.hit("Board");
    assert_eq!(s.state().epic, None);
    assert_eq!(s.state().repo, project);
}

#[test]
fn graph_round_trip_keeps_the_board_project_and_epic() {
    let mut s = harbor();
    s.hit("Epic filter");
    s.hit("Visitor services");
    assert_eq!(s.state().epic.as_deref(), Some("harb-1"));
    let project = s.state().repo;
    s.graph();
    assert_eq!(s.state().epic.as_deref(), Some("harb-1"));
    s.hit("Show on board");
    assert_eq!(s.state().epic.as_deref(), Some("harb-1"));
    assert_eq!(s.state().repo, project);
}
