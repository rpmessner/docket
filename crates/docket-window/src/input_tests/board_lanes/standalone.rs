use super::{DATA, Session, sample_seeded};
use std::{fs, io::Write, path::Path};

const WORK: [(&str, &str); 7] = [
    (
        "docket-21m",
        "Keep remote projects in the same layout as Local",
    ),
    ("docket-tn7", "Start a chat from a ticket or question"),
    ("docket-c4k", "Choose who can reopen a closed review"),
    (
        "docket-r3v",
        "Restore the last filter after switching projects",
    ),
    ("docket-7sn", "Show file names in the attachment preview"),
    ("docket-b95", "Copy a link to a saved search"),
    ("docket-98h", "Keep drafts when the connection drops"),
];

fn seed(dir: &Path, count: usize) {
    let write = |id: &str, title: &str, done: bool| {
        let mut ticket = include_str!("../../../../docket-core/tests/fixtures/complete.ticket")
            .replace("test-1", id)
            .replace("Read me", title);
        if done {
            ticket = ticket
                .replace("status: open", "status: closed")
                .replace("closed: null", "closed: 2026-12-15")
                .replace("close_reason: null", "close_reason: Verified");
        } else if id == "docket-c4k" {
            ticket = ticket.replace("blocked_by: []", "blocked_by: [docket-z9r]");
        } else if !matches!(id, "docket-tn7" | "docket-7sn" | "docket-z9r") {
            ticket = ticket.replace("status: open", "status: in_progress");
        }
        fs::File::create_new(dir.join(format!("{id}.md")))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
    };
    for &(id, title) in WORK.iter().take(count) {
        write(id, title, false);
    }
    write("docket-z9r", "Save preferred date format", false);
    for i in 100..142 {
        write(&format!("docket-{i}"), "Archive old reports", true);
    }
}

fn fixture(width: f32, count: usize, far: bool) -> Session {
    let mut s = sample_seeded(
        width,
        false,
        &DATA[1..5],
        800.,
        |_, text| text,
        |dir| seed(dir, count),
    );
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    s.shell.update(&mut s.app, |shell, _| {
        let repo = shell.repo().unwrap();
        let root = repo.root.clone();
        let live: Vec<_> = repo
            .list(Some("in_progress"), None)
            .iter()
            .map(|t| t.id.clone())
            .collect();
        if far {
            let repo = docket_core::Repository::load(&root).unwrap();
            shell.machines.restart_answers(s.dir.path());
            shell.machines.studio(&repo, &live, "board");
        }
        shell.live = Some(live.into_iter().collect());
        let mut reviews = vec!["docket-tn7"];
        if count == 7 {
            reviews.push("docket-7sn");
            let mut step = crate::input_tests::machines::example_step();
            step.ticket = Some("docket-c4k".into());
            shell
                .model
                .as_mut()
                .unwrap()
                .steps
                .insert(root.clone(), vec![step]);
        }
        crate::pulls::tests::seed_reviews(&mut shell.pulls, &root, &reviews);
    });
    s.draw();
    s.bounds("tile-@none");
    s
}

#[test]
fn standalone_ticket_ids_use_the_monospace_ticket_style() {
    use crate::{input_tests::PaintedTextStyles, theme};
    use gpui::{px, rgb};

    for width in [658., 1198.] {
        let mut s = fixture(width, 2, false);
        let accent = s.shell.update(&mut s.app, |shell, _| {
            let model = shell.model.as_mut().unwrap();
            model.theme = theme::Theme::default().pinned();
            model.theme.accent
        });
        s.draw();
        for id in ["docket-21m", "docket-tn7"] {
            s.app.update(|cx| {
                let (style, rem) = &cx.global::<PaintedTextStyles>().0[id];
                assert_eq!(style.font_family.as_ref(), theme::mono(cx), "{width} {id}");
                assert_eq!(style.font_size.to_pixels(*rem), px(12.), "{width} {id}");
                assert_eq!(style.line_height_in_pixels(*rem), px(14.), "{width} {id}");
                assert_eq!(style.color, rgb(accent).into(), "{width} {id}");
            });
            assert_eq!(
                s.bounds(&format!("standalone-{id}")).size.height,
                px(40.),
                "{width} {id}"
            );
        }
    }
}

#[test]
fn standalone_actions() {
    let mut s = fixture(658., 2, false);
    assert!(!s.visible("standalone-all"));
    s.hit("standalone-docket-tn7");
    assert_eq!(s.state().selection.as_deref(), Some("docket-tn7"));

    let mut s = fixture(658., 7, false);
    assert!(s.bounds("standalone-docket-c4k").bottom() <= s.bounds("standalone-docket-21m").top());
    assert!(!s.visible("standalone-docket-tn7"));
    s.hit("standalone-all");
    s.shell.update(&mut s.app, |shell, _| {
        assert!(shell.screen.list());
        assert!(shell.list_contains("docket-tn7"));
        assert!(!shell.list_contains("docket-100"));
        assert!(!shell.list_contains("docket-q4a.19"));
    });

    let mut s = fixture(1198., 2, true);
    s.hit("Work approvals");
    s.hit("standalone-docket-21m");
    assert_eq!(s.state().machine, "studio_mac");
    assert!(s.visible("Back to board"));

    let mut s = fixture(1198., 7, true);
    s.hit("Work approvals");
    s.hit("standalone-all");
    assert!(s.visible("Search tickets"));
    assert!(s.visible("Open project-a docket-21m"));
}

#[test]
fn capture_standalone() {
    let out = std::env::var_os("Q2I_OUT");
    for (scenario, count) in [("two", 2), ("seven", 7), ("far", 2)] {
        for width in [658., 1198.] {
            if scenario == "far" && width < 800. {
                continue;
            }
            let mut s = fixture(width, count, scenario == "far");
            let expected: &[&str] = match scenario {
                "seven" => &["docket-c4k", "docket-21m", "docket-98h", "all"],
                "far" => &["docket-21m"], // Studio's PR is unrelated to the local fixture.
                _ => &["docket-21m", "docket-tn7"],
            };
            let summary = s.bounds("tile-@none");
            let mut bottom = summary.bottom();
            for id in expected {
                let row = s.bounds(&format!("standalone-{id}"));
                // The summary's hit target sits inside its one-pixel border.
                assert_eq!(row.left() + gpui::px(1.), summary.left());
                assert_eq!(row.right(), summary.right() + gpui::px(1.));
                assert!(bottom < row.top());
                bottom = row.bottom();
            }
            assert!(bottom <= gpui::px(744.));
            assert_eq!(s.visible("standalone-all"), count == 7);
            assert!(!s.visible("standalone-docket-z9r"));
            assert!(!s.visible("standalone-docket-100"));
            let bytes = s.shell.update(&mut s.app, |shell, cx| {
                shell.scale = 1.;
                shell.graph.capture_motion = Some(cx.reduce_motion());
                let (reply, bytes) = shell.request(docket_wire::Request::Shot);
                shell.graph.capture_motion = None;
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            if let Some(dir) = &out {
                docket_platform::save_capture(
                    &Path::new(dir).join(format!("{scenario}-{width}.png")),
                    &bytes,
                )
                .unwrap();
            }
        }
    }
}
