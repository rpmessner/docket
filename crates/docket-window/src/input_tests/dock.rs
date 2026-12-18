use super::*;
use crate::{theme::Theme, viewer::Viewer};
use std::path::Path;
const ID: &str = "docket-dnc.37.17";
const LONG: &str = concat!(
    "Restore the previously selected route when reopening a project from a search result ",
    "on a second display after the original project window has been closed again."
);
fn atlas(width: u16) -> Session {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("tickets")).unwrap();
    let docs = root.join(format!("builds/{ID}"));
    fs::create_dir_all(&docs).unwrap();
    for (n, title) in [
        "Keep project settings in sync across laptops and shared workstations in different offices",
        "Route changes",
        "Arrival forecasts",
        "Network maps",
        "Fare updates",
        "Timetables",
    ]
    .iter()
    .enumerate()
    {
        let epic = format!("docket-dnc.{}", 37usize.saturating_add(n));
        let save = |id: &str, name: &str, template: String| {
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(
                    template
                        .replace("test-1", id)
                        .replace("Read me", name)
                        .as_bytes(),
                )
                .unwrap();
        };
        save(&epic, title, COMPLETE.replace("type: task", "type: epic"));
        for (i, task) in [
            LONG,
            "Remember the last stop",
            "Refresh station names after a transfer",
            "Show a warning before discarding unsaved changes",
            "Keep the route visible when the train is delayed",
        ]
        .iter()
        .enumerate()
        {
            let id = format!("{epic}.{}", 17usize.saturating_add(i));
            let mut text = COMPLETE.replace("parent: null", &format!("parent: {epic}"));
            if id == ID {
                text = text
                    .replace("priority: 2", "priority: 0")
                    .replace("status: open", "status: in_progress");
            }
            save(&id, task, text);
        }
    }
    let mut body = String::from(
        "# Restore the selected route\n\nWhen a dispatcher moves from the station laptop to the control room, the map should open on the route they were following. Today it jumps to the first route in the timetable.\n\n## Check the evening service\n\n1. Open Central Station and select the 18:40 departure to Riverside.\n2. Move the map to the second display and close the original window.\n3. Reopen Atlas from search. The same departure should still be selected.\n\n## What to keep\n\nSave the route number and direction with the project. Keep the map scale and the list of nearby stops local to each display.\n\n",
    );
    for stop in [
        "North Pier",
        "Civic Hall",
        "East Market",
        "Museum",
        "West End",
    ] {
        use std::fmt::Write as _;
        write!(body,"## {stop}\n\nCheck both platforms after the last train leaves. If the route is no longer running, show the next departure from {stop} instead of returning to Central Station.\n\n").unwrap();
    }
    fs::File::create_new(docs.join("brief.md"))
        .unwrap()
        .write_all(body.as_bytes())
        .unwrap();
    let mut shell = Shell::empty(None);
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    let other = dir.path().join("timetable");
    fs::create_dir_all(other.join("tickets")).unwrap();
    model.add_repo(docket_core::Repository::load(&other).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, f32::from(width), 850.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    if s.visible("Hide decisions") {
        s.hit("Hide decisions");
    } else if s.visible("Tickets") {
        s.hit("Tickets");
    }
    s.hit("List");
    s
}
fn portrait() -> image::RgbImage {
    let t = Theme::default();
    image::RgbImage::from_fn(356, 620, |x, y| {
        let dy = y.saturating_sub(40);
        let bar = 56_u32.saturating_add((dy / 54).saturating_mul(28));
        let c = if !(40..580).contains(&y) || !(24..332).contains(&x) || dy % 54 >= 32 {
            t.chrome
        } else if x >= bar {
            t.surface
        } else if y > 526 {
            t.needs_you
        } else if y > 364 {
            t.accent
        } else {
            t.identity
        };
        let [_, red, green, blue] = c.to_be_bytes();
        image::Rgb([red, green, blue])
    })
}
fn pictures(s: &mut Session, path: String) {
    // Match open_target even when TMPDIR goes through a symlink.
    let root = s.dir.path().join("atlas").canonicalize().unwrap();
    let names = vec!["overview.png".into(), path, "map.png".into()];
    let image = portrait();
    for name in &names {
        image.save(root.join(name)).unwrap();
    }
    s.shell.update(&mut s.app, |sh, _| {
        sh.viewer = Some(Viewer::open(root, names, 1).unwrap());
    });
    s.draw();
}
fn trend(after: bool) -> std::sync::Arc<gpui::RenderImage> {
    let t = Theme::default();
    let heights = [
        98_u32, 142, 116, 192, 248, 272, 356, 226, 214, 146, 162, 115,
    ];
    let data = image::RgbaImage::from_fn(1200, 504, |x, y| {
        let dx = x.saturating_sub(60);
        let col = usize::try_from(dx / 90).unwrap();
        let h = heights.get(col).copied().unwrap_or_default();
        let c = if !(60..1140).contains(&x) || !(54..450).contains(&y) {
            t.chrome
        } else if (10..80).contains(&(dx % 90)) && y >= 450u32.saturating_sub(h) {
            if !after {
                t.muted
            } else if col == 6 {
                t.colors[0]
            } else {
                t.accent
            }
        } else if y % 72 < 2 {
            t.border
        } else {
            t.chrome
        };
        let [_, red, green, blue] = c.to_be_bytes();
        image::Rgba([blue, green, red, 255])
    });
    std::sync::Arc::new(gpui::RenderImage::new([image::Frame::new(data)]))
}
fn comparison(width: u16) -> Session {
    let mut s = atlas(width);
    s.hit(if width == 658 {
        "Decisions"
    } else {
        "Show decisions"
    });
    let mut pics = vec![];
    let mut rows = vec![];
    for n in 1..=3 {
        let before = format!("station-{n}.png");
        let after = format!("peak-{n}.png");
        pics.extend([(before.clone(), trend(false)), (after.clone(), trend(true))]);
        rows.push(crate::paired::Entry::Pair {
            before: Some(before),
            after,
            caption: "Central Station · Highlight the busiest quarter hour on the evening service"
                .into(),
        });
    }
    s.shell.update(&mut s.app, |sh, _| {
        sh.viewer = Some(Viewer::screenshots(pics, "peak-2.png", rows).unwrap());
        sh.screenshot_mode = crate::paired::mode::State::Paired;
    });
    s.draw();
    s
}
#[test]
fn dock_windows() {
    for w in [658, 1198] {
        let capture = |s: &mut Session, mode: &str| {
            if let Some(dir) = std::env::var_os("DOCKET_DOCK_SHOTS") {
                s.save_offscreen_fixture(dir, &format!("{w}-{mode}"));
            }
        };
        let mut s = atlas(w);
        s.hit(ID);
        s.hit("brief.md");
        assert_eq!(s.state().screen, "ListDocument");
        capture(&mut s, "document");
        let path = format!("builds/{ID}/evening-service-platform-load.png");
        pictures(&mut s, path.clone());
        assert_eq!(s.state().viewer.as_deref(), Some(path.as_str()));
        capture(&mut s, "picture");
        let mut pair = comparison(w);
        assert_eq!(pair.state().viewer.as_deref(), Some("peak-2.png"));
        capture(&mut pair, "compare");
        pair.list_key("right");
        assert_eq!(pair.state().viewer.as_deref(), Some("station-3.png"));
        pair.list_key("left");
        assert_eq!(pair.state().viewer.as_deref(), Some("station-2.png"));
    }
}
#[test]
fn dock_contains_caption_and_tools() {
    assert_eq!(LONG.len(), 160);
    for (width, minimum) in [(658, false), (1198, false), (1198, true)] {
        let mut s = atlas(width);
        s.hit(ID);
        s.hit("brief.md");
        if minimum {
            s.shell
                .update(&mut s.app, |sh, _| sh.set_split(Some(99)).unwrap());
            s.draw();
        }
        let panel = s.bounds("reader panel");
        let header = s.bounds("reader header");
        let viewport = s.bounds("reader viewport");
        let ticket = s.bounds("document ticket");
        let name = s.bounds("document name");
        let back = s.bounds("Back to ticket");
        let close = s.bounds("Close");
        assert!(!s.visible("document dock"));
        assert_eq!(header.top(), panel.top());
        assert!(header.bottom() < viewport.top());
        assert!(
            header.left() <= back.left()
                && back.right() <= ticket.left()
                && ticket.right() <= name.left()
                && name.right() <= close.left()
                && close.right() <= header.right(),
            "{width}/{minimum}: header={header:?} back={back:?} ticket={ticket:?} name={name:?} close={close:?}"
        );
        assert!(
            header.top() <= back.top()
                && back.bottom() <= header.bottom()
                && header.top() <= close.top()
                && close.bottom() <= header.bottom()
        );
        assert!(header.right() <= px(f32::from(width)));
        let path = format!("{ID}-{}.png", "W".repeat(139));
        assert_eq!(path.len(), 160);
        pictures(&mut s, path);
        let dock = s.bounds("viewer dock");
        let caption = s.bounds("viewer caption");
        assert!(
            dock.left() >= px(0.)
                && dock.right() <= px(f32::from(width))
                && dock.bottom() <= px(818.)
        );
        assert!(
            caption.left() >= dock.left()
                && caption.right() <= dock.right()
                && caption.top() >= dock.top()
        );
        if minimum {
            assert!(dock.size.width < px(300.));
        }
        pane_pulls::timeline::check_ellipsis(&mut s, caption);
        let mut prev: Option<gpui::Bounds<gpui::Pixels>> = None;
        for label in [
            "Previous",
            "2 of 3",
            "Next",
            "Zoom out",
            "Fit",
            "Zoom in",
            "Open in image viewer",
            "Close",
        ] {
            let b = s.bounds(label);
            assert!(
                b.left() >= dock.left()
                    && b.right() <= dock.right()
                    && b.top() >= caption.bottom()
                    && b.bottom() <= dock.bottom(),
                "{label} {b:?} {dock:?}"
            );
            if let Some(p) = prev {
                assert!(b.top() >= p.bottom() || b.left() >= p.right());
            }
            prev = Some(b);
        }
        s.hit("Close");
        assert!(s.state().viewer.is_none());
        s.hit("Close");
        assert_ne!(s.state().screen, "Document");
    }
}
#[test]
fn document_dock_returns_keyboard_to_list_reader() {
    for width in [658, 1198] {
        let mut s = atlas(width);
        s.hit(ID);
        s.hit("brief.md");
        for name in ["Back to ticket", "Close"] {
            let tip = format!("Tooltip {name}");
            for _ in 0..32 {
                kit::key(&mut s, "tab");
                if s.visible(&tip) {
                    break;
                }
            }
            assert!(s.visible(&tip), "{width}: {tip}");
            kit::key(&mut s, "enter");
        }
        assert_eq!(s.state().screen, "List");
    }
}

