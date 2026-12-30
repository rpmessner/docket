use super::*;
use std::{fs, io::Write};

fn fixture(rows: &[(&str, &str, &str, &str)]) -> Repository {
    let root = tempfile::tempdir().expect("fixture root");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(root.path())
            .status()
            .expect("git init")
            .success()
    );
    let dir = root.path().join("tickets");
    fs::create_dir(&dir).expect("tickets");
    for &(id, parent, blockers, closed) in rows {
        let mut text = include_str!("../../../tests/fixtures/canonical.ticket")
            .replace("test-1", id)
            .replace("Read me", id)
            .replace("blocked_by: []", &format!("blocked_by: [{blockers}]"));
        if parent.starts_with("epic") {
            text = text.replace("type: task", "type: epic");
        }
        let parent = parent.strip_prefix("epic").unwrap_or(parent);
        if !parent.is_empty() {
            text = text.replace("parent: null", &format!("parent: {parent}"));
        }
        if closed == "backlog" {
            text = text.replace("status: open", "status: deferred");
        } else if closed == "claimed" {
            text = text.replace("status: open", "status: in_progress");
        } else if !closed.is_empty() {
            text = text
                .replace("status: open", "status: closed")
                .replace("closed: null", &format!("closed: {closed}"))
                .replace("close_reason: null", "close_reason: shipped");
        }
        fs::File::create(dir.join(format!("{id}.md")))
            .expect("ticket")
            .write_all(text.as_bytes())
            .expect("fixture");
    }
    Repository::load(root.path()).expect("repo")
}

#[test]
fn local_status_precedence_keeps_cli_lane_contract() {
    let repo = fixture(&[
        ("test-1", "epic", "", ""),
        ("test-1.1", "test-1", "test-1.2", ""),
        ("test-1.2", "test-1", "", ""),
        ("test-1.3", "test-1", "test-1.2", ""),
        ("test-1.4", "test-1", "test-1.2", "claimed"),
        ("test-1.5", "test-1", "test-1.2", "2026-12-13"),
    ]);
    let live: BTreeSet<_> = ["test-1.3", "test-1.5"].map(str::to_owned).into();
    let board = display_board(&repo, Some(&live), Scope::All, &BoardWaits::default());
    let [row] = board.rows.as_slice() else {
        panic!("expected one epic")
    };
    let lanes: Vec<_> = board
        .headers
        .iter()
        .zip(&row.cells)
        .filter(|(header, _)| header.lane != Lane::SlotWait)
        .map(|(header, cell)| {
            let [card] = cell.cards.as_slice() else {
                panic!("expected one ticket in {}", header.lane.title())
            };
            (header.lane.title(), card.ticket.id.as_str())
        })
        .collect();
    assert_eq!(
        lanes,
        [
            ("Blocked", "test-1.1"),
            ("Ready", "test-1.2"),
            ("Building", "test-1.3"),
            ("Stalled", "test-1.4"),
            ("Done", "test-1.5"),
        ]
    );
    let legacy = dashboard(&repo, Some(&live));
    assert_eq!(
        legacy.headers.each_ref().map(|h| h.lane.title()),
        ["Blocked", "Ready", "Building", "Done"]
    );
    assert_eq!(legacy.headers.each_ref().map(|h| h.count), [2, 1, 1, 1]);
    let ticket = repo.get("test-1.4").expect("claim");
    assert_eq!(
        super::super::display_state(&repo, ticket, None),
        State::Building,
        "unavailable Herdr is not evidence of a stalled claim"
    );
}

#[test]
fn unreadable_question_takes_precedence_over_a_stalled_claim_on_board() {
    let repo = fixture(&[("test-1", "", "", "claimed")]);
    let waits = BoardWaits {
        unreadable_questions: ["test-1".to_owned()].into(),
        ..BoardWaits::default()
    };
    let board = display_board(&repo, Some(&BTreeSet::new()), Scope::All, &waits);
    let [row] = board.rows.as_slice() else {
        panic!("expected one Board row")
    };
    let [blocked, _, _, _, stalled, _] = &row.cells;
    assert!(stalled.cards.is_empty());
    let [card] = blocked.cards.as_slice() else {
        panic!("expected the claimed ticket in Blocked")
    };
    assert_eq!(card.detail, "test-1 · Held · state unknown");
    assert!(matches!(card.unreadable, Some(Unreadable::Question)));
}

