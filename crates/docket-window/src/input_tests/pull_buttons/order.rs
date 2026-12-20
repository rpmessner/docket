use super::{Session, buttons, fixture, stub};

const MIXED: &[(u64, &str)] = &[
    (1, "approved"),
    (2, "conflict"),
    (3, "checking"),
    (4, "ready"),
    (5, "sent"),
    (6, "draft"),
    (7, "missing"),
    (8, "pending"),
    (9, "failed"),
    (10, "retry"),
    (11, "saving"),
    (12, "sending"),
];

fn seed(s: &mut Session, project: &str, rows: &[(u64, &str)]) {
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::numbered(
            &mut shell.pulls,
            &s.dir.path().join(project),
            rows,
            cx.background_executor().now(),
        );
    });
    s.draw();
}

fn order(s: &mut Session, expected: &[u64], all: bool) {
    let mut actual = expected.to_vec();
    actual.sort_by_key(|n| {
        let project = if all && n % 2 == 0 { "beta" } else { "alpha" };
        s.bounds(&format!("Pull {project} #{n}")).top()
    });
    assert_eq!(actual, expected);
}

#[test]
fn project_and_combined_order() {
    let expected = [4, 6, 8, 2, 7, 9, 10, 1, 3, 5, 11, 12];
    let mut s = fixture(658, 3900.);
    s.dispatch(gpui::PlatformInput::MouseMove(
        gpui::MouseMoveEvent::default(),
    ));
    seed(&mut s, "alpha", MIXED);
    order(&mut s, &expected, false);
    let (shell, dir) = Session::fixture_shell();
    stub(dir.path(), "echo '[]'");
    let mut s = Session::with_shell(shell, dir, 658., 3900.);
    s.hit("Project picker");
    s.hit("All projects");
    s.hit("Decisions");
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.dispatch(gpui::PlatformInput::MouseMove(
        gpui::MouseMoveEvent::default(),
    ));
    for (project, parity) in [("alpha", 1), ("beta", 0)] {
        let rows = MIXED
            .iter()
            .copied()
            .filter(|(n, _)| n % 2 == parity)
            .collect::<Vec<_>>();
        seed(&mut s, project, &rows);
    }
    order(&mut s, &expected, true);
}

#[test]
fn refresh_during_approve_keeps_the_target() {
    let mut s = fixture(658, 1100.);
    seed(&mut s, "alpha", &[(1, "checking"), (2, "ready")]);
    order(&mut s, &[2, 1], false);
    let point = s.bounds("Approve").center();
    s.press(point.x.into(), point.y.into());
    seed(&mut s, "alpha", &[(1, "ready"), (2, "ready")]);
    order(&mut s, &[2, 1], false);
    s.release(point.x.into(), point.y.into());
    s.shell.update(&mut s.app, |shell, _| {
        assert!(buttons::received(&shell.pulls, 2));
        assert!(!buttons::received(&shell.pulls, 1));
    });
}

#[test]
fn promotion_waits_for_pointer_exit() {
    let mut s = fixture(658, 1100.);
    seed(&mut s, "alpha", &[(1, "checking"), (2, "ready")]);
    let position = s.bounds("Approve").center();
    s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
        position,
        ..Default::default()
    }));
    seed(&mut s, "alpha", &[(1, "ready"), (2, "ready")]);
    order(&mut s, &[2, 1], false);
    s.dispatch(gpui::PlatformInput::MouseMove(
        gpui::MouseMoveEvent::default(),
    ));
    s.draw();
    order(&mut s, &[1, 2], false);
}

#[test]
fn keyboard_approves_first_visual_card_across_refresh() {
    use crate::input_tests::kit::key;
    let mut s = fixture(658, 1100.);
    seed(
        &mut s,
        "alpha",
        &[(1, "checking"), (2, "ready"), (3, "ready")],
    );
    for _ in 0..40 {
        key(&mut s, "tab");
        let inside = s
            .app
            .update_window(s.handle.into(), |_, w, cx| {
                buttons::focused(&s.shell.read(cx).pulls, w, cx)
            })
            .unwrap();
        if inside {
            break;
        }
    }
    // Refresh now starts the list's tab order. Pass the first card's disclosure.
    key(&mut s, "tab");
    key(&mut s, "tab");
    seed(&mut s, "alpha", &[(1, "ready"), (2, "ready"), (3, "ready")]);
    order(&mut s, &[2, 3, 1], false);
    key(&mut s, "enter");
    s.shell.update(&mut s.app, |shell, _| {
        assert!(buttons::received(&shell.pulls, 2));
    });
}

#[test]
fn capture_order() {
    let Some(side) = std::env::var_os("DOCKET_ORDER_SHOTS") else {
        return;
    };
    for width in [658, 1198] {
        let mut s = fixture(width, 1850.);
        seed(&mut s, "alpha", MIXED.get(..6).unwrap());
        let png = s.shell.update(&mut s.app, |shell, cx| {
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (_, png) = shell.request(docket_wire::Request::Shot);
            shell.graph.capture_motion = None;
            png
        });
        let path = std::path::PathBuf::from(&side).join(format!("order-{width}.png"));
        docket_platform::save_capture(&path, &png).unwrap();
    }
}
