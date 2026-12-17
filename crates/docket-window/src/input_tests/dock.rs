use super::*;
use crate::{theme::Theme, viewer::Viewer};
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
        let doc = s.bounds("document dock");
        let ticket = s.bounds("document ticket");
        let back = s.bounds("Back to ticket");
        let close = s.bounds("Close");
        assert!(
            doc.left() <= back.left()
                && back.right() <= ticket.left()
                && ticket.right() <= close.left()
                && close.right() <= doc.right()
        );
        assert!(doc.bottom() <= px(818.) && doc.right() <= px(f32::from(width)));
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
