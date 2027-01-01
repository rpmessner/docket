use super::{COMPLETE, Session};
use docket_core::{
    Repository,
    column::{Actor, Change, Event, Run},
};
use docket_wire::{Action, Reply, Request};
use std::{fs::File, io::Write as _, path::Path};

fn write_ticket(root: &Path, id: &str, title: &str, kind: &str, parent: &str) {
    let text = COMPLETE
        .replace("test-1", id)
        .replace("Read me", title)
        .replace("type: task", &format!("type: {kind}"))
        .replace("parent: null", &format!("parent: {parent}"));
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

fn save_moves(root: &Path, moves: &[(Actor, Event, Run, Option<&str>)]) {
    let mut last = None;
    for &(actor, cause, run, public_reason) in moves {
        last = Some(
            Repository::move_column(
                root,
                "test-1.1",
                last.as_ref(),
                Change {
                    actor,
                    cause,
                    run,
                    public_reason,
                    at: jiff::Timestamp::now(),
                },
            )
            .unwrap(),
        );
    }
}

const START: [(Actor, Event, Run, Option<&str>); 2] = [
    (Actor::Owner, Event::Schedule, Run::Idle, None),
    (Actor::Coordinator, Event::PickUp, Run::Running, None),
];

fn save_review(root: &Path) {
    save_moves(
        root,
        &[
            START[0],
            START[1],
            (Actor::Worker, Event::HandOff, Run::HandedOff, None),
        ],
    );
}

#[test]
fn non_review_captions_keep_the_live_stage_and_saved_wait_text() {
    use docket_core::{
        board_evidence::Stage,
        herdr::{Build, Turn},
    };
    for waiting in [false, true] {
        let (mut shell, dir) = Session::fixture_shell();
        let root = dir.path().join("alpha");
        let (label, reason) = if waiting {
            save_moves(
                &root,
                &[
                    START[0],
                    START[1],
                    (
                        Actor::Coordinator,
                        Event::Wait,
                        Run::Idle,
                        Some("Waiting for the test machine"),
                    ),
                ],
            );
            ("Blocked", "Waiting for the test machine")
        } else {
            save_moves(&root, &START);
            ("In progress", "Designing")
        };
        let mut model = crate::model::Model::default();
        model.add_repo(Repository::load(&root).unwrap());
        let mut record = crate::display_state::BuildRecord::default();
        record.stage = Some(Stage::Design);
        model
            .status_records
            .insert(root, [("test-1.1".into(), record)].into());
        shell.model = Some(model);
        shell.live = Some(["test-1.1".into()].into());
        shell.terminals.insert(
            "test-1.1".into(),
            Build {
                terminal: "t1".into(),
                turn: Turn::Building,
                gate: None,
                usage_limit: None,
            },
        );
        let mut s = Session::with_shell(shell, dir, 1642., 685.);
        send(&mut s, Action::List);
        assert!(s.visible(&format!("List test-1.1 · {reason}")));
        s.hit(&format!("List test-1.1 {label}"));
        assert!(s.visible(&format!("Reader status {label}")));
        assert!(s.visible(&format!("Reader test-1.1 · {reason}")));
    }
}

#[test]
fn review_diagnostics_are_identical_in_list_and_detail() {
    use docket_core::board_evidence::Stage;
    for reason in [
        "Approved 5 min ago",
        "Finished, waiting for review",
        "Tests running",
    ] {
        let (mut shell, dir) = Session::fixture_shell();
        let root = dir.path().join("alpha");
        save_review(&root);
        let now = jiff::Timestamp::now();
        let mut model = crate::model::Model::default();
        model.add_repo(Repository::load(&root).unwrap());
        let mut evidence = crate::display_state::BuildRecord::default();
        match reason {
            "Approved 5 min ago" => {
                let approved = now.checked_sub(jiff::SignedDuration::from_mins(5)).unwrap();
                crate::pulls::tests::seed_status_approval(&mut shell.pulls, &root, approved);
            }
            "Finished, waiting for review" => evidence.report_at = Some(now),
            "Tests running" => {
                evidence.stage = Some(Stage::Review);
                evidence.pending_gate_at = Some(now);
            }
            _ => panic!("unknown fixture"),
        }
        model
            .status_records
            .insert(root, [("test-1.1".into(), evidence)].into());
        shell.model = Some(model);
        let mut s = Session::with_shell(shell, dir, 1642., 685.);
        send(&mut s, Action::List);
        assert!(s.visible(&format!("List test-1.1 · {reason}")), "{reason}");
        s.hit("List test-1.1 Review");
        assert!(s.visible("Reader status Review"));
        assert!(
            s.visible(&format!("Reader test-1.1 · {reason}")),
            "{reason}"
        );
    }
}

#[test]
fn stalled_summary_remembers_a_live_diagnostic_after_herdr_fails() {
    use docket_core::herdr::{Build, Turn};
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    save_review(&root);
    let mut model = crate::model::Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    shell.model = Some(model);
    shell.live = Some(std::collections::BTreeSet::new());
    shell.terminals.insert(
        "test-1.1".into(),
        Build {
            terminal: "t1".into(),
            turn: Turn::Error,
            gate: None,
            usage_limit: None,
        },
    );
    shell.remember_status_builds();
    let mut s = Session::with_shell(shell, dir, 1198., 685.);
    send(&mut s, Action::List);
    assert_eq!(s.state().stalled.values().map(Vec::len).sum::<usize>(), 1);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.set_builds(Err(std::io::Error::other("Herdr unavailable")));
        cx.notify();
    });
    s.draw();
    assert_eq!(s.state().stalled.values().map(Vec::len).sum::<usize>(), 1);
}

