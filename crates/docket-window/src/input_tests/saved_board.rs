//! Board regressions through the rendered app, not through a second move implementation.
use super::*;
use docket_core::{Repository, column::Column};
use std::path::Path;

fn board() -> Session {
    let (shell, dir) = Session::fixture_shell();
    Session::with_shell(shell, dir, 972., 595.)
}

pub(super) fn saved(root: &Path, id: &str) -> Column {
    Repository::load(root)
        .expect("read the saved repository")
        .get(id)
        .expect("ticket")
        .column()
}

fn reload(s: &mut Session, root: &Path) {
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().expect("model");
        let repo = model
            .repos
            .iter_mut()
            .find(|repo| repo.root == root)
            .expect("project");
        *repo = Repository::load(root).expect("repo").into();
    });
    s.draw();
}

fn key(s: &mut Session, name: &'static str) {
    s.list_key(name);
    s.dispatch(PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(name).expect("key"),
    }));
    s.draw();
}

pub(super) fn moved(s: &mut Session, root: &Path, id: &str, col: Column) {
    for _ in 0..100 {
        if saved(root, id) == col {
            return;
        }
        s.wait(10);
        std::thread::yield_now();
    }
    assert_eq!(saved(root, id), col);
}

#[test]
fn review_desk_overlays_the_same_four_columns_at_972() {
    let mut s = board();
    let active = [
        "Column Ready",
        "Column In progress",
        "Column Review",
        "Column Blocked",
    ];
    let before = active.map(|label| s.bounds(label));
    for pair in before.windows(2) {
        let [a, b] = pair else {
            continue;
        };
        assert!(a.right() < b.left());
        assert_eq!(a.top(), b.top());
        assert_eq!(a.bottom(), b.bottom());
    }
    assert!(s.bounds("Column Backlog").size.width < px(40.));
    assert!(s.bounds("Column Done").size.width < px(40.));
    assert!(!s.visible("Board card test-1.1"));
    assert!(!s.visible("Review desk overlay"));
    s.hit("Open Review desk");
    assert!(s.visible("Review desk overlay"));
    assert_eq!(active.map(|label| s.bounds(label)), before);
    s.list_key("escape");
    assert!(!s.visible("Review desk overlay"));
}

