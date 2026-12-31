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
fn stuck_chip_remembers_a_live_diagnostic_after_herdr_fails() {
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
    assert!(s.visible("1 stuck"));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.set_builds(Err(std::io::Error::other("Herdr unavailable")));
        cx.notify();
    });
    s.draw();
    assert!(s.visible("1 stuck"));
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
    s.hit("Winter crossings");
    assert!(s.visible("Board card test-2.1"));
    assert!(!s.visible("Board card test-1.1"));
    s.hit("Graph");
    assert_eq!(s.state().epic.as_deref(), Some("test-2"));
    send(&mut s, Action::Home);
    assert!(s.state().all_projects);
    assert!(s.visible("Board card test-2.1"));
    assert!(!s.visible("Board card test-1.1"));
    super::kit::key(&mut s, "escape");
    assert!(s.visible("Board card test-1.1"));
    assert!(s.visible("Board card test-2.1"));
}
