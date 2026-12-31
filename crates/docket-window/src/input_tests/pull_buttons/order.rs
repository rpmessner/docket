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
    let expected = [3, 4, 6, 7, 8, 2, 9, 10, 1, 5, 11, 12];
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
    order(&mut s, &[2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 5, 1], true);
}

fn combined(width: u16) -> Session {
    combined_with(width, |_| {})
}

fn combined_with(width: u16, setup: impl FnOnce(&mut Session)) -> Session {
    let (shell, dir) = Session::fixture_shell();
    stub(dir.path(), "echo '[]'");
    let mut s = Session::with_shell(shell, dir, f32::from(width), 1280.);
    setup(&mut s);
    s.hit("Project picker");
    s.hit("All projects");
    if width == 658 {
        s.hit("Decisions");
    }
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.app.run_until_parked();
    s
}

#[test]
fn all_projects_shows_oldest_waiting_then_sent_back_by_repo() {
    for width in [1198, 658] {
        let mut s = combined(width);
        s.dispatch(gpui::PlatformInput::MouseMove(
            gpui::MouseMoveEvent::default(),
        ));
        seed(&mut s, "alpha", &[(4, "ready"), (5, "sent")]);
        seed(&mut s, "beta", &[(2, "conflict"), (1, "sent")]);
        let rows = [
            "Pull beta #2",
            "Pull alpha #4",
            "Pull alpha #5",
            "Pull beta #1",
        ];
        let tops = rows.map(|label| s.bounds(label).top());
        assert!(
            tops.windows(2).all(|pair| pair[0] < pair[1]),
            "queue at {width}: {tops:?}"
        );
        assert!(s.visible("2 waiting"));
        assert!(s.visible("Conflicts") && s.visible("Mergeable"));
        assert!(!s.visible("Ready"));
        assert!(s.visible("Send back for a fix"));
        assert!(s.visible("Approve"));
        assert!(s.visible("send-back receipt"));
        assert!(s.visible("Repo chip alpha") && s.visible("Repo chip beta"));
        assert!(s.bounds("Pull alpha #4").top() < s.bounds("Sent back in alpha").top());
        assert!(s.bounds("Sent back in alpha").top() < s.bounds("Pull alpha #5").top());
        assert!(s.bounds("Pull alpha #5").top() < s.bounds("Sent back in beta").top());
        assert!(s.bounds("Sent back in beta").top() < s.bounds("Pull beta #1").top());
    }
}

#[test]
fn all_projects_refresh_reads_each_repo_and_shows_the_oldest_read() {
    use std::time::Duration;
    let mut s = combined(658);
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::empty_read(&mut shell.pulls, &alpha, cx.background_executor().now());
    });
    s.app.advance_clock(Duration::from_secs(30));
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::empty_read(&mut shell.pulls, &beta, cx.background_executor().now());
    });
    s.draw();
    assert!(s.visible("read 30s ago"));
    assert!(!s.visible("read 0s ago"));
    assert!(s.visible("Nothing waiting") && !s.visible("0 waiting"));

    let sample = crate::pulls::tests::SAMPLE;
    let beta_sample = sample.replace("demo/alpha", "demo/beta");
    stub(
        s.dir.path(),
        &format!(
            "case \"$*\" in *--state*closed*) echo '[]';; *demo/beta*) echo '{beta_sample}';; *) echo '{sample}';; esac"
        ),
    );
    s.hit("Refresh");
    s.draw();
    assert!(s.visible("Pull alpha #7") && s.visible("Pull beta #7"));
    assert!(s.visible("2 waiting"));
    assert!(!s.visible("read 30s ago"));
}

#[test]
fn all_projects_opens_pictures_from_the_clicked_card() {
    let mut s = combined(658);
    let alpha_url = "https://github.com/user-attachments/assets/alpha";
    let beta_url = "https://github.com/user-attachments/assets/beta";
    let sample = crate::pulls::tests::SAMPLE;
    let with_body =
        |listing: &str, body: &str| listing.replace(r#""body":"""#, &format!(r#""body":"{body}""#));
    let alpha = with_body(
        sample,
        &format!(
            "![first]({alpha_url}) ![second](https://github.com/user-attachments/assets/second)"
        ),
    );
    let beta = with_body(
        &sample.replace("demo/alpha", "demo/beta").replace(
            "feat/test-1.1-index",
            &format!("feat/test-1.1-{}", "long-branch-".repeat(16)),
        ),
        &format!("![fixture]({beta_url})"),
    );
    let image = s.dir.path().join("picture.png");
    image::RgbImage::new(32, 24).save(&image).unwrap();
    stub(
        s.dir.path(),
        &format!(
            "if [ \"$1\" = api ]; then exec /bin/cat '{}'; fi\ncase \"$*\" in *--state*closed*) echo '[]';; *demo/beta*) echo '{beta}';; *) echo '{alpha}';; esac",
            image.display(),
        ),
    );
    s.hit("Refresh");
    s.draw();
    let button = s.bounds("View 1 picture").center();
    let card = s.bounds("Pull beta #7");
    let chip = s.bounds("Repo chip beta");
    assert!(card.contains(&button));
    assert!(card.contains(&chip.origin) && chip.right() < card.right());
    s.hit("View 1 picture");
    s.draw();
    assert_eq!(s.state().viewer.as_deref(), Some(beta_url));
    assert_eq!(s.state().decisions, "Pulls");
}

#[test]
fn all_projects_shows_each_cards_chat_state() {
    let mut s = combined_with(1198, |s| {
        s.hit("beta");
        s.shell.update(&mut s.app, |shell, _| {
            shell.chat_fixture("test-1.1", "reader-1198");
        });
        s.hit("alpha");
    });
    let alpha = crate::pulls::tests::SAMPLE;
    let beta = alpha.replace("demo/alpha", "demo/beta");
    stub(
        s.dir.path(),
        &format!(
            "case \"$*\" in *--state*closed*) echo '[]';; *demo/beta*) echo '{beta}';; *) echo '{alpha}';; esac",
        ),
    );
    s.hit("Refresh");
    s.draw();
    let open = s.bounds("Open chat").center();
    assert!(s.bounds("Pull beta #7").contains(&open));
    let start = s.bounds("Chat about this").center();
    assert!(s.bounds("Pull alpha #7").contains(&start));
}

#[test]
fn refresh_during_approve_keeps_the_target() {
    let mut s = fixture(658, 1100.);
    seed(&mut s, "alpha", &[(1, "unavailable"), (2, "ready")]);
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
    seed(&mut s, "alpha", &[(1, "unavailable"), (2, "ready")]);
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
        &[(1, "unavailable"), (2, "ready"), (3, "ready")],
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
