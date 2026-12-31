use super::*;
use crate::input_tests::kit::key;

fn graph(width: f32) -> Session {
    let mut data = DATA;
    for (epic, states) in data
        .iter_mut()
        .zip(["bwbrd", "brbdb", "brbdd", "rrrdd", "drrrb", "rdddd"])
    {
        epic.2 = states;
    }
    let mut s = sample(width, false, &data, 760.);
    s.graph();
    assert_eq!(s.state().epic.as_deref(), Some("docket-q4a"));
    s
}

fn reload_graph(s: &mut Session) {
    let mut model = Model::default();
    model.add_repo(Repository::load(&s.dir.path().join("docket")).unwrap());
    s.shell.update(&mut s.app, |shell, cx| {
        assert!(shell.install(model, std::time::Instant::now(), cx));
    });
    s.draw();
}

#[test]
fn jump_to_epic() {
    let mut s = graph(1198.);
    let root = s.dir.path().join("docket");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    // The jump menu travels within one category. Keep all six epics active
    // after reload, while only the first epic supplies the live animation.
    for id in [
        "docket-q4a.18",
        "docket-dnc.37.18",
        "docket-k6f.18",
        "docket-v2z.17",
        "docket-m8p.18",
        "docket-h3j.17",
    ] {
        start_card(&root, id);
    }
    reload_graph(&mut s);
    s.shell.update(&mut s.app, |shell, _| {
        shell.desk.layout = crate::desk::State::SplitTickets;
        shell.live = Some([String::from("docket-q4a.18")].into());
        shell.graph.invalidate();
    });
    s.draw();
    let p = s.bounds("1 of 6").center();
    s.press(p.x.into(), p.y.into());
    s.wait(80);
    s.draw();
    s.release(p.x.into(), p.y.into());
    assert!(s.visible("Epic menu"));
    for frame in 1..=24 {
        assert!(
            s.shell
                .update(&mut s.app, |shell, _| shell.graph.frame_pending())
        );
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: p,
            ..Default::default()
        }));
        if frame == 12 {
            reload_graph(&mut s);
        }
        s.wait(70);
        s.draw();
        assert!(s.visible("Epic menu"), "menu gone at frame {frame}");
    }
    s.hit("Jump to docket-dnc.37");
    assert_eq!(s.state().epic.as_deref(), Some("docket-dnc.37"));
    assert!(s.visible("2 of 6"));
    assert!(!s.visible("Epic menu"));
    key(&mut s, "enter");
    assert!(s.visible("Epic menu"));
    key(&mut s, "escape");
    s.copy_number("docket-dnc.37");
}

#[test]
fn jump_follows_the_highlighted_epic_across_refresh() {
    let mut s = graph(658.);
    s.hit("1 of 6");
    key(&mut s, "down");
    key(&mut s, "down");
    // Remove the second epic while the third is highlighted.
    for entry in fs::read_dir(s.dir.path().join("docket/tickets")).unwrap() {
        let file = entry.unwrap();
        if file
            .file_name()
            .to_string_lossy()
            .starts_with("docket-dnc.37.")
        {
            fs::rename(file.path(), s.dir.path().join(file.file_name())).unwrap();
        }
    }
    reload_graph(&mut s);
    assert!(s.visible("1 of 5"));
    key(&mut s, "enter");
    assert!(s.visible("2 of 5"));
    assert!(!s.visible("Epic menu"));
}

#[test]
fn jump_ends_on_outside_press_tab_or_project_change() {
    let mut s = Session::open();
    s.graph();
    s.hit("1 of 1");
    assert!(s.visible("Epic menu"));
    let p = s.bounds("List").center();
    s.press(p.x.into(), p.y.into());
    s.draw();
    assert!(!s.visible("Epic menu"));
    s.release(p.x.into(), p.y.into());
    s.graph();
    assert!(!s.visible("Epic menu"));
    s.hit("1 of 1");
    assert!(s.visible("Epic menu"));
    s.hit("beta");
    s.hit("alpha");
    assert!(s.visible("1 of 1"));
    assert!(!s.visible("Epic menu"));
}

#[test]
fn keyboard_jump_and_escape() {
    let mut s = graph(658.);
    s.hit("1 of 6");
    key(&mut s, "down");
    key(&mut s, "escape");
    assert!(!s.visible("Jump to docket-dnc.37"));
    key(&mut s, "enter");
    assert!(s.visible("Jump to docket-dnc.37"));
    key(&mut s, "down");
    key(&mut s, "enter");
    assert!(!s.visible("Jump to docket-dnc.37"));
    assert_eq!(s.state().epic.as_deref(), Some("docket-dnc.37"));
    s.hit("Next epic");
    key(&mut s, "shift-tab");
    key(&mut s, "space");
    assert!(s.visible("Jump to docket-dnc.37"));
    key(&mut s, "up");
    key(&mut s, "enter");
    assert!(s.visible("2 of 6"));
    s.hit("Previous epic");
    assert!(s.visible("1 of 6"));
}

