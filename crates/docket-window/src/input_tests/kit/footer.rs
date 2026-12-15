use super::{Session, open, sample_shell};
use std::{env, fs, io::Write, path::PathBuf};

fn fixture(width: u16, state: &str) -> Session {
    let (mut shell, dir) = sample_shell("Restore album selection across displays");
    let root = dir.path().join("alpha");
    let model = shell.model.as_mut().unwrap();
    model.routing.repos = vec![root.clone()];
    model.routing.coordinator_start = Some("launcher".into());
    let file = env::temp_dir().join("root");
    if state == "well" {
        writeln!(fs::File::create_new(&file).unwrap(), "{}", root.display()).unwrap();
    }
    let snapshot = if state == "attention" {
        Err(std::io::Error::other("offline"))
    } else {
        docket_core::herdr::snapshot()
    };
    if state == "well" {
        fs::remove_file(file).unwrap();
    }
    model.routes = model.routing.links(&snapshot);
    if state == "attention" {
        let crate::model::Health::Readable(repo) = &mut model.repos.first_mut().unwrap().health
        else {
            panic!("expected a readable fixture")
        };
        for id in ["docket-lib.3.17", "docket-lib.4.17", "docket-lib.5.17"] {
            repo.edit_go(id, true, Some(docket_core::Role::Owner))
                .unwrap();
        }
    } else {
        model.limits.global = Some(8);
        shell.builds = Some(vec![
            super::ID.into(),
            "docket-lib.1.17".into(),
            "docket-lib.2.17".into(),
        ]);
    }
    let app = gpui::HeadlessAppContext::with_platform(
        docket_platform::headless_text_system(),
        std::sync::Arc::new(()),
        docket_platform::current_headless_renderer,
    );
    let mut s = Session::with_app(
        app,
        shell,
        dir,
        f32::from(width),
        if width == 658 { 580. } else { 684. },
    );
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    if width >= 658 {
        open(&mut s, "step");
    }
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            s.shell.update(cx, |shell, cx| {
                shell
                    .desk_focus
                    .get_or_insert_with(|| cx.focus_handle())
                    .focus(w, cx);
            });
        })
        .unwrap();
    s.draw();
    s
}

#[test]
fn direct_footer() {
    if !crate::input_tests::wake::isolated_case(
        "direct_footer",
        "input_tests::kit::footer::direct_footer",
    ) {
        return;
    }
    let t = crate::theme::Theme::default();
    for width in [240_u16, 658, 1198] {
        for (state, labels) in [
            (
                "well",
                ["Coordinator: t42", "Focus", "3 running", "Build limit: 8"],
            ),
            (
                "none",
                [
                    "No coordinator",
                    "Start coordinator",
                    "3 running",
                    "Build limit: 8",
                ],
            ),
            (
                "attention",
                [
                    "Herdr offline",
                    "3 stalled",
                    "Running: unknown · Approved work waits for Herdr",
                    "Set build limit",
                ],
            ),
        ] {
            let mut s = fixture(width, state);
            if state == "attention" {
                let chip = s.bounds("3 stalled");
                s.app.update(|cx| {
                    let text = &cx.global::<crate::input_tests::TextTargets>().0["stalled label"];
                    assert_eq!(text.text(), "3 stalled");
                    let bounds = text.bounds();
                    assert!(bounds.left() >= chip.left() && bounds.right() <= chip.right());
                    assert!(bounds.top() >= chip.top() && bounds.bottom() <= chip.bottom());
                });
            }
            if width == 240 {
                let panel = s.bounds("footer panel");
                let second = if state == "none" { "Start" } else { labels[1] };
                let mut left = panel.left();
                for label in [
                    "coordinator status",
                    second,
                    "running status",
                    "build indicator",
                ] {
                    let cell = s.bounds(label);
                    assert!(
                        cell.left() >= left
                            && cell.right() <= panel.right()
                            && cell.top() >= panel.top()
                            && cell.bottom() <= panel.bottom()
                            && cell.size.width >= gpui::px(13.),
                        "{state} {label} {cell:?}"
                    );
                    left = cell.right();
                }
                continue;
            }
            let frame = docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap();
            if let Some(output) = env::var_os("DIRECT_SHOTS").map(PathBuf::from) {
                let folder = output.join(format!("footer-{width}-{state}"));
                fs::create_dir_all(&folder).unwrap();
                frame.save(folder.join("frame.png")).unwrap();
            }
            let panel = s.bounds("footer panel");
            let mut left = panel.left();
            let colors = if state == "attention" {
                [t.colors[0], t.colors[2], t.muted, t.colors[0]]
            } else {
                [t.foreground; 4]
            };
            for (label, color) in labels.into_iter().zip(colors) {
                let cell = s.bounds(label);
                assert!(
                    cell.left() >= left
                        && cell.right() <= panel.right()
                        && cell.top() >= panel.top()
                        && cell.bottom() <= panel.bottom(),
                    "{label} {cell:?}"
                );
                left = cell.right();
                assert_ink(&frame, cell, color);
            }
            assert_eq!(s.visible("3 stalled"), state == "attention");
        }
    }
}

