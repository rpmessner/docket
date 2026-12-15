use super::{COMPLETE, Model, Session};
use docket_core::{Repository, Role::Owner};
use std::{fs, io::Write, path::Path};

const ID: &str = "docket-dnc.37.17";
const EPIC: &str = "docket-dnc.37";
const TITLE: &str = "Restore the last platform change when a dispatcher switches depots and comes back to the original service area";

fn write(path: &Path, text: &str) {
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn timetable(width: f32, height: f32, title: &str) -> Session {
    let mut s = Session::sized(width, height);
    let root = s.dir.path().join("alpha");
    let tickets = root.join("tickets");
    fs::rename(&tickets, root.join("other")).unwrap();
    fs::create_dir(&tickets).unwrap();
    write(&root.join("docket.toml"), "prefix='docket'\n");
    let task = COMPLETE.replace("Hello.\n", "")
        .replace("Find archived notes.", "Keep the selected platform visible across depots.")
        .replace("Search skips them.", "Switching depots clears the platform field. Dispatchers have to look up the change again before they can publish the timetable.")
        .replace("Search index.", "The departure board and the dispatcher’s saved view.")
        .replace("Sorting.", "Published departure times and passenger alerts.")
        .replace("Search for an archived note and see it.", "Choose platform 7, change depots and switch back. The same departure should still show platform 7.")
        .replace("Larger index.", "An old selection could hide a more recent platform change.");
    for epic in ["dnc.37", "brt", "hrw", "tds", "rtx", "snd"] {
        let parent = format!("docket-{epic}");
        let text = COMPLETE
            .replace("test-1", &parent)
            .replace("Read me", "Weekend timetable changes")
            .replace("type: task", "type: epic");
        write(&tickets.join(format!("{parent}.md")), &text);
        for (n, name) in [
            (17, title),
            (18, "Check transfer times"),
            (19, "Publish the timetable"),
            (20, "Update route maps"),
            (21, "Notify station staff"),
        ] {
            let id = format!("{parent}.{n}");
            let mut text = task
                .replace("test-1", &id)
                .replace("Read me", name)
                .replace("parent: null", &format!("parent: {parent}"));
            if matches!(n, 19 | 21) {
                text = text.replace("blocked_by: []", &format!("blocked_by: [{parent}.17]"));
            }
            write(&tickets.join(format!("{id}.md")), &text);
        }
    }
    let mut repo = Repository::load(&root).unwrap();
    for id in [EPIC, ID] {
        repo.edit_go(id, true, Some(Owner)).unwrap();
    }
    let mut model = Model::default();
    model.limits.global = Some(8);
    model.add_repo(Repository::load(&root).unwrap());
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.draw();
    s.hit("Board");
    s.hit("tile-docket-dnc.37");
    s
}

const CHILD: &str = "test-1.1";

fn check_route(route: &str) {
    for (mark, status) in [
        (Some(CHILD), "reader Approved"),
        (Some("test-1"), "reader Approved through epic test-1"),
        (None, "reader Not decided"),
    ] {
        let mut s = Session::sized(658., 1400.);
        let root = s.dir.path().join("alpha");
        write(&root.join("docket.toml"), "prefix='test'\n");
        let load = || Repository::load(&root).unwrap();
        if let Some(id) = mark {
            load().edit_go(id, true, Some(Owner)).unwrap();
        }
        let target = match route {
            "Your steps" => {
                let step = docket_core::steps::Steps::open(&root)
                    .unwrap()
                    .create(Some(CHILD), "Check this.", "I will check it.", None, "t99")
                    .unwrap();
                format!("{} link {CHILD}", step.id)
            }
            "Work approvals" => format!("read go {CHILD}"),
            _ => CHILD.to_owned(),
        };
        let mut model = Model::default();
        model.add_repo(load());
        s.shell.update(&mut s.app, |shell, _| {
            shell.model = Some(model);
            shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
        });
        s.draw();
        if matches!(route, "Your steps" | "Work approvals") {
            s.hit("Decisions");
            s.reveal(route, "›");
        }
        s.hit(route);
        if route == "Board" {
            s.hit("tile-test-1");
        }
        if route == "Work approvals" && mark.is_some() {
            s.hit(&format!("expand {CHILD}"));
        }
        s.hit(&target);
        s.bounds(status);
        assert!(!s.visible("approval overlay"));
        s.hit("Move to Backlog");
        if mark.is_none() {
            s.list_key("enter");
        }
        assert!(load().get(CHILD).unwrap().is_backlogged());
        if mark.is_none() {
            // Triage writes off-thread; supply the snapshot normally delivered by the watcher.
            let mut refreshed = Model::default();
            refreshed.add_repo(load());
            s.shell
                .update(&mut s.app, |shell, _| shell.model = Some(refreshed));
            s.draw();
        }
        s.bounds("reader Backlog");
        assert!(!s.visible("Move to Backlog"));
        if mark.is_some() {
            s.hit("Undo");
            assert!(!load().get(CHILD).unwrap().is_backlogged());
            s.bounds(status);
        } else {
            // Core can refuse restoring legacy undecided work without Go.
            s.bounds("backlog Undo test-1.1");
        }
    }
}

#[test]
fn from_board() {
    check_route("Board");
}
#[test]
fn from_list() {
    check_route("List");
}
#[test]
fn from_graph() {
    check_route("Graph");
}
#[test]
fn from_step() {
    check_route("Your steps");
}
#[test]
fn from_work_approvals() {
    check_route("Work approvals");
}

#[test]
fn keyboard_parks_without_opening_approval() {
    let mut s = timetable(658., 900., TITLE);
    s.hit(ID);
    s.list_key("tab");
    s.list_key("enter");
    s.bounds("reader Backlog");
    s.hit("Undo");
    s.bounds("reader Approved");
}

#[test]
fn unknown_build_state_locks_the_direct_button() {
    let mut s = Session::sized(658., 900.);
    s.hit(CHILD);
    s.bounds("Build state unknown");
    s.hit("Move to Backlog");
    assert!(!s.visible("backlog Park test-1.1"));
    s.bounds("reader Not decided");
}

#[test]
fn closed_reader_has_no_actions() {
    let mut s = Session::sized(658., 900.);
    let root = s.dir.path().join("alpha");
    let path = root.join("tickets/test-1.1.md");
    let closed = fs::read_to_string(&path)
        .unwrap()
        .replace("status: open", "status: closed")
        .replace("closed: null", "closed: 2026-12-13");
    fs::File::create(path)
        .unwrap()
        .write_all(closed.as_bytes())
        .unwrap();
    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.draw();
    s.hit("List");
    s.hit("Done");
    s.hit(CHILD);
    s.bounds("reader body");
    assert!(!s.visible("Move to Backlog"));
    assert!(!s.visible("Approval"));
}

#[test]
fn approval_remains_reachable_in_a_short_split() {
    let title = format!("{TITLE} before the morning rush begins on the eastern run");
    let mut s = timetable(1198., 480., &title);
    s.shell
        .update(&mut s.app, |shell, _| shell.divider.share = 9900);
    s.draw();
    s.hit(ID);
    s.hit("Approval");
    let menu = s.bounds("approval overlay");
    assert!(
        menu.bottom() <= s.bounds("build indicator").top(),
        "{menu:?}"
    );
}

#[test]
fn reader_header_wraps() {
    use gpui::px;
    for length in [120, 160] {
        let long = format!("{TITLE} before the morning rush begins on the eastern run");
        let title = long.get(..length).unwrap();
        for (width, minimum) in [(658., false), (1198., false), (1198., true)] {
            let mut s = timetable(width, 900., title);
            if minimum {
                s.shell
                    .update(&mut s.app, |shell, _| shell.divider.share = 9900);
                s.draw();
            }
            s.hit(ID);
            s.draw();
            let body = s.bounds("reader body");
            let close = s.bounds("Close");
            let status = s.bounds("reader Approved");
            let park = s.bounds("Move to Backlog");
            let menu = s.bounds("Approval");
            let (number, heading) = s.app.update(|cx| {
                let layouts = &cx.global::<super::TextTargets>().0;
                (layouts[ID].clone(), layouts[title].clone())
            });
            for text in [&number, &heading] {
                for line in text.line_layouts() {
                    assert!(text.bounds().left() + line.width() <= body.right());
                }
            }
            let heading = heading.bounds();
            assert!(number.bounds().right() <= close.left());
            assert!(close.bottom() <= heading.top());
            for cell in [number.bounds(), close, heading, status, park, menu] {
                assert!(
                    body.left() <= cell.left()
                        && cell.right() <= body.right()
                        && cell.bottom() <= body.top(),
                    "{cell:?} vs {body:?}"
                );
            }
            assert!(
                heading.bottom() <= status.top(),
                "{heading:?} vs {status:?}"
            );
            assert!(park.size.width >= px(108.) && menu.size.width >= px(182.));
            if minimum {
                assert!(body.size.width <= px(268.));
                assert!(status.bottom() <= park.top() && park.bottom() <= menu.top());
            } else {
                assert!(status.right() <= park.left() && park.right() <= menu.left());
                assert_eq!(park.center().y, menu.center().y);
            }
        }
    }
}

#[test]
fn reader_park_captures() {
    let Some(dir) = std::env::var_os("DOCKET_PARK_SHOTS") else {
        return;
    };
    let long = format!("{TITLE} before the morning rush begins on the eastern run");
    for (name, width, height, title) in [
        ("row-658", 658., 700., long.as_str()),
        ("reader-658", 658., 900., long.as_str()),
        ("reader-1198", 1198., 900., TITLE),
    ] {
        let mut s = timetable(width, height, title);
        if name.starts_with("reader") {
            s.hit(ID);
            assert!(s.visible("Approval"));
        }
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: gpui::point(gpui::px(2.), gpui::px(2.)),
            ..Default::default()
        }));
        s.draw();
        s.shell.update(&mut s.app, |shell, _| shell.scale = 1.);
        s.save_offscreen_fixture(&dir, name);
    }
}
