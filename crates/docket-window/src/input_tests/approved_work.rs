use super::{COMPLETE, Model, Session};
use docket_core::{Repository, Role::Owner, pickup::Hold};
use std::{fs, io::Write};

fn fixture(width: f32) -> Session {
    sized_fixture(width, 3400.)
}

fn sized_fixture(width: f32, height: f32) -> Session {
    let mut s = Session::sized(width, height);
    let mut model = Model::default();
    model.limits.global = Some(8);
    for name in ["alpha", "beta"] {
        let root = s.dir.path().join(name);
        fs::File::create_new(root.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix='test'\n")
            .unwrap();
        for (id, title) in [
            (
                2,
                "Keep the selected route visible after refreshing the map",
            ),
            (
                3,
                "Flag stops with missing arrival times before publishing a timetable",
            ),
            (4, "Restore unsaved notes after reconnecting"),
            (
                5,
                "Restore the last set of route filters when a dispatcher switches depots and then returns to the original service area during the same shift",
            ),
            (
                6,
                "Recalculate transfer times when an express train skips a station",
            ),
            (7, "Import weekend service changes from the regional feed"),
            (8, "Compare two proposed detours on the same map"),
            (9, "Send delay alerts to the station display"),
            (10, "Include platform changes in the daily summary"),
            (11, "Deduplicate stops shared by local and express routes"),
        ] {
            let text = COMPLETE
                .replace("test-1", &format!("test-{id}"))
                .replace("Read me", title);
            let text = if id == 10 && name == "beta" {
                text.replace("blocked_by: []", "blocked_by: [test-3]")
            } else if id == 8 && name == "alpha" {
                text.replace("labels: []", "labels: [design]")
                    .replace("## Visual change\nNo", "## Visual change\nYes")
            } else {
                text
            };
            fs::File::create(root.join(format!("tickets/test-{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let mut repo = Repository::load(&root).unwrap();
        for id in 5..=11 {
            repo.edit_go(&format!("test-{id}"), true, Some(Owner))
                .unwrap();
        }
        model.add_repo(repo);
        model.holds.entry(root.clone()).or_default().insert(
            "test-7".into(),
            Hold {
                reason: "Waiting for the new feed.".into(),
                waits_on: "feed".into(),
                by: "coordinator".into(),
                at: String::new(),
                approved_at: String::new(),
                recheck: None,
                ask_text: None,
                owner: None,
                clearable: None,
            },
        );
        let step = docket_core::steps::Steps::open(&root)
            .unwrap()
            .create(
                Some("test-9"),
                "Check the station display.",
                "I will verify the alerts.",
                None,
                "t99",
            )
            .unwrap();
        model.steps.insert(root, vec![step]);
    }
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        // At 2398 the right pane is 1198 px after the divider.
        if width > 2000. {
            shell.divider.share = 5000;
        }
        // Exercise the real installation path, including an observation with
        // live labels but no per-terminal details.
        let mut snapshot = docket_core::herdr::Snapshot::default();
        snapshot.builds = vec!["test-6".into(), "test-11".into()];
        shell.set_builds(Ok(snapshot));
    });
    pending_design(&mut s);
    s.draw();
    if width < 800. {
        s.hit("Decisions");
    }
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s
}

#[test]
fn reader_approves_an_undecided_ticket_in_one_click() {
    let mut s = fixture(1150.);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .decision_transition(crate::Event::Pick, Some("test-2".into()))
            .unwrap();
    });
    s.draw();
    s.bounds("reader Not decided");
    assert!(
        s.visible("Approve"),
        "Approve is visible without opening a menu"
    );
    s.hit("Approve");
    s.bounds("reader Approved");
}

#[test]
fn reader_approve_and_more_actions_are_consecutive_tab_stops() {
    use super::kit::key;
    let mut s = fixture(1150.);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .decision_transition(crate::Event::Pick, Some("test-2".into()))
            .unwrap();
    });
    s.draw();
    s.hit("More actions for test-2");
    for k in ["escape", "shift-tab", "tab", "down"] {
        key(&mut s, k);
    }
    s.bounds("row menu test-2");
    for k in ["escape", "shift-tab", "enter"] {
        key(&mut s, k);
    }
    s.bounds("reader Approved");
}