#[test]
fn zoom_matches_wheel_and_fit_restores_the_whole_map() {
    let mut s = graph(658.);
    s.hit("Fit");
    let fit = s.state();
    for (name, direction, limit) in [("Zoom in", 1., 300), ("Zoom out", -1., 25)] {
        let position = s.bounds("Graph surface").center();
        s.dispatch(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Lines(point(0., direction)),
            ..Default::default()
        }));
        s.draw();
        let wheel = s.state();
        assert_ne!(wheel.zoom, fit.zoom);
        s.hit("Fit");
        assert_eq!((s.state().zoom, s.state().pan), (fit.zoom, fit.pan));
        s.hit(name);
        assert_eq!(s.state().zoom, wheel.zoom);
        // Window input rounds the pointer and the viewport origin separately.
        // The two centers can differ by one logical pixel (10 hundredths at one zoom step).
        for (button, wheel) in s.state().pan.unwrap().into_iter().zip(wheel.pan.unwrap()) {
            assert!(button.abs_diff(wheel) <= 10);
        }
        for _ in 0..21 {
            s.hit(name);
        }
        assert_eq!(s.state().zoom, Some(limit));
        s.hit("Fit");
        assert_eq!((s.state().zoom, s.state().pan), (fit.zoom, fit.pan));
    }
}

#[test]
fn graph_control_geometry() {
    let [(id, _, _, [_, _, _, long, _]), ..] = DATA;
    assert_eq!(long.len(), 160);
    // 550 framed pixels give the same 536px content as the minimum split pane.
    for width in [480., 548., 550., 658., 1198.] {
        let mut s = sample(width, false, &[(id, long, "bwbrd", [long; 5])], 760.);
        s.graph();
        check_row(&mut s);
        s.hit("1 of 1");
        let item = s.bounds("Jump to docket-dnc.37");
        assert!(item.left() >= px(0.) && item.right() <= px(width));
        let number = s.bounds("Menu number docket-dnc.37");
        let name = s.bounds("Menu title docket-dnc.37");
        let chips = s.bounds("Menu counts docket-dnc.37");
        assert!(number.top() >= item.top() && number.bottom() <= name.top());
        assert!(name.bottom() <= item.bottom() && name.left() >= item.left());
        assert!(name.right() <= chips.left() && chips.right() <= item.right());
        key(&mut s, "escape");
        // A normal click replaces the whole Graph with the reader at narrow widths.
        s.shell.update(&mut s.app, |shell, _| {
            shell.graph.apply(
                crate::Event::Toggle,
                Some("docket-dnc.37.17"),
                &mut shell.selected,
            );
        });
        s.draw();
        check_row(&mut s);
    }
}

fn check_row(s: &mut Session) {
    let title = s.bounds("Graph title");
    let counts = s.bounds("Graph counts");
    let nav = s.bounds("Graph navigation");
    let zoom = s.bounds("Graph zoom");
    let pane = s.bounds("Graph surface");
    assert!(s.bounds("Epic map").left() >= pane.left());
    assert!(s.bounds("Epic map").right() <= title.left());
    assert!(title.right() <= nav.left() && nav.right() <= pane.right());
    let header = s.bounds("Ticket header");
    assert!(counts.right() <= pane.right() && nav.bottom() <= counts.top());
    assert!(zoom.right() <= header.right());
    assert!(zoom.top() >= header.top() && zoom.bottom() <= header.bottom());
    for (group, buttons) in [
        (nav, ["Previous epic", "1 of 1", "Next epic"]),
        (zoom, ["Zoom out", "Zoom in", "Fit"]),
    ] {
        let mut end = group.left();
        for label in buttons {
            let b = s.bounds(label);
            assert!(end <= b.left() && b.right() <= group.right());
            assert!(group.top() <= b.top() && b.bottom() <= group.bottom());
            end = b.right();
        }
    }
    s.app.update(|cx| {
        let (label, cell) = cx
            .global::<Targets>()
            .0
            .iter()
            .find(|(label, _)| label.starts_with("Graph text "))
            .unwrap();
        assert!(cell.left() >= title.left() && cell.right() <= title.right());
        assert!(
            cell.top() >= title.top() && cell.bottom() <= title.bottom(),
            "{title:?} {cell:?}"
        );
        assert!(label.ends_with('…'), "{label} {cell:?}");
    });
}

