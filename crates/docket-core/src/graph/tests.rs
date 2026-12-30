use super::*;
use std::io::Write;

fn fixture() -> (tempfile::TempDir, Repository) {
    let dir = tempfile::tempdir().unwrap();
    let tickets = dir.path().join("tickets");
    fs::create_dir(&tickets).unwrap();
    for (id, parent, blockers, status) in [
        ("test-1", None, "", "open"),
        ("test-1.1", Some("test-1"), "", "deferred"),
        ("test-1.2", Some("test-1"), "test-1.3", "deferred"),
        ("test-1.3", Some("test-1"), "", "open"),
        ("test-2", None, "", "closed"),
        ("test-2.1", Some("test-2"), "", "deferred"),
        ("test-2.2", Some("test-2"), "", "open"),
    ] {
        write_ticket(&tickets, id, parent, blockers, status);
    }
    let repo = Repository::load(dir.path()).unwrap();
    (dir, repo)
}

fn write_ticket(tickets: &Path, id: &str, parent: Option<&str>, blockers: &str, status: &str) {
    let text = include_str!("../../tests/fixtures/canonical.ticket")
        .replace("test-1", id)
        .replace("blocked_by: []", &format!("blocked_by: [{blockers}]"))
        .replace("status: open", &format!("status: {status}"));
    let text = parent.map_or_else(
        || text.replace("type: task", "type: epic"),
        |id| text.replace("parent: null", &format!("parent: {id}")),
    );
    let text = if status == "closed" {
        text.replace("closed: null", "closed: 2026-12-12")
            .replace("close_reason: null", "close_reason: Done")
    } else {
        text
    };
    fs::File::create(tickets.join(format!("{id}.md")))
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn label(repo: &Repository, id: &str) -> &'static str {
    eligibility_with_parent(repo, repo.get(id).unwrap(), None, ClosedParent::Blocks).label()
}

#[test]
fn deferred_without_an_open_blocker_is_backlog() {
    let (_dir, repo) = fixture();
    assert_eq!(label(&repo, "test-1.1"), "Backlog");
}

#[test]
fn open_blocker_wins_over_backlog() {
    let (_dir, repo) = fixture();
    assert_eq!(label(&repo, "test-1.2"), "Blocked");
}

#[test]
fn unblocked_ticket_stays_ready() {
    let (_dir, repo) = fixture();
    assert_eq!(label(&repo, "test-1.3"), "Ready");
}

#[test]
fn closed_parent_blocks_open_and_deferred_children() {
    let (_dir, repo) = fixture();
    assert_eq!(label(&repo, "test-2.1"), "Blocked");
    assert_eq!(label(&repo, "test-2.2"), "Blocked");
}

#[test]
fn foreign_blocker_must_close_before_the_diagram_shows_backlog() {
    let (dir, _repo) = fixture();
    let foreign = tempfile::tempdir().unwrap();
    let foreign_tickets = foreign.path().join("tickets");
    fs::create_dir(&foreign_tickets).unwrap();
    write_ticket(
        &dir.path().join("tickets"),
        "test-1.1",
        Some("test-1"),
        "foreign-1",
        "deferred",
    );
    for (status, expected) in [("open", "Blocked"), ("closed", "Backlog")] {
        write_ticket(&foreign_tickets, "foreign-1", None, "", status);
        let repo =
            Repository::load_with(dir.path(), Some(&[foreign.path().to_path_buf()])).unwrap();
        assert_eq!(
            diagram_state(&repo, repo.get("test-1.1").unwrap(), None).label(),
            expected
        );
    }
}

#[test]
fn an_unreadable_legacy_hold_does_not_schedule_a_card_or_change_graph() {
    let (dir, _repo) = fixture();
    assert!(
        std::process::Command::new("git")
            .arg("init")
            .arg("-q")
            .current_dir(dir.path())
            .status()
            .unwrap()
            .success()
    );
    let holds = dir.path().join(".git/docket/hold");
    fs::create_dir_all(&holds).unwrap();
    fs::File::create_new(holds.join("test-1.1"))
        .unwrap()
        .write_all(b"unreadable hold")
        .unwrap();
    let repo = Repository::load(dir.path()).unwrap();
    let ticket = repo.get("test-1.1").unwrap();
    assert_eq!(ticket.column(), crate::column::Column::Backlog);
    assert_eq!(diagram_state(&repo, ticket, None), DiagramState::Backlog);
    assert_eq!(
        fs::read(holds.join("test-1.1")).unwrap(),
        b"unreadable hold"
    );
}

#[test]
fn the_diagram_does_not_change_shared_or_serialized_state() {
    use crate::column::{Actor, Change, Event, Run};
    #[derive(serde::Deserialize)]
    struct CliNode {
        state: String,
    }

    let (dir, _) = fixture();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir.path())
            .status()
            .unwrap()
            .success()
    );
    Repository::load(dir.path()).unwrap();
    Repository::move_column(
        dir.path(),
        "test-1.3",
        None,
        Change {
            actor: Actor::Owner,
            cause: Event::Schedule,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .unwrap();
    let repo = Repository::load(dir.path()).unwrap();
    let ticket = repo.get("test-1.1").unwrap();
    assert_eq!(diagram_state(&repo, ticket, None), DiagramState::Backlog);
    assert_eq!(display_state(&repo, ticket, None), State::Blocked);
    assert_eq!(eligibility(&repo, ticket, None), State::Blocked);
    assert_eq!(
        repo.ready(None, None)
            .iter()
            .map(|t| t.id.as_str())
            .collect::<Vec<_>>(),
        ["test-1.3"]
    );

    let graph = build(&repo, Some("test-1"), None).unwrap();
    let node = graph
        .epics
        .iter()
        .flat_map(|e| &e.nodes)
        .find(|n| n.ticket.id == ticket.id)
        .unwrap();
    let json = serde_json::to_vec(node).unwrap();
    let cli_node: CliNode = serde_json::from_slice(&json).unwrap();
    assert_eq!(cli_node.state, "blocked");
}
