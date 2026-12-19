use super::*;

mod advisory;
pub(super) mod screenshots;
pub(super) mod timeline;
use crate::pulls::tests::{SAMPLE, stub};

fn capture(s: &mut Session, width: u32, view: &str) {
    let Some(dir) = std::env::var_os("DOCKET_PANE_SHOTS") else {
        return;
    };
    s.save_offscreen_fixture(dir, &format!("{width}-{view}"));
}

#[test]
fn decision_places_survive_reload_and_hidden_panes() {
    if !wake::isolated_case(
        "pane_pulls",
        "input_tests::pane_pulls::decision_places_survive_reload_and_hidden_panes",
    ) {
        return;
    }
    let bin = std::env::temp_dir();
    fs::File::create_new(bin.join("global")).expect("record global coverage");
    // A resting agent receives just the safe pointer. Working agents get the approval verb.
    fs::File::create_new(bin.join("resting")).expect("resting global");
    for width in [520_u16, 658, 1198] {
        if width == 658 {
            fs::remove_file(bin.join("resting")).unwrap();
        }
        let mut s = Session::sized(f32::from(width), 480.);
        let (store, id) = s.ask(None);
        let config = s.dir.path().join("config.toml");
        writeln!(
            fs::File::create_new(&config).expect("config"),
            "repos = [{:?}]",
            s.dir.path().join("alpha")
        )
        .expect("fixture");
        let sample = SAMPLE.replace(
            r#""body":"""#,
            &format!(
                r#""body":"{}""#,
                "Check the index after a restart.\\n\\n".repeat(24)
            ),
        );
        stub(s.dir.path(), &format!("printf '%s' '{sample}'"));
        s.hit("question badge");
        s.shell.update(&mut s.app, |shell, _| {
            shell.scroll.questions.set_offset(point(px(0.), px(-30.)));
        });
        s.draw();
        let questions = s.state().scroll.questions;
        assert!(questions[1] < 0.);
        s.reveal("Pull requests", "›");
        s.hit("Pull requests");
        s.draw();
        capture(&mut s, width.into(), "list");
        s.hit("pull title slot");
        assert_eq!(s.state().decisions, "PullReading");
        capture(&mut s, width.into(), "card");
        s.shell.update(&mut s.app, |shell, _| {
            shell.scroll.pull_card.set_offset(point(px(0.), px(-60.)));
        });
        s.draw();
        s.reveal("Questions", "‹");
        s.hit("Questions");
        assert_eq!(s.state().question.as_ref(), Some(&id));
        assert_eq!(s.state().scroll.questions, questions);
        s.hit(if width < 860 {
            "Tickets"
        } else {
            "Hide decisions"
        });
        s.hit("List");
        s.shell.update(&mut s.app, |shell, cx| {
            assert!(shell.install(Model::read(&config), std::time::Instant::now(), cx));
        });
        s.draw();
        s.hit(if width < 860 {
            "Decisions"
        } else {
            "Show decisions"
        });
        assert_eq!(s.state().question, Some(id));
        assert_eq!(s.state().scroll.questions, questions);
        s.reveal("Pull requests", "›");
        s.hit("Pull requests");
        assert_eq!(s.state().tickets, "List");
        assert_eq!(s.state().decisions, "PullReading");
        s.shell.update(&mut s.app, |shell, _| {
            assert_eq!(shell.scroll.pull_card.offset().y, px(-60.));
        });
        s.hit("Close");
        s.shell.update(&mut s.app, |shell, _| {
            shell.scroll.pulls.scroll_to_bottom();
        });
        s.draw();
        s.hit("Approve");
        s.draw();
        assert_approved(&store, ALPHA_PULL, HEAD);
        assert!(!s.visible("Approve"));
        capture(&mut s, width.into(), "receipt");
    }
    assert_covered_approvals(
        &fs::read_to_string(bin.join("messages")).expect("recorded approvals"),
    );
}

fn assert_covered_approvals(recorded: &str) {
    assert_eq!(recorded.lines().count(), 3, "{recorded}");
    assert_eq!(
        recorded
            .matches("[docket pull] Approved. Verify: docket pull show https://github.com/demo/alpha/pull/7 --json This repo has no coordinator.")
            .count(),
        3,
        "{recorded}"
    );
}

fn mixed_timeline(window: f32) -> Session {
    use jiff::ToSpan;
    use std::fmt::Write as _;
    let mut s = Session::sized(window, 720.);
    let root = s.dir.path().join("alpha");
    let today: jiff::civil::Date = docket_core::status::today().parse().expect("today");
    for (id, days, title) in [
        (
            "test-1",
            0_i32,
            "Keep the weather station connected when the network changes",
        ),
        ("test-1.1", 1, "Update the weather station instructions"),
        ("test-2", 10, "Record overnight temperatures"),
        ("test-3", 40, "Add a rainfall chart to the monthly report"),
    ] {
        let mut text = include_str!("../../../docket-core/tests/fixtures/canonical.ticket")
            .replace("test-1", id)
            .replace("Read me", title)
            .replace(
                "2026-12-12",
                &today.checked_sub(days.days()).expect("date").to_string(),
            );
        if days == 40 {
            writeln!(
                text,
                "\n## Notes\n- {} owner: still wanted",
                today.checked_sub(12.days()).expect("note date")
            )
            .expect("note");
        }
        fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(root.join(format!("tickets/{id}.md")))
            .expect("ticket")
            .write_all(text.as_bytes())
            .expect("write");
    }
    s.shell.update(&mut s.app, |shell, _| {
        let mut model = Model::default();
        model.add_repo(docket_core::Repository::load(&root).expect("load"));
        shell.model = Some(model);
    });
    s.draw();
    s.hit("Timeline");
    s.shell.update(&mut s.app, |shell, _| {
        shell.selected = Some("test-1".into());
    });
    s.draw();
    s
}