#[test]
fn reader_names_the_missing_answer_without_opening_more_actions() {
    let mut s = Session::sized(658., 900.);
    let root = s.dir.path().join("alpha");
    let ticket = root.join("tickets/test-1.1.md");
    let complete = fs::read_to_string(&ticket).unwrap();
    let (before, rest) = complete.split_once("## How to check").unwrap();
    let (_, after) = rest.split_once("## Risk or cost").unwrap();
    fs::File::create(&ticket)
        .unwrap()
        .write_all(format!("{before}## Risk or cost{after}").as_bytes())
        .unwrap();
    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.draw();
    s.hit("test-1.1");
    s.bounds("Can’t approve yet. Missing: How to check.");
    s.hit("Approve");
    s.bounds("reader Not decided");
    assert!(!s.visible("row menu test-1.1"));
    assert!(
        Repository::load(&root)
            .unwrap()
            .get("test-1.1")
            .unwrap()
            .own_go()
            .is_none()
    );
}

#[test]
fn ticket_actions_capture() {
    let Some(dir) = std::env::var_os("DOCKET_ACTION_SHOTS") else {
        return;
    };
    for width in [658., 1198.] {
        let mut s = sized_fixture(width, 930.);
        s.save_offscreen_fixture(&dir, &format!("approved-{width}"));
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .decision_transition(crate::Event::Pick, Some("test-5".into()))
                .unwrap();
        });
        s.draw();
        s.hit("More actions for test-5");
        s.draw();
        s.save_offscreen_fixture(&dir, &format!("reader-{width}"));
        let mut s = Session::sized(width, 930.);
        s.hit("Epic map");
        s.draw();
        let position = s.bounds("tile-test-1").center();
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        s.draw();
        s.save_offscreen_fixture(&dir, &format!("numbers-{width}"));
    }
}

#[test]
fn approval_overlay_preserves_body_and_fits_window() {
    for width in [658., 1198.] {
        let mut s = sized_fixture(width, 689.);
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .decision_transition(crate::Event::Pick, Some("test-5".into()))
                .unwrap();
        });
        s.draw();
        let body = s.bounds("reader body");
        let trigger = s.bounds("More actions for test-5");
        s.hit("More actions for test-5");
        s.assert_menu_stays_open("row menu test-5");
        assert_eq!(s.bounds("reader body"), body);
        let menu = s.bounds("row menu test-5");
        assert!(menu.left() >= gpui::px(0.) && menu.right() <= gpui::px(width));
        assert!(menu.bottom() <= trigger.top() && menu.top() >= body.top());
        assert!((menu.right() - trigger.right()).abs() <= gpui::px(1.));
        assert!(menu.bottom() > body.top());
        s.assert_ink("reader Approved", |t| t.colors[1]);
        s.hit("reader Approved");
        s.draw();
        assert!(!s.visible("row menu test-5"));
        assert!(s.visible("More actions for test-5"));
    }
}

#[test]
fn reader_pause_confirmation_keeps_approval_and_names_its_impact() {
    let mut s = fixture(1150.);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .decision_transition(crate::Event::Pick, Some("test-5".into()))
            .unwrap();
        shell.live = Some(std::collections::BTreeSet::new());
    });
    s.draw();
    assert!(!s.visible("Pause test-5"));
    s.row_action("test-5", "Pause");
    s.draw();
    assert!(s.visible("1 ticket won’t start. 0 running builds will finish."));
    assert!(s.visible("reader Approved"));
    s.hit("Pause until");
    s.draw();
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            use gpui::EntityInputHandler;
            let editor = crate::editor::first_spot(w, cx).unwrap();
            editor.update(cx, |input, cx| {
                assert!(input.focus.is_focused(w));
                input.replace_text_in_range(None, "test-6", w, cx);
            });
        })
        .unwrap();
    s.draw();
    s.hit("Pause until test-6");
    s.draw();
    assert!(s.visible("Recalculate transfer times when an express train skips a station (test-6)"));
    s.hit("Cancel pause");
    s.draw();
    s.hit("More actions for test-5");
    assert!(s.visible("Pause test-5"));
}

#[test]
fn reader_approval_and_undo() {
    let mut s = fixture(658.);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .decision_transition(crate::Event::Pick, Some("test-5".into()))
            .unwrap();
    });
    s.draw();
    s.hit("More actions for test-5");
    assert!(s.visible("Remove approval test-5"));
    s.list_key("escape");
    assert!(!s.visible("Remove approval test-5"));
    s.bounds("reader Approved");
    s.row_action("test-5", "Move to Backlog");
    s.draw();
    assert!(s.visible("reader Backlog"));
    s.hit("Undo");
    s.draw();
    assert!(s.visible("reader Approved"));
}