#[test]
fn long_menu_scrolls_to_keyboard_choice() {
    let ids: Vec<_> = (1..=18).map(|i| format!("a{i:02}")).collect();
    let data: Vec<_> = ids
        .iter()
        .map(|id| (id.as_str(), "A long project", "bwbrd", ["Ticket"; 5]))
        .collect();
    let mut s = sample(658., false, &data, 760.);
    s.graph();
    s.hit("1 of 18");
    key(&mut s, "up");
    s.draw();
    let last = s.bounds("Jump to docket-a18");
    let panel = s.bounds("Epic menu");
    assert!(last.bottom() <= panel.bottom() && last.top() >= panel.top());
    key(&mut s, "enter");
    assert!(s.visible("18 of 18"));
    assert_eq!(s.state().epic.as_deref(), Some("docket-a18"));
}

#[test]
fn graph_capture() {
    let temporary = tempfile::tempdir().unwrap();
    let output = std::env::var_os("DOCKET_GRAPH_SHOTS")
        .map_or_else(|| temporary.path().to_path_buf(), std::path::PathBuf::from);
    for width in [658_u16, 1198] {
        let mut s = graph(f32::from(width));
        s.hit("Next epic");
        assert_eq!(s.state().epic.as_deref(), Some("docket-dnc.37"));
        let dir = output.join(format!("graph-{width}"));
        fs::create_dir_all(&dir).unwrap();
        for name in ["after.png", "menu.png"] {
            if name == "menu.png" {
                s.hit("2 of 6");
            }
            let png = s
                .shell
                .update(&mut s.app, |shell, _| {
                    shell.scale = 1.;
                    shell.graph.capture_motion = Some(false);
                    let result = shell.shot();
                    shell.graph.capture_motion = None;
                    result
                })
                .unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
            docket_platform::save_capture(&dir.join(name), &png).unwrap();
        }
    }
}

#[test]
fn graph_counts_follow_the_shared_status_order() {
    for width in [658., 1198.] {
        let mut s = graph(width);
        s.draw();
        let order = [
            "Backlog",
            "Ready",
            "In progress",
            "Review",
            "Blocked",
            "Done",
        ]
        .map(|label| {
            let b = s.bounds(&format!("Graph count {label}"));
            (label, b.left())
        });
        for pair in order.windows(2) {
            assert!(pair[0].1 < pair[1].1, "{order:?} at {width}");
        }
        assert!(s.bounds("Graph counts").right() <= px(width));
    }
}

#[test]
fn graph_toolbar_capture() {
    use docket_platform::Appearance::{Dark, Light};
    let Some(dir) = std::env::var_os("DOCKET_TOOLBAR_SHOTS") else {
        return;
    };
    let prefix = std::env::var("DOCKET_TOOLBAR_PREFIX").unwrap_or_else(|_| "after".into());
    let root = std::path::PathBuf::from(dir);
    fs::create_dir_all(&root).unwrap();
    for (width, layout, name) in [
        (
            1198.,
            Some(crate::desk::State::SplitTickets),
            "graph-1198-split",
        ),
        (658., Some(crate::desk::State::NarrowTickets), "graph-658"),
        (1400., None, "graph-1400"),
    ] {
        for (theme_name, appearance) in [("dark", Dark), ("light", Light)] {
            if name == "graph-1400" && theme_name == "light" {
                continue;
            }
            let mut s = graph(width);
            s.shell.update(&mut s.app, |shell, cx| {
                if let Some(layout) = layout {
                    shell.desk.layout = layout;
                }
                if let Some(model) = shell.model.as_mut() {
                    model.theme = crate::theme::Theme::default()
                        .resolve(Some(appearance))
                        .pinned();
                }
                shell.graph.invalidate();
                cx.notify();
            });
            s.draw();
            let folder = root.join(format!("{name}-{theme_name}"));
            fs::create_dir_all(&folder).unwrap();
            let png = s
                .shell
                .update(&mut s.app, |shell, _| {
                    shell.scale = 1.;
                    shell.graph.capture_motion = Some(false);
                    let result = shell.shot();
                    shell.graph.capture_motion = None;
                    result
                })
                .unwrap();
            docket_platform::save_capture(&folder.join(format!("{prefix}.png")), &png).unwrap();
            if name == "graph-1400" {
                s.hit("1 of 6");
                let png = s
                    .shell
                    .update(&mut s.app, |shell, _| {
                        shell.scale = 1.;
                        shell.graph.capture_motion = Some(false);
                        let result = shell.shot();
                        shell.graph.capture_motion = None;
                        result
                    })
                    .unwrap();
                let folder = root.join("jump-menu-1400-dark");
                fs::create_dir_all(&folder).unwrap();
                docket_platform::save_capture(&folder.join(format!("{prefix}.png")), &png).unwrap();
            }
        }
    }
}
