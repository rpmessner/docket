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