#[test]
fn approval_menu_keyboard_and_build_lock() {
    let mut s = fixture(658.);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .decision_transition(crate::Event::Pick, Some("test-6".into()))
            .unwrap();
    });
    s.draw();
    s.hit("More actions for test-6");
    super::kit::key(&mut s, "escape");
    assert!(!s.visible("row menu test-6"));
    super::kit::key(&mut s, "down");
    assert!(s.visible("Remove approval test-6"));
    assert!(s.visible("Actions are locked during a build."));
    s.hit("Move to Backlog test-6");
    s.hit("Remove approval test-6");
    s.draw();
    assert!(s.visible("reader Approved"));
    assert!(s.visible("row menu test-6"));
}

#[test]
fn epic_number_does_not_navigate_when_copied() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 930.);
        s.hit("Epic map");
        let position = s.bounds("tile-test-1").center();
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        s.hit("Copy number test-1");
        s.draw();
        assert_eq!(s.clipboard().as_deref(), Some("test-1"));
        assert!(s.visible("Copied test-1"));
        assert!(s.visible("tile-test-1"));
    }
}

#[test]
fn approved_heading_does_not_jump_or_collapse() {
    for width in [658., 1198.] {
        let mut s = fixture(width);
        assert!(!s.visible("Show approved 7"));
        let initial = s.bounds("Approved 7");
        s.hit("Approved 7");
        assert_eq!(initial, s.bounds("Approved 7"));
        s.hit("expand test-7");
        assert!(s.visible("More actions for test-7"));
        s.hit("expand test-7");
        assert!(!s.visible("More actions for test-7"));
    }
}

