use super::{Model, Session, Shell};
use crate::{pulls::tests::visual_system_fixture, theme::Theme};
use docket_platform::Appearance;
use docket_wire::{Action, Reply, Request};
use std::{
    collections::BTreeSet,
    env, fs,
    io::Write as _,
    path::{Path, PathBuf},
};

fn write_ticket(dir: &Path, id: &str, body: &str) {
    fs::File::create_new(dir.join("tickets").join(format!("{id}.md")))
        .expect("ticket file")
        .write_all(body.as_bytes())
        .expect("write ticket");
}

fn ticket_md(
    id: &str,
    title: &str,
    kind: &str,
    status: &str,
    priority: u8,
    parent: Option<&str>,
    blocked_by: &[&str],
) -> String {
    let parent_yaml = parent.unwrap_or("null");
    let blockers = if blocked_by.is_empty() {
        "[]".to_owned()
    } else {
        format!("[{}]", blocked_by.join(", "))
    };
    let closed_line = if status == "closed" {
        "closed: 2026-12-15\nclose_reason: done"
    } else {
        "closed: null\nclose_reason: null"
    };
    format!(
        "---\nid: {id}\ntitle: \"{title}\"\ntype: {kind}\nstatus: {status}\npriority: {priority}\nparent: {parent_yaml}\nblocked_by: {blockers}\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-14\n{closed_line}\n---\n\n## For you\n\nKeep {title} reliable across reconnects and low-contrast displays.\n\n## Why now\n\nPart of the upcoming release checklist.\n\n## Touches\n\nSync worker and status surfaces.\n\n## Leaves alone\n\nExisting storage format and CLI commands.\n\n## How to check\n\nRun the focused suite and confirm the output matches the spec.\n\n## Risk or cost\n\nLow; isolated to the cache sync path.\n\n## Visual change\n\nNo\n"
    )
}

fn init_git(repo: &Path, name: &str) {
    let url = format!("git@github.com:demo/{name}.git");
    for args in [vec!["init", "-q"], vec!["remote", "add", "origin", &url]] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo)
                .status()
                .expect("git")
                .success()
        );
    }
}

type TicketSpec<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    u8,
    Option<&'a str>,
    &'a [&'a str],
);

fn seed_harbor(harbor: &Path) {
    let rows: &[TicketSpec<'_>] = &[
        ("harb-1", "Offline cache sync", "epic", "open", 1, None, &[]),
        (
            "harb-1.1",
            "Store manifest checksums",
            "task",
            "closed",
            1,
            Some("harb-1"),
            &[],
        ),
        (
            "harb-1.2",
            "Stream delta snapshots over TLS",
            "feature",
            "in_progress",
            1,
            Some("harb-1"),
            &["harb-1.1"],
        ),
        (
            "harb-1.3",
            "Verify resume tokens after sleep",
            "feature",
            "open",
            1,
            Some("harb-1"),
            &["harb-1.1"],
        ),
        (
            "harb-1.4",
            "Compact stale mirror segments",
            "task",
            "open",
            2,
            Some("harb-1"),
            &["harb-1.2", "harb-1.3"],
        ),
        (
            "harb-1.5",
            "Surface mirror lag in status bar",
            "feature",
            "open",
            2,
            Some("harb-1"),
            &["harb-1.4"],
        ),
        (
            "harb-1.6",
            "Rotate archive signing keys",
            "task",
            "open",
            1,
            Some("harb-1"),
            &[],
        ),
        (
            "harb-2",
            "Trim diagnostic bundle logs",
            "chore",
            "open",
            3,
            None,
            &[],
        ),
    ];
    for &(id, title, kind, status, prio, parent, blocked) in rows {
        write_ticket(
            harbor,
            id,
            &ticket_md(id, title, kind, status, prio, parent, blocked),
        );
    }
    let docs = harbor.join("builds/harb-1.4");
    fs::create_dir_all(&docs).expect("docs");
    fs::File::create_new(docs.join("brief.md"))
        .expect("brief")
        .write_all(b"# Brief\n\nCompact mirror segments after delta sync finishes.\n")
        .expect("write brief");
}

fn seed_beacon(beacon: &Path) {
    let rows: &[TicketSpec<'_>] = &[
        (
            "beac-1",
            "Alert digest delivery",
            "epic",
            "open",
            1,
            None,
            &[],
        ),
        (
            "beac-1.1",
            "Group quiet-hour notifications",
            "feature",
            "open",
            1,
            Some("beac-1"),
            &[],
        ),
        (
            "beac-1.2",
            "Retry webhook timeouts",
            "task",
            "open",
            2,
            Some("beac-1"),
            &["beac-1.1"],
        ),
    ];
    for &(id, title, kind, status, prio, parent, blocked) in rows {
        write_ticket(
            beacon,
            id,
            &ticket_md(id, title, kind, status, prio, parent, blocked),
        );
    }
}

