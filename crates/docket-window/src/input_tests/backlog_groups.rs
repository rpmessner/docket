//! Backlog by epic: headings, counts, folding, the restore and its Undo.
use super::wake::{harbor_board, isolated_case, reload_override};
use super::{Session, Targets};
use docket_core::Repository;
use std::{fs, io::Write};

fn isolated(test: &str) -> bool {
    isolated_case(test, &format!("input_tests::backlog_groups::{test}"))
}

fn write(s: &Session, id: &str, from: &str, edit: impl Fn(String) -> String) {
    let root = s.dir.path().join("alpha");
    let text = fs::read_to_string(root.join(format!("tickets/{from}.md"))).unwrap();
    let text = edit(text.replace(from, id));
    fs::File::create_new(root.join(format!("tickets/{id}.md")))
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

/// Harbor parked with seven tickets, plus a new and a kept ticket with no epic.
fn parked_harbor(width: f32) -> Session {
    let mut s = harbor_board(width);
    write(&s, "test-9", "test-1.1", |t| {
        t.replace("parent: test-1", "parent: null")
            .replace("status: open", "status: deferred")
    });
    write(&s, "test-10", "test-1.1", |t| {
        let t = t
            .replace("parent: test-1", "parent: null")
            .replace("status: open", "status: deferred");
        format!("{t}\n## Notes\n- 2026-12-10 owner: Backlog: Waiting for the feed.\n")
    });
    reload_override(&mut s);
    s.hit("Board");
    s.hit("park epic test-1");
    s.hit("confirm park epic test-1");
    reload_override(&mut s);
    s.hit("Backlog tab");
    s
}

fn backlog_ids(s: &Session) -> Vec<String> {
    let root = s.dir.path().join("alpha");
    let repo = Repository::load(&root).unwrap();
    let mut ids: Vec<_> = repo.backlog().iter().map(|r| r.ticket.id.clone()).collect();
    ids.sort();
    ids
}

fn gone(s: &mut Session, labels: &[&str]) {
    for label in labels {
        assert!(!s.visible(label), "{label}");
    }
}

#[test]
fn each_epic_gets_one_heading_with_its_count_and_a_no_epic_group() {
    if !isolated("each_epic_gets_one_heading_with_its_count_and_a_no_epic_group") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = parked_harbor(width);
        for shown in [
            "backlog group test-1 count 7",
            "backlog group none count 2",
            "fold backlog group test-1",
            "fold backlog group none",
            "Bring back epic",
            "backlog status test-9 New",
            "backlog status test-10 Kept",
            "backlog status test-1.4 Parked with epic",
        ] {
            assert!(s.visible(shown), "{width}: {shown}");
        }
        // The epic is its heading, not a row; Bring back epic is only on that heading.
        gone(
            &mut s,
            &["backlog row test-1", "backlog status test-9 Kept"],
        );
        let bring_back = s.bounds("Bring back epic");
        let harbor = s.bounds("backlog group test-1");
        let none = s.bounds("backlog group none");
        assert!(harbor.contains(&bring_back.center()), "{width}");
        assert!(!none.contains(&bring_back.center()), "{width}");
        let targets = s.app.update(|cx| cx.global::<Targets>().0.len());
        assert!(targets > 0);
    }
}

#[test]
fn hide_tickets_folds_one_group_and_keeps_bring_back_epic_visible() {
    if !isolated("hide_tickets_folds_one_group_and_keeps_bring_back_epic_visible") {
        return;
    }
    let mut s = parked_harbor(1198.);
    assert!(s.visible("backlog row test-1.4"));
    s.hit("fold backlog group test-1");
    gone(&mut s, &["backlog row test-1.4", "backlog row test-1.1"]);
    for shown in [
        "backlog group test-1 count 7",
        "Bring back epic",
        "backlog row test-9",
        "backlog row test-10",
    ] {
        assert!(s.visible(shown), "{shown}");
    }
    s.hit("fold backlog group none");
    gone(&mut s, &["backlog row test-9"]);
    s.hit("fold backlog group test-1");
    assert!(s.visible("backlog row test-1.4"));
    assert!(!s.visible("backlog row test-9"));
}