#[test]
fn all_projects_epic_filter_narrows_cards_and_survives_graph_handoff() {
    let (mut shell, dir) = Session::fixture_shell();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    write_ticket(&beta, "test-2", "Winter crossings", "epic", "null");
    write_ticket(&beta, "test-2.1", "Chart the route", "task", "test-2");
    for (root, id) in [(&alpha, "test-1.1"), (&beta, "test-2.1")] {
        Repository::move_column(
            root,
            id,
            None,
            Change {
                actor: Actor::Owner,
                cause: Event::Schedule,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
    }
    let mut model = crate::model::Model::default();
    for root in [alpha, beta] {
        model.add_repo(Repository::load(&root).unwrap());
    }
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1600., 900.);
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Home);
    assert!(s.visible("Board card test-1.1"));
    assert!(s.visible("Board card test-2.1"));
    s.hit("Epic filter");
    assert!(s.visible("Read me · alpha") && s.visible("Read me · beta"));
    s.hit("Winter crossings · beta");
    assert!(s.visible("Board card test-2.1"));
    assert!(!s.visible("Board card test-1.1"));
    s.hit("List");
    assert!(s.visible("List test-2.1 Ready"));
    assert!(!s.visible("List test-1.1 Ready"));
    s.hit("Graph");
    assert!(s.state().all_projects);
    assert_eq!(s.state().epic.as_deref(), Some("test-2"));
    assert!(s.visible("1 more card isn’t waiting on anything and isn’t holding anything up"));
    assert!(!s.visible("test-2.1") && !s.visible("test-1.1"));
    s.list_key("right");
    assert_eq!(s.state().epic.as_deref(), Some("test-2"));
    s.hit("Clear epic filter");
    s.hit("List");
    assert!(s.visible("List test-2.1 Ready") && s.visible("List test-1.1 Ready"));
    s.hit("Board");
    assert!(s.visible("Board card test-1.1") && s.visible("Board card test-2.1"));
    s.hit("Epic filter");
    s.hit("Winter crossings · beta");
    s.hit("List");
    send(&mut s, Action::Home);
    assert!(s.state().all_projects);
    assert!(s.visible("Board card test-2.1"));
    assert!(!s.visible("Board card test-1.1"));
    send(&mut s, Action::Repo("alpha".into()));
    assert!(s.visible("Epic filter: All epics"));
    assert!(s.visible("Board card test-1.1"));
}