#[test]
fn finished_epics_require_closed_work_at_every_depth() {
    let done = "2026-12-13";
    let repo = fixture(&[
        ("test-a", "epic", "", ""),
        ("test-b", "epictest-a", "", ""),
        ("test-c", "test-b", "", done),
        ("test-d", "epic", "", ""),
        ("test-e", "epic", "", ""),
        ("test-f", "test-e", "", "backlog"),
        ("test-g", "epic", "", ""),
        ("test-h", "epictest-g", "", done),
        ("test-i", "test-h", "", ""),
        ("test-j", "epic", "", done),
        ("test-k", "test-j", "", done),
    ]);
    for (id, count) in [
        ("test-b", Some(1)),
        ("test-a", None),
        ("test-d", None),
        ("test-e", None),
        ("test-g", None),
        ("test-j", None),
        ("test-c", None),
    ] {
        assert_eq!(repo.finished_epic(id), count, "{id}");
    }
    assert!(!repo.get("test-b").unwrap().on_board());
    assert!(!repo.ready(None, None).iter().any(|t| t.id == "test-b"));
    assert!(
        projects(&repo, None)
            .iter()
            .any(|p| p.id.as_deref() == Some("test-g")
                && p.summary.group != crate::graph::EpicGroup::Finished)
    );
}

#[test]
fn project_shows_open_dependencies_and_recent_completions() {
    let repo = fixture(&[
        ("test-a", "epic", "", ""),
        ("test-b", "test-a", "test-c, test-d", ""),
        ("test-c", "test-a", "", ""),
        ("test-d", "test-a", "", "2026-12-13"),
        ("test-e", "test-a", "", "2026-12-16"),
        ("test-f", "test-a", "", "2026-12-15"),
        ("test-g", "test-a", "", "2026-12-14"),
    ]);
    let board = dashboard(&repo, None);
    assert_eq!(board.headers.each_ref().map(|h| h.count), [1, 1, 0, 4]);
    let project = &board.rows[0];
    assert_eq!(project.progress, "4 of 6 done");
    let [blocked, ready, building, done] = &project.cells;
    assert_eq!(blocked.cards[0].detail, "test-b · blocked by test-c");
    assert_eq!(
        blocked.cards[0].compact.as_deref(),
        Some("test-b · blocked by 1")
    );
    assert_eq!(ready.cards[0].detail, "test-c · unblocks 1");
    assert_eq!(building.note.as_deref(), Some("—"));
    assert_eq!(done.cards.len(), 3);
    assert_eq!(done.cards[0].detail, "test-e · closed 2026-12-16");
    assert_eq!(
        done.cards[0].compact.as_deref(),
        Some("test-e · closed 12-16")
    );
    assert_eq!(done.note.as_deref(), Some("+1 more"));
}

#[test]
fn open_projects_come_first_and_three_completions_fit_without_overflow() {
    let repo = fixture(&[
        ("test-a", "epic", "", "2026-12-16"),
        ("test-b", "epic", "", ""),
        ("test-c", "test-a", "", ""),
        ("test-d", "test-b", "", ""),
        ("test-e", "test-b", "", "2026-12-14"),
        ("test-f", "test-b", "", "2026-12-15"),
        ("test-g", "test-b", "", "2026-12-16"),
    ]);
    let board = dashboard(&repo, None);
    assert_eq!(board.rows[0].title, "test-b");
    let done = &board.rows[0].cells[3];
    assert_eq!(done.cards.len(), 3);
    assert_eq!(done.note, None);
    let graph = crate::graph::build(&repo, None, None).expect("graph");
    assert_eq!(graph.epics[0].id, "test-b");
}

#[test]
fn graph_places_isolates_last_and_routes_downward_bundles_first() {
    let repo = fixture(&[
        ("test-1", "epic", "", ""),
        ("test-2", "test-1", "", ""),
        ("test-a", "test-1", "", ""),
        ("test-b", "test-1", "", ""),
        ("test-c", "test-1", "", ""),
        ("test-d", "test-1", "test-a, test-b", ""),
        ("test-e", "test-1", "test-a, test-b, test-c", ""),
        ("test-f", "test-1", "test-b, test-c", ""),
    ]);
    let graph = crate::graph::build(&repo, None, None).expect("graph");
    let epic = &graph.epics[0];
    let row = |id: &str| {
        epic.nodes
            .iter()
            .find(|n| n.ticket.id == id)
            .expect("card")
            .row
    };
    assert_eq!(
        [row("test-a"), row("test-b"), row("test-c"), row("test-2")],
        [0, 1, 2, 3]
    );
    // f bends down, d bends up, and e is centered between its sources.
    for (target, track) in [("test-f", 0), ("test-d", 1), ("test-e", 2)] {
        let arrivals: Vec<_> = epic.edges.iter().filter(|edge| edge.to == target).collect();
        assert!(!arrivals.is_empty());
        for edge in arrivals {
            // Lines into one ticket share its lane; a straight one needs none.
            assert!(
                edge.tracks == [Some(track)] || edge.tracks == [None],
                "{target}"
            );
        }
    }
}