fn harbor_fixture(width: f32, height: f32, appearance: Appearance) -> (Session, PathBuf, PathBuf) {
    super::isolate_herdr();
    let dir = tempfile::tempdir().expect("fixture dir");
    let harbor = dir.path().join("harbor");
    let beacon = dir.path().join("beacon");
    for root in [&harbor, &beacon] {
        fs::create_dir_all(root.join("tickets")).expect("tickets");
    }
    seed_harbor(&harbor);
    seed_beacon(&beacon);
    init_git(&harbor, "harbor");
    init_git(&beacon, "beacon");

    let mut h_repo = docket_core::Repository::load(&harbor).expect("load harbor");
    h_repo
        .edit_go("harb-1", true, Some(docket_core::Role::Owner))
        .expect("go harb-1");
    let harb_2 = h_repo.get("harb-2").cloned();
    docket_core::Repository::record_triage(
        &harbor,
        "harb-2",
        docket_core::Triage::Park,
        "Wait for next release",
        harb_2.as_ref(),
        docket_core::Role::Owner,
    )
    .expect("park harb-2");
    let h_repo = docket_core::Repository::load(&harbor).expect("reload harbor");

    let mut b_repo = docket_core::Repository::load(&beacon).expect("load beacon");
    b_repo
        .edit_go("beac-1", true, Some(docket_core::Role::Owner))
        .expect("go beac-1");

    let mut shell = Shell::empty(None);
    let mut model = Model {
        theme: Theme::default().resolve(Some(appearance)).pinned(),
        ..Model::default()
    };
    model.add_repo(h_repo);
    model.add_repo(b_repo);
    shell.model = Some(model);
    shell.live = Some(BTreeSet::from(["harb-1.2".to_owned()]));

    let mut s = Session::with_shell(shell, dir, width, height);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    reseed_pulls(&mut s, &harbor, &beacon);
    (s, harbor, beacon)
}

#[test]
fn all_projects_pr_cards_call_ready_to_merge_mergeable() {
    let (mut s, harbor, beacon) = harbor_fixture(658., 1400., Appearance::Light);
    go_action(&mut s, Action::AllProjects);
    go_action(&mut s, Action::Pulls);
    reseed_pulls(&mut s, &harbor, &beacon);

    assert!(s.visible("Mergeable"), "expected the PR status Mergeable");
    assert!(!s.visible("Ready"), "Ready is a ticket status");
    assert!(s.visible("Sent back in harbor"));
    assert!(s.visible("Pull harbor #41 Approved"));
}

fn reseed_pulls(s: &mut Session, harbor: &Path, beacon: &Path) {
    s.shell.update(&mut s.app, |shell, cx| {
        let now = cx.background_executor().now();
        visual_system_fixture(&mut shell.pulls, harbor, beacon, now);
    });
    s.draw();
}

fn go_action(s: &mut Session, action: Action) {
    s.shell.update(&mut s.app, |shell, _| {
        let (reply, _) = shell.request(Request::Send(action));
        assert!(matches!(reply, Reply::State(_)), "action failed: {reply:?}");
    });
    s.draw();
}

fn capture(s: &mut Session, out: Option<&Path>, folder: &str, name: &str, greyscale: bool) {
    s.draw();
    s.draw();
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(Request::Shot);
        shell.graph.capture_motion = None;
        assert!(
            !bytes.is_empty(),
            "shot failed for {folder}/{name}: {reply:?}"
        );
        bytes
    });
    if let Some(root) = out {
        let dir = root.join(folder);
        fs::create_dir_all(&dir).expect("create shot dir");
        let path = dir.join(format!("{name}.png"));
        if greyscale {
            let img = image::load_from_memory(&bytes)
                .expect("decode shot")
                .grayscale();
            img.save(&path).expect("save greyscale png");
        } else {
            docket_platform::save_capture(&path, &bytes).expect("save color png");
        }
    }
}

const ATLAS: &str = "atlas-1";
const CLAIM: &str = "atlas-1.4";

