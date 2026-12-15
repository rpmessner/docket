use super::{Model, Session};
use docket_core::Repository;

mod grouped;

#[test]
fn new_backlog_decisions() {
    for width in [1198., 658.] {
        let mut s = Session::sized(width, 689.);
        let root = s.dir.path().join("beta");
        let load = || Repository::load(&root).unwrap();
        let ticket = Repository::write(&root, |repo| {
            let mut t = super::proposed_task(repo, "Remember the last folder".into(), None)?;
            t.body = t.body.replace(
                "Hello.",
                "## Why\nOpening the same folder every morning takes six clicks.",
            );
            Ok(t)
        })
        .unwrap();
        s.shell.update(&mut s.app, |shell, cx| {
            let mut model = Model::default();
            model.add_repo(Repository::load(&s.dir.path().join("alpha")).unwrap());
            model.add_repo(load());
            shell.model = Some(model);
            cx.notify();
        });
        s.draw();
        s.hit("needs you beta");
        if let Some(dir) = std::env::var_os("DOCKET_DECISION_SHOTS") {
            s.save_offscreen_fixture(dir, &format!("s2p-after-{width}"));
        }
        assert!(s.visible("New, needs your decision"));
        assert!(!s.visible("Show approved 0"));
        assert!(s.visible("Work approvals"));
        assert!(s.visible("Awaiting approval"));
        assert!(s.bounds("Keep in Backlog").bottom() < s.bounds("Approve all ready").top());
        assert!(s.bounds("read go test-1.1").bottom() < s.bounds("Move to Backlog").top());
        assert!(s.visible("repo 1 needs you 2"));
        assert_eq!(s.state().backlog_by_repo[&root], 1);
        assert_eq!(s.state().go_by_repo[&root], 2);
        let id = ticket.id;
        s.hit(&format!("read go {id}"));
        s.reader_action("Approve");
        assert!(load().ready_go(None, None).iter().any(|t| t.id == id));
        s.hit("Undo Go");
        s.hit("Close");
        s.hit("Keep in Backlog");
        assert_eq!(s.state().go_by_repo[&root], 1);
        assert_eq!(s.state().backlog_by_repo[&root], 1);
        s.hit("Undo");
        assert_eq!(s.state().go_by_repo[&root], 2);
        s.hit(&format!("Approve {id}"));
        assert!(load().ready_go(None, None).iter().any(|t| t.id == id));
        assert_eq!(s.state().go_by_repo[&root], 1);
        s.hit("Undo");
        assert_eq!(s.state().go_by_repo[&root], 2);
    }
}