#[test]
fn heading_click_folds_and_keyboard_reopens_the_same_group() {
    if !isolated("heading_click_folds_and_keyboard_reopens_the_same_group") {
        return;
    }
    let mut s = parked_harbor(1198.);
    let count = s.bounds("backlog group test-1 count 7").center();
    s.click(count.x.into(), count.y.into());
    assert!(
        !s.visible("backlog row test-1.4"),
        "the count is part of the heading"
    );
    s.list_key("shift-tab");
    s.list_key("tab");
    for (key, visible) in [("enter", true), ("space", false)] {
        s.list_key(key);
        s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        }));
        s.draw();
        assert_eq!(s.visible("backlog row test-1.4"), visible, "{key}");
    }
    assert!(s.visible("Bring back epic"));
}

#[test]
fn bring_back_epic_leaves_an_undo_above_the_remaining_groups() {
    if !isolated("bring_back_epic_leaves_an_undo_above_the_remaining_groups") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = parked_harbor(width);
        let before = backlog_ids(&s);
        assert_eq!(before.len(), 10);
        s.hit("fold backlog group test-1");
        s.hit("Bring back epic");
        assert_eq!(backlog_ids(&s), ["test-10", "test-9"]);
        // What the file watcher does after the write.
        reload_override(&mut s);
        assert!(s.visible("undo-epic-restore"), "{width}");
        gone(&mut s, &["backlog group test-1", "Bring back epic"]);
        let receipt = s.bounds("undo-epic-restore");
        let remaining = s.bounds("backlog group none");
        assert!(receipt.bottom() <= remaining.top(), "{width}");
        assert!(s.visible("backlog group none count 2"));
        s.hit("undo-epic-restore");
        assert_eq!(backlog_ids(&s), before, "{width}");
        reload_override(&mut s);
        assert!(s.visible("backlog group test-1 count 7"), "{width}");
        assert!(s.visible("Bring back epic"), "{width}");
        // The fold survives the round trip.
        assert!(!s.visible("backlog row test-1.4"), "{width}");
        assert!(!s.visible("undo-epic-restore"), "{width}");
    }
}

#[test]
fn a_stale_undo_changes_nothing_and_says_so() {
    if !isolated("a_stale_undo_changes_nothing_and_says_so") {
        return;
    }
    let mut s = parked_harbor(1198.);
    let root = s.dir.path().join("alpha");
    s.hit("Bring back epic");
    Repository::note(&root, "test-1.4", "owner", "Decided after the restore").unwrap();
    reload_override(&mut s);
    s.hit("undo-epic-restore");
    assert!(s.visible("Couldn’t undo. This epic changed after you brought it back."));
    assert_eq!(backlog_ids(&s), ["test-10", "test-9"]);
    let repo = Repository::load(&root).unwrap();
    assert!(repo.get("test-1.4").unwrap().body.contains("Decided after"));
}

#[test]
fn a_child_of_an_epic_outside_backlog_has_ticket_controls_only() {
    if !isolated("a_child_of_an_epic_outside_backlog_has_ticket_controls_only") {
        return;
    }
    let mut s = harbor_board(1198.);
    write(&s, "test-1.9", "test-1.2", |t| {
        let t = t.replace("status: in_progress", "status: deferred");
        format!("{t}\n## Notes\n- 2026-12-10 owner: Backlog: Not now.\n")
    });
    reload_override(&mut s);
    s.hit("Backlog tab");
    assert!(s.visible("backlog group test-1 count 1"));
    assert!(s.visible("backlog row test-1.9"));
    assert!(s.visible("backlog status test-1.9 Kept"));
    assert!(s.visible("fold backlog group test-1"));
    gone(&mut s, &["Bring back epic"]);
    // The row keeps its own actions.
    assert!(
        s.visible("backlog Approve test-1.9") || s.visible("backlog Use epic approval test-1.9")
    );
}
