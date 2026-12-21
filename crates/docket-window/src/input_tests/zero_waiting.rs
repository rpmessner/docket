use super::*;
use crate::theme::Theme;
use docket_platform::Appearance;
use std::path::Path;

fn seed_harbour_repo(repo_root: &Path) -> docket_core::Repository {
    use docket_core::Role;
    let tickets = repo_root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    let url = "git@github.com:demo/harbour.git";
    for args in [vec!["init", "-q"], vec!["remote", "add", "origin", url]] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo_root)
                .status()
                .unwrap()
                .success()
        );
    }
    let put = |path, text: &str| {
        fs::File::create_new(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    put(repo_root.join("docket.toml"), "prefix='harbour'\n");
    let epic = COMPLETE
        .replace("test-1", "harbour-1")
        .replace("Read me", "Evening timetable updates")
        .replace("type: task", "type: epic");
    put(tickets.join("harbour-1.md"), &epic);

    for (id, title, status, parent) in [
        (
            "harbour-1.1",
            "Refresh pier departures on reconnect",
            "in_progress",
            Some("harbour-1"),
        ),
        (
            "harbour-1.2",
            "Keep evening ferry departures on the board",
            "open",
            Some("harbour-1"),
        ),
        (
            "harbour-2.1",
            "Show platform changes in station alerts",
            "open",
            Some("harbour-1"),
        ),
        ("harbour-3", "Archive seasonal timetables", "deferred", None),
    ] {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("status: open", &format!("status: {status}"));
        if let Some(p) = parent {
            text = text.replace("parent: null", &format!("parent: {p}"));
        }
        put(tickets.join(format!("{id}.md")), &text);
    }

    let go = repo_root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    for id in ["harbour-1", "harbour-1.1", "harbour-1.2", "harbour-2.1"] {
        put(go.join(id), r#"{"by":"owner","at":"2026-12-15T12:00:00Z"}"#);
    }

    let mut repo = docket_core::Repository::load(repo_root).unwrap();
    repo.keep_backlog("harbour-3", Some(Role::Owner)).unwrap();
    repo
}

fn open_harbour_pulls(width: f32, appearance: Appearance) -> (Session, std::path::PathBuf) {
    let mut s = Session::sized(width, 780.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let repo_root = s.dir.path().join("harbour");
    let repo = seed_harbour_repo(&repo_root);
    let mut model = Model::default();
    model.add_repo(repo);
    model.theme = Theme::default().resolve(Some(appearance)).pinned();

    s.shell.update(&mut s.app, |shell, cx| {
        shell.model = Some(model);
        cx.notify();
    });
    s.app.run_until_parked();
    s.draw();
    if width < 800. {
        s.hit("Decisions");
        s.draw();
    }
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.app.run_until_parked();
    (s, repo_root)
}

fn capture_frame(s: &mut Session, shot_name: Option<&str>) -> image::RgbaImage {
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    if let (Some(name), Some(dir)) = (shot_name, std::env::var_os("DOCKET_ZERO_WAITING_SHOTS")) {
        let dir = std::path::PathBuf::from(dir);
        fs::create_dir_all(&dir).unwrap();
        docket_platform::save_capture(&dir.join(format!("{name}.png")), &bytes).unwrap();
    }
    image::load_from_memory(&bytes).unwrap().into_rgba8()
}

fn font_size(s: &mut Session, label: &str) -> gpui::Pixels {
    s.app.update(|cx| cx.global::<Targets>().1[label])
}

fn check_waiting_header(
    s: &mut Session,
    frame: &image::RgbaImage,
    count: usize,
    detail: &str,
    right_neighbor: Option<&str>,
    tag: &str,
) -> Vec<String> {
    let mut failures = Vec::new();
    let theme = s.window_theme();
    if !s.visible("pulls waiting header")
        || !s.visible("pulls waiting separator")
        || !s.visible(detail)
    {
        failures.push(format!("{tag}: missing waiting header targets"));
        return failures;
    }

    let sep = s.bounds("pulls waiting separator");
    let detail_bounds = s.bounds(detail);
    if let Some(right) = right_neighbor {
        let right_bounds = s.bounds(right);
        if detail_bounds.right() >= right_bounds.left() {
            failures.push(format!(
                "{tag}: detail {detail_bounds:?} overlaps {right} {right_bounds:?}"
            ));
        }
    }

    if count > 0 {
        let label = format!("{count} waiting");
        if !s.visible(&label) {
            failures.push(format!("{tag}: missing '{label}' pill"));
            return failures;
        }
        if s.visible("Nothing waiting") {
            failures.push(format!(
                "{tag}: unexpected 'Nothing waiting' at count {count}"
            ));
        }
        let pill = s.bounds(&label);
        if !(pill.right() < sep.left() && sep.right() < detail_bounds.left()) {
            failures.push(format!(
                "{tag}: bad header order pill={pill:?} sep={sep:?} detail={detail_bounds:?}"
            ));
        }
        s.assert_frame_ink(&label, frame, theme.wash(theme.needs_you, 15));
        s.assert_frame_ink(&label, frame, theme.needs_you);
        s.assert_frame_ink(detail, frame, theme.muted);
        s.assert_frame_no_ink(detail, frame, theme.needs_you);
    } else {
        if !s.visible("Nothing waiting") {
            failures.push(format!("{tag}: missing 'Nothing waiting' text"));
            return failures;
        }
        if s.visible("0 waiting") {
            failures.push(format!("{tag}: unexpected '0 waiting' text"));
        }
        let nothing = s.bounds("Nothing waiting");
        if !(nothing.right() < sep.left() && sep.right() < detail_bounds.left()) {
            failures.push(format!(
                "{tag}: bad header order nothing={nothing:?} sep={sep:?} detail={detail_bounds:?}"
            ));
        }
        if font_size(s, "Nothing waiting") != font_size(s, detail) {
            failures.push(format!(
                "{tag}: mismatched font sizes nothing={:?} detail={:?}",
                font_size(s, "Nothing waiting"),
                font_size(s, detail)
            ));
        }
        s.assert_frame_ink("Nothing waiting", frame, theme.muted);
        s.assert_frame_ink(detail, frame, theme.muted);
        s.assert_frame_no_ink("pulls waiting header", frame, theme.needs_you);
        s.assert_frame_no_ink(
            "pulls waiting header",
            frame,
            theme.wash(theme.needs_you, 15),
        );
    }
    failures
}

#[test]
fn single_repo_pull_waiting_header_uses_muted_zero_and_pill_above_zero() {
    let cases = [
        (1198., Appearance::Dark, false, Some("1198-dark")),
        (1198., Appearance::Light, false, Some("1198-light")),
        (658., Appearance::Dark, false, Some("658-dark")),
        (658., Appearance::Light, false, Some("658-light")),
        (1198., Appearance::Dark, true, Some("1198-dark-one-waiting")),
        (1198., Appearance::Light, true, None),
        (658., Appearance::Dark, true, None),
        (658., Appearance::Light, true, None),
        (860., Appearance::Dark, false, None),
        (860., Appearance::Dark, true, None),
    ];

    let mut failures = Vec::new();
    for (width, appearance, one_waiting, shot_name) in cases {
        let (mut s, repo_root) = open_harbour_pulls(width, appearance);
        s.shell.update(&mut s.app, |shell, cx| {
            let now = cx.background_executor().now();
            crate::pulls::tests::seed_harbour_pulls(&mut shell.pulls, &repo_root, now, one_waiting);
            cx.notify();
        });
        s.draw();

        let expected = usize::from(one_waiting);
        s.shell.update(&mut s.app, |shell, _| {
            assert!(shell.pulls.checked(&repo_root));
            assert_eq!(shell.pull_count(shell.repo), Some(expected));
        });

        let frame = capture_frame(&mut s, shot_name);
        let tag = format!("{width}-{appearance:?}-waiting={expected}");
        failures.extend(check_waiting_header(
            &mut s,
            &frame,
            expected,
            "read 12s ago",
            Some("Refresh"),
            &tag,
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn single_repo_empty_and_stale_pull_headers() {
    let (mut s, repo_root) = open_harbour_pulls(1198., Appearance::Dark);
    s.shell.update(&mut s.app, |shell, cx| {
        let now = cx.background_executor().now();
        crate::pulls::tests::seed_empty_pulls(&mut shell.pulls, &repo_root, now);
        cx.notify();
    });
    s.draw();
    let frame = capture_frame(&mut s, None);
    let failures = check_waiting_header(
        &mut s,
        &frame,
        0,
        "read 12s ago",
        Some("Refresh"),
        "empty-1198-dark",
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    s.shell.update(&mut s.app, |shell, cx| {
        let now = cx.background_executor().now();
        crate::pulls::tests::seed_stale_pulls(&mut shell.pulls, &repo_root, now, "offline");
        cx.notify();
    });
    s.draw();
    assert!(!s.visible("pulls waiting header"));
    assert!(!s.visible("Nothing waiting"));
}

#[test]
fn all_projects_pull_waiting_header_uses_muted_zero_and_pill_above_zero() {
    let mut failures = Vec::new();
    for appearance in [Appearance::Dark, Appearance::Light] {
        for (alpha_waiting, beta_waiting) in [(false, false), (true, false), (true, true)] {
            let mut s = Session::sized(1198., 780.);
            s.app
                .simulate_window_scale_factor_change(s.handle.into(), 1.);
            let alpha = s.dir.path().join("alpha");
            let beta = s.dir.path().join("beta");
            s.shell.update(&mut s.app, |shell, cx| {
                shell.model.as_mut().unwrap().theme =
                    Theme::default().resolve(Some(appearance)).pinned();
                cx.notify();
            });
            s.draw();
            s.hit("Project picker");
            s.hit("All projects");
            s.draw();
            s.reveal("Pull requests", "›");
            s.hit("Pull requests");
            s.app.run_until_parked();

            s.shell.update(&mut s.app, |shell, cx| {
                let now = cx.background_executor().now();
                crate::pulls::tests::seed_repo_pull(
                    &mut shell.pulls,
                    &alpha,
                    "alpha",
                    now,
                    alpha_waiting,
                );
                crate::pulls::tests::seed_repo_pull(
                    &mut shell.pulls,
                    &beta,
                    "beta",
                    now,
                    beta_waiting,
                );
                cx.notify();
            });
            s.draw();

            let count = usize::from(alpha_waiting).saturating_add(usize::from(beta_waiting));
            let frame = capture_frame(&mut s, None);
            let tag = format!("all-projects-{appearance:?}-waiting={count}");
            failures.extend(check_waiting_header(
                &mut s,
                &frame,
                count,
                "Oldest first",
                None,
                &tag,
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
