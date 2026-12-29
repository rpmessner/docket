use super::{Model, Session};
use docket_core::Repository;

mod context;
mod grouped;
pub(super) mod proposal;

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
        assert!(s.visible("Needs your decision 2"));
        assert!(!s.visible("Show approved 0"));
        s.assert_desk_count(2);
        assert!(s.visible("Approve all ready"));
        assert!(
            s.bounds(&format!("More actions for {}", ticket.id))
                .bottom()
                < s.bounds("Approve all ready").top()
        );
        assert!(
            s.bounds("read go test-1.1").bottom() < s.bounds("More actions for test-1.1").top()
        );
        assert!(s.visible("repo 1 needs you 2"));
        assert_eq!(s.state().backlog_by_repo[&root], 1);
        assert_eq!(s.state().go_by_repo[&root], 2);
        let id = ticket.id;
        let expand = format!("Show proposal {id}");
        let collapse = format!("Hide proposal {id}");
        s.hit(&expand);
        s.bounds(&collapse);
        s.hit(&format!("read go {id}"));
        s.reader_action("Approve");
        assert!(load().ready_go(None, None).iter().any(|t| t.id == id));
        s.hit("Undo Go");
        s.hit("Close");
        s.bounds(&expand);
        s.hit(&expand);
        s.row_action(&id, "Keep in Backlog");
        assert_eq!(s.state().go_by_repo[&root], 1);
        assert_eq!(s.state().backlog_by_repo[&root], 1);
        s.hit("Undo");
        assert_eq!(s.state().go_by_repo[&root], 2);
        s.hit(&expand);
        s.hit(&format!("Approve {id}"));
        assert!(load().ready_go(None, None).iter().any(|t| t.id == id));
        assert_eq!(s.state().go_by_repo[&root], 1);
        s.hit("Undo");
        assert_eq!(s.state().go_by_repo[&root], 2);
        s.bounds(&expand);
    }
}