#[test]
fn loading_a_project_opens_the_board_without_cards_for_grouping_tickets() {
    use docket_core::column::{Actor, Change, Event, Run};
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let map = COMPLETE
        .replace("test-1", "test-2")
        .replace("labels: []", "labels: [wayfinder:map]");
    fs::File::create_new(root.join("tickets/test-2.md"))
        .expect("planning map")
        .write_all(map.as_bytes())
        .expect("write map");
    for id in ["test-1", "test-2"] {
        fs::File::create_new(root.join(format!("tickets/{id}.column.json"))).expect("old column").write_all(br#"{"from":"ready","column":"blocked","cause":"wait","actor":"coordinator","at":"2026-12-29T00:00:00Z","public_reason":"Old planning wait"}"#).expect("write column");
    }
    Repository::move_column(
        &root,
        "test-1.1",
        None,
        Change {
            actor: Actor::Owner,
            cause: Event::Schedule,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .expect("schedule card");
    let model = shell.model.as_mut().expect("model");
    let project = model
        .repos
        .iter_mut()
        .find(|repo| repo.root == root)
        .expect("alpha");
    *project = Repository::load(&root).expect("board repo").into();
    let mut s = Session::with_shell(shell, dir, 972., 595.);
    assert!(s.visible("Board card test-1.1"));
    assert!(!s.visible("Board card test-1"));
    assert!(!s.visible("Board card test-2"));
    assert!(!s.visible("Old planning wait"));
    assert!(s.visible("Column Blocked (0)"));
}

#[test]
fn the_review_desk_closes_from_the_header_row() {
    let mut s = board();
    s.hit("Open Review desk");
    let close = s.bounds("Close");
    let history = s.bounds("History");
    assert!((close.center().y - history.center().y).abs() <= px(2.));
    assert!(close.left() > history.right());
    s.hit("Close");
    assert!(!s.visible("Review desk overlay"));
}

#[test]
fn home_shows_the_same_columns_at_both_widths_in_every_scope() {
    for (width, height) in [(972., 595.), (1642., 685.)] {
        let (shell, dir) = Session::fixture_shell();
        let mut s = Session::with_shell(shell, dir, width, height);
        for all_projects in [false, true] {
            if all_projects {
                s.shell.update(&mut s.app, |shell, _| {
                    assert!(matches!(
                        shell
                            .request(Request::Send(docket_wire::Action::AllProjects))
                            .0,
                        docket_wire::Reply::State(_)
                    ));
                    assert!(matches!(
                        shell.request(Request::Send(docket_wire::Action::Home)).0,
                        docket_wire::Reply::State(_)
                    ));
                });
                s.draw();
            }
            assert_eq!(s.state().all_projects, all_projects);
            let left = s.bounds("Column Backlog").left();
            let right = s.bounds("Column Done").right();
            for label in ["Ready", "In progress", "Review", "Blocked"] {
                let bounds = s.bounds(&format!("Column {label}"));
                assert!(bounds.left() > left && bounds.right() < right, "{label}");
                assert!(bounds.size.width > px(150.), "{label} at {width}");
            }
            assert!(!s.visible("Triage"));
            assert!(!s.visible("Backlog tab"));
            assert!(!s.visible("Review desk overlay"));
        }
    }
}

#[test]
fn scrolling_one_long_column_does_not_move_the_board() {
    let mut s = board();
    let root = s.dir.path().join("alpha");
    for index in 2..30 {
        let text = COMPLETE.replace("test-1", &format!("test-{index}"));
        fs::File::create_new(root.join(format!("tickets/test-{index}.md")))
            .expect("ticket")
            .write_all(text.as_bytes())
            .expect("write");
    }
    reload(&mut s, &root);
    assert!(s.visible("Column Backlog (29)"));
    s.hit("Column Backlog");
    let viewport = s.bounds("Column Backlog");
    let other = s.bounds("Column Ready");
    let card = s.bounds("Board card test-29");
    s.scroll_at(60., -230.);
    s.draw();
    assert!(s.bounds("Board card test-29").top() < card.top());
    assert_eq!(s.bounds("Column Backlog"), viewport);
    assert_eq!(s.bounds("Column Ready"), other);
}

pub(super) fn drag_card(s: &mut Session, id: &str, destination: &str) {
    let at = s.bounds(&format!("Board card {id}")).center();
    let target = s.bounds(&format!("Column {destination}")).center();
    s.press(at.x.into(), at.y.into());
    for pos in [point(at.x, at.y + px(13.)), target] {
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: pos,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }));
        s.draw();
    }
    s.release(target.x.into(), target.y.into());
}

#[test]
fn dragging_a_backlog_card_persists_it_as_ready_and_list_and_graph_agree() {
    let mut s = board();
    let root = s.dir.path().join("alpha");
    s.hit("Column Backlog");
    drag_card(&mut s, "test-1.1", "Ready");
    moved(&mut s, &root, "test-1.1", Column::Ready);
    reload(&mut s, &root);
    s.hit("List");
    assert!(s.visible("List test-1.1 Ready"));
    let observed = s.shell.update(&mut s.app, |shell, _| {
        let repo = shell.repo().expect("project");
        let list = shell.parity_list(repo).remove("test-1.1");
        let ticket = repo.get("test-1.1").expect("ticket");
        assert_eq!(list, shell.parity_reader(repo, ticket));
        list
    });
    s.hit("Graph");
    assert!(s.visible("Graph legend Ready") || s.visible("Epic status: All"));
    let graph_state = s.shell.update(&mut s.app, |shell, _| {
        let repo = shell.repo().expect("project");
        shell
            .parity_graph(repo)
            .remove("test-1.1")
            .expect("graph card")
    });
    assert_eq!(graph_state.0, Some(crate::display_state::State::OnDeck));
    assert_eq!(observed, Some(graph_state));
}

#[test]
fn keyboard_can_choose_and_save_a_destination_from_backlog() {
    let mut s = board();
    let root = s.dir.path().join("alpha");
    s.hit("Column Backlog");
    let lane = s.bounds("Column Ready");
    key(&mut s, "tab");
    key(&mut s, "space");
    assert!(s.visible("Move test-1.1 to Ready?  ← / → choose · Enter move · Esc cancel"));
    assert_eq!(s.bounds("Column Ready"), lane);
    key(&mut s, "right");
    assert!(s.visible("Move test-1.1 to Done?  ← / → choose · Enter move · Esc cancel"));
    key(&mut s, "left");
    key(&mut s, "enter");
    assert_eq!(s.state().screen, "Home");
    assert_eq!(s.bounds("Column Ready"), lane);
    moved(&mut s, &root, "test-1.1", Column::Ready);
}
