use super::*;
use docket_core::{Repository, Role, Status, status::Event};

fn reload(s: &mut Session) {
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        model.add_repo(Repository::load(&root).expect("repo"));
        assert!(shell.install(model, std::time::Instant::now(), cx));
    });
    s.draw();
}

fn open(width: f32, done: usize) -> Session {
    let mut s = Session::sized(width, 689.);
    let root = s.dir.path().join("alpha");
    Repository::load(&root)
        .unwrap()
        .edit_go("test-1", true, Some(Role::Owner))
        .unwrap();
    Repository::write(&root, |repo| {
        let mut epic = repo.get("test-1").unwrap().clone();
        epic.title = "Release the atlas".into();
        Ok(epic)
    })
    .unwrap();
    for (index, title) in ["Check the map", "Print the legend"]
        .into_iter()
        .enumerate()
    {
        Repository::write(&root, |repo| {
            let mut ticket = if index == 0 {
                repo.get("test-1.1").unwrap().clone()
            } else {
                repo.new_task(title.into(), Some("test-1".into()))?
            };
            ticket.title = title.into();
            if index < done {
                ticket.transition(Event::Close, "2026-12-14");
                ticket.close_reason = Some("Verified".into());
            }
            Ok(ticket)
        })
        .unwrap();
    }
    reload(&mut s);
    if width < 800. {
        s.hit("Tickets");
    }
    s.draw();
    s
}

fn capture(s: &mut Session, width: f32, view: &str) {
    if let Some(dir) = std::env::var_os("DOCKET_FINISHED_SHOTS") {
        let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
        fs::File::create_new(std::path::Path::new(&dir).join(format!("{width}-{view}.png")))
            .unwrap()
            .write_all(&png)
            .unwrap();
    }
}

#[test]
fn finished_epic_views() {
    let expected = [(0, 0., 160.), (1, 80., 80.), (2, 160., 0.)];
    for width in [658., 1198.] {
        for (done, fill, rest) in expected {
            let mut s = open(width, done);
            capture(&mut s, width, &format!("board-{done}"));
            assert_eq!(
                s.bounds("progress Release the atlas done").size.width,
                px(fill)
            );
            assert_eq!(
                s.bounds("progress Release the atlas remaining").size.width,
                px(rest)
            );
            assert_eq!(s.visible("test-1 Close epic"), done == 2);
            if done != 2 {
                continue;
            }
            for tab in ["Board", "Graph", "Work approvals"] {
                if tab == "Work approvals" && width < 800. {
                    s.hit("Decisions");
                }
                s.hit(tab);
                s.draw();
                capture(&mut s, width, tab);
                assert!(s.visible("Finished · 2 closed"), "{width} {tab}");
                s.hit("test-1 Close epic");
                assert!(s.visible("test-1 Confirm"), "{width} {tab}");
                s.hit("test-1 Cancel");
            }
        }
    }
}

#[test]
fn finished_epic_follows_new_and_precedes_ready_without_counting_twice() {
    for width in [1198., 658.] {
        let mut s = Session::sized(width, 689.);
        let root = s.dir.path().join("alpha");
        for (id, title) in [
            ("test-2", "Plan the next edition"),
            ("test-3", "Release the atlas"),
        ] {
            Repository::write(&root, |repo| {
                let mut epic = repo.new_task(title.into(), None)?;
                epic.id = id.into();
                epic.ticket_type = docket_core::TicketType::Epic;
                Ok(epic)
            })
            .unwrap();
            Repository::write(&root, |repo| {
                let mut ticket = repo.new_task("Check the index".into(), Some(id.into()))?;
                ticket.transition(Event::Close, "2026-12-14");
                ticket.close_reason = Some("Verified".into());
                Ok(ticket)
            })
            .unwrap();
        }
        Repository::load(&root)
            .unwrap()
            .edit_go("test-3", true, Some(Role::Owner))
            .unwrap();
        let repo = Repository::load(&root).unwrap();
        assert_eq!(
            repo.new_tickets()
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["test-2"]
        );
        assert_eq!(repo.finished_epic("test-2"), None);
        assert_eq!(repo.finished_epic("test-3"), Some(1));
        assert!(
            docket_core::graph::dashboard::projects(&repo, None)
                .iter()
                .any(|p| {
                    p.id.as_deref() == Some("test-2")
                        && p.summary.group != docket_core::graph::EpicGroup::Finished
                })
        );
        Repository::write(&root, |repo| {
            let mut ticket = repo.new_task("Archive the notes".into(), None)?;
            ticket.transition(Event::Close, "2026-12-14");
            ticket.close_reason = Some("Verified".into());
            Ok(ticket)
        })
        .unwrap();
        reload(&mut s);
        if width < 800. {
            s.hit("Tickets");
        }
        s.draw();
        capture(&mut s, width, "mixed-board");
        assert!(s.visible("tile-@none"));
        assert!(s.bounds("map group Outside epics").bottom() <= s.bounds("tile-@none").top());
        s.hit("needs you alpha");
        s.draw();
        capture(&mut s, width, "mixed-Go");
        assert_eq!(s.state().go_by_repo[&root], 2);
        assert!(s.visible("repo 0 needs you 2"));
        assert!(!s.visible("test-2 Close epic"));
        assert!(!s.visible("Approve test-3"));
        assert!(s.bounds("New, needs your decision").top() < s.bounds("Approve test-2").top());
        assert!(s.bounds("Approve test-2").top() < s.bounds("Finished epics").top());
        assert!(s.bounds("Finished epics").top() < s.bounds("test-3 Close epic").top());
        assert!(s.bounds("test-3 Close epic").top() < s.bounds("Awaiting approval").top());
    }
}

#[test]
fn finished_epic_confirmation_rechecks_children_under_lock() {
    let mut s = open(658., 2);
    let root = s.dir.path().join("alpha");
    s.hit("test-1 Close epic");
    Repository::write(&root, |repo| {
        repo.new_task("Fix the scale".into(), Some("test-1".into()))
    })
    .unwrap();
    s.hit("test-1 Confirm");
    s.draw();
    let repo = Repository::load(&root).unwrap();
    assert!(repo.open_ticket("test-1").unwrap().own_go().is_some());
    assert!(s.visible("test-1 Dismiss"));
}

#[test]
fn finished_epic_close_and_undo() {
    let mut s = open(658., 2);
    let root = s.dir.path().join("alpha");
    let status = || {
        Repository::load(&root)
            .unwrap()
            .get("test-1")
            .unwrap()
            .status()
    };
    s.hit("test-1 Close epic");
    assert_eq!(status(), Status::Open);
    s.hit("test-1 Cancel");
    s.hit("test-1 Close epic");
    s.hit("test-1 Confirm");
    s.draw();
    assert_eq!(status(), Status::Closed);
    reload(&mut s);
    s.hit("test-1 Undo");
    assert_eq!(status(), Status::Deferred);
    assert_eq!(Repository::load(&root).unwrap().new_tickets().len(), 0);
    assert!(!root.join(".git/docket/go/test-1").exists());
}