#[test]
fn timeline_one_day_at_midpoint() {
    let mut s = mixed_timeline(830.);
    let position = s.bounds("timeline scale").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    // Zoom 40 → 20 → 10 → 5 → 2 days.
    for _ in 0..4 {
        s.dispatch(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(12.))),
            ..Default::default()
        }));
        s.draw();
    }
    capture(&mut s, 830, "two-days");
    assert!(!s.visible("test-3 created"));
    s.bounds("Idle");
    let marker = s.bounds("test-1.1 created").center();
    assert_eq!(marker.x, position.x);
    assert!(s.bounds("test-1.1 track").contains(&marker));
}

#[test]
fn timeline_rows() {
    // Single panels lose 14px; at the 1198px split the frame uses 12px.
    for (width, window, inner) in [(658, 658., 644), (830, 830., 816), (1198, 1843., 1186)] {
        let mut s = mixed_timeline(window);
        assert_eq!(s.app.update(|cx| s.shell.read(cx).ticket_width()), inner);
        s.assert_ink("Idle", |t| t.needs_you);
        capture(&mut s, width, "timeline");
        for key in [
            "Created",
            "Last note",
            "Idle",
            "Last commit",
            "Status since",
        ] {
            s.bounds(key);
        }
        let row = s.bounds("test-1");
        // Row actions reserve their width at rest, so the title ends before them.
        assert!(s.bounds("test-1 title").right() <= s.bounds("test-1 Still wanted").left());
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: row.center(),
            ..Default::default()
        }));
        s.draw();
        let buttons = s.bounds("test-1 Close as stale");
        let scale = s.bounds("timeline scale");
        assert!(buttons.right() <= scale.right());
        assert!(s.bounds("test-1 title").right() < s.bounds("test-1 Still wanted").left());
        assert!(buttons.bottom() < s.bounds("test-1 track").top());
        assert_eq!(s.bounds("test-1"), row);
        for id in ["test-1", "test-1.1", "test-2", "test-3"] {
            let track = s.bounds(&format!("{id} track"));
            let marker = s.bounds(&format!("{id} created")).center();
            assert_eq!(track.left(), scale.left());
            assert_eq!(track.right(), scale.right());
            assert_eq!(marker.y, track.center().y);
            assert!((track.left()..=track.right()).contains(&marker.x));
        }
        assert_eq!(s.bounds("test-1 created").right(), scale.right());
        assert_eq!(s.bounds("test-3 created").left(), scale.left());
    }
}

#[test]
fn timeline_scroll_returns_after_changing_ticket_tabs() {
    let mut s = Session::sized(1198., 480.);
    let root = s.dir.path().join("alpha");
    let template = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
    for i in 2..=24 {
        let id = format!("test-{i}");
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .expect("ticket")
            .write_all(template.replace("test-1", &id).as_bytes())
            .expect("write");
    }
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        model.add_repo(docket_core::Repository::load(&root).expect("repo"));
        assert!(shell.install(model, std::time::Instant::now(), cx));
    });
    s.hit("Timeline");
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.timeline.set_offset(point(px(0.), px(-90.)));
    });
    s.draw();
    let before = s.state().scroll.timeline;
    assert!(before[1] < 0.);
    s.hit("Board");
    s.hit("Timeline");
    capture(&mut s, 1198, "timeline-return");
    assert_eq!(s.state().scroll.timeline, before);
}

#[test]
fn selected_epic_survives_reload_while_another_tab_is_visible() {
    let mut s = Session::sized(1198., 520.);
    let root = s.dir.path().join("alpha");
    for (id, source) in [("test-2", "test-1"), ("test-2.1", "test-1.1")] {
        docket_core::Repository::write(&root, |repo| {
            let mut ticket = repo.get(source).expect("template").clone();
            ticket.id = id.into();
            ticket.parent = ticket.parent.map(|_| "test-2".into());
            Ok(ticket)
        })
        .expect("fixture");
    }
    let reload = |s: &mut Session| {
        s.shell.update(&mut s.app, |shell, cx| {
            let mut model = Model::default();
            model.add_repo(docket_core::Repository::load(&root).expect("repo"));
            assert!(shell.install(model, std::time::Instant::now(), cx));
        });
        s.draw();
    };
    reload(&mut s);
    s.graph();
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
    s.hit("Epic map");
    s.hit("tile-test-2");
    let selected = s.state().epic;
    assert_eq!(selected.as_deref(), Some("test-2"));
    s.hit("List");
    reload(&mut s);
    s.graph();
    assert_eq!(s.state().epic, selected);
}

#[test]
fn graph_camera_returns_after_changing_ticket_tabs() {
    let mut s = Session::sized(1198., 520.);
    s.graph();
    let initial = s.state().zoom;
    s.shell.update(&mut s.app, |shell, _| {
        shell.graph.controls = docket_platform::graph_input::Controls::Trackpad;
    });
    s.wheel(210.);
    s.draw();
    let before = s.state();
    assert_ne!(before.zoom, initial);
    s.hit("List");
    s.graph();
    capture(&mut s, 1198, "graph-return");
    let after = s.state();
    assert_eq!(
        (after.epic, after.zoom, after.pan),
        (before.epic, before.zoom, before.pan)
    );
}