#[test]
fn reader_unmarked_park_then_approve() {
    let mut s = Session::sized(658., 800.);
    s.hit("test-1.1");
    assert!(s.visible("reader Not decided"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.draw();
    s.row_action("test-1.1", "Move to Backlog");
    s.list_key("escape");
    assert!(s.visible("Approve"));
    s.row_action("test-1.1", "Move to Backlog");
    s.list_key("enter");
    let root = s.dir.path().join("alpha");
    let load = || Repository::load(&root).unwrap();
    assert!(load().get("test-1.1").unwrap().is_backlogged());
    s.shell.update(&mut s.app, |shell, _| {
        let mut model = Model::default();
        model.add_repo(load());
        shell.model = Some(model);
    });
    s.draw();
    assert!(s.visible("reader Backlog"));
    assert!(!s.visible("More actions for test-1.1"));
    s.hit("Approve");
    s.draw();
    assert!(load().get("test-1.1").unwrap().own_go().is_some());
    s.hit("backlog Undo test-1.1");
    s.draw();
    assert!(load().get("test-1.1").unwrap().is_backlogged());
}

#[test]
fn board_copy_by_keyboard() {
    let mut s = Session::sized(658., 960.);
    let area = "Number area test-1";
    s.list_key("tab");
    for _ in 0..20 {
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
            .unwrap();
        s.draw();
        if s.bounds(area).size.width > gpui::px(0.) {
            break;
        }
    }
    assert!(s.bounds(area).size.width >= gpui::px(32.));
    assert!(s.bounds("Tooltip Copy number").size.height <= gpui::px(44.));
    let before = s.state().ticket_selection;
    super::kit::key(&mut s, "enter");
    assert_eq!(s.clipboard().as_deref(), Some("test-1"));
    assert_eq!(s.state().ticket_selection, before);
    assert!(s.visible("Copied test-1"));
}

fn rail_copy(s: &mut Session) {
    use gpui::px;
    // The reveal keeps its width at rest; hover must not move it.
    let region = "Number area test-1";
    let rest = s.bounds(region);
    assert!(rest.size.width >= px(32.));
    let position = s.bounds("Reveal number test-1").center();
    s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
    let icon = s.bounds("Copy number test-1");
    assert_eq!(icon.size, gpui::size(px(32.), px(32.)));
    assert_eq!(rest, s.bounds(region));
    s.copy_number("test-1");
    assert_eq!(icon, s.bounds("Copied test-1"));
}

#[test]
fn parent_numbers_use_the_epic_not_the_child() {
    let mut s = Session::sized(658., 960.);
    rail_copy(&mut s);
    s.hit("List");
    s.copy_number("test-1");
    s.hit("needs you alpha");
    rail_copy(&mut s);
    s.row_action("test-1.1", "Move to Backlog");
    s.list_key("enter");
    s.shell.update(&mut s.app, |shell, _| {
        let mut model = Model::default();
        model.add_repo(Repository::load(&s.dir.path().join("alpha")).unwrap());
        shell.model = Some(model);
    });
    // Backlog rows sit under their epic's heading, so they carry no parent line.
    s.hit("Tickets");
    s.hit("Backlog tab");
    assert!(s.visible("backlog group test-1"));
    assert!(!s.visible("Number area test-1"));
}

fn held_work(reason: &str, target: &str) -> (Session, Model) {
    let s = Session::sized(658., 1400.);
    let root = s.dir.path().join("alpha");
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='test'\n")
        .unwrap();
    let id = "test-2";
    fs::File::create_new(root.join("tickets/test-2.md"))
        .unwrap()
        .write_all(COMPLETE.replace("test-1", id).as_bytes())
        .unwrap();
    let mut repo = Repository::load(&root).unwrap();
    repo.edit_go(id, true, Some(Owner)).unwrap();
    repo.hold(id, reason, target, "t99", &[]).unwrap();
    let repo = Repository::load(&root).unwrap();
    let ticket = repo.get(id).unwrap();
    assert_eq!(ticket.status(), docket_core::Status::Open);
    assert!(ticket.parent.is_none() && ticket.blocked_by.is_empty() && ticket.own_go().is_some());
    assert_eq!(repo.owner_hold(id, None).is_some(), target == "owner");
    let mut model = Model::default();
    model.add_repo(repo);
    model.add_repo(Repository::load(&s.dir.path().join("beta")).unwrap());
    (s, model)
}

#[test]
fn instruction_hold_shows_the_reason_without_a_step() {
    let reason = "Stopped by you. Say resume test-2 in chat.";
    let (mut s, model) = held_work(reason, "instruction:f960114c3a07");
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.draw();
    s.hit("Decisions");
    assert!(!s.visible("Your steps 1"));
    s.hit("Work approvals");
    s.bounds("Held test-2");
    assert_eq!(
        s.state().pickup_by_repo[&root]["test-2"].reason.as_deref(),
        Some(reason)
    );
}

fn owner_wait() -> (Session, String) {
    let (mut s, model) = held_work("Move this ticket to Backlog.", "owner");
    let root = s.dir.path().join("alpha");
    let id = "test-2";
    let [step] = model.steps[&root].as_slice() else {
        panic!("expected one owner step")
    };
    assert_eq!(step.state, docket_core::steps::State::Open);
    assert_eq!(step.ticket.as_deref(), Some(id));
    let link = format!("{} link {id}", step.id);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.draw();
    s.hit("Decisions");
    (s, link)
}

#[test]
fn owner_wait_project_approved_and_step_can_park() {
    let (mut s, _) = owner_wait();
    s.hit("Work approvals");
    s.bounds("Approved 1");
    s.bounds("Waiting on you test-2");
    s.row_action("test-2", "Move to Backlog");
    s.bounds("Moved test-2 to Backlog and removed Go.");
    let (mut s, link) = owner_wait();
    s.hit("Your steps");
    s.hit(&link);
    s.bounds("reader Approved");
    s.row_action("test-2", "Move to Backlog");
    s.bounds("reader Backlog");
}

#[test]
fn owner_wait_all_projects_requires_choosing_a_project_to_park() {
    let (mut s, _) = owner_wait();
    s.hit("Project picker");
    s.hit("All projects");
    assert!(s.state().all_projects);
    s.bounds("Review desk");
    s.choose_desk_queue("Questions");
    s.bounds("Review questions");
    s.choose_desk_queue("Pull requests");
    s.bounds("Review pull requests");
    s.hit("Work approvals");
    assert!(s.state().all_projects);
    s.hit("choose alpha");
    assert!(!s.state().all_projects);
    s.hit("View step test-2");
    assert_eq!(s.state().decisions, "Steps");
    s.hit("Work approvals");
    s.bounds("Approved 1");
    s.bounds("Waiting on you test-2");
    s.row_action("test-2", "Move to Backlog");
    s.bounds("Moved test-2 to Backlog and removed Go.");
}

fn pending_design(s: &mut Session) {
    let root = s.dir.path().join("alpha");
    let store = docket_core::question::Questions::open(&root).unwrap();
    let id = super::design::propose_for(&store, None, "test-8");
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .model
            .as_mut()
            .unwrap()
            .questions
            .insert(root, vec![store.show(&id).unwrap()]);
    });
}

fn capture(s: &mut Session, name: &str, width: f32) {
    if let Some(path) = std::env::var_os("DOCKET_APPROVED_FIXTURE") {
        let folder = std::path::PathBuf::from(path).join(format!("{name}{width}"));
        fs::create_dir_all(&folder).unwrap();
        s.save_offscreen_fixture(folder, "work");
    }
}

