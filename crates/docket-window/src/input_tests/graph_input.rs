use super::*;

#[test]
fn graph_pan_never_reaches_the_page_tracker() {
    use gpui::NavigationDirection::Back;
    let mut s = trackpad();
    let before = s.state();
    s.swipe(Back);
    assert_ne!(s.state().pan, before.pan);
    assert_eq!(s.state().history_position, before.history_position);
    s.hit("Timeline");
    let timeline = s.state().history_position;
    assert_ne!(timeline, before.history_position);
    s.swipe(Back);
    assert_eq!(s.state().history_position, before.history_position);
    assert_eq!(s.state().screen, "Graph");
}

fn trackpad() -> Session {
    let mut s = Session::open();
    s.graph();
    s.shell.update(&mut s.app, |shell, _| {
        shell.graph.controls = docket_platform::graph_input::Controls::Trackpad;
    });
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(210.), px(350.)),
        ..Default::default()
    }));
    s
}

fn pinch(s: &mut Session, delta: f32) {
    s.dispatch(PlatformInput::Pinch(gpui::PinchEvent {
        position: point(px(210.), px(350.)),
        delta,
        ..Default::default()
    }));
}

#[test]
fn graph_pinch_matches_pointer_anchored_line_zoom_and_stops_at_limits() {
    let mut s = trackpad();
    let before = s.state();
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position: point(px(210.), px(350.)),
        delta: ScrollDelta::Lines(point(0., 1.)),
        ..Default::default()
    }));
    let wheel = s.state();
    assert_eq!(wheel.zoom, Some(110));
    assert_ne!(wheel.pan, before.pan);
    let mut other = trackpad();
    pinch(&mut other, 0.1);
    let after = other.state();
    assert_eq!((after.zoom, after.pan), (wheel.zoom, wheel.pan));
    for (delta, expected) in [(3., 300), (0.1, 300), (-1., 25), (-0.1, 25)] {
        pinch(&mut other, delta);
        let state = other.state();
        assert_eq!(state.zoom, Some(expected));
        assert_eq!(state.selection, before.selection);
        assert_eq!(state.history_position, before.history_position);
        assert_eq!(state.history_length, before.history_length);
    }
    for _ in 0..8 {
        pinch(&mut other, 0.005);
    }
    assert_eq!(other.state().zoom, Some(26));
}

#[test]
fn graph_pan_follows_signed_pixels_including_momentum_without_travel() {
    let mut s = trackpad();
    let before = s.state();
    let [x, y] = before.pan.expect("camera");
    for (dx, dy, phase, expected) in [
        (
            -12.5,
            4.,
            gpui::TouchPhase::Started,
            [x.saturating_sub(1250), y.saturating_add(400)],
        ),
        (12.5, -4., gpui::TouchPhase::Moved, [x, y]),
        (0., 0., gpui::TouchPhase::Ended, [x, y]),
        (2., 0., gpui::TouchPhase::Moved, [x.saturating_add(200), y]),
        // A horizontal page-sized stroke still belongs to the canvas.
        (
            400.,
            0.,
            gpui::TouchPhase::Started,
            [x.saturating_add(40200), y],
        ),
        (
            0.,
            0.,
            gpui::TouchPhase::Ended,
            [x.saturating_add(40200), y],
        ),
    ] {
        s.dispatch(PlatformInput::Scroll(ScrollEvent {
            position: point(px(210.), px(350.)),
            delta: ScrollDelta::Pixels(point(px(dx), px(dy))),
            touch_phase: phase,
            ..Default::default()
        }));
        let after = s.state();
        assert_eq!((after.zoom, after.pan), (before.zoom, Some(expected)));
        assert_eq!(after.selection, before.selection);
        assert_eq!(after.history_position, before.history_position);
        assert_eq!(after.history_length, before.history_length);
    }
}