const ATLAS_ROWS: &[TicketSpec<'_>] = &[
    (
        ATLAS,
        "Release the Atlas desk",
        "epic",
        "open",
        1,
        None,
        &[],
    ),
    (
        "atlas-1.1",
        "Publish the release notes",
        "task",
        "open",
        1,
        Some(ATLAS),
        &[CLAIM],
    ),
    (
        "atlas-1.2",
        "Check the preview at 658 pixels",
        "task",
        "open",
        1,
        Some(ATLAS),
        &[],
    ),
    (
        "atlas-1.3",
        "Wire the calendar controls",
        "task",
        "in_progress",
        1,
        Some(ATLAS),
        &[],
    ),
    (
        CLAIM,
        "Record the Atlas walkthrough",
        "task",
        "in_progress",
        1,
        Some(ATLAS),
        &[],
    ),
    (
        "atlas-1.5",
        "Name the ticket states",
        "task",
        "closed",
        1,
        Some(ATLAS),
        &[],
    ),
    (
        "atlas-1.6",
        "Pick the status mark",
        "task",
        "closed",
        1,
        Some(ATLAS),
        &[],
    ),
    (
        "atlas-1.7",
        "Draft the desk layout",
        "task",
        "closed",
        1,
        Some(ATLAS),
        &[],
    ),
];

fn atlas_status_fixture(width: f32) -> Session {
    atlas_status_fixture_with(width, &[])
}