#[test]
fn approved_work() {
    for width in [658., 1198., 2398.] {
        let mut s = fixture(width);
        capture(&mut s, "approved", width);
        let disclosure = s.bounds("expand test-6");
        s.click(
            (disclosure.left() + gpui::px(10.)).into(),
            disclosure.center().y.into(),
        );
        for label in [
            "More actions for test-5",
            "Building test-6",
            "Held test-7",
            "Waiting on you test-9",
            "View step test-9",
            "View options test-8",
            "More actions for test-6",
        ] {
            assert!(
                s.visible(label),
                "{width}px: {label}, disclosure {disclosure:?}, opened: {}",
                s.visible("read go test-6")
            );
        }
        s.hit("More actions for test-6");
        assert!(s.visible("Locked during a build"));
        assert!(s.visible("Remove Go test-6"));
        assert!(s.visible("Move to Backlog test-6"));
        s.list_key("enter");
        assert!(s.visible("row menu test-6"));
        s.list_key("escape");
        assert!(!s.visible("row menu test-6"));
        s.click(
            (disclosure.left() + gpui::px(10.)).into(),
            disclosure.center().y.into(),
        );
        capture(&mut s, "queue", width);
        assert!(!s.visible("More actions for test-6"));
        let root = s.dir.path().join("alpha");
        let mark = root.join(".git/docket/go/test-5");
        let original = fs::read(&mark).unwrap();
        s.row_action("test-5", "Move to Backlog");
        assert!(s.visible("Approved 6"));
        assert!(s.visible("Moved test-5 to Backlog and removed Go."));
        assert!(!mark.exists());
        assert!(
            Repository::load(&root)
                .unwrap()
                .get("test-5")
                .unwrap()
                .is_backlogged()
        );
        capture(&mut s, "undo", width);
        s.hit("Undo Go");
        assert_eq!(fs::read(&mark).unwrap(), original);
        s.row_action("test-5", "Remove Go");
        assert!(s.visible("Removed Go and moved test-5 to Backlog."));
        assert!(!mark.exists());
        s.hit("Undo Go");
        assert_eq!(fs::read(&mark).unwrap(), original);
        s.hit("expand test-7");
        s.hit("beta");
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        assert!(s.visible("More actions for test-5"));
        assert!(s.visible("reason test-10"));
        assert!(!s.visible("More actions for test-7"));
        capture(&mut s, "studio", width);
        s.hit("alpha");
        assert!(s.visible("Approved 7"));
        assert!(s.visible("More actions for test-7"));
    }
}

#[test]
fn building_glyph_turns_without_moving_its_box() {
    // The glyph turns through gpui's timed transform, which never changes layout.
    let mut s = fixture(658.);
    let before = s.bounds("Building test-6");
    for _ in 0..4 {
        s.wait(200);
        s.draw();
        assert_eq!(s.bounds("Building test-6"), before);
    }
    s.app.update(|cx| cx.set_reduce_motion(true));
    s.wait(400);
    s.draw();
    assert_eq!(s.bounds("Building test-6"), before);
    assert!(s.visible("Building test-6"));
}

#[test]
fn approved_work_uses_one_build_reading() {
    let mut s = fixture(658.);
    let root = s.dir.path().join("alpha");
    let state = s.state();
    for id in ["test-6", "test-11"] {
        assert!(s.visible(&format!("Building {id}")));
        assert!(
            !state.stalled[&root].iter().any(|row| row.id == id),
            "{id} both building and stalled"
        );
    }
    s.shell.update(&mut s.app, |shell, _| {
        shell.set_builds(Err(std::io::Error::other("Herdr unavailable")));
    });
    s.draw();
    assert!(!s.visible("Ready test-5"));
    assert!(!s.visible("Remove Go test-5"));
    assert!(!s.visible("Move to Backlog test-5"));
    s.hit("More actions for test-5");
    assert!(s.visible("Build state unknown"));
}

#[test]
fn approved_work_keyboard() {
    let mut s = fixture(658.);
    s.hit("Questions");
    let focused = |s: &mut Session| {
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.focused(cx))
            .unwrap()
    };
    let previous = focused(&mut s);
    s.list_key("tab");
    assert_eq!(focused(&mut s), previous);
    s.hit("Work approvals");
    s.list_key("tab");
    let first = focused(&mut s);
    assert_ne!(first, previous);
    s.list_key("tab");
    assert_ne!(focused(&mut s), first);
    s.list_key("shift-tab");
    assert_eq!(focused(&mut s), first);
    s.list_key("enter");
    s.bounds("Confirm");
    s.bounds("Cancel");
    assert!(!s.visible("Undo Go"));
}
