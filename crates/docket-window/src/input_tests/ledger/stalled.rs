use super::{ASKS, STUCK, WORK, fixture};
use docket_core::{
    Repository, Role,
    herdr::{Build, Snapshot, Turn},
};
use std::{fs, io::Write, path::Path};

const IDLE: &str = "docket-dnc.37.4";
const TURNS: [(&str, Turn); 3] = [
    ("docket-dnc.37.5", Turn::Ended),
    ("docket-dnc.37.6", Turn::Blocked),
    ("docket-dnc.37.7", Turn::Error),
];

fn add_idle_and_stopped(root: &Path) -> Repository {
    let tickets = root.join("tickets");
    let extra = [IDLE].into_iter().chain(TURNS.map(|(id, _)| id));
    for id in extra.clone() {
        let source = if id == IDLE { WORK[0].0 } else { ASKS[1].0 };
        let template = fs::read_to_string(tickets.join(format!("{source}.md"))).unwrap();
        let text = template
            .replace(source, id)
            .replace("parent: docket-dnc.38", "parent: docket-dnc.37");
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let mut repo = Repository::load(root).unwrap();
    for id in extra {
        repo.edit_go(id, true, Some(Role::Owner)).unwrap();
    }
    repo
}

#[test]
fn work_approvals_ledger_is_broader_than_the_stalled_chip() {
    let mut s = fixture::window(1758., 1650., 1000);
    let root = s.dir.path().join("docket");
    let repo = add_idle_and_stopped(&root);
    s.shell.update(&mut s.app, |shell, cx| {
        let running = [WORK[0].0, WORK[1].0, WORK[4].0];
        let mut snapshot = Snapshot::default();
        snapshot.builds = running.map(String::from).into();
        shell.set_builds(Ok(snapshot));
        for (id, turn) in TURNS
            .into_iter()
            .chain(running.map(|id| (id, Turn::Building)))
        {
            shell.terminals.insert(
                id.into(),
                Build {
                    terminal: format!("t{id}"),
                    turn,
                    gate: None,
                    usage_limit: None,
                },
            );
        }
        let model = shell.model.as_mut().unwrap();
        // Three running, one free slot: the two ready tickets split between
        // unclaimed and waiting for a slot.
        model.limits.global = Some(4);
        model.repos[0] = repo.into();
        model.queue.get_mut(&root).unwrap().insert(IDLE.into());
        let holds = model.holds.get_mut(&root).unwrap();
        holds.remove(WORK[0].0);
        holds.get_mut(WORK[2].0).unwrap().waits_on = WORK[1].0.into();
        holds.get_mut(WORK[5].0).unwrap().waits_on = "owner".into();
        let mut ask = holds[WORK[2].0].clone();
        ask.waits_on = model.questions[&root][1].header.id.clone();
        holds.insert(ASKS[1].0.into(), ask);
        cx.notify();
    });
    s.draw();
    let state = s.state();
    let stalled = &state.stalled[&root];
    assert_eq!(stalled.len(), 7);
    s.bounds("2 stuck");
    s.bounds(&format!("Stuck · nobody on it {}", stalled.len()));
    for id in [IDLE, WORK[3].0, STUCK[0].0, STUCK[1].0]
        .into_iter()
        .chain(TURNS.map(|(id, _)| id))
    {
        assert!(stalled.iter().any(|row| row.id == id), "{id}");
        s.bounds(&format!("reason {id}"));
    }
    for (id, _, label) in ASKS {
        s.bounds(&format!("{label} {id}"));
    }
    s.bounds("Mockups being prepared docket-dnc.37.2");
    s.bounds("Waiting for a slot docket-dnc.42.8");
    s.bounds("17 waiting on docket-dnc.38.4");
}

#[test]
fn gate_stalled_live_build_appears_in_window_stalled_chip_and_stuck_ledger() {
    use docket_core::stalled::{GATE_STALL_LIMIT_SECS, GateActivity, GateHolder, GateStallKind};

    let mut s = fixture::window(1758., 1650., 1000);
    let root = s.dir.path().join("docket");
    let now_secs = jiff::Timestamp::now().as_second();
    let stalled_id = WORK[0].0;
    let fresh_id = WORK[1].0;
    s.shell.update(&mut s.app, |shell, cx| {
        let running = [stalled_id, fresh_id];
        let mut snapshot = Snapshot::default();
        snapshot.builds = running.map(String::from).into();
        shell.set_builds(Ok(snapshot));
        shell.terminals.insert(
            stalled_id.into(),
            Build {
                terminal: "t8".into(),
                turn: Turn::Building,
                gate: Some(GateActivity {
                    kind: GateStallKind::BlockedOnLock,
                    started_at_secs: now_secs.saturating_sub(GATE_STALL_LIMIT_SECS + 180),
                    holder: GateHolder {
                        pid: 54321,
                        command: "docket_window-stuck".into(),
                        worktree: Some("/home/u/dev/docket-a56".into()),
                    },
                }),
                usage_limit: None,
            },
        );
        shell.terminals.insert(
            fresh_id.into(),
            Build {
                terminal: "t9".into(),
                turn: Turn::Building,
                gate: Some(GateActivity {
                    kind: GateStallKind::BlockedOnLock,
                    started_at_secs: now_secs.saturating_sub(60),
                    holder: GateHolder {
                        pid: 54321,
                        command: "docket_window-stuck".into(),
                        worktree: Some("/home/u/dev/docket-a56".into()),
                    },
                }),
                usage_limit: None,
            },
        );
        shell.gate_stalled.insert(stalled_id.into(), 48);
        let model = shell.model.as_mut().unwrap();
        model.limits.global = Some(4);
        model.holds.get_mut(&root).unwrap().remove(stalled_id);
        model
            .status_holds
            .get_mut(&root)
            .unwrap()
            .remove(stalled_id);
        model.holds.get_mut(&root).unwrap().remove(fresh_id);
        cx.notify();
    });
    s.draw();
    let state = s.state();
    let stalled = &state.stalled[&root];
    let row = stalled
        .iter()
        .find(|row| row.id == stalled_id)
        .expect("gate-stalled build should appear in window stalled list");
    assert!(row.why.contains("t8"), "{}", row.why);
    assert!(row.why.contains("54321"), "{}", row.why);
    assert!(row.why.contains("docket_window-stuck"), "{}", row.why);
    assert!(row.why.contains("/home/u/dev/docket-a56"), "{}", row.why);
    assert!(
        !stalled.iter().any(|row| row.id == fresh_id),
        "fresh lock wait under the limit must stay building"
    );
    s.bounds("1 stuck");
    s.bounds(&format!("reason {stalled_id}"));
    s.bounds(&format!("Building {fresh_id}"));
}