fn atlas_status_fixture_with(width: f32, extra: &[TicketSpec<'_>]) -> Session {
    let (shell, dir) = atlas_shell(extra, Appearance::Dark);
    let mut s = Session::with_shell(shell, dir, width, 900.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    s
}

mod status_followup;

fn atlas_shell(extra: &[TicketSpec<'_>], appearance: Appearance) -> (Shell, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("tickets")).unwrap();
    init_git(&root, "atlas");
    for &(id, title, kind, status, priority, parent, blocked) in ATLAS_ROWS.iter().chain(extra) {
        write_ticket(
            &root,
            id,
            &ticket_md(id, title, kind, status, priority, parent, blocked),
        );
    }
    let path = root.join("builds").join(ATLAS);
    fs::create_dir_all(&path).unwrap();
    fs::File::create_new(path.join("brief.md"))
        .unwrap()
        .write_all(b"# Brief\n\nRelease the Atlas desk.\n")
        .unwrap();
    let mut model = Model {
        theme: Theme::default().resolve(Some(appearance)).pinned(),
        ..Model::default()
    };
    let mut repo = docket_core::Repository::load(&root).unwrap();
    for id in ["atlas-1.1", "atlas-1.2"] {
        repo.edit_go(id, true, Some(docket_core::Role::Owner))
            .unwrap();
    }
    for id in ["atlas-2.1", "atlas-2.2"] {
        if repo.open_ticket(id).is_some() {
            repo.edit_go(id, true, Some(docket_core::Role::Owner))
                .unwrap();
        }
    }
    model.add_repo(repo);
    let mut shell = Shell::empty(None);
    shell.model = Some(model);
    shell.live = Some(BTreeSet::from(["atlas-1.3".to_owned()]));
    shell.terminals.insert(
        CLAIM.into(),
        docket_core::herdr::Build {
            terminal: "t7".into(),
            turn: docket_core::herdr::Turn::Error,
            gate: None,
            usage_limit: None,
        },
    );
    (shell, dir)
}

#[test]
fn status_vocabulary_graph_paints_two_pause_bars() {
    let mut s = atlas_status_fixture(1198.);
    go_action(&mut s, Action::Graph(Some(ATLAS.into())));
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (_, bytes) = shell.request(Request::Shot);
        shell.graph.capture_motion = None;
        bytes
    });
    let frame = image::load_from_memory(&bytes).unwrap().into_rgba8();
    let mark = s.bounds(&format!("node {CLAIM} mark"));
    let [_, red, green, blue] = s.window_theme().needs_you.to_be_bytes();
    let y = u32::from(mark.center().y);
    let runs = (u32::from(mark.left())..u32::from(mark.right()))
        .map(|x| {
            let color = frame.get_pixel(x, y).0;
            color[0].abs_diff(red) <= 4
                && color[1].abs_diff(green) <= 4
                && color[2].abs_diff(blue) <= 4
        })
        .fold((0_u32, false), |(runs, previous), on| {
            (runs.saturating_add(u32::from(on && !previous)), on)
        })
        .0;
    assert_eq!(runs, 2, "Stuck must paint two needs-you bars");
    for prefix in ["Graph count", "Graph legend"] {
        let mut left = gpui::px(0.);
        for word in [
            "Building",
            "Finishing up",
            "On deck",
            "Blocked",
            "Stuck",
            "Done",
            "Needs your approval",
        ] {
            let bounds = s.bounds(&format!("{prefix} {word}"));
            assert!(bounds.left() > left, "{prefix} {word} is out of order");
            left = bounds.left();
        }
    }
    for (id, word) in SHARED_STATES {
        assert!(
            s.visible(&format!("Graph node {id} {word}")),
            "{id}: {word}"
        );
    }
}

const ATLAS_STATES: [(&str, &str); 5] = [
    ("atlas-1.1", "Blocked"),
    ("atlas-1.2", "Ready"),
    ("atlas-1.3", "Building"),
    (CLAIM, "Stalled"),
    ("atlas-1.5", "Done"),
];

const SHARED_STATES: [(&str, &str); 5] = [
    ("atlas-1.3", "Building"),
    ("atlas-1.2", "On deck"),
    ("atlas-1.1", "Blocked"),
    (CLAIM, "Stuck"),
    ("atlas-1.5", "Done"),
];

fn atlas_board(s: &mut Session) {
    go_action(s, Action::Board);
    if s.visible("tile-atlas-1") {
        s.hit("tile-atlas-1");
        s.draw();
    }
    s.hit("Show Done");
    s.draw();
}

#[test]
fn status_vocabulary_board_lanes() {
    let mut s = atlas_status_fixture(1198.);
    atlas_board(&mut s);
    let mut prev = gpui::px(0.);
    for (id, word) in ATLAS_STATES {
        let count = if word == "Done" { 3 } else { 1 };
        let heading = s.bounds(&format!("{word} ({count})"));
        let card = s.bounds(id);
        assert!(
            heading.left() > prev
                && card.left() >= heading.left()
                && card.right() <= heading.right() + gpui::px(1.),
            "{id}: {word} heading {heading:?}, card {card:?}",
        );
        prev = heading.left();
    }
}

#[test]
fn status_vocabulary_list_words_and_filter_order() {
    let mut s = atlas_status_fixture(1198.);
    go_action(&mut s, Action::List);
    s.hit("List status Done");
    s.draw();
    let mut prev = gpui::px(0.);
    for (id, word) in SHARED_STATES {
        assert!(s.visible(&format!("List {id} {word}")), "{id}: {word}");
        let filter = s.bounds(&format!("List status {word}"));
        assert!(filter.left() > prev, "{word} is out of order");
        prev = filter.left();
    }
    s.hit("List status Stuck");
    s.draw();
    assert!(!s.visible(CLAIM));
    s.hit("List status Stuck");
    s.draw();
    assert!(s.visible(CLAIM));
}

#[test]
fn status_vocabulary_timeline_words() {
    let mut s = atlas_status_fixture(1198.);
    go_action(&mut s, Action::Timeline);
    for row in [
        "Timeline atlas-1 Epic",
        "Timeline atlas-1.6 Done",
        "Timeline atlas-1.7 Done",
    ] {
        assert!(s.visible(row), "{row} is missing");
    }
    let mut top = gpui::px(0.);
    for (id, word) in ATLAS_STATES {
        let row = s.bounds(&format!("Timeline {id} {word}"));
        assert!(row.top() > top, "{id}: {word} is out of order");
        top = row.top();
    }
    assert!(!s.visible("atlas-1.5 Close as stale"));
}

#[test]
fn status_vocabulary_timeline_keeps_closed_epics_out() {
    let mut s = atlas_status_fixture_with(
        1198.,
        &[(
            "atlas-0",
            "Previous desk release",
            "epic",
            "closed",
            1,
            None,
            &[],
        )],
    );
    go_action(&mut s, Action::Timeline);
    assert!(s.visible("Timeline atlas-1.5 Done"));
    assert!(!s.visible("Timeline atlas-0 Closed"));
    assert!(!s.visible("atlas-0"));
}

#[test]
fn status_vocabulary_reader_words() {
    let mut s = atlas_status_fixture(658.);
    go_action(&mut s, Action::List);
    s.hit("Done");
    for (id, word) in SHARED_STATES {
        go_action(&mut s, Action::Select(id.into()));
        assert!(s.visible(&format!("Reader status {word}")), "{id}: {word}");
        go_action(&mut s, Action::Close);
    }
}

#[test]
fn status_vocabulary_children_column() {
    let mut s = atlas_status_fixture(658.);
    go_action(&mut s, Action::List);
    go_action(&mut s, Action::Select(ATLAS.into()));
    let mut aligned = None;
    for (id, word) in SHARED_STATES {
        let badge = s.bounds(&format!("Children {id} {word}"));
        assert_eq!(
            *aligned.get_or_insert(badge.left()),
            badge.left(),
            "{id}: {word}"
        );
    }
}

#[test]
fn status_vocabulary_captures() {
    let Some(dir) = env::var_os("DOCKET_STATUS_SHOTS") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let focus = env::var_os("DOCKET_STATUS_FOCUS").is_some();
    for width in [1198., 658.] {
        if focus && width < 1000. {
            continue;
        }
        let mut s = atlas_status_fixture(width);
        if focus {
            s.hit("Hide decisions");
            s.draw();
        }
        let name = if width > 1000. { "1198" } else { "658" };
        go_action(&mut s, Action::List);
        s.hit("Done");
        capture(&mut s, Some(&dir), "list", name, false);
        atlas_board(&mut s);
        capture(&mut s, Some(&dir), "board", name, false);
        go_action(&mut s, Action::Graph(Some(ATLAS.into())));
        capture(&mut s, Some(&dir), "graph", name, false);
        go_action(&mut s, Action::Timeline);
        capture(&mut s, Some(&dir), "timeline", name, false);
        go_action(&mut s, Action::List);
        go_action(&mut s, Action::Select(CLAIM.into()));
        capture(&mut s, Some(&dir), "reader-state", name, false);
        go_action(&mut s, Action::Close);
        go_action(&mut s, Action::Select(ATLAS.into()));
        capture(&mut s, Some(&dir), "reader-children", name, false);
    }
}

#[test]
fn board_and_list_use_shared_borders_selected_wash_and_accent_ids() {
    let mut s = Session::sized(1198., 920.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().theme =
            Theme::default().resolve(Some(Appearance::Dark)).pinned();
    });
    s.draw();
    assert_border_ink(&mut s, "Board", Theme::control_border);
    assert_border_ink(&mut s, "Blocked only", Theme::control_border);
    assert_border_ink(&mut s, "Show Done", Theme::control_border);
    // Selecting a Board card paints the accent wash rather than the low-contrast border fill.
    s.hit("test-1.1");
    s.draw();
    s.assert_ink("test-1.1", |t| t.wash(t.accent, 15));
    // List rows paint accent ticket IDs.
    s.hit("List");
    s.draw();
    assert_border_ink(&mut s, "List", Theme::control_border);
    s.assert_ink("test-1.1", |t| t.accent);
}