#[test]
fn epic_menu_search_keyboard_and_empty_project() {
    let (mut shell, dir) = Session::fixture_shell();
    let empty = dir.path().join("empty");
    std::fs::create_dir_all(empty.join("tickets")).unwrap();
    shell
        .model
        .as_mut()
        .unwrap()
        .add_repo(Repository::load(&empty).unwrap());
    let mut s = Session::with_shell(shell, dir, 1198., 760.);
    send(&mut s, Action::Home);
    s.hit("Epic filter");
    assert!(s.visible("Search placeholder Find an epic"));
    s.list_key("down");
    s.list_key("up");
    s.list_key("enter");
    assert!(s.visible("Epic filter: All epics"));
    super::kit::key(&mut s, "enter");
    assert!(s.visible("Epic menu rows"));
    s.app.update(|cx| docket_platform::copy_text(cx, "missing"));
    s.list_key("ctrl-v");
    assert!(s.visible("No epics match"));
    s.list_key("ctrl-a");
    s.app.update(|cx| docket_platform::copy_text(cx, "eAd M"));
    s.list_key("ctrl-v");
    assert!(s.visible("Read me") && !s.visible("No epics match"));
    s.list_key("enter");
    assert!(s.visible("Epic filter: Read me"));
    s.hit("Epic filter");
    s.list_key("escape");
    assert!(s.visible("Epic filter: Read me") && !s.visible("All epics"));
    send(&mut s, Action::Repo("empty".into()));
    s.hit("Epic filter");
    assert!(s.visible("No epics yet"));
}

#[test]
fn epic_menu_keeps_a_finished_epic_selected_after_reload() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    write_ticket(&root, "test-2", "Still open", "epic", "null");
    write_ticket(&root, "test-2.1", "Other work", "task", "test-2");
    let move_to = |id, from, cause| {
        Repository::move_column(
            &root,
            id,
            from,
            Change {
                actor: Actor::Owner,
                cause,
                run: Run::Idle,
                public_reason: (cause == Event::CloseWithoutDelivery).then_some("Fixture finished"),
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap()
    };
    let ready = move_to("test-1.1", None, Event::Schedule);
    let mut model = crate::model::Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1198., 760.);
    send(&mut s, Action::Home);
    s.hit("Epic filter");
    s.hit("Read me");
    s.hit("Graph");
    assert!(s.visible("1 more card isn’t waiting on anything and isn’t holding anything up"));
    move_to("test-1.1", Some(&ready), Event::CloseWithoutDelivery);
    Repository::write(&root, |repo| {
        let mut epic = repo.get("test-1").unwrap().clone();
        epic.transition(docket_core::status::Event::Close, "2026-12-30");
        epic.close_reason = Some("Fixture finished".into());
        Ok(epic)
    })
    .unwrap();
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = crate::model::Model::default();
        model.add_repo(Repository::load(&root).unwrap());
        assert!(shell.install(model, std::time::Instant::now(), cx));
    });
    s.draw();
    assert!(s.visible("Epic filter: Read me"));
    assert!(s.visible("1 more card isn’t waiting on anything and isn’t holding anything up"));
    s.hit("List");
    assert!(s.visible("List test-1.1 Done") && !s.visible("List test-2.1 Backlog"));
    s.hit("Clear epic filter");
    s.hit("Epic filter");
    assert!(!s.visible("Read me"));
    s.hit("Show 1 finished");
    assert!(s.visible("Read me"));
    s.hit("Read me");
    assert!(s.visible("Epic filter: Read me"));
    s.hit("Graph");
    s.hit("Clear epic filter");
    assert!(s.visible("2 more cards aren’t waiting on anything and aren’t holding anything up"));
}