fn assert_ink(frame: &image::RgbaImage, cell: gpui::Bounds<gpui::Pixels>, color: u32) {
    let [_, red, green, blue] = color.to_be_bytes();
    let columns = u32::from(cell.left())..u32::from(cell.right());
    let mut rows = u32::from(cell.top())..u32::from(cell.bottom());
    assert!(
        rows.any(|y| columns
            .clone()
            .any(|x| frame.get_pixel_checked(x, y).is_some_and(|pixel| pixel
                .0
                .into_iter()
                .zip([red, green, blue])
                .all(|(a, b)| a.abs_diff(b) < 12)))),
        "{cell:?} {color:x}"
    );
}

#[test]
fn footer_ended_and_full() {
    if !crate::input_tests::wake::isolated_case(
        "footer_ended_and_full",
        "input_tests::kit::footer::footer_ended_and_full",
    ) {
        return;
    }
    let mut s = fixture(658, "none");
    writeln!(
        fs::File::create_new(env::temp_dir().join("ended")).unwrap(),
        "{}",
        s.dir.path().join("alpha").display()
    )
    .unwrap();
    writeln!(
        fs::File::create_new(env::temp_dir().join("ended-ms")).unwrap(),
        "{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    )
    .unwrap();
    let snapshot = docket_core::herdr::window_snapshot();
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().unwrap();
        model.limits.global = Some(3);
        model.routes = model.routing.links(&snapshot);
    });
    s.draw();
    let theme = crate::theme::Theme::default();
    let frame = docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap();
    for (label, color) in [
        ("Resume coordinator", theme.foreground),
        (
            "3 running · Approved work waits: limit reached",
            theme.muted,
        ),
        ("Build limit: 3", theme.foreground),
    ] {
        assert_ink(&frame, s.bounds(label), color);
    }
    s.hit("Project picker");
    s.hit("All projects");
    let frame = docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap();
    assert_ink(
        &frame,
        s.bounds("Global coordinator: Herdr offline"),
        theme.colors[0],
    );
}

#[test]
fn footer_tab_order() {
    if !crate::input_tests::wake::isolated_case(
        "footer_tab_order",
        "input_tests::kit::footer::footer_tab_order",
    ) {
        return;
    }
    let mut s = fixture(658, "well");
    let path = s.dir.path().join("limits.toml");
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().config_path = path;
    });
    s.app
        .update_window(s.handle.into(), |_, w, cx| w.focus_prev(cx))
        .unwrap();
    // From Build limit, walk back through Focus and Projects to the selected tab.
    for _ in 0..3 {
        super::key(&mut s, "shift-tab");
    }
    let project = s
        .app
        .update(|cx| s.shell.read(cx).picker.project_focus.clone().unwrap());
    assert!(
        s.app
            .update_window(s.handle.into(), |_, w, _| project.is_focused(w))
            .unwrap()
    );
    for _ in 0..3 {
        super::key(&mut s, "tab");
    }
    super::key(&mut s, "enter");
    assert!(s.visible("Global-+"));
    for label in [
        "Build limit: 7",
        "Build limit: 8",
        "Set build limit",
        "3 running · repo 3/1",
    ] {
        super::key(&mut s, "tab");
        super::key(&mut s, "space");
        s.bounds(label);
    }
    super::key(&mut s, "shift-tab");
    super::key(&mut s, "enter");
    s.bounds("Repo (docket): 0");
    super::key(&mut s, "tab");
    super::key(&mut s, "enter");
    s.bounds("Repo (docket): unset");
}
