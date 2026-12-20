use super::{ATLAS, CLAIM, Session, Shell, TicketSpec, atlas_shell, go_action};
use docket_core::{
    Repository, Role,
    herdr::{Build, Turn},
};
use docket_platform::Appearance;
use docket_wire::Action;

const OFFLINE_MAP: &str = "atlas-2";
const LIVE: &str = "atlas-1.3";
const SLOT: &str = "atlas-1.8";
const HELD: &str = "atlas-1.9";
const ENDED: &str = "atlas-3";
const EXTRA: &[TicketSpec<'_>] = &[
    (
        OFFLINE_MAP,
        "Release the offline map",
        "epic",
        "open",
        1,
        None,
        &[],
    ),
    (
        "atlas-2.1",
        "Reserve the map tile cache",
        "task",
        "open",
        1,
        Some(OFFLINE_MAP),
        &[LIVE],
    ),
    (
        "atlas-2.2",
        "Bundle the offline map",
        "task",
        "open",
        1,
        Some(OFFLINE_MAP),
        &["atlas-2.1"],
    ),
    (
        "atlas-2.3",
        "Pick the map scale",
        "task",
        "closed",
        1,
        Some(OFFLINE_MAP),
        &[],
    ),
    (
        SLOT,
        "Export the weekly report",
        "task",
        "open",
        1,
        Some(ATLAS),
        &[],
    ),
    (
        HELD,
        "Confirm the rollout date",
        "task",
        "open",
        1,
        Some(ATLAS),
        &[],
    ),
    (
        ENDED,
        "Recheck the keyboard shortcuts",
        "task",
        "open",
        2,
        None,
        &[],
    ),
];

fn atlas(appearance: Appearance) -> (Shell, tempfile::TempDir) {
    super::super::isolate_herdr();
    let (mut shell, dir) = atlas_shell(EXTRA, appearance);
    let root = dir.path().join("atlas");
    let mut repo = Repository::load(&root).unwrap();
    for id in [LIVE, CLAIM, SLOT, ENDED, HELD] {
        repo.edit_go(id, true, Some(Role::Owner)).unwrap();
    }
    repo.hold(HELD, "Confirm the rollout date", "owner", "t30", &[])
        .unwrap();
    let model = shell.model.as_mut().unwrap();
    model.repos.clear();
    model.add_repo(Repository::load(&root).unwrap());
    model.limits.global = Some(1);
    shell.builds = Some(vec![LIVE.into()]);
    for (ticket, terminal) in [(CLAIM, "t31"), (ENDED, "t32")] {
        shell.terminals.insert(
            ticket.into(),
            Build {
                terminal: terminal.into(),
                turn: Turn::Ended,
                gate: None,
                usage_limit: None,
            },
        );
    }
    (shell, dir)
}

#[test]
fn epic_progress_counts_all_children_even_in_a_filtered_list() {
    let (shell, dir) = atlas(Appearance::Light);
    let mut s = Session::with_shell(shell, dir, 658., 900.);
    go_action(&mut s, Action::List);
    s.type_search("Release the");
    assert!(
        s.visible("atlas-1 3 of 9 done"),
        "count closed children even if filtered out"
    );
    assert!(!s.visible("atlas-1 children Blocked"));
    assert!(s.visible("atlas-2 1 of 3 done"));
    assert!(s.visible("atlas-2 children Blocked"));
}

#[test]
fn epic_progress_handles_complete_and_empty_epics() {
    let extra = [
        ("atlas-2", "Complete epic", "epic", "open", 1, None, &[][..]),
        (
            "atlas-2.1",
            "Finished child",
            "task",
            "closed",
            1,
            Some("atlas-2"),
            &[][..],
        ),
        ("atlas-3", "Empty epic", "epic", "open", 1, None, &[][..]),
    ];
    let mut s = super::atlas_status_fixture_with(1198., &extra);
    go_action(&mut s, Action::List);
    assert!(s.visible("atlas-2 1 of 1 done"));
    assert_eq!(
        s.bounds("atlas-2 progress meter"),
        s.bounds("atlas-2 progress fill")
    );
    assert!(!s.visible("atlas-2 children Blocked"));
    assert!(s.visible("atlas-3 0 of 0 done"));
    assert!(!s.visible("atlas-3 progress meter"));
    assert!(!s.visible("atlas-3 children Blocked"));
}

#[test]
fn epic_reader_shows_the_same_progress_as_its_list_row() {
    let (shell, dir) = atlas(Appearance::Dark);
    let mut s = Session::with_shell(shell, dir, 1198., 900.);
    go_action(&mut s, Action::List);
    if s.visible("Hide decisions") {
        s.hit("Hide decisions");
        s.draw();
    }
    go_action(&mut s, Action::Select(OFFLINE_MAP.into()));
    let reader = s.bounds("Reader epic progress");
    assert!(reader.contains(&s.bounds("atlas-2 1 of 3 done").center()));
    assert!(reader.contains(&s.bounds("atlas-2 children Blocked").center()));
    assert!(s.visible("Children atlas-2.1 Blocked"));
    assert!(s.visible("Children atlas-2.3 Done"));
}

#[test]
fn local_footer_counts_stalled_tickets_not_the_work_approvals_ledger() {
    for (width, appearance) in [(1198., Appearance::Dark), (658., Appearance::Light)] {
        let (shell, dir) = atlas(appearance);
        let mut s = Session::with_shell(shell, dir, width, 900.);
        go_action(&mut s, Action::List);
        assert!(s.visible(&format!("List {CLAIM} Stalled")));
        assert!(!s.visible(&format!("List {ENDED} Stalled")));
        assert!(s.visible("1 stalled"), "one stalled claim at {width}px");
        assert!(!s.visible("2 stalled"), "the ledger has two entries");
        let chip = s.bounds("1 stalled");
        s.app.update(|cx| {
            let text = &cx.global::<crate::input_tests::TextTargets>().0["stalled label"];
            assert_eq!(text.text(), "1 stalled");
            let bounds = text.bounds();
            assert!(bounds.left() >= chip.left() && bounds.right() <= chip.right());
            assert!(bounds.top() >= chip.top() && bounds.bottom() <= chip.bottom());
        });
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: chip.center(),
            ..Default::default()
        }));
        s.draw();
        s.wait(1000);
        s.draw();
        assert!(
            s.visible("Tooltip Stalled tickets in this project. See Tickets → Board → Stalled.")
        );
        s.shell.update(&mut s.app, |shell, cx| {
            shell.live = None;
            cx.notify();
        });
        s.draw();
        assert!(
            !s.visible("stalled chip"),
            "unknown live state has no count"
        );
    }
}

#[test]
fn remote_footers_name_the_reported_ledger_not_local_stalled_tickets() {
    for page in ["go", "list"] {
        let (mut shell, dir) = atlas(Appearance::Dark);
        let repo = Repository::load(&dir.path().join("atlas")).unwrap();
        shell.status_followup_far_fixture(&repo, page);
        let mut s = Session::with_shell(shell, dir, 1198., 900.);
        if page == "list" {
            s.hit("Hide decisions");
            s.draw();
        }
        assert!(
            s.visible("2 stuck"),
            "{page} should show the two Stuck ledger entries"
        );
        assert!(!s.visible("2 stalled"), "{page} is not a Local ticket view");
    }
}