#[test]
fn dock_keyboard_names() {
    let mut s = atlas(658);
    s.hit(ID);
    s.hit("brief.md");
    pictures(&mut s, "route.png".into());
    s.hit("Zoom in");
    for name in ["Open in image viewer", "Close"] {
        kit::key(&mut s, "tab");
        assert!(s.visible(&format!("Tooltip {name}")), "{name}");
    }
    kit::key(&mut s, "enter");
    assert!(s.state().viewer.is_none());
}

#[test]
fn dock_actions() {
    let mut s = atlas(658);
    s.hit(ID);
    s.hit("brief.md");
    pictures(&mut s, "route.png".into());
    s.hit("Next");
    assert_eq!(s.state().viewer.as_deref(), Some("map.png"));
    s.hit("Previous");
    assert_eq!(s.state().viewer.as_deref(), Some("route.png"));
    s.list_key("left");
    assert_eq!(s.state().viewer.as_deref(), Some("overview.png"));
    s.list_key("right");
    assert_eq!(s.state().viewer.as_deref(), Some("route.png"));
    s.hit("Zoom in");
    assert!(s.visible("viewer zoom 2"));
    s.list_key("+");
    assert!(s.visible("viewer zoom 3"));
    s.list_key("-");
    assert!(s.visible("viewer zoom 2"));
    s.hit("Zoom out");
    assert!(s.visible("viewer zoom 1"));
    s.hit("Zoom in");
    s.hit("Fit");
    assert!(s.visible("viewer zoom 1"));
    s.hit("Open in image viewer");
    assert!(s.state().recorded_open.unwrap().ends_with("/route.png"));
    s.list_key("escape");
    assert!(s.state().viewer.is_none());
    pictures(&mut s, "route.png".into());
    let dock = s.bounds("viewer dock");
    s.click(dock.left().into(), 400.);
    assert!(s.state().viewer.is_none());
}

