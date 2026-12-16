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
fn stalled_matches_work_approvals_across_pickup_states() {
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
    s.bounds(&format!("{} stalled", stalled.len()));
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
    assert_eq!(
        crate::view::STALLED_TIP,
        "See Decisions → Work approvals → Stuck."
    );
}