fn seed_zoomed_epic_repo(repo_root: &std::path::Path) -> docket_core::Repository {
    let tickets = repo_root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    for args in [
        &["init", "-q"][..],
        &["config", "user.email", "t@e"],
        &["config", "user.name", "T"],
    ] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo_root)
                .status()
                .unwrap()
                .success()
        );
    }
    let put = |path: std::path::PathBuf, text: &str| {
        fs::File::create_new(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    put(repo_root.join("docket.toml"), "prefix='harbour'\n");
    let epic = COMPLETE
        .replace("test-1", "harbour-ep1")
        .replace("Read me", "Harbour timetable rollout")
        .replace("type: task", "type: epic");
    put(tickets.join("harbour-ep1.md"), &epic);

    let tasks: &[(&str, &str, &str, &[&str])] = &[
        ("harbour-ep1.1", "Parse ferry schedules", "closed", &[]),
        ("harbour-ep1.2", "Validate pier slots", "closed", &[]),
        ("harbour-ep1.3", "Build route index", "closed", &[]),
        ("harbour-ep1.4", "Sync tide offsets", "open", &[]),
        ("harbour-ep1.5", "Cache berth assignments", "open", &[]),
        (
            "harbour-ep1.6",
            "Format departure board rows",
            "closed",
            &["harbour-ep1.1"],
        ),
        (
            "harbour-ep1.7",
            "Publish timetable snapshots",
            "open",
            &["harbour-ep1.4", "harbour-ep1.6"],
        ),
        (
            "harbour-ep1.8",
            "Stream platform updates",
            "open",
            &["harbour-ep1.7"],
        ),
        (
            "harbour-ep1.9",
            "Notify dockside displays",
            "open",
            &["harbour-ep1.8"],
        ),
        (
            "harbour-ep1.10",
            "Verify night ferry cutover",
            "open",
            &["harbour-ep1.9"],
        ),
        (
            "harbour-ep1.11",
            "Archive legacy feed",
            "open",
            &["harbour-ep1.10"],
        ),
    ];

    for (id, title, status, blockers) in tasks {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("status: open", &format!("status: {status}"))
            .replace("parent: null", "parent: harbour-ep1");
        if *status == "closed" {
            text = text.replace(
                "created: 2026-12-10\n",
                "created: 2026-12-10\nclosed: 2026-12-12\nclose_reason: Done\n",
            );
        }
        if !blockers.is_empty() {
            let list = blockers.join(", ");
            text = text.replace("blocked_by: []", &format!("blocked_by: [{list}]"));
        }
        put(tickets.join(format!("{id}.md")), &text);
    }

    let mut repo = docket_core::Repository::load(repo_root).unwrap();
    let owner = Some(docket_core::Role::Owner);
    repo.edit_go("harbour-ep1", true, owner).unwrap();
    repo.edit_go("harbour-ep1.5", true, owner).unwrap();
    docket_core::Repository::load(repo_root).unwrap()
}

pub(super) fn open_zoomed_graph(width: f32) -> (Session, tempfile::TempDir) {
    let mut s = Session::sized(width, 689.);
    let dir = tempfile::tempdir().unwrap();
    let repo_root = dir.path().join("harbour");
    let repo = seed_zoomed_epic_repo(&repo_root);
    let mut model = Model::default();
    model.add_repo(repo);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model = Some(model);
        cx.notify();
    });
    s.app.run_until_parked();
    s.draw();
    s.hit("Graph");
    s.draw();
    if s.visible("harbour-ep1") {
        s.hit("harbour-ep1");
        s.draw();
    }
    (s, dir)
}

#[test]
fn graph_nodes_always_show_ticket_id_when_zoomed_out() {
    let all_ids = [
        "harbour-ep1.1",
        "harbour-ep1.2",
        "harbour-ep1.3",
        "harbour-ep1.4",
        "harbour-ep1.5",
        "harbour-ep1.6",
        "harbour-ep1.7",
        "harbour-ep1.8",
        "harbour-ep1.9",
        "harbour-ep1.10",
        "harbour-ep1.11",
    ];
    for width in [658., 1198.] {
        let (mut s, _dir) = open_zoomed_graph(width);
        s.hit("Fit");
        let zoom = s.state().zoom.expect("graph zoom");
        assert!(
            zoom <= 50,
            "expected zoomed-out fit at {width}, got {zoom}%"
        );
        // harbour-ep1.1 is closed and carries no label, so its ID gets the
        // whole row. A label on any other node must not take width from the ID.
        let reference = s.bounds("node harbour-ep1.1 id").size.width;
        for id in all_ids {
            let card = s.bounds(id);
            let id_box = s.bounds(&format!("node {id} id"));
            assert!(
                id_box.size.width >= px(24.) && id_box.size.width >= reference - px(1.),
                "at {width}px ({zoom}%), {id} id box was crushed to {:?} inside card {:?}",
                id_box.size.width,
                card.size.width
            );
            for label in ["Approved via harbour-ep1", "Approved"] {
                assert!(
                    !s.visible(&format!("node {id} {label}")),
                    "at {width}px ({zoom}%), {id} shows {label:?} on a card too narrow for it"
                );
            }
        }
        s.shell.update(&mut s.app, |shell, cx| {
            shell.graph.framing = crate::graph::Framing::Manual(crate::graph::Camera::default());
            cx.notify();
        });
        s.draw();
        let reference = s.bounds("node harbour-ep1.1 id").size.width;
        for (id, label) in [
            ("harbour-ep1.4", "Approved via harbour-ep1"),
            ("harbour-ep1.5", "Approved"),
        ] {
            let id_box = s.bounds(&format!("node {id} id"));
            let go = s.bounds(&format!("node {id} {label}"));
            assert!(
                id_box.origin.x + id_box.size.width <= go.origin.x,
                "at 100%, {id} should lead before {label:?}"
            );
            assert!(
                id_box.size.width >= reference - px(1.),
                "at 100%, {id} id was crushed to {:?}",
                id_box.size.width
            );
        }
    }
}

#[test]
fn graph_node_id_captures() {
    let Ok(out) = std::env::var("DOCKET_GRAPH_ID_SHOTS") else {
        return;
    };
    let prefix = std::env::var("DOCKET_GRAPH_ID_PREFIX").unwrap_or_else(|_| "after".into());
    let root = std::path::PathBuf::from(out);
    fs::create_dir_all(&root).unwrap();
    let shot = |s: &mut Session, name: String| {
        let bytes = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(Request::Shot);
            shell.graph.capture_motion = None;
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        docket_platform::save_capture(&root.join(name), &bytes).unwrap();
    };
    for width in [658., 1198.] {
        let (mut s, _dir) = open_zoomed_graph(width);
        s.hit("Fit");
        shot(&mut s, format!("{prefix}-{width:.0}.png"));
        s.shell.update(&mut s.app, |shell, cx| {
            shell.graph.framing = crate::graph::Framing::Manual(crate::graph::Camera::default());
            cx.notify();
        });
        s.draw();
        shot(&mut s, format!("{prefix}-{width:.0}-100.png"));
    }
}