#[test]
fn drawer_ignores_non_directory_builds_but_reports_invalid_roots() {
    let dir = tempfile::tempdir().expect("checkout");
    let file = dir.path().join("builds");
    fs::File::create(&file).expect("file");
    assert_eq!(
        crate::graph::drawer_documents(dir.path(), "test-1").expect("no builds"),
        Vec::<String>::new()
    );
    assert!(crate::graph::drawer_documents(&file, "test-1").is_err());
}

#[test]
fn parentless_blocker_leads_ready_until_claimed() {
    let repo = fixture(&[
        ("test-1", "", "", ""),
        ("test-2", "", "", ""),
        ("test-3", "", "test-2", ""),
    ]);
    let board = dashboard(&repo, None);
    assert_eq!(board.rows[0].title, "No project");
    assert_eq!(board.rows[0].cells[1].cards[0].ticket.id, "test-2");
    let live = BTreeSet::from([String::from("test-2")]);
    assert_eq!(dashboard(&repo, Some(&live)).headers[2].count, 1);
}

#[test]
fn building_cards_show_impact_not_open_blockers() {
    let repo = fixture(&[
        ("test-1", "", "", ""),
        ("test-2", "", "test-1", ""),
        ("test-3", "", "test-2", ""),
    ]);
    let live = BTreeSet::from([String::from("test-2"), String::from("test-3")]);
    let board = dashboard(&repo, Some(&live));
    let cards = &board.rows[0].cells[2].cards;
    assert_eq!(cards[0].detail, "test-2 · unblocks 1");
    assert_eq!(cards[1].detail, "test-3");
    assert_eq!(
        board.blockers("test-2").as_deref(),
        Some("Blocked by test-1")
    );
}

#[test]
fn tile_lanes_match_the_focused_board_and_keep_finished_work() {
    let repo = fixture(&[
        ("test-a", "epic", "", ""),
        ("test-b", "test-a", "test-c", ""),
        ("test-c", "test-a", "", ""),
        ("test-d", "test-a", "", ""),
        ("test-e", "test-a", "", "2026-12-13"),
        ("test-f", "test-a", "", "2026-12-14"),
        ("test-g", "", "test-c", ""),
        ("test-h", "epic", "", ""),
        ("test-i", "test-h", "", "2026-12-14"),
    ]);
    let live = BTreeSet::from([String::from("test-d")]);
    let tiles = projects(&repo, Some(&live));
    assert_eq!(tiles.len(), 3);
    assert_eq!(tiles[0].counts, [1, 1, 1, 2]);
    assert_eq!(tiles[1].summary.group, crate::graph::EpicGroup::Finished);
    assert_eq!(
        tiles[2].summary.group,
        crate::graph::EpicGroup::CrossBlocked
    );
    for tile in tiles {
        let board = project_board(&repo, Some(&live), Scope::Project(tile.id.as_deref()));
        assert_eq!(board.rows.len(), 1);
        assert_eq!(board.headers.map(|h| h.count), tile.counts);
    }
}

#[test]
fn projects_precede_unassigned_work_and_share_counts() {
    let repo = fixture(&[
        ("test-a", "epic", "", ""),
        ("test-b", "test-a", "", ""),
        ("test-c", "epic", "", ""),
        ("test-d", "test-c", "", ""),
        ("test-e", "", "test-b, test-d", ""),
        ("test-f", "epic", "", "2026-12-14"),
        ("test-g", "test-f", "", "2026-12-13"),
    ]);
    let board = dashboard(&repo, None);
    assert_eq!(
        board.rows.iter().map(|r| r.title).collect::<Vec<_>>(),
        ["test-a", "test-c", "No project"]
    );
    assert_eq!(board.headers.each_ref().map(|h| h.count), [1, 2, 0, 1]);
    assert_eq!(
        board.rows[2].cells[0].cards[0].detail,
        "test-e · blocked by 2"
    );
    assert_eq!(
        board.blockers("test-e").as_deref(),
        Some("Blocked by test-b, test-d")
    );
    assert_eq!(
        board.finished.as_deref(),
        Some("Finished projects: test-f (1)")
    );
    assert_eq!(board.empty, None);
}

#[test]
fn completed_projects_share_one_summary_and_one_empty_message() {
    let repo = fixture(&[
        ("test-a", "epic", "", "2026-12-15"),
        ("test-b", "test-a", "", "2026-12-13"),
        ("test-c", "epic", "", "2026-12-15"),
        ("test-d", "test-c", "", "2026-12-14"),
    ]);
    let board = dashboard(&repo, None);
    assert!(board.rows.is_empty());
    assert_eq!(
        board.finished.as_deref(),
        Some("Finished projects: test-a (1) · test-c (1)")
    );
    assert_eq!(board.empty, Some("No open work."));
}
