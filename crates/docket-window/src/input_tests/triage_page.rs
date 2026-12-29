use super::{COMPLETE, Session};
use gpui::{MouseButton, MouseMoveEvent, Pixels, PlatformInput, Point, px};
use std::io::Write;

fn carry(s: &mut Session, id: &str, to: Point<Pixels>) {
    let from = s.bounds(&format!("Drag {id}")).center();
    s.press(from.x.into(), from.y.into());
    for _ in 0..2 {
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: to,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }));
        s.draw();
    }
}

#[test]
fn dropping_in_paused_reviews_the_same_pause_as_the_button() {
    let mut s = Session::sized(1600., 1000.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(std::collections::BTreeSet::new());
    });
    s.hit("Triage");
    let source = s.bounds("Triage card test-1");
    let to = s.bounds("Triage lane Paused").center();
    carry(&mut s, "test-1", to);
    assert!(s.visible("Drop to review pause"));
    s.release(to.x.into(), to.y.into());
    s.draw();
    assert!(s.visible("Pause Read me?"));
    assert_eq!(s.bounds("Triage card test-1"), source);
}

fn activate_key(s: &mut Session, key: &'static str) {
    s.list_key(key);
    s.dispatch(PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).unwrap(),
    }));
    s.draw();
}

#[test]
fn keyboard_opens_an_epic_and_reviews_a_pause_for_just_its_ticket() {
    let mut s = Session::sized(1600., 1000.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(std::collections::BTreeSet::new());
    });
    s.hit("Triage");
    s.hit("Triage card test-1");
    s.list_key("tab");
    activate_key(&mut s, "enter");
    assert!(s.visible("Pause test-1.1"));
    s.list_key("tab");
    s.list_key("tab");
    activate_key(&mut s, "space");
    assert!(s.visible("Triage selected test-1.1"));
    assert!(s.visible("1 ticket won’t start. 0 running builds will finish."));
    s.list_key("escape");
    assert!(s.visible("Pause test-1.1"));
}

#[test]
fn escape_during_a_drag_leaves_the_card_where_it_was() {
    let mut s = Session::sized(1600., 1000.);
    s.hit("Triage");
    let source = s.bounds("Triage card test-1");
    let to = s.bounds("Triage lane First").center();
    carry(&mut s, "test-1", to);
    // The First insertion point is in the lane's empty space beneath the hint.
    assert!(
        s.visible("Drop at end of First"),
        "pick a First insertion point before cancelling"
    );
    s.list_key("escape");
    assert!(!s.visible("Drop at end of First"));
    s.release(to.x.into(), to.y.into());
    assert_eq!(s.bounds("Triage card test-1"), source);
}

#[test]
fn triage_stacks_at_narrow_width_and_keeps_its_selection_strip() {
    for (width, stacked) in [(1600., false), (760., true)] {
        let mut s = Session::sized(width, 900.);
        s.hit("Triage");
        assert_eq!(s.state().tickets, "Triage");
        let first = s.bounds("Triage lane First");
        let in_turn = s.bounds("Triage lane In turn");
        let paused = s.bounds("Triage lane Paused");
        if stacked {
            assert!(first.bottom() <= in_turn.top() && in_turn.bottom() <= paused.top());
        } else {
            assert!(first.right() <= in_turn.left() && in_turn.right() <= paused.left());
            assert!(first.size.width > in_turn.size.width);
            assert!(first.size.width > paused.size.width);
        }
        assert!(s.bounds("Triage selection strip").bottom() <= px(900.));
        assert!(s.visible("Do first"));
        assert!(!s.visible("Timeline"));
    }
}

#[test]
fn a_saved_timeline_view_opens_on_triage() {
    let mut s = Session::sized(1600., 1000.);
    for screen in ["Timeline", "TimelineReading", "TimelineDocument"] {
        s.hit("List");
        s.shell.update(&mut s.app, |shell, cx| {
            shell.pending_session = Some(crate::update::RelaunchSession {
                version: 1,
                screen: Some(screen.into()),
                ..Default::default()
            });
            shell.restore_relaunch_session(cx);
        });
        s.draw();
        assert_eq!(s.state().tickets, "Triage");
    }
}

