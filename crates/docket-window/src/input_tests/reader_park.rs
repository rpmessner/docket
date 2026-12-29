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

// The reader open on the long-title ticket, as the reader header tests see it.
pub(super) fn fixture_for_reveal(width: f32) -> Session {
    let mut s = timetable(width, 900., TITLE);
    s.hit(ID);
    s.draw();
    s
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
            let name = match id.as_str() {
                "docket-brt.18" => "Check bus connections",
                "docket-hrw.20" => "Confirm lift access",
                "docket-rtx.18" => "Verify departure times",
                "docket-snd.20" => "Test station displays",
                "docket-tds.18" => "Review shift coverage",
                _ => name,
            };
            let mut text = task
                .replace("test-1", &id)
                .replace("Read me", name)
                .replace("parent: null", &format!("parent: {parent}"));
            if matches!(n, 19 | 21) {
                text = text.replace("blocked_by: []", &format!("blocked_by: [{parent}.17]"));
            }
            if id == ID {
                text = text.replace("blocked_by: []", "blocked_by: [docket-brt.18, docket-brt.20, docket-hrw.20, docket-rtx.18, docket-snd.20, docket-tds.18]");
                let builds = root.join("builds").join(ID);
                fs::create_dir_all(&builds).unwrap();
                for name in [
                    "brief",
                    "depot-map",
                    "dispatch-notes",
                    "evening-run",
                    "handover",
                    "morning-run",
                    "platform-changes",
                    "report",
                    "roster",
                    "station-audit",
                    "test-plan",
                    "weekend-trial",
                ] {
                    write(&builds.join(format!("{name}.md")), "Check the timetable.");
                }
                text.push_str("\n\n## Notes\n\n- 2026-12-13 Dispatch: Check the morning and evening schedules at each depot.\n- 2026-12-14 Dispatch: Compare the printed platform list with the departure board.\n- 2026-12-15 Dispatch: Verify the last service after midnight.\n");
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
        assert!(!s.visible(&format!("row menu {CHILD}")));
        s.row_action(CHILD, "Move to Backlog");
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
        assert!(!s.visible(&format!("More actions for {CHILD}")));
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

fn open_from(s: &mut Session, route: &str) -> &'static str {
    match route {
        "Backlog" => {
            let root = s.dir.path().join("alpha");
            let path = root.join("tickets/test-1.1.md");
            let deferred = fs::read_to_string(&path)
                .unwrap()
                .replace("status: open", "status: deferred");
            fs::File::create(path)
                .unwrap()
                .write_all(deferred.as_bytes())
                .unwrap();
            let mut repo = Repository::load(&root).unwrap();
            repo.keep_backlog(CHILD, Some(Owner)).unwrap();
            let mut model = Model::default();
            model.add_repo(repo);
            s.shell
                .update(&mut s.app, |shell, _| shell.model = Some(model));
            s.draw();
            s.hit("Backlog tab");
            "read backlog test-1.1"
        }
        "Questions" => {
            let (_, id) = s.ask(None);
            s.hit("beta");
            s.hit("Project picker");
            s.hit("All projects");
            s.hit(&format!("decision alpha {id}"));
            if s.visible("question ticket test-1.1") {
                "question ticket test-1.1"
            } else {
                "evidence"
            }
        }
        "Work approvals" => {
            if s.visible("Decisions") {
                s.hit("Decisions");
            }
            s.reveal(route, "›");
            s.hit(route);
            "read go test-1.1"
        }
        _ => {
            s.hit(route);
            if route == "Board" {
                s.hit("tile-test-1");
            }
            CHILD
        }
    }
}

#[test]
fn reader_returns_to_origin() {
    for route in [
        "Board",
        "List",
        "Graph",
        "Timeline",
        "Backlog",
        "Work approvals",
        "Questions",
    ] {
        for width in [658., 1198.] {
            let mut s = Session::sized(width, 720.);
            let target = open_from(&mut s, route);
            for escape in [true, false] {
                let before = s.state();
                let selected = s
                    .shell
                    .update(&mut s.app, |shell, _| shell.combined_row().clone());
                let other_offsets = |s: &mut Session| {
                    s.shell.update(&mut s.app, |shell, _| {
                        (shell.scroll.backlog.offset(), shell.go.scroll.offset())
                    })
                };
                let offsets = other_offsets(&mut s);
                let row = s.bounds(target);
                s.hit(target);
                let panel = s.bounds("reader panel");
                if route == "Backlog" {
                    let approve = s.bounds("Approve");
                    assert!(panel.left() <= approve.left() && approve.right() <= panel.right());
                    let more = format!("More actions for {CHILD}");
                    assert!(!s.visible(&more) || !panel.contains(&s.bounds(&more).center()));
                }
                if escape {
                    s.list_key("escape");
                } else {
                    s.hit("Close");
                }
                let after = s.state();
                assert_eq!(after.tickets, before.tickets, "{route} {width}");
                assert_eq!(after.decisions, before.decisions, "{route} {width}");
                assert!(
                    s.shell
                        .update(&mut s.app, |shell, _| shell.combined_row() == &selected)
                );
                assert_eq!(other_offsets(&mut s), offsets);
                // In All projects the selected card belongs to the combined list,
                // not the question field of the previously active checkout.
                if !before.all_projects {
                    assert_eq!(after.question, before.question);
                }
                assert_eq!(
                    after.ticket_selection, before.ticket_selection,
                    "{route} {width}"
                );
                assert_eq!(after.scroll.list, before.scroll.list);
                assert_eq!(after.scroll.board, before.scroll.board);
                assert_eq!(after.scroll.timeline, before.scroll.timeline);
                assert_eq!(after.scroll.questions, before.scroll.questions);
                assert_eq!((after.pan, after.zoom), (before.pan, before.zoom));
                assert_eq!(s.bounds(target), row);
            }
        }
    }
}

#[test]
fn reader_list_search_keeps_keyboard_navigation() {
    let mut s = Session::sized(1198., 720.);
    s.hit("List");
    s.type_search("test-1.|");
    s.list_key("left");
    s.list_key("delete");
    s.type_search("1");
    s.list_key("enter");
    assert_eq!(s.state().ticket_selection.as_deref(), Some(CHILD));
    s.list_key("escape");
    s.list_key("enter");
    s.bounds("reader panel");
    s.hit("Close");
    s.list_key("enter");
    s.bounds("reader panel");
}

#[test]
fn reader_keyboard_at_scroll_extremes() {
    use super::kit::key;
    for route in ["Board", "List"] {
        for width in [658., 1198.] {
            for at_end in [false, true] {
                let mut s = timetable(width, 550., TITLE);
                if route == "List" {
                    s.hit("List");
                    s.type_search(ID);
                }
                let card = s.bounds(ID);
                s.click(card.center().x.into(), (card.top() + gpui::px(10.)).into());
                s.bounds("reader panel");
                if at_end {
                    s.shell.update(&mut s.app, |shell, _| {
                        let scroll = &shell.scroll.drawer;
                        scroll.set_offset(-scroll.max_offset());
                    });
                    s.draw();
                    assert!(s.state().scroll.drawer[1] < 0.);
                }
                for _ in 0..32 {
                    key(&mut s, "tab");
                    if s.visible("Tooltip Close") {
                        break;
                    }
                }
                assert!(s.visible("Tooltip Close"), "{route} {width}");
                for k in ["tab", "tab", "tab", "down"] {
                    key(&mut s, k);
                }
                let menu = format!("row menu {ID}");
                assert!(s.visible(&menu), "{route} {width}");
                key(&mut s, "escape");
                assert!(!s.visible(&menu));
                for k in ["shift-tab", "shift-tab", "shift-tab", "space"] {
                    key(&mut s, k);
                }
                assert!(!s.visible("reader panel"), "{route} {width}");
                if route == "List" {
                    s.list_key("enter");
                    s.bounds("reader panel");
                }
            }
        }
    }
}

#[test]
fn keyboard_parks_from_ticket_menu() {
    let mut s = timetable(658., 900., TITLE);
    s.hit(ID);
    s.scroll_at(300., -300.);
    s.draw();
    assert!(s.state().scroll.drawer[1] < 0.);
    s.hit(&format!("More actions for {ID}"));
    for k in ["down", "enter"] {
        super::kit::key(&mut s, k);
    }
    s.bounds("reader Backlog");
    s.hit("Undo");
    s.bounds("reader Approved");
}

#[test]
fn unknown_build_state_locks_the_direct_button() {
    let mut s = Session::sized(658., 900.);
    s.hit(CHILD);
    s.bounds("Build state unknown");
    s.hit("Approve");
    s.row_action(CHILD, "Move to Backlog");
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
    assert!(!s.visible("Approve"));
    assert!(!s.visible(&format!("More actions for {CHILD}")));
}

#[test]
fn approval_remains_reachable_in_a_short_split() {
    let title = format!("{TITLE} before the morning rush begins on the eastern run");
    let mut s = timetable(1198., 480., &title);
    s.shell
        .update(&mut s.app, |shell, _| shell.divider.share = 9900);
    s.draw();
    s.hit(ID);
    s.hit(&format!("More actions for {ID}"));
    let menu = s.bounds(&format!("row menu {ID}"));
    assert!(
        menu.bottom() <= s.bounds("build indicator").top(),
        "{menu:?}"
    );
}

// Inspect actual painted rows: the body must never bleed into the gutters or rules.
fn check_edges(s: &mut Session, name: &str, scrolled: bool) {
    let panel = s.bounds("reader panel");
    let top = u32::from(s.bounds("reader header").bottom());
    let bottom = u32::from(s.bounds("reader footer").top().round()).saturating_sub(1);
    let theme = s.window_theme();
    let png = s.shell.update(&mut s.app, |shell, _| {
        shell.scale = 1.;
        shell.shot().unwrap()
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    let row = |y, color: u32| {
        let [_, r, g, b] = color.to_be_bytes();
        for x in u32::from(panel.left())..u32::from(panel.right()) {
            assert_eq!(frame.get_pixel(x, y).0, [r, g, b], "{name} ({x}, {y})");
        }
    };
    row(top, if scrolled { theme.accent } else { theme.muted });
    row(bottom, theme.border);
    for i in 1..=7 {
        row(top.saturating_add(1).saturating_add(i), theme.chrome);
        row(bottom.saturating_sub(i), theme.chrome);
    }
    if let Some(dir) = std::env::var_os("DOCKET_BOOKENDS") {
        let suffix = if scrolled { "-scrolled" } else { "" };
        docket_platform::save_capture(&Path::new(&dir).join(format!("{name}{suffix}.png")), &png)
            .unwrap();
    }
}

#[test]
fn reader_bookends() {
    use gpui::{point, px};

    for (name, width, height) in [
        ("narrow", 1198., 852.),
        ("658", 658., 1044.),
        ("1198", 1198., 930.),
    ] {
        let mut s = timetable(width, height, &format!("{TITLE} at midday"));
        if name == "narrow" {
            s.shell
                .update(&mut s.app, |shell, _| shell.divider.share = 9900);
            s.draw();
        }
        s.hit(ID);
        s.draw();
        let close = s.bounds("Close");
        let body = s.bounds("reader viewport");
        let panel = s.bounds("reader panel");
        let top = px(if name == "658" { 102. } else { 59. });
        let inner = s
            .shell
            .update(&mut s.app, |shell, _| shell.decision_width());
        let right = px(width) - px(7.);
        assert_eq!(
            panel.origin,
            point(right - gpui::Pixels::from(f64::from(inner)), top)
        );
        assert_eq!(panel.right(), right);
        // Six pixels between panels, plus the two one-pixel borders.
        assert_eq!(panel.bottom() + px(8.), s.bounds("footer panel").top());
        let header = s.bounds("reader header");
        let footer = s.bounds("reader footer");
        assert_eq!(panel.top(), header.top());
        assert_eq!(panel.bottom(), footer.bottom());
        assert!(header.bottom() < body.top() && body.bottom() < footer.top());
        check_edges(&mut s, name, false);
        let anchor = if name == "658" {
            "brief.md"
        } else {
            "dispatch-notes.md"
        };
        // Stop between lines at both ends of the viewport.
        let delta = body.top() - s.bounds(anchor).top() + px(2.);
        s.scroll_at(body.center().x.into(), delta.into());
        s.draw();
        check_edges(&mut s, name, true);
        assert_eq!(s.bounds("reader viewport"), body);
        assert_eq!(s.bounds("reader header"), header);
        assert_eq!(s.bounds("reader footer"), footer);
        assert_eq!(s.bounds("Close"), close);
        assert!(s.state().scroll.drawer[1] < 0.);
    }
}

#[test]
fn reader_header_wraps() {
    use gpui::px;
    let long = format!("{TITLE} before the morning rush begins on the eastern run");
    for title in [
        long.get(..120).unwrap(),
        long.get(..160).unwrap(),
        &"W".repeat(160),
    ] {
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
            let first = s.bounds("Do first");
            let menu = s.bounds(&format!("More actions for {ID}"));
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
            let header = s.bounds("reader header");
            let footer = s.bounds("reader footer");
            for (row, cell) in [
                (header, number.bounds()),
                (header, close),
                (body, heading),
                (footer, status),
                (footer, first),
                (footer, menu),
            ] {
                assert!(
                    row.left() <= cell.left()
                        && cell.right() <= row.right()
                        && row.top() <= cell.top()
                        && cell.bottom() <= row.bottom(),
                    "{cell:?} vs {row:?}"
                );
            }
            assert!(first.right() <= menu.left());
            // The key's 3px bottom edge puts the center of its measured interior 1px higher.
            assert_eq!(first.center().y + px(1.), menu.center().y);
            if minimum {
                assert!(body.size.width <= px(268.));
            }
            assert!(status.right() <= first.left() || status.bottom() <= first.top());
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
            assert!(s.visible(&format!("More actions for {ID}")));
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
