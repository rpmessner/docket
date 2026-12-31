use super::*;
use docket_core::{
    column::Column,
    herdr::BuildShortcut,
    slots::reading::{Allocation, Usage},
};
use std::{collections::BTreeSet, env};

const ACTION: &str = "Open build in Herdr test-1.1";
const TIP: &str = "Tooltip Open build in Herdr";

#[test]
fn remote_build_keeps_its_saved_column_and_leaves_capacity_unchanged() {
    let mut s = in_progress_card(1198.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(BTreeSet::new());
        shell.builds = Some(Vec::new());
        shell.model.as_mut().unwrap().limits.global = Some(8);
        shell.allocation = Some(Allocation {
            total: 8,
            projects: ["alpha".to_owned()].into(),
            usage: Some(Usage {
                running: 0,
                granted: 1,
                waiting: 2,
                lent: 0,
            }),
        });
    });
    s.draw();
    s.bounds("Column In progress (1)");
    s.click_target("List");
    let counts = "0 running in all projects · 1 granted · 2 waiting";
    s.bounds(counts);
    s.click_target("Board");

    s.shell.update(&mut s.app, |shell, _| {
        shell.set_build_shortcuts(
            [("test-1.1".into(), BuildShortcut::Remote("studio".into()))].into(),
        );
    });
    s.draw();
    s.bounds("Column In progress (1)");
    let card = s.bounds("Board card test-1.1");
    assert!(card.contains(&s.bounds("Runs on studio").center()));
    assert!(!s.visible(ACTION));
    s.click_target("List");
    s.bounds(counts);
}

fn recording_build() -> tempfile::TempDir {
    use crate::pulls::tests::stub;
    let bin = tempfile::tempdir().unwrap();
    stub(
        bin.path(),
        r#"
case "$*" in
  'ls --json')
    test ! -f "$TMPDIR/offline" || exit 1
    echo '{"terminals":[{"address":"t7","state":"live"}]}' ;;
  'get t7 --json')
    if test -f "$TMPDIR/ended"; then
      echo '{"address":"t7","created_ms":456,"state":"finished"}'
    else
      echo '{"address":"t7","created_ms":456,"state":"live","labels":{"ticket":"test-1.1"}}'
    fi ;;
  *) printf '%s\n' "$*" >> "$TMPDIR/unexpected"; exit 1 ;;
esac"#,
    );
    fs::rename(bin.path().join("gh"), bin.path().join("hc")).unwrap();
    stub(bin.path(), r#"printf '%s\n' "$*" >> "$TMPDIR/focused""#);
    fs::rename(bin.path().join("gh"), bin.path().join("herdr-app")).unwrap();
    bin
}

fn in_progress_card(width: f32) -> Session {
    let mut s = Session::sized(width, 960.);
    let root = s.dir.path().join("alpha");
    let proposal = COMPLETE
        .replace("test-1", "test-1.2")
        .replace("parent: null", "parent: test-1");
    fs::File::create_new(root.join("tickets/test-1.2.md"))
        .unwrap()
        .write_all(proposal.as_bytes())
        .unwrap();
    // In the recording-Herdr cases migration already sees the running build.
    let column = saved_board::saved(&root, "test-1.1");
    if column == Column::Backlog {
        start_card(&root, "test-1.1");
    } else {
        assert_eq!(column, Column::InProgress);
    }
    let repo = docket_core::Repository::load(&root).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().repos[0] = repo.into();
    });
    s.draw();
    s
}

#[test]
fn build_shortcut_focuses_from_cards_and_reports_a_stale_press_without_launching() {
    if env::var_os("DOCKET_WAKE_TEST").is_none() {
        wake::run_isolated(
            "open_build",
            "input_tests::open_build::build_shortcut_focuses_from_cards_and_reports_a_stale_press_without_launching",
            &recording_build(),
        );
        return;
    }

    let bin = env::temp_dir();
    let mut s = in_progress_card(1198.);
    assert!(
        !s.visible(ACTION),
        "unknown presence should reserve no action"
    );
    let focused = bin.join("focused");
    let command = "do agent.focus --terminal t7\n";
    refresh(&mut s);
    assert!(s.visible(ACTION));
    s.hit(ACTION);
    assert_eq!(fs::read_to_string(&focused).unwrap(), command, "Board");
    assert_eq!(s.state().selection, None);
    s.graph();
    assert!(s.visible(ACTION));
    s.hit(ACTION);
    assert_eq!(
        fs::read_to_string(&focused).unwrap(),
        command.repeat(2),
        "Graph"
    );
    assert_eq!(s.state().selection, None);
    for _ in 0..5 {
        s.hit("Zoom out");
    }
    assert!(s.visible("node test-1.1 id"));
    assert!(!s.visible(ACTION));

    s.hit("Home");
    s.shell.update(&mut s.app, |shell, _| {
        shell.pane(crate::desk::Event::Focus).unwrap();
    });
    s.draw();
    assert!(s.visible(ACTION));
    fs::File::create(bin.join("ended")).unwrap();
    s.hit(ACTION);
    assert!(!s.visible(ACTION));
    let card = s.bounds("Board card test-1.1");
    assert!(card.contains(&s.bounds("This build ended.").center()));
    assert_eq!(fs::read_to_string(&focused).unwrap(), command.repeat(2));
    refresh(&mut s);
    s.wait(9_000);
    s.draw();
    assert!(!s.visible(ACTION));
    assert!(!s.visible("This build ended."));
    fs::File::create(bin.join("offline")).unwrap();
    refresh(&mut s);
    assert!(!s.visible(ACTION));
    assert!(!s.visible("This build ended."));
    assert!(
        !bin.join("unexpected").exists(),
        "shortcut must only read or focus"
    );
}

