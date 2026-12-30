use crate::input_tests::{COMPLETE, Session};
use docket_core::{
    Repository,
    column::{Actor, Change, Event, Run},
    herdr::{Build, Snapshot, Turn},
    stalled::{GATE_STALL_LIMIT_SECS, GateActivity, GateHolder, GateStallKind},
};
use std::io::Write as _;

#[test]
fn stale_gate_appears_in_window_stalled_summary_and_list_chip() {
    let mut s = Session::sized(1642., 685.);
    let root = s.dir.path().join("alpha");
    let stalled_id = "test-1.1";
    let fresh_id = "test-2";
    std::fs::File::create_new(root.join("tickets/test-2.md"))
        .unwrap()
        .write_all(COMPLETE.replace("test-1", fresh_id).as_bytes())
        .unwrap();
    for id in [stalled_id, fresh_id] {
        let change = |actor, cause, run| Change {
            actor,
            cause,
            run,
            public_reason: None,
            at: jiff::Timestamp::now(),
        };
        let ready = Repository::move_column(
            &root,
            id,
            None,
            change(Actor::Owner, Event::Schedule, Run::Idle),
        )
        .unwrap();
        Repository::move_column(
            &root,
            id,
            Some(&ready),
            change(Actor::Coordinator, Event::PickUp, Run::Running),
        )
        .unwrap();
    }
    let now_secs = jiff::Timestamp::now().as_second();
    s.shell.update(&mut s.app, |shell, _| {
        let running = [stalled_id, fresh_id];
        let mut snapshot = Snapshot::default();
        snapshot.builds = running.map(String::from).into();
        shell.set_builds(Ok(snapshot));
        for (id, terminal, elapsed) in [
            (stalled_id, "t8", GATE_STALL_LIMIT_SECS + 180),
            (fresh_id, "t9", 60),
        ] {
            shell.terminals.insert(
                id.into(),
                Build {
                    terminal: terminal.into(),
                    turn: Turn::Building,
                    gate: Some(GateActivity {
                        kind: GateStallKind::BlockedOnLock,
                        started_at_secs: now_secs.saturating_sub(elapsed),
                        holder: GateHolder {
                            pid: 54321,
                            command: "docket_window-stuck".into(),
                            worktree: Some("/home/u/dev/docket-a56".into()),
                        },
                    }),
                    usage_limit: None,
                },
            );
        }
        shell.model.as_mut().unwrap().repos[0] = Repository::load(&root).unwrap().into();
    });
    s.draw();
    s.hit("List");
    let state = s.state();
    let stalled = &state.stalled[&root];
    let [row] = stalled.as_slice() else {
        panic!("expected only the stalled gate: {stalled:?}");
    };
    assert_eq!(row.id, stalled_id);
    for detail in [
        "t8",
        "54321",
        "docket_window-stuck",
        "/home/u/dev/docket-a56",
    ] {
        assert!(row.why.contains(detail), "{}", row.why);
    }
    s.bounds("1 stuck");
}
