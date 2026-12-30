use super::*;

fn graph(width: f32) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let repo = dir.path().join("alpha");
    for (id, status, blockers) in [
        ("test-1.2", "deferred", ""),
        ("test-1.3", "deferred", "test-1.1"),
    ] {
        let text = COMPLETE
            .replace("test-1", id)
            .replace("parent: null", "parent: test-1")
            .replace("status: open", &format!("status: {status}"))
            .replace("blocked_by: []", &format!("blocked_by: [{blockers}]"));
        fs::File::create_new(repo.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&repo).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, width, 760.);
    s.graph();
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
    s
}

#[test]
fn graph_card_labels_backlog_even_when_the_ticket_has_a_blocker() {
    for width in [658., 1198.] {
        let mut s = graph(width);
        assert!(
            s.visible("Graph node test-1.1 Needs your approval"),
            "{width}px"
        );
        assert!(s.visible("Graph node test-1.3 Backlog"), "{width}px");

        assert!(s.visible("Graph node test-1.2 Backlog"), "{width}px");
        assert!(!s.visible("Graph node test-1.2 Blocked"), "{width}px");
    }
}

#[test]
fn graph_counts_backlog_separately_and_explains_its_mark() {
    for width in [658., 1198.] {
        let mut s = graph(width);
        let backlog_mark = s.bounds("Graph legend Backlog");
        let approval = s.bounds("Graph legend Needs your approval");
        assert!(
            backlog_mark.top() > approval.top() || backlog_mark.left() > approval.right(),
            "{width}px"
        );
        assert!(s.visible("Graph count Backlog (2)"), "{width}px");
        assert!(s.visible("Graph count Blocked (0)"), "{width}px");
    }
}