#[test]
fn triage_accounts_for_dependencies_that_are_not_named_causes() {
    use docket_core::{Repository, Role};
    let mut s = Session::sized(1600., 1000.);
    let root = s.dir.path().join("alpha");
    for (id, name, blockers) in [
        ("test-5", "Open the pier", "[test-6, test-8]"),
        ("test-6", "Test the mooring lines", "[test-7]"),
        ("test-7", "Approve the mooring plan", "[]"),
        ("test-8", "Inspect the ramp anchors", "[]"),
    ] {
        let text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", name)
            .replace("blocked_by: []", &format!("blocked_by: {blockers}"));
        std::fs::File::create_new(root.join("tickets").join(format!("{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let mut repo = Repository::load(&root).unwrap();
    for id in ["test-5", "test-6"] {
        repo.edit_go(id, true, Some(Role::Owner)).unwrap();
    }
    s.shell.update(&mut s.app, |shell, _| {
        let project = shell
            .model
            .as_mut()
            .unwrap()
            .repos
            .iter_mut()
            .find(|project| project.root == root)
            .unwrap();
        *project = repo.into();
    });
    s.hit("Triage");
    s.hit("Triage card test-5");
    assert!(s.visible("and 1 other ticket"));
    assert!(s.visible("Waits for · 3 tickets"));
    s.hit("Triage card test-6");
    assert!(s.visible("Waits for · 1 ticket"));
    assert!(!s.visible("and 1 other ticket"));
}

fn projects_with_interleaved_first() -> Session {
    use docket_core::{Repository, Role, first};
    let (mut shell, dir) = Session::fixture_shell();
    let roots = [dir.path().join("alpha"), dir.path().join("beta")];
    for id in ["test-1", "test-1.1"] {
        std::fs::remove_file(roots[1].join(format!("tickets/{id}.md"))).unwrap();
    }
    for (project, id, title, blockers) in [
        (0, "test-2", "Open the pier", "[beta-3]"),
        (0, "test-3", "Check the life jackets", "[]"),
        (0, "test-4", "Print berth numbers", "[]"),
        (1, "beta-1", "Plan the harvest", "[]"),
        (1, "beta-2", "Sort the apples", "[]"),
        (1, "beta-3", "Inspect the irrigation pump", "[]"),
        (1, "beta-4", "Paint the packing shed", "[]"),
    ] {
        let text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("blocked_by: []", &format!("blocked_by: {blockers}"));
        std::fs::File::create_new(roots[project].join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let data = docket_platform::data_dir().unwrap();
    std::fs::create_dir_all(&data).unwrap();
    std::fs::File::create_new(first::path(&data))
        .unwrap()
        .write_all(br#"["beta-1", "test-2", "beta-2", "test-3"]"#)
        .unwrap();
    for (root, id) in roots.iter().zip(["test-4", "beta-4"]) {
        Repository::pause(root, id, None, &roots, Some(Role::Owner)).unwrap();
    }
    Repository::load(&roots[0])
        .unwrap()
        .edit_go("test-2", true, Some(Role::Owner))
        .unwrap();
    let mut model = crate::model::Model::default();
    model.routing.repos = roots.to_vec();
    for root in &roots {
        model.add_repo(Repository::load_with(root, Some(&roots)).unwrap());
    }
    shell.model = Some(model);
    shell.live = Some(std::collections::BTreeSet::new());
    Session::with_shell(shell, dir, 1600., 1000.)
}

#[test]
fn triage_project_switch_scopes_lanes_without_losing_machine_wide_order_or_blockers() {
    use docket_core::first;
    let name = "triage_project_switch_scopes_lanes_without_losing_machine_wide_order_or_blockers";
    if !super::wake::isolated_case(name, &format!("input_tests::triage_page::{name}")) {
        return;
    }
    let mut s = projects_with_interleaved_first();
    let data = docket_platform::data_dir().unwrap();
    s.hit("Project picker");
    s.hit("Choose beta");
    s.hit("List");
    s.hit("Project picker");
    s.hit("Choose alpha");
    s.hit("Triage");
    assert!(s.visible("Triage First count 2"));
    assert!(s.visible("Triage In turn count 1"));
    assert!(s.visible("Triage Paused count 1"));
    for n in 1..=4 {
        assert!(s.visible(&format!("Triage card test-{n}")));
        assert!(!s.visible(&format!("Triage card beta-{n}")));
    }
    assert!(s.visible("Triage place test-2: 2"));
    assert!(s.visible("Triage place test-3: 4"));
    assert!(s.visible("Triage selected test-2"));
    s.hit("Triage card test-2");
    assert!(s.visible("Waits for · 1 ticket"));
    assert!(s.visible("link caption Needs your approval · Inspect the irrigation pump"));

    s.hit("Project picker");
    s.hit("Choose beta");
    assert_eq!(s.state().tickets, "Triage");
    assert!(s.visible("Triage selected beta-1"));
    for n in 1..=4 {
        assert!(s.visible(&format!("Triage card beta-{n}")));
        assert!(!s.visible(&format!("Triage card test-{n}")));
    }
    s.hit("Triage card beta-3");
    s.hit("Open the pier");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    assert!(s.visible("Triage selected test-2"));

    s.hit("Project picker");
    s.hit("Choose All projects");
    assert!(s.state().all_projects);
    for count in ["First count 4", "In turn count 2", "Paused count 2"] {
        assert!(s.visible(&format!("Triage {count}")));
    }
    for lane in [
        &["beta-1", "test-2", "beta-2", "test-3"][..],
        &["test-1", "beta-3"],
        &["test-4", "beta-4"],
    ] {
        for pair in lane.windows(2) {
            let upper = s.bounds(&format!("Triage card {}", pair[0]));
            let lower = s.bounds(&format!("Triage card {}", pair[1]));
            assert!(upper.bottom() <= lower.top(), "wrong order: {pair:?}");
        }
    }

    s.hit("Project picker");
    s.hit("Choose alpha");
    s.hit("Triage card test-2");
    s.hit("Move earlier");
    assert_eq!(
        first::List::read(&data).unwrap().ids(),
        ["beta-1", "test-2", "beta-2", "test-3"]
    );
    s.hit("Move later");
    s.draw();
    assert_eq!(
        first::List::read(&data).unwrap().ids(),
        ["beta-1", "beta-2", "test-3", "test-2"]
    );
    assert!(s.visible("Triage place test-2: 4"));
    s.hit("Move earlier");
    s.draw();
    assert_eq!(
        first::List::read(&data).unwrap().ids(),
        ["beta-1", "beta-2", "test-2", "test-3"]
    );
}

#[test]
fn triage_wide_in_turn_scrolls_to_work_below_the_fold() {
    let mut s = Session::sized(1600., 1000.);
    let root = s.dir.path().join("alpha");
    for number in 30..90 {
        let id = format!("test-{number}");
        let ticket = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", &format!("Verify marker {number}"));
        std::fs::File::create_new(root.join("tickets").join(format!("{id}.md")))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
    }
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().unwrap();
        let project = model
            .repos
            .iter_mut()
            .find(|project| project.root == root)
            .unwrap();
        *project = docket_core::Repository::load(&root).unwrap().into();
    });
    s.hit("Triage");
    let target = "Triage card test-55";
    let strip = s.bounds("Triage selection strip");
    assert!(!s.visible(target));
    let x = s.bounds("Triage lane In turn").center().x.into();
    for _ in 0..12 {
        if s.visible(target) && s.bounds(target).center().y < strip.top() {
            s.hit(target);
            assert!(s.visible("Triage selected test-55"));
            assert_eq!(s.bounds("Triage selection strip"), strip);
            return;
        }
        s.scroll_at(x, -240.);
        s.draw();
    }
    panic!("In turn never scrolled to {target}");
}

#[test]
fn triage_does_not_reopen_work_that_had_no_approval() {
    use docket_core::{Repository, Status};
    for (action, confirm, expected) in [
        ("Move to Backlog", "Park", Status::Deferred),
        ("Close as stale", "Confirm close", Status::Closed),
    ] {
        let mut s = Session::sized(1600., 1000.);
        let root = s.dir.path().join("alpha");
        let ticket = COMPLETE.replace("test-1", "test-5");
        std::fs::File::create_new(root.join("tickets/test-5.md"))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            let project = shell
                .model
                .as_mut()
                .unwrap()
                .repos
                .iter_mut()
                .find(|project| project.root == root)
                .unwrap();
            *project = Repository::load(&root).unwrap().into();
        });
        s.hit("Triage");
        s.hit("Triage card test-5");
        s.row_action("test-5", action);
        s.hit(&format!("test-5 {confirm}"));
        s.draw();
        assert_eq!(
            Repository::load(&root)
                .unwrap()
                .get("test-5")
                .unwrap()
                .status(),
            expected
        );
        if expected == Status::Closed {
            s.hit("test-5 Undo");
        } else {
            assert!(!s.visible("test-5 Undo"));
        }
        let repo = Repository::load(&root).unwrap();
        assert_eq!(repo.get("test-5").unwrap().status(), Status::Deferred);
        assert_eq!(repo.go_approver("test-5"), None);
    }
}

#[test]
fn triage_undo_restores_direct_or_inherited_approval() {
    use docket_core::{Repository, Role, Status};
    for (id, approver) in [("test-5", "test-5"), ("test-1.1", "test-1")] {
        for (action, confirm, expected) in [
            ("Move to Backlog", "Park", Status::Deferred),
            ("Close as stale", "Confirm close", Status::Closed),
        ] {
            let mut s = Session::sized(1600., 1000.);
            let root = s.dir.path().join("alpha");
            if id == "test-5" {
                let ticket = COMPLETE.replace("test-1", id);
                std::fs::File::create_new(root.join("tickets/test-5.md"))
                    .unwrap()
                    .write_all(ticket.as_bytes())
                    .unwrap();
            }
            let mut repo = Repository::load(&root).unwrap();
            repo.edit_go(approver, true, Some(Role::Owner)).unwrap();
            s.shell.update(&mut s.app, |shell, _| {
                shell.live = Some(std::collections::BTreeSet::new());
                shell
                    .model
                    .as_mut()
                    .unwrap()
                    .repos
                    .retain(|r| r.root == root);
                shell.install_triage_snapshot(repo);
            });
            s.hit("Triage");
            if id == "test-5" {
                s.hit("Triage card test-5");
            } else {
                s.hit("Open tickets test-1");
                s.hit("Pause test-1.1");
                s.list_key("escape");
            }
            s.row_action(id, action);
            s.hit(&format!("{id} {confirm}"));
            let repo = Repository::load(&root).unwrap();
            assert_eq!(repo.get(id).unwrap().status(), expected, "{id} {action}");
            assert_eq!(repo.go_approver(id), None, "{id} {action}");
            s.hit(&format!("{id} Undo"));
            let repo = Repository::load(&root).unwrap();
            assert_eq!(repo.get(id).unwrap().status(), Status::Open);
            assert_eq!(repo.go_approver(id), Some(approver));
        }
    }
}

#[test]
fn triage_keeps_undo_for_an_epic_park_with_a_saved_approval() {
    use docket_core::{Repository, Role, Status};
    let mut s = Session::sized(1600., 1000.);
    let root = s.dir.path().join("alpha");
    let mut repo = Repository::load(&root).unwrap();
    repo.edit_go("test-1", true, Some(Role::Owner)).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        let project = shell
            .model
            .as_mut()
            .unwrap()
            .repos
            .iter_mut()
            .find(|project| project.root == root)
            .unwrap();
        *project = repo.into();
    });
    s.hit("Triage");
    s.row_action("test-1", "Move to Backlog");
    s.hit("test-1 Park");
    s.hit("test-1 Undo");
    let restored = Repository::load(&root).unwrap();
    assert_eq!(restored.get("test-1").unwrap().status(), Status::Open);
    assert_eq!(restored.go_approver("test-1"), Some("test-1"));
}

#[test]
fn triage_more_actions_accepts_arrow_keys_and_enter() {
    let mut s = Session::sized(1600., 1000.);
    s.hit("Triage");
    s.hit("More actions for test-1");
    assert!(s.visible("Move to Backlog test-1"));
    s.list_key("down");
    s.list_key("enter");
    assert!(s.visible("test-1 Confirm close"));
    assert!(!s.visible("Move to Backlog test-1"));
}

#[test]
fn triage_pause_can_be_cancelled_from_the_keyboard() {
    let mut s = Session::sized(1600., 1000.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(std::collections::BTreeSet::new());
    });
    s.hit("Triage");
    s.hit("Pause");
    assert!(s.visible("Pause Read me?"));
    s.list_key("escape");
    assert!(!s.visible("Pause Read me?"));
    assert!(s.visible("Pause"));
    assert_eq!(s.state().tickets, "Triage");
}
