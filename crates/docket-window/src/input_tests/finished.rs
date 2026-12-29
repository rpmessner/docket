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
                proposed_task(repo, title.into(), Some("test-1".into()))?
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
        s.save_offscreen_fixture(dir, &format!("{width}-{view}"));
    }
}

#[test]
fn finished_epic_views() {
    for width in [658., 1198.] {
        for done in 0..=2 {
            let mut s = open(width, done);
            s.hit("Graph");
            assert_eq!(s.visible("test-1 Close epic"), done == 2);
            if done != 2 {
                continue;
            }
            for tab in ["Graph", "Work approvals"] {
                if tab == "Work approvals" && width < 800. {
                    s.hit("Decisions");
                }
                if tab != "Graph" {
                    s.hit(tab);
                }
                s.draw();
                capture(&mut s, width, tab);
                assert!(
                    s.visible(if tab == "Work approvals" {
                        "2 closed"
                    } else {
                        "Finished · 2 closed"
                    }),
                    "{width} {tab}"
                );
                if tab == "Work approvals" {
                    s.row_action("test-1", "Close epic");
                } else {
                    s.hit("test-1 Close epic");
                }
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
                let mut epic = proposed_task(repo, title.into(), None)?;
                epic.id = id.into();
                epic.ticket_type = docket_core::TicketType::Epic;
                Ok(epic)
            })
            .unwrap();
            Repository::write(&root, |repo| {
                let mut ticket = proposed_task(repo, "Check the index".into(), Some(id.into()))?;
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
            let mut ticket = proposed_task(repo, "Archive the notes".into(), None)?;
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
        s.hit("needs you alpha");
        s.draw();
        capture(&mut s, width, "mixed-Go");
        assert_eq!(s.state().go_by_repo[&root], 2);
        assert!(s.visible("repo 0 needs you 2"));
        assert!(!s.visible("test-2 Close epic"));
        assert!(!s.visible("Approve test-3"));
        assert!(s.bounds("Needs your decision").top() < s.bounds("Approve test-2").top());
        assert!(s.bounds("Approve test-2").top() < s.bounds("More actions for test-3").top());
        assert!(s.bounds("More actions for test-3").top() < s.bounds("Approve all ready").top());
    }
}

#[test]
fn finished_epic_confirm_takes_close_epics_place() {
    let mut s = open(1198., 2);
    s.hit("Graph");
    let close = s.bounds("test-1 Close epic");
    let content = s.bounds("Graph surface");

    s.hit("test-1 Close epic");
    let confirm = s.bounds("test-1 Confirm");
    let cancel = s.bounds("test-1 Cancel");
    assert_eq!(
        (confirm.right(), confirm.top()),
        (close.right(), close.top())
    );
    assert!(cancel.right() < confirm.left());
    assert_eq!(s.bounds("Graph surface"), content);

    s.hit("test-1 Cancel");
    assert_eq!(s.bounds("test-1 Close epic"), close);
}

#[test]
fn finished_epic_confirmation_rechecks_children_under_lock() {
    let mut s = open(658., 2);
    let root = s.dir.path().join("alpha");
    s.hit("Graph");
    s.hit("test-1 Close epic");
    Repository::write(&root, |repo| {
        proposed_task(repo, "Fix the scale".into(), Some("test-1".into()))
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
    s.hit("Graph");
    s.hit("test-1 Close epic");
    assert_eq!(status(), Status::Open);
    s.hit("test-1 Cancel");
    s.hit("test-1 Close epic");
    s.hit("test-1 Confirm");
    s.draw();
    assert_eq!(status(), Status::Closed);
    reload(&mut s);
    s.hit("backlog Undo test-1");
    assert_eq!(status(), Status::Deferred);
    assert_eq!(Repository::load(&root).unwrap().new_tickets().len(), 0);
    assert!(!root.join(".git/docket/go/test-1").exists());
}

fn inside(outer: gpui::Bounds<gpui::Pixels>, inner: gpui::Bounds<gpui::Pixels>) -> bool {
    inner.left() >= outer.left()
        && inner.right() <= outer.right()
        && inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
}

// The Graph card is the bounds rule: confirmation and long Finished titles stay inside it.
#[test]
fn graph_card_text_stays_inside_card_in_narrow_panes() {
    let single = f32::from(u16::try_from(crate::theme::Theme::SINGLE_TRIM).unwrap());
    for pane in [536., 658., 767.] {
        let mut s = open(pane + single, 2);
        let root = s.dir.path().join("alpha");
        Repository::write(&root, |repo| {
            let mut epic = repo.get("test-1").unwrap().clone();
            epic.title =
                "Navigation and views: structure the window around what the owner is doing".into();
            Ok(epic)
        })
        .unwrap();
        reload(&mut s);
        s.hit("Graph");
        s.hit("Epic map");
        s.draw();
        let card = s.bounds("tile-test-1");
        assert!(s.visible("tile title test-1"), "{pane}");
        assert!(
            inside(card, s.bounds("tile title test-1")),
            "{pane} title {:?} card {card:?}",
            s.bounds("tile title test-1")
        );
        s.hit("test-1 Close epic");
        s.draw();
        // The card grows while confirming, so measure it after the click.
        let card = s.bounds("tile-test-1");
        let text = s.bounds("close confirmation test-1");
        assert!(inside(card, text), "{pane} text {text:?} card {card:?}");
        for button in ["test-1 Confirm", "test-1 Cancel"] {
            let b = s.bounds(button);
            assert!(inside(card, b), "{pane} {button} {b:?} card {card:?}");
        }
    }
}