#[test]
fn build_shortcut_enter_focuses_herdr_once() {
    if env::var_os("DOCKET_WAKE_TEST").is_none() {
        wake::run_isolated(
            "open_build_enter",
            "input_tests::open_build::build_shortcut_enter_focuses_herdr_once",
            &recording_build(),
        );
        return;
    }

    let focused = env::temp_dir().join("focused");
    for pane in ["Board", "Graph"] {
        let mut s = in_progress_card(1198.);
        refresh(&mut s);
        if pane == "Graph" {
            s.graph();
        }
        tab_to_shortcut(&mut s, pane);
        assert!(!focused.exists(), "{pane}: focus must not activate");
        s.list_key("enter");
        s.dispatch(PlatformInput::KeyUp(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        }));
        assert_eq!(
            fs::read_to_string(&focused).expect("Enter should record a Herdr focus call"),
            "do agent.focus --terminal t7\n",
            "{pane}: one Enter"
        );
        assert_eq!(s.state().selection, None, "{pane}: no card activation");
        fs::remove_file(&focused).unwrap();
    }
}

#[test]
fn graph_tabs_through_the_toolbar() {
    if env::var_os("DOCKET_WAKE_TEST").is_none() {
        wake::run_isolated(
            "open_build_graph_order",
            "input_tests::open_build::graph_tabs_through_the_toolbar",
            &recording_build(),
        );
        return;
    }

    for width in [1198., 658.] {
        let mut s = in_progress_card(width);
        refresh(&mut s);
        s.graph();
        let zoom = focus_target(&mut s, "Zoom in");
        let before = s.state().zoom;
        kit::key(&mut s, "enter");
        assert!(
            s.state().zoom > before,
            "{width}: keyboard zoom from header"
        );
        assert_eq!(focused(&mut s), zoom);
        let fit = focus_target(&mut s, "Fit");
        focus_target(&mut s, "Zoom in");
        s.list_key("tab");
        assert_eq!(focused(&mut s), fit);
        kit::key(&mut s, "space");
        let toolbar = ["Epic map", "1 of 1"].map(|label| (label, focus_target(&mut s, label)));
        focus_target(&mut s, "Epic map");
        for (label, stop) in toolbar.into_iter().skip(1) {
            s.list_key("tab");
            assert_eq!(focused(&mut s), stop, "{width}: {label}");
            assert!(s.visible(ACTION), "{width}: open-build shortcut");
            assert!(!s.visible(TIP), "{width}: still in toolbar");
        }
        s.list_key("tab");
        s.list_key("enter");
        assert_eq!(
            s.clipboard().as_deref(),
            Some("test-1"),
            "{width}: Copy epic id"
        );
        s.list_key("tab");
        assert!(s.visible(TIP), "{width}: toolbar to shortcut");
        let shortcut = focused(&mut s);
        s.list_key("tab");
        assert_ne!(
            focused(&mut s),
            shortcut,
            "{width}: tab should leave the shortcut"
        );
        assert!(!s.visible(TIP));
        s.list_key("shift-tab");
        assert_eq!(focused(&mut s), shortcut, "{width}: back to shortcut");
    }
}

#[test]
fn build_shortcut_focus_tooltip_is_one_line() {
    if env::var_os("DOCKET_WAKE_TEST").is_none() {
        wake::run_isolated(
            "open_build_tooltip",
            "input_tests::open_build::build_shortcut_focus_tooltip_is_one_line",
            &recording_build(),
        );
        return;
    }

    for width in [1198., 658.] {
        for pane in ["Board", "Graph"] {
            let mut s = in_progress_card(width);
            refresh(&mut s);
            if pane == "Graph" {
                s.graph();
            }
            tab_to_shortcut(&mut s, pane);
            let tip = s.bounds(TIP);
            assert!(tip.size.height <= px(38.), "{pane}, {width}: {tip:?}");
        }
    }
}

fn tab_to_shortcut(s: &mut Session, pane: &str) {
    if pane == "Board" {
        focus_target(s, "Board card test-1.1");
        for _ in 0..24 {
            s.list_key("tab");
            let focused = s
                .app
                .update_window(s.handle.into(), |_, w, _| {
                    w.context_stack()
                        .iter()
                        .any(|context| context.contains("OpenBuild"))
                })
                .unwrap();
            if focused {
                assert!(
                    s.visible(TIP),
                    "focused Board shortcut must show its tooltip"
                );
                return;
            }
        }
    } else {
        focus_target(s, "Fit");
        for _ in 0..32 {
            s.list_key("tab");
            if s.visible(TIP) {
                return;
            }
        }
    }
    assert!(s.visible(TIP), "{pane}: keyboard must reach shortcut");
}

pub(super) fn focus_target(s: &mut Session, label: &str) -> gpui::FocusHandle {
    let button = s.bounds(label).center();
    s.press(button.x.into(), button.y.into());
    let outside = point(px(1.), px(1.));
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: outside,
        ..Default::default()
    }));
    s.draw();
    s.release(1., 1.);
    focused(s)
}

fn focused(s: &mut Session) -> gpui::FocusHandle {
    s.app
        .update_window(s.handle.into(), |_, w, cx| w.focused(cx).unwrap())
        .unwrap()
}

fn refresh(s: &mut Session) {
    let observed = crate::open_build::Observation::read(docket_core::herdr::snapshot(), &[]);
    s.shell.update(&mut s.app, |shell, _| {
        shell.set_build_observation(observed);
    });
    s.draw();
}