#[test]
fn graph_nodes_use_accent_ids_and_shaped_marks() {
    let mut s = Session::sized(1198., 920.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().theme =
            Theme::default().resolve(Some(Appearance::Dark)).pinned();
    });
    s.graph();
    s.draw();
    assert_border_ink(&mut s, "Graph", Theme::control_border);
    s.assert_ink("node test-1.1 id", |t| t.accent);
}

#[test]
fn graph_node_marks_clear_ids_and_pulse_ring_is_concentric() {
    let (mut s, harbor, beacon) = harbor_fixture(1198., 920., Appearance::Light);
    go_action(&mut s, Action::Graph(Some("harb-1".into())));
    go_action(&mut s, Action::Pulls);
    reseed_pulls(&mut s, &harbor, &beacon);
    let png = s.shell.update(&mut s.app, |shell, cx| {
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgba8();
    let theme = s.window_theme();
    let [_, sr, sg, sb] = theme.surface.to_be_bytes();
    let near_surface = |x: u32, y: u32| {
        let px = frame.get_pixel(x, y).0;
        px[0].abs_diff(sr) <= 3 && px[1].abs_diff(sg) <= 3 && px[2].abs_diff(sb) <= 3
    };
    // With light = 0 (Closed and Blocked nodes), no pulse ring renders and nothing bleeds outside mark.
    for id in ["harb-1.1", "harb-1.4", "harb-1.5"] {
        assert!(
            !s.visible(&format!("node {id} pulse")),
            "{id}: light=0 node should not render a pulse ring"
        );
        let mark = s.bounds(&format!("node {id} mark"));
        let id_box = s.bounds(&format!("node {id} id"));
        assert!(
            mark.right() < id_box.left(),
            "{id}: mark {mark:?} overlaps or touches id {id_box:?}"
        );
        let halo_x = u32::from(mark.left()).saturating_sub(2);
        let halo_y = u32::from(mark.top()).saturating_sub(2);
        assert!(
            near_surface(halo_x, halo_y),
            "{id}: unexpected ink at ({halo_x},{halo_y}) outside light=0 mark {mark:?}"
        );
    }
    // With light > 0 (Building and approved Ready nodes), the pulse ring is concentric around
    // mark with equal margins, clears the ticket ID, and never covers Ready's hollow center.
    for id in ["harb-1.2", "harb-1.3", "harb-1.6"] {
        assert!(
            s.visible(&format!("node {id} pulse")),
            "{id}: light>0 node should render a pulse ring"
        );
        let card = s.bounds(id);
        let mark = s.bounds(&format!("node {id} mark"));
        let pulse = s.bounds(&format!("node {id} pulse"));
        let id_box = s.bounds(&format!("node {id} id"));
        let left_margin = mark.left() - pulse.left();
        let right_margin = pulse.right() - mark.right();
        let top_margin = mark.top() - pulse.top();
        let bottom_margin = pulse.bottom() - mark.bottom();
        assert!(
            left_margin >= gpui::px(2.) && top_margin >= gpui::px(2.),
            "{id}: pulse {pulse:?} does not ring outside mark {mark:?}"
        );
        assert!(
            (left_margin - right_margin).abs() <= gpui::px(0.5)
                && (top_margin - bottom_margin).abs() <= gpui::px(0.5)
                && (left_margin - top_margin).abs() <= gpui::px(0.5),
            "{id}: pulse {pulse:?} is not concentric with mark {mark:?} (margins l={left_margin:?} r={right_margin:?} t={top_margin:?} b={bottom_margin:?})"
        );
        assert!(
            pulse.left() >= card.left() && pulse.top() >= card.top(),
            "{id}: pulse {pulse:?} clipped outside card {card:?}"
        );
        assert!(
            pulse.right() < id_box.left(),
            "{id}: pulse {pulse:?} touches or overlaps id {id_box:?}"
        );
    }
    // Ready nodes keep a clean hollow center inside both the ring mark and the outer pulse ring.
    for id in ["harb-1.3", "harb-1.6"] {
        let mark = s.bounds(&format!("node {id} mark"));
        let cx = u32::from(mark.left()).saturating_add(u32::from(mark.size.width) / 2);
        let cy = u32::from(mark.top()).saturating_add(u32::from(mark.size.height) / 2);
        assert!(
            near_surface(cx, cy),
            "{id}: ready ring center ({cx},{cy}) is not hollow inside {mark:?}"
        );
    }
}

#[test]
fn reader_footer_distinguishes_the_key_picker_and_result() {
    let mut s = Session::sized(1198., 920.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().theme =
            Theme::default().resolve(Some(Appearance::Dark)).pinned();
    });
    s.hit("test-1.1");
    s.draw();
    assert_border_ink(&mut s, "Chat about this", Theme::control_border);
    s.assert_no_ink("More actions for test-1.1", Theme::control_border);
    s.assert_ink("reader Not decided", |t| t.needs_you);
    s.assert_no_ink("reader Not decided", |t| t.wash(t.needs_you, 15));
}

fn assert_border_ink(session: &mut Session, name: &str, role: impl FnOnce(Theme) -> u32) {
    let theme = session.window_theme();
    let color = role(theme);
    let [_, red, green, blue] = color.to_be_bytes();
    let png = session
        .shell
        .update(&mut session.app, |shell, _| shell.shot().unwrap());
    let frame = image::load_from_memory(&png).unwrap().into_rgba8();
    let bounds = session.bounds(name);
    let width = session
        .shell
        .update(&mut session.app, |shell, _| u32::from(shell.size.width));
    let pixel = |pos: gpui::Pixels| {
        u32::from(pos)
            .saturating_mul(frame.width())
            .checked_div(width)
            .unwrap()
    };
    let left = pixel(bounds.left()).saturating_sub(2);
    let right = pixel(bounds.right()).saturating_add(2).min(frame.width());
    let top = pixel(bounds.top()).saturating_sub(2);
    let bottom = pixel(bounds.bottom()).saturating_add(2).min(frame.height());
    let found = (top..bottom).any(|y| {
        (left..right).any(|x| {
            let rgba = frame.get_pixel(x, y).0;
            rgba[0].abs_diff(red) <= 2
                && rgba[1].abs_diff(green) <= 2
                && rgba[2].abs_diff(blue) <= 2
        })
    });
    assert!(
        found,
        "{name} border missing {red:02x}{green:02x}{blue:02x} around {bounds:?}"
    );
}

fn grey_mark_patch(s: &mut Session, name: &str, size: u32) -> Vec<u8> {
    let png = s.shell.update(&mut s.app, |shell, cx| {
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    let grey = image::load_from_memory(&png).unwrap().into_luma8();
    let bounds = s.bounds(name);
    let left = u32::from(bounds.left());
    let top = u32::from(bounds.top());
    let mut patch = Vec::new();
    for y in top..top.saturating_add(size).min(grey.height()) {
        for x in left..left.saturating_add(size).min(grey.width()) {
            patch.push(grey.get_pixel(x, y).0[0]);
        }
    }
    patch
}

#[test]
fn pulls_use_secondary_pictures_button_muted_ticket_id_and_status_pills() {
    let (mut s, harbor, beacon) = harbor_fixture(1198., 1120., Appearance::Dark);
    go_action(&mut s, Action::Pulls);
    reseed_pulls(&mut s, &harbor, &beacon);
    // Pictures button says "pictures" and uses the Secondary 3:1 control border.
    assert!(s.visible("View 2 changes"));
    assert_border_ink(&mut s, "View 2 changes", Theme::control_border);
    // PR ticket hint is non-clickable muted mono (not accent).
    s.assert_no_ink("pull ticket", |t| t.accent);
    s.assert_ink("pull ticket", |t| t.muted);
    s.assert_ink("send-back receipt", |t| t.colors[2]);
    let before = s.state();
    s.hit("Already sent back");
    assert_eq!(s.state().decisions, before.decisions);
    // All projects combined Pull requests shows explicit Status word pills beside the colour bar.
    go_action(&mut s, Action::AllProjects);
    go_action(&mut s, Action::Pulls);
    reseed_pulls(&mut s, &harbor, &beacon);
    s.assert_ink("Pull harbor #42", |t| t.wash(t.colors[1], 15));
    s.assert_ink("Pull harbor #40", |t| t.wash(t.colors[2], 15));
}

#[test]
fn greyscale_distinguishes_blocked_from_ready_on_list_and_graph() {
    let (mut s, _, _) = harbor_fixture(1198., 920., Appearance::Dark);
    go_action(&mut s, Action::List);
    // harb-1.3 is Ready (hollow ring); harb-1.4 is Blocked (circle with slash).
    let ready_list = grey_mark_patch(&mut s, "harb-1.3", 26);
    let blocked_list = grey_mark_patch(&mut s, "harb-1.4", 26);
    // Normalize each patch to binary ink vs background so hue luminance differences don't count.
    let shape = |patch: &[u8]| -> Vec<bool> {
        let min = *patch.iter().min().unwrap_or(&0);
        let max = *patch.iter().max().unwrap_or(&0);
        let mid = min.saturating_add(max.saturating_sub(min) / 2);
        patch.iter().map(|&v| v > mid).collect()
    };
    let diff_list = shape(&ready_list)
        .into_iter()
        .zip(shape(&blocked_list))
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        diff_list >= 12,
        "List Blocked and Ready shapes look identical in greyscale ({diff_list} differing pixels)"
    );

    let (mut s, _, _) = harbor_fixture(1198., 920., Appearance::Dark);
    go_action(&mut s, Action::Graph(Some("harb-1".into())));
    let ready_graph = grey_mark_patch(&mut s, "harb-1.3", 22);
    let blocked_graph = grey_mark_patch(&mut s, "harb-1.4", 22);
    let diff_graph = shape(&ready_graph)
        .into_iter()
        .zip(shape(&blocked_graph))
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        diff_graph >= 8,
        "Graph Blocked and Ready shapes look identical in greyscale ({diff_graph} differing pixels)"
    );
}

#[test]
fn window_strings_use_pictures_and_approved_count_formats() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src_dir];
    let mut bad_screenshots = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).expect("read src dir") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                if path
                    .file_name()
                    .is_some_and(|n| n == "input_tests" || n == "tests")
                {
                    continue;
                }
                stack.push(path);
                continue;
            }
            if path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            if path
                .file_name()
                .is_some_and(|n| n == "input_tests.rs" || n == "tests.rs")
            {
                continue;
            }
            let text = fs::read_to_string(&path).expect("read source");
            let mut in_test_attr = false;
            let mut test_depth: usize = 0;
            for (line_no, line) in text.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed == "#[cfg(test)]" {
                    in_test_attr = true;
                    continue;
                }
                if in_test_attr {
                    let opens = trimmed.bytes().filter(|&b| b == b'{').count();
                    let closes = trimmed.bytes().filter(|&b| b == b'}').count();
                    if opens > 0 {
                        test_depth = opens.saturating_sub(closes);
                        in_test_attr = false;
                    } else if trimmed.ends_with(';') {
                        in_test_attr = false;
                    }
                    continue;
                }
                if test_depth > 0 {
                    let opens = trimmed.bytes().filter(|&b| b == b'{').count();
                    let closes = trimmed.bytes().filter(|&b| b == b'}').count();
                    test_depth = test_depth.saturating_add(opens).saturating_sub(closes);
                    continue;
                }
                if trimmed.starts_with("//") {
                    continue;
                }
                let lower = line.to_ascii_lowercase();
                if !lower.contains("screenshot") {
                    continue;
                }
                for literal in line.split('"').skip(1).step_by(2) {
                    let lit_lower = literal.to_ascii_lowercase();
                    if lit_lower.contains("screenshot")
                        && literal != "window-screenshot-mode"
                        && !literal.starts_with("docket screenshot preference")
                        && literal != "screenshots"
                    {
                        bad_screenshots.push(format!(
                            "{}:{}: {literal:?}",
                            path.display(),
                            line_no.saturating_add(1)
                        ));
                    }
                }
            }
        }
    }
    assert!(
        bad_screenshots.is_empty(),
        "found forbidden 'screenshot' UI strings:\n{}",
        bad_screenshots.join("\n")
    );

    // Confirm no legacy count formats remain in the six shared-style screens.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (rel, forbidden) in [
        ("board.rs", "format!(\"Done {done}\")"),
        ("list/view.rs", "format!(\"{matches} tickets\")"),
        ("list/view.rs", "\"1 ticket\""),
        ("overview.rs", "format!(\"{name} · {}\""),
        ("pulls/view.rs", "Other target branches ·"),
        ("graph/breadcrumb.rs", "format!(\"{count} {label}\")"),
    ] {
        let text = fs::read_to_string(root.join(rel)).expect("read screen file");
        assert!(
            !text.contains(forbidden),
            "{rel} still contains legacy count format {forbidden:?}"
        );
    }
}