fn check_document_header_edge(s: &mut Session, label: &str, scrolled: bool) {
    let panel = s.bounds("reader panel");
    let top = u32::from(s.bounds("reader header").bottom());
    let theme = s.window_theme();
    let png = s.shell.update(&mut s.app, |shell, _| {
        shell.scale = 1.;
        let (reply, bytes) = shell.request(Request::Shot);
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    let check_row = |y: u32, color: u32| {
        let [_, r, g, b] = color.to_be_bytes();
        for x in u32::from(panel.left())..u32::from(panel.right()) {
            assert_eq!(frame.get_pixel(x, y).0, [r, g, b], "{label} ({x}, {y})");
        }
    };
    check_row(top, if scrolled { theme.accent } else { theme.muted });
    for i in 1..=7 {
        check_row(top.saturating_add(1).saturating_add(i), theme.chrome);
    }
}

#[test]
fn document_header_bookends_scroll_and_back_navigation() {
    for (width, minimum) in [(658, false), (1198, false), (1198, true)] {
        let mut s = atlas(width);
        if minimum {
            s.shell
                .update(&mut s.app, |sh, _| sh.set_split(Some(99)).unwrap());
            s.draw();
        }
        let long_doc = format!("report-{}.md", "w".repeat(90));
        let long_path = s.dir.path().join(format!("atlas/builds/{ID}/{long_doc}"));
        fs::File::create_new(&long_path)
            .unwrap()
            .write_all(b"# Long report\n\nBody text.\n")
            .unwrap();
        s.hit(ID);
        let ticket_header = s.bounds("reader header");
        let ticket_close = s.bounds("Close");
        s.hit("brief.md");
        assert_eq!(s.state().screen, "ListDocument");
        let doc_header = s.bounds("reader header");
        let doc_close = s.bounds("Close");
        assert_eq!(doc_header, ticket_header);
        assert_eq!(doc_close, ticket_close);
        if width == 658 {
            assert!(!s.visible("List"), "{width}: Tickets sub-tabs should hide");
        } else {
            assert!(
                s.visible("List"),
                "{width}: Split left pane keeps Tickets sub-tabs"
            );
        }
        assert!(
            !s.visible("Questions"),
            "{width}: Decisions tabs should hide"
        );
        let viewport = s.bounds("reader viewport");
        let label = format!("{width}-min={minimum}");
        check_document_header_edge(&mut s, &label, false);
        s.scroll_at(viewport.center().x.into(), -180.);
        s.draw();
        check_document_header_edge(&mut s, &label, true);
        assert_eq!(s.bounds("reader header"), doc_header);
        assert_eq!(s.bounds("reader viewport"), viewport);
        assert!(s.state().scroll.drawer[1] < 0.);

        s.hit("document ticket");
        assert_eq!(s.state().screen, "ListReading");

        s.hit(&long_doc);
        assert_eq!(s.state().screen, "ListDocument");
        let name = s.bounds("document name");
        let close = s.bounds("Close");
        assert!(name.right() <= close.left());
        pane_pulls::timeline::check_ellipsis(&mut s, name);

        s.hit("Back to ticket");
        assert_eq!(s.state().screen, "ListReading");
    }
}

#[test]
fn missing_document_keeps_top_header_controls() {
    let mut s = atlas(658);
    s.hit(ID);
    s.hit("brief.md");
    assert_eq!(s.state().screen, "ListDocument");
    let brief = s.dir.path().join(format!("atlas/builds/{ID}/brief.md"));
    fs::remove_file(&brief).unwrap();
    s.shell.update(&mut s.app, |sh, _| sh.refresh_drawer());
    s.draw();
    assert_eq!(s.state().screen, "ListDocument");
    let panel = s.bounds("reader panel");
    let header = s.bounds("reader header");
    assert_eq!(header.top(), panel.top());
    assert!(s.visible("document name"));
    assert!(s.visible("Close"));
    s.hit("Back to ticket");
    assert_eq!(s.state().screen, "ListReading");
}

fn write_brief(builds: &Path) {
    let mut brief = String::from(
        "# Brief: docket-dnc.37.17\n\n## Goal\n\nWhen a dispatcher moves from the station laptop to the control room, the map should open on the route they were following. Today it jumps to the first route in the timetable.\n\n## Standing rules\n\n- Work only in the isolated timetable worktree on branch feat/docket-dnc.37.17.\n- Keep the map scale and nearby stops list local to each display.\n- Run focused tests while working and record the final gate before reporting.\n\n## Check the evening service\n\n1. Open Central Station and select the 18:40 departure to Riverside.\n2. Move the map to the second display and close the original window.\n3. Reopen Atlas from search. The same departure should still be selected.\n\n## What to keep\n\nSave the route number and direction with the project. Leave zoom level and pan position per display so wall monitors keep their overview.\n\n",
    );
    for stop in [
        "North Pier",
        "Civic Hall",
        "East Market",
        "Museum",
        "West End",
        "Harbor View",
    ] {
        use std::fmt::Write as _;
        write!(
            brief,
            "## {stop}\n\nCheck both platforms after the last train leaves. If the route is no longer running, show the next departure from {stop} instead of returning to Central Station.\n\n"
        )
        .unwrap();
    }
    fs::File::create_new(builds.join("brief.md"))
        .unwrap()
        .write_all(brief.as_bytes())
        .unwrap();
    fs::File::create_new(builds.join("report.md"))
        .unwrap()
        .write_all(b"# Report\n\nAll checks passed.\n")
        .unwrap();
}

fn evidence_fixture(width: f32, appearance: docket_platform::Appearance) -> Session {
    let mut s = Session::sized(width, 850.);
    let root = s.dir.path().join("alpha");
    let tickets = root.join("tickets");
    fs::rename(&tickets, root.join("other")).unwrap();
    fs::create_dir(&tickets).unwrap();
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='docket'\n")
        .unwrap();
    let task = COMPLETE
        .replace("Hello.\n", "")
        .replace(
            "Find archived notes.",
            "Keep the selected route visible across displays.",
        )
        .replace(
            "Search skips them.",
            "Reopening from search jumps back to the first route in the timetable.",
        )
        .replace(
            "Search index.",
            "The departure board and saved route state.",
        )
        .replace(
            "Sorting.",
            "Published departure times and passenger alerts.",
        )
        .replace(
            "Search for an archived note and see it.",
            "Select the 18:40 departure, move to the second display, reopen from search.",
        )
        .replace(
            "Larger index.",
            "An old selection could hide a more recent route change.",
        );
    for (epic, epic_title) in [
        ("dnc.37", "Weekend timetable changes"),
        ("brt", "Bus connections"),
        ("hrw", "Station displays"),
    ] {
        let parent = format!("docket-{epic}");
        let text = COMPLETE
            .replace("test-1", &parent)
            .replace("Read me", epic_title)
            .replace("type: task", "type: epic");
        fs::File::create_new(root.join(format!("tickets/{parent}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        for (n, name) in [
            (
                17,
                "Restore the selected route when reopening a project from search",
            ),
            (18, "Check transfer times at Central"),
            (19, "Publish the weekend timetable"),
            (20, "Update station route maps"),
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
            if id == ID {
                let builds = root.join("builds").join(ID);
                fs::create_dir_all(&builds).unwrap();
                write_brief(&builds);
            }
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
    }
    let mut repo = docket_core::Repository::load(&root).unwrap();
    for id in ["docket-dnc.37", ID] {
        repo.edit_go(id, true, Some(docket_core::Role::Owner))
            .unwrap();
    }
    let mut model = Model::default();
    model.limits.global = Some(8);
    model.theme = Theme::default().resolve(Some(appearance)).pinned();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    s.draw();
    s.hit("Board");
    s.hit("tile-docket-dnc.37");
    s.hit(ID);
    s
}

#[test]
fn capture_document_header_evidence() {
    let Some(dir) = std::env::var_os("DOCKET_XG4_4_SHOTS") else {
        return;
    };
    let suffix = std::env::var("DOCKET_XG4_4_SUFFIX").unwrap_or_else(|_| "after".into());
    let dir = Path::new(&dir);
    fs::create_dir_all(dir).unwrap();
    for (width, label) in [(658., "658"), (1198., "1198")] {
        for (appearance, tone) in [
            (docket_platform::Appearance::Dark, "dark"),
            (docket_platform::Appearance::Light, "light"),
        ] {
            let mut s = evidence_fixture(width, appearance);
            s.hit("brief.md");
            assert!(
                s.state().screen.ends_with("Document"),
                "screen={}",
                s.state().screen
            );
            s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
                position: point(px(2.), px(2.)),
                ..Default::default()
            }));
            s.draw();
            let png = s.shell.update(&mut s.app, |shell, _| {
                shell.scale = 1.;
                let (reply, bytes) = shell.request(Request::Shot);
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            let path = dir.join(format!("{label}-{tone}-{suffix}.png"));
            drop(fs::remove_file(&path));
            docket_platform::save_capture(&path, &png).expect("write evidence shot");
        }
    }
}
