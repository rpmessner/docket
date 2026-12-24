use super::{Model, Repository, Session};
use crate::input_tests::COMPLETE;
use std::{fs, io::Write};

const TITLES: [&str; 11] = [
    "Search archived project notes by author, ticket number and the date of the original review",
    "Show matching paragraphs with the search phrase highlighted and a link back to the original note, even when the project has moved to a different folder on disk.",
    "Keep the last search and scroll position when returning from a long archived discussion",
    "Include notes from renamed projects without duplicating results from the old project folder",
    "Show which project owns each match when two projects use the same ticket number",
    "Let reviewers narrow results to decisions recorded between two release dates",
    "Open a matching note at the right paragraph after the search index has been rebuilt",
    "Update the archive as soon as an owner corrects the date on a decision",
    "Explain why a result is missing when its project folder is temporarily unavailable",
    "Export a reading list of archived notes with permanent links for the next release meeting",
    "Remember the preferred sort order separately for personal notes and shared project notes",
];

fn fixture(width: f32, height: f32, stress: bool) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("docket");
    let folder = root.join("tickets");
    fs::create_dir_all(&folder).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    let seed = |id: &str, title: &str, parent: Option<&str>, epic: bool, closed: bool| {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("status: open", "status: deferred")
            .replace("Hello.", "")
            .replace(
                "Find archived notes.",
                "Look up past decisions without leaving the current project.",
            )
            .replace(
                "Search skips them.",
                "Reviewers have to open each archive to find an earlier decision.",
            );
        if epic {
            text = text.replace("type: task", "type: epic");
        }
        if let Some(p) = parent {
            text = text.replace("parent: null", &format!("parent: {p}"));
        }
        if closed {
            text = text
                .replace("status: deferred", "status: closed")
                .replace("closed: null", "closed: 2026-12-13")
                .replace("close_reason: null", "close_reason: Released");
        }
        fs::File::create_new(folder.join(format!("{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    for (n, title) in TITLES.iter().enumerate() {
        let id = match n {
            0 => "docket-dnc.37".to_owned(),
            1..=8 => format!("docket-dnc.37.{}", n.saturating_add(9)),
            _ => format!("docket-z{n}"),
        };
        let long = stress_title(&id);
        seed(
            &id,
            if stress { &long } else { title },
            (1..=8).contains(&n).then_some("docket-dnc.37"),
            n == 0,
            false,
        );
    }
    for n in 1usize..=5 {
        let id = format!("docket-old{n}");
        seed(
            &id,
            [
                "Import the old archive",
                "Link notes to releases",
                "Restore deleted notes",
                "Preview draft changes",
                "Set up review reminders",
            ][n.saturating_sub(1)],
            None,
            true,
            true,
        );
        for k in 1..=4 {
            seed(
                &format!("{id}.{k}"),
                "Scan project folders for archived notes",
                Some(&id),
                false,
                true,
            );
        }
    }
    let mut repo = Repository::load(&root).unwrap();
    for id in ["docket-z9", "docket-z10"] {
        repo.keep_backlog(id, Some(docket_core::Role::Owner))
            .unwrap();
    }
    assert_eq!(repo.new_tickets().len(), 9);
    assert_eq!(repo.backlog().len(), 11);
    assert_eq!(repo.decided_backlog().len(), 2);
    let mut model = Model::default();
    model.add_repo(repo);
    shell.model = Some(model);
    Session::with_shell(shell, dir, width, height)
}

const EPIC: &str = "docket-dnc.37";
const CHILD: &str = "docket-dnc.37.10";

#[test]
fn epic_preview_requires_owner_and_exact_unchanged_membership() {
    use docket_core::Role::Owner;
    let s = fixture(658., 900., false);
    let root = s.dir.path().join("docket");
    let load = || Repository::load(&root).unwrap();
    let mut repo = load();
    let (ids, excluded) = repo.preview_new_epic(EPIC);
    assert_eq!((ids.len(), excluded), (8, 0));
    assert!(repo.approve_new_epic(EPIC, &ids, None).is_err());
    assert!(
        repo.approve_new_epic(EPIC, &std::collections::BTreeSet::new(), Some(Owner))
            .is_err()
    );
    let keep = load().keep_backlog(CHILD, Some(Owner)).unwrap();
    assert!(repo.approve_new_epic(EPIC, &ids, Some(Owner)).is_err());
    let mut stale = load();
    let seven = stale.preview_new_epic(EPIC).0;
    load().undo_keep(&keep, Some(Owner)).unwrap();
    assert!(stale.approve_new_epic(EPIC, &seven, Some(Owner)).is_err());
    Repository::note(&root, CHILD, "docket", "Changed scope").unwrap();
    assert!(repo.approve_new_epic(EPIC, &ids, Some(Owner)).is_err());
    assert_eq!(load().new_tickets().len(), 9);
    let mut approved = load();
    let saved = approved.approve_new_epic(EPIC, &ids, Some(Owner)).unwrap();
    approved.edit_go(CHILD, true, Some(Owner)).unwrap();
    assert!(saved.undo(&root, Owner).is_err());
    let repo = load();
    assert_eq!(repo.go_source(CHILD).unwrap().id, CHILD);
    assert_eq!(repo.backlog().len(), 2);
    assert!(repo.go_source(EPIC).is_some());
}

#[test]
fn epic_preview_excludes_kept_and_incomplete_at_any_depth() {
    use docket_core::Role::Owner;
    let s = fixture(658., 900., false);
    let root = s.dir.path().join("docket");
    let load = || Repository::load(&root).unwrap();
    let edit = |id: &str, from: &str, to: &str| {
        let path = root.join("tickets").join(format!("{id}.md"));
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(from));
        fs::File::create(path)
            .unwrap()
            .write_all(text.replace(from, to).as_bytes())
            .unwrap();
    };
    edit(CHILD, "type: task", "type: epic");
    let nested = "docket-dnc.37.11";
    edit(nested, "parent: docket-dnc.37", &format!("parent: {CHILD}"));
    let incomplete = "docket-dnc.37.12";
    edit(incomplete, "## Touches", "## Other");
    load().keep_backlog(CHILD, Some(Owner)).unwrap();
    let (ids, excluded) = load().preview_new_epic(EPIC);
    assert_eq!((ids.len(), excluded), (6, 2));
    assert!(ids.contains(nested));
    let saved = load().approve_new_epic(EPIC, &ids, Some(Owner)).unwrap();
    let repo = load();
    assert_eq!(repo.go_source(nested).unwrap().id, EPIC);
    assert!(repo.get(incomplete).unwrap().is_backlogged());
    assert!(repo.get(CHILD).unwrap().is_backlogged());
    saved.undo(&root, Owner).unwrap();
    assert_eq!(load().preview_new_epic(EPIC), (ids, 2));
}

#[test]
fn epic_approval_and_undo_refuse_unwritable_child_before_any_edit() {
    use docket_core::Role::Owner;
    let s = fixture(658., 900., false);
    let root = s.dir.path().join("docket");
    let load = || Repository::load(&root).unwrap();
    let path = root.join("tickets/docket-dnc.37.17.md");
    let original = fs::metadata(&path).unwrap().permissions();
    let mut locked = original.clone();
    locked.set_readonly(true);
    let ids = load().preview_new_epic(EPIC).0;
    fs::set_permissions(&path, locked.clone()).unwrap();
    assert!(load().approve_new_epic(EPIC, &ids, Some(Owner)).is_err());
    assert_eq!(load().new_tickets().len(), 9);
    fs::set_permissions(&path, original.clone()).unwrap();
    let saved = load().approve_new_epic(EPIC, &ids, Some(Owner)).unwrap();
    fs::set_permissions(&path, locked).unwrap();
    assert!(saved.undo(&root, Owner).is_err());
    assert_eq!(load().backlog().len(), 2);
    assert_eq!(load().go_source(CHILD).unwrap().id, EPIC);
    fs::set_permissions(&path, original).unwrap();
    saved.undo(&root, Owner).unwrap();
    assert_eq!(load().new_tickets().len(), 9);
}

#[test]
fn epic_preview_empty_or_all_kept() {
    use docket_core::Role::Owner;
    let s = fixture(658., 900., false);
    let root = s.dir.path().join("docket");
    let load = || Repository::load(&root).unwrap();
    for id in load().preview_new_epic(EPIC).0 {
        load().keep_backlog(&id, Some(Owner)).unwrap();
    }
    for excluded in [8, 0] {
        if excluded == 0 {
            for n in 10..=17 {
                let path = root.join("tickets").join(format!("{EPIC}.{n}.md"));
                let text = fs::read_to_string(&path)
                    .unwrap()
                    .replace("parent: docket-dnc.37", "parent: null");
                fs::File::create(path)
                    .unwrap()
                    .write_all(text.as_bytes())
                    .unwrap();
            }
        }
        let (ids, n) = load().preview_new_epic(EPIC);
        assert!(ids.is_empty());
        assert_eq!(n, excluded);
        let saved = load().approve_new_epic(EPIC, &ids, Some(Owner)).unwrap();
        assert_eq!(load().backlog().len(), 10);
        saved.undo(&root, Owner).unwrap();
        assert_eq!(load().backlog().len(), 11);
    }
}

fn open(s: &mut Session, narrow: bool, all: bool) {
    s.hit("needs you docket");
    if all {
        s.hit("Project picker");
        s.hit("All projects");
    }
    if narrow && s.visible("Decisions") {
        s.hit("Decisions");
    }
    s.hit("Work approvals");
    let root = s.dir.path().join("docket");
    assert_eq!(s.state().go_by_repo[&root], 9);
    for ticket in Repository::load(&root).unwrap().new_tickets() {
        assert_eq!(s.visible(&format!("read go {}", ticket.id)), !all);
    }
    assert!(!s.visible("read go docket-z9"));
    assert!(!s.visible("read go docket-z10"));
    assert_eq!(s.visible("Needs your decision 9"), !all);
    s.hit(if narrow { "Tickets" } else { "Hide decisions" });
    s.hit("Backlog tab");
}

#[test]
fn grouped_counts() {
    for (width, height) in [(658., 1240.), (1198., 940.)] {
        let mut s = fixture(width, height, false);
        open(&mut s, width < 800., false);
        if let Some(out) = std::env::var_os("BACKLOG_SHOTS") {
            s.save_offscreen_fixture(out, &format!("backlog-{width}"));
        }
    }
    for all in [false, true] {
        let mut s = fixture(658., 1400., false);
        open(&mut s, true, all);
        let root = s.dir.path().join("docket");
        assert_eq!(s.state().backlog_by_repo[&root], 11);
        assert!(s.visible("Backlog count 11"));
        assert!(s.visible(&format!("backlog group {EPIC} count 9")));
        assert!(s.visible("backlog group none count 2"));
        // An epic in Backlog that was never parked has no group action.
        assert!(!s.visible("Bring back epic"));
        for id in &s.state().backlog[&root] {
            assert!(s.visible(&format!("read backlog {id}")));
        }
    }
}

#[test]
fn grouped_actions() {
    for all in [true, false] {
        let mut s = fixture(658., 1400., false);
        open(&mut s, true, all);
        let root = s.dir.path().join("docket");
        let load = || Repository::load(&root).unwrap();
        s.hit(&format!("Approve {CHILD}"));
        assert_eq!(load().go_source(CHILD).unwrap().id, CHILD);
        assert_eq!(load().new_tickets().len(), 8);
        s.hit("Undo");
        assert_eq!(load().new_tickets().len(), 9);
        s.hit(&format!("Keep in Backlog {CHILD}"));
        assert!(s.visible(&format!("backlog status {CHILD} Kept")));
        assert!(s.visible(&format!("Approve epic + 7 {EPIC}")));
        assert_eq!(load().new_tickets().len(), 8);
        s.hit("Undo");
        s.hit(&format!("Approve epic + 8 {EPIC}"));
        assert_eq!(load().backlog().len(), 2);
        assert_eq!(load().go_source(CHILD).unwrap().id, EPIC);
        s.hit("Undo");
        assert_eq!(load().new_tickets().len(), 9);
    }
}

#[test]
fn grouped_all_projects_routes_to_the_second_checkout() {
    let (mut shell, dir) = Session::fixture_shell();
    let mut model = Model::default();
    for name in ["alpha", "beta"] {
        let root = dir.path().join(name);
        let path = root.join("tickets/test-1.1.md");
        let text = fs::read_to_string(&path)
            .unwrap()
            .replace("status: open", "status: deferred");
        fs::File::create(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        model.add_repo(Repository::load(&root).unwrap());
    }
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 658., 900.);
    s.hit("Project picker");
    s.hit("All projects");
    s.hit("Tickets");
    s.hit("Backlog tab");
    assert!(s.visible("Backlog count 2"));
    // The target map retains the last drawn button for the repeated ticket number.
    s.hit("Approve test-1.1");
    let base = s.dir.path().to_owned();
    let count = |name: &str| {
        Repository::load(&base.join(name))
            .unwrap()
            .new_tickets()
            .len()
    };
    assert_eq!((count("alpha"), count("beta")), (1, 0));
    s.hit("Undo");
    assert_eq!((count("alpha"), count("beta")), (1, 1));
}

#[test]
fn grouped_work_approvals() {
    let mut s = fixture(658., 1240., false);
    s.hit("needs you docket");
    s.hit(&format!("Approve epic + 8 {EPIC}"));
    let root = s.dir.path().join("docket");
    assert_eq!(Repository::load(&root).unwrap().backlog().len(), 2);
    s.hit("Undo");
    assert_eq!(Repository::load(&root).unwrap().new_tickets().len(), 9);
}

fn stress_title(id: &str) -> String {
    format!("{id}{}", "W".repeat(160usize.saturating_sub(id.len())))
}

#[test]
fn grouped_measures() {
    use gpui::px;
    for width in [548., 658., 1198.] {
        let mut s = fixture(width, 3500., true);
        open(&mut s, width < 800., false);
        let mut bottom = px(0.);
        let mut ids = s.state().backlog[&s.dir.path().join("docket")].clone();
        ids.sort_by_key(|id| id.starts_with("docket-z"));
        assert_eq!(ids.len(), 11);
        for id in &ids {
            let first = if id == EPIC {
                "Approve epic + 8"
            } else {
                "Approve"
            };
            let second = if id.starts_with("docket-z") {
                "Close as stale"
            } else {
                "Keep in Backlog"
            };
            let title = s.bounds(&format!("read backlog {id}"));
            let row = s.bounds(&format!("backlog row {id}"));
            let meta = s.bounds(&format!("backlog meta {id}"));
            let a = s.bounds(&format!("{first} {id}"));
            let b = s.bounds(&format!("{second} {id}"));
            assert!(bottom <= row.top() && row.top() <= meta.top() && meta.bottom() <= title.top());
            assert!(title.bottom() <= row.bottom() && title.size.height > px(40.));
            assert!(title.right() + px(16.) <= a.left() && meta.right() + px(16.) <= a.left());
            assert!(
                a.left() == b.left()
                    && a.right() == b.right()
                    && a.bottom() < b.top()
                    && b.right() < px(width)
                    && b.bottom() <= row.bottom()
            );
            s.app.update(|cx| {
                let texts = &cx.global::<crate::input_tests::TextTargets>().0;
                for (value, cell) in [(stress_title(id), title), (id.clone(), meta)] {
                    let layout = &texts[&value];
                    assert_eq!(layout.len(), value.len());
                    for index in 0..value.len() {
                        let pos = layout.position_for_index(index).unwrap();
                        assert!(
                            cell.left() <= pos.x
                                && pos.x < cell.right()
                                && pos.y >= cell.top()
                                && pos.y + layout.line_height() <= cell.bottom() + px(1.),
                            "{width} {id} {index} {pos:?} {cell:?}"
                        );
                    }
                }
            });
            bottom = row.bottom();
        }
    }
}
