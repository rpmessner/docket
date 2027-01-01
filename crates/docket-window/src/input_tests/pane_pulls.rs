use super::*;

mod advisory;
pub(super) mod screenshots;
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
        let mut s = Session::sized(f32::from(width), 480.).on_list();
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
        s.open_fixture_question();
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

#[test]
fn selected_epic_survives_reload_while_another_tab_is_visible() {
    let mut s = Session::sized(1198., 520.);
    let root = s.dir.path().join("alpha");
    for (id, source) in [("test-2", "test-1"), ("test-2.1", "test-1.1")] {
        docket_core::Repository::write(&root, |repo| {
            let mut ticket = repo.get(source).expect("template").clone();
            ticket.id = id.into();
            if id == "test-2" {
                ticket.title = "Second epic".into();
            }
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
    assert_eq!(s.state().epic, None);
    s.hit("Epic filter");
    s.hit("Second epic");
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
    s.wheel_graph_at(210);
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

pub(super) fn check_ellipsis(s: &mut Session, title: gpui::Bounds<gpui::Pixels>) {
    let theme = s.window_theme();
    check_dots(s, title, theme.foreground, theme.background);
}

pub(super) fn check_dots(
    s: &mut Session,
    title: gpui::Bounds<gpui::Pixels>,
    foreground: u32,
    background: u32,
) {
    let png = s.shell.update(&mut s.app, |shell, _| {
        shell.scale = 1.;
        shell.shot().unwrap()
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    // Count the solid part of each dot (over two-thirds ink coverage).
    // The antialiased fringe can bridge dots; light mode reverses contrast.
    let paper = background.to_be_bytes()[1];
    let text = foreground.to_be_bytes()[1];
    let mut dots = 0_u8;
    let mut inside = false;
    for x in (u32::from(title.left())..u32::from(title.right())).rev() {
        let ink = (u32::from(title.top())..u32::from(title.bottom()))
            .filter(|&y| {
                let value = frame.get_pixel(x, y).0[0];
                value.abs_diff(text).saturating_mul(2) < value.abs_diff(paper)
            })
            .count();
        if ink > 4 {
            break;
        }
        if ink > 0 && !inside {
            dots = dots.saturating_add(1);
        }
        inside = ink > 0;
        if dots == 3 {
            return;
        }
    }
    panic!("no ellipsis inside {title:?}");
}
