use super::*;
use docket_core::{
    herdr::BuildShortcut,
    slots::reading::{Allocation, Usage},
};
use std::{collections::BTreeSet, env};

const ACTION: &str = "Open build in Herdr test-1.1";

#[test]
fn remote_build_joins_the_building_lane_without_changing_slot_or_capacity_counts() {
    let mut s = Session::sized(1198., 760.);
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
    assert!(s.visible("Building (0)"));
    let counts = "0 running in all projects · 1 granted · 2 waiting";
    assert!(s.visible(counts));

    s.shell.update(&mut s.app, |shell, _| {
        shell.set_build_shortcuts(
            [("test-1.1".into(), BuildShortcut::Remote("studio".into()))].into(),
        );
    });
    s.draw();
    assert!(s.visible("Building (1)"));
    let card = s.bounds("test-1.1");
    assert!(card.contains(&s.bounds("Runs on studio").center()));
    assert!(!s.visible(ACTION));
    assert!(s.visible(counts));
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

fn approved_work() -> Session {
    let mut s = Session::sized(1198., 960.);
    let root = s.dir.path().join("alpha");
    let proposal = COMPLETE
        .replace("test-1", "test-1.2")
        .replace("parent: null", "parent: test-1");
    fs::File::create_new(root.join("tickets/test-1.2.md"))
        .unwrap()
        .write_all(proposal.as_bytes())
        .unwrap();
    let mut repo = docket_core::Repository::load(&root).unwrap();
    repo.edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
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
    let mut s = approved_work();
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
    let batch = s.bounds("This epic · Approve 1").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: batch,
        ..Default::default()
    }));
    s.draw();
    assert!(!s.visible(ACTION), "preview must not expose a focus action");
    let surface = s.bounds("Graph surface").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: surface,
        ..Default::default()
    }));
    s.draw();
    assert!(s.visible(ACTION));
    for _ in 0..5 {
        s.hit("Zoom out");
    }
    assert!(s.visible("node test-1.1 id"));
    assert!(!s.visible(ACTION));

    s.shell.update(&mut s.app, |shell, _| {
        shell.transition(crate::Event::ShowGo, None).unwrap();
    });
    s.draw();
    assert!(s.visible(ACTION));
    s.hit(ACTION);
    assert!(
        !s.visible("Remove Go test-1.1"),
        "focus must not expand the row"
    );
    assert_eq!(
        fs::read_to_string(&focused).unwrap(),
        command.repeat(3),
        "Work approvals: {:?}",
        s.bounds(ACTION)
    );

    s.hit("Board");
    s.shell.update(&mut s.app, |shell, _| {
        shell.pane(crate::desk::Event::Focus).unwrap();
    });
    s.draw();
    assert!(s.visible(ACTION));
    fs::File::create(bin.join("ended")).unwrap();
    s.hit(ACTION);
    assert!(!s.visible(ACTION));
    let card = s.bounds("test-1.1");
    assert!(card.contains(&s.bounds("This build ended.").center()));
    assert_eq!(fs::read_to_string(&focused).unwrap(), command.repeat(3));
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

fn refresh(s: &mut Session) {
    let observed = crate::open_build::Observation::read(docket_core::herdr::snapshot());
    s.shell.update(&mut s.app, |shell, _| {
        shell.set_build_observation(observed);
    });
    s.draw();
}