struct Scene<'a> {
    folder: &'a str,
    width: f32,
    appearance: Appearance,
    actions: &'a [Action],
    pulls: bool,
    hide_decisions: bool,
    grey: Option<&'a str>,
}

fn capture_scene(out: &Path, side: &str, scene: &Scene<'_>) {
    let (mut s, harbor, beacon) = harbor_fixture(scene.width, 920., scene.appearance);
    for action in scene.actions {
        go_action(&mut s, action.clone());
    }
    if scene.hide_decisions && s.visible("Hide decisions") {
        s.hit("Hide decisions");
        s.draw();
    }
    if scene.pulls {
        reseed_pulls(&mut s, &harbor, &beacon);
    }
    capture(&mut s, Some(out), scene.folder, side, false);
    if side == "after"
        && let Some(grey) = scene.grey
    {
        capture(&mut s, Some(out), "greyscale-1198-dark", grey, true);
    }
}

#[test]
fn visual_system_captures() {
    let Some(out) = env::var_os("DOCKET_VISUAL_SYSTEM_SHOTS").map(PathBuf::from) else {
        return;
    };
    let side = env::var("DOCKET_VISUAL_SYSTEM_SIDE").unwrap_or_else(|_| "after".into());
    let scenes = [
        Scene {
            folder: "list-pulls-1198-dark",
            width: 1198.,
            appearance: Appearance::Dark,
            actions: &[Action::List, Action::Pulls],
            pulls: true,
            hide_decisions: false,
            grey: None,
        },
        Scene {
            folder: "board-reader-1198-dark",
            width: 1198.,
            appearance: Appearance::Dark,
            actions: &[Action::Select("harb-1.4".into())],
            pulls: false,
            hide_decisions: false,
            grey: Some("board"),
        },
        Scene {
            folder: "graph-pulls-1198-light",
            width: 1198.,
            appearance: Appearance::Light,
            actions: &[Action::Graph(Some("harb-1".into())), Action::Pulls],
            pulls: true,
            hide_decisions: false,
            grey: None,
        },
        Scene {
            folder: "all-projects-1198-dark",
            width: 1198.,
            appearance: Appearance::Dark,
            actions: &[Action::AllProjects, Action::Pulls],
            pulls: true,
            hide_decisions: false,
            grey: Some("all-projects"),
        },
        Scene {
            folder: "list-658-light",
            width: 658.,
            appearance: Appearance::Light,
            actions: &[Action::List],
            pulls: false,
            hide_decisions: false,
            grey: None,
        },
        Scene {
            folder: "reader-658-dark",
            width: 658.,
            appearance: Appearance::Dark,
            actions: &[Action::Select("harb-1.4".into())],
            pulls: false,
            hide_decisions: false,
            grey: None,
        },
        Scene {
            folder: "shapes-list-1198-dark",
            width: 1198.,
            appearance: Appearance::Dark,
            actions: &[Action::List],
            pulls: false,
            hide_decisions: true,
            grey: Some("list"),
        },
        Scene {
            folder: "shapes-graph-1198-dark",
            width: 1198.,
            appearance: Appearance::Dark,
            actions: &[Action::Graph(Some("harb-1".into())), Action::Pulls],
            pulls: true,
            hide_decisions: false,
            grey: Some("graph"),
        },
    ];
    for scene in &scenes {
        capture_scene(&out, &side, scene);
    }
    if side == "after" {
        let (mut s, _, _) = harbor_fixture(1198., 920., Appearance::Light);
        go_action(&mut s, Action::Graph(Some("harb-1".into())));
        if s.visible("Hide decisions") {
            s.hit("Hide decisions");
            s.draw();
        }
        capture(&mut s, Some(&out), "graph-pulse-1198-light", "after", false);
    }
}
