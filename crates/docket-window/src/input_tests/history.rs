use super::*;
use gpui::NavigationDirection::{self, Back, Forward};

impl Session {
    pub(super) fn side(&mut self, direction: NavigationDirection) {
        self.side_over(direction, "Home");
    }
    pub(super) fn side_over(&mut self, direction: NavigationDirection, region: &str) {
        let position = self.bounds(region).center();
        let button = MouseButton::Navigate(direction);
        self.dispatch(PlatformInput::MouseDown(MouseDownEvent {
            position,
            button,
            click_count: 1,
            ..Default::default()
        }));
        self.dispatch(PlatformInput::MouseUp(MouseUpEvent {
            position,
            button,
            click_count: 1,
            ..Default::default()
        }));
        self.draw();
    }
}

// GPUI macOS 0.3.0 events.rs:224–248 emits only a down for an ended Swipe.
fn ended_swipe(s: &mut Session, direction: NavigationDirection) {
    let position = s.bounds("Home").center();
    s.dispatch(PlatformInput::MouseDown(MouseDownEvent {
        position,
        button: MouseButton::Navigate(direction),
        click_count: 1,
        ..Default::default()
    }));
    s.draw();
}

#[test]
fn review_desk_heading_leaves_two_finger_swipe_to_history() {
    let mut s = Session::open();
    s.hit("Triage");
    s.hit("Needs you");
    let before = s.state().history_position;
    assert!(before > 0);
    s.app.update(|cx| cx.set_global(Page(Back)));
    let position = s.bounds("Review desk").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(-40.), px(0.))),
        touch_phase: gpui::TouchPhase::Started,
        ..Default::default()
    }));
    s.draw();
    assert!(!s.visible("‹") && !s.visible("›"));
    s.bounds("Review desk");
    s.bounds("Switch queue");
    assert_eq!(s.state().history_position, before.saturating_sub(1));
}

#[test]
fn ended_swipe_moves_one_visit_without_a_mouse_up() {
    let mut s = Session::open();
    s.hit("Triage");
    s.hit("List");
    for (direction, index, tab) in [
        (Back, 1, "Triage"),
        (Back, 0, "Home"),
        (Back, 0, "Home"),
        (Forward, 1, "Triage"),
        (Forward, 2, "List"),
        (Forward, 2, "List"),
    ] {
        ended_swipe(&mut s, direction);
        let state = s.state();
        assert_eq!((state.history_position, state.history_length), (index, 3));
        assert_eq!(state.tickets, tab);
    }
}

#[test]
fn scroll_without_navigate_never_travels() {
    // GPUI drops cancelled Swipe. With tracking off we expect only scroll.
    // Cancelled scroll and momentum both look like Moved, not Navigate.
    use gpui::TouchPhase::{Ended, Moved, Started};
    let mut s = Session::open();
    s.hit("Triage");
    s.hit("List");
    ended_swipe(&mut s, Back);
    let position = s.bounds("Home").center();
    for (phase, dx) in [
        (Started, 0.),
        (Moved, 450.),
        (Moved, -450.),
        (Moved, 0.),
        (Started, 0.),
        (Moved, -600.),
        (Ended, 0.),
        (Moved, -100.),
    ] {
        s.dispatch(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            touch_phase: phase,
            ..Default::default()
        }));
        let state = s.state();
        assert_eq!((state.history_position, state.history_length), (1, 3));
        assert_eq!(state.tickets, "Triage");
    }
}

#[test]
fn map_graph_and_reader_are_distinct_visits() {
    let mut s = Session::open();
    s.graph();
    s.hit("Epic map");
    s.filter_fixture_graph("Active");
    let map = s.state();
    s.hit("tile-test-1");
    s.side_over(Back, "test-1.1");
    assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
    assert_eq!(s.state().graph_filter, map.graph_filter);
    assert_eq!(s.state().history_position, map.history_position);
    s.side_over(Forward, "tile-test-1");
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
    s.open_fixture_ticket("test-1.1");
    s.side_over(Back, "brief.md");
    assert_eq!(s.state().screen, "Graph");
    assert_eq!(s.state().ticket_selection, None);
    s.side_over(Forward, "Review desk");
    assert_eq!(s.state().screen, "GraphReading");
    s.side(Back);
    s.side(Back);
    s.side(Back);
    assert_eq!(s.state().graph_filter.as_deref(), Some("all"));
    s.side(Back);
    assert_eq!(s.state().graph_mode.as_deref(), Some("focus"));
}

#[test]
fn projects_and_combined_scope_branch_at_the_current_visit() {
    let mut s = Session::open();
    s.hit("List");
    s.hit("beta");
    s.side_over(Back, "alpha");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    assert_eq!(s.state().tickets, "List");
    s.side_over(Forward, "beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    s.hit("Project picker");
    s.hit("All projects");
    s.side(Back);
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert!(!s.state().all_projects);
    s.side(Forward);
    assert!(s.state().all_projects);
    s.side(Back);
    s.hit("Triage");
    s.side(Forward);
    assert!(!s.state().all_projects);
    assert_eq!(s.state().tickets, "Triage");
}

#[test]
fn combined_question_history_keeps_the_ticket_project() {
    let mut s = Session::open();
    let (_, id) = s.ask(None);
    let row = format!("decision alpha {id}");
    s.hit("beta");
    s.hit("Project picker");
    s.hit("All projects");
    s.hit(&row);
    assert!(s.visible("Accept"));
    s.side(Back);
    assert!(s.state().all_projects);
    assert!(s.visible(&row));
    s.side(Forward);
    assert!(s.visible("Accept"));
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    s.hit("beta");
    s.side(Back);
    assert!(s.state().all_projects);
    s.side(Forward);
    assert!(!s.state().all_projects);
}

#[test]
fn search_is_frozen_per_visit_and_picker_does_not_block_back() {
    let mut s = Session::open();
    s.hit("List");
    s.type_search("no-match");
    s.hit("Home");
    s.hit("List");
    s.list_key("escape");
    assert!(s.visible("test-1.1"));
    assert_eq!(s.state().history_length, 4);
    s.hit("Project picker");
    s.side_over(Back, "All projects");
    assert_eq!(s.state().tickets, "Home");
    assert!(!s.visible("All projects"));
    s.side(Back);
    assert_eq!(s.state().tickets, "List");
    assert!(!s.visible("test-1.1"));
    s.side(Forward);
    s.side(Forward);
    assert!(s.visible("test-1.1"));
}

#[test]
fn back_and_forward_across_backlog() {
    let mut s = Session::open();
    s.hit("Backlog tab");
    s.hit("Triage");
    s.side(Back);
    assert_eq!(s.state().tickets, "Backlog");
    s.side(Back);
    assert_eq!(s.state().tickets, "Home");
    s.side(Forward);
    assert_eq!(s.state().tickets, "Backlog");
    s.side(Forward);
    assert_eq!(s.state().tickets, "Triage");
}

#[test]
fn alt_arrows_branch_and_defer_to_the_editor() {
    let mut s = Session::open();
    s.hit("Triage");
    s.hit("Triage");
    s.hit("List");
    assert_eq!(s.state().history_length, 3);
    s.list_key("alt-left");
    assert_eq!(s.state().tickets, "Triage");
    s.list_key("alt-right");
    assert_eq!(s.state().tickets, "List");
    s.type_search("test");
    s.list_key("alt-left");
    assert_eq!(s.state().tickets, "List");
    assert_eq!(s.state().history_length, 3);
    s.side(Back);
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.side(Forward);
    let state = s.state();
    assert_eq!((state.history_length, state.history_position), (4, 3));
    assert_eq!(state.screen, "Go");
}

#[test]
fn narrow_history_restores_the_active_side_without_changing_width() {
    let mut s = Session::sized(760., 689.);
    s.hit("Triage");
    s.hit("Decisions");
    s.list_key("alt-left");
    assert_eq!(s.state().layout, "NarrowTickets");
    s.list_key("alt-right");
    assert_eq!(s.state().layout, "NarrowDecisions");
}

#[test]
fn alt_arrows_do_not_resize_the_focused_divider() {
    let mut s = Session::open();
    s.hit("Triage");
    let split = s.state().split_basis_points;
    s.list_key("f6");
    s.list_key("alt-left");
    assert_eq!(s.state().tickets, "Home");
    assert_eq!(s.state().split_basis_points, split);
}

#[test]
fn command_history_keeps_the_draft_and_leaves_option_arrows_to_text() {
    use gpui::EntityInputHandler;
    let mut s = Session::open();
    s.app
        .update(|cx| cx.set_global(docket_platform::KeyMap::Command));
    let (store, id) = s.ask(None);
    s.open_fixture_question();
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                input.focus.focus(w, cx);
                input.replace_text_in_range(None, "draft 🦀", w, cx);
            });
        })
        .expect("type answer");
    s.draw();
    s.list_key("alt-left");
    assert_eq!(s.state().history_position, 1);
    s.list_key("cmd-[");
    assert_eq!(s.state().history_position, 0);
    s.list_key("alt-right");
    assert_eq!(s.state().history_position, 0);
    s.list_key("cmd-]");
    assert_eq!(s.state().question, Some(id.clone()));
    s.shell.update(&mut s.app, |shell, cx| {
        assert_eq!(shell.inbox.editors[&id].read(cx).text, "draft 🦀");
    });
    assert!(store.show(&id).expect("question").header.answer.is_none());
}

#[test]
fn answer_editor_keeps_arrows_and_draft_across_history() {
    use gpui::EntityInputHandler;
    let mut s = Session::open();
    let (_, id) = s.ask(None);
    s.open_fixture_question();
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                input.focus.focus(w, cx);
                input.replace_text_in_range(None, "draft", w, cx);
            });
        })
        .expect("type answer");
    s.draw();
    s.list_key("alt-left");
    assert_eq!(s.state().history_position, 1);
    s.hit("beta");
    s.side(Back);
    assert_eq!(s.state().question, Some(id.clone()));
    s.shell.update(&mut s.app, |shell, cx| {
        assert_eq!(shell.inbox.editors[&id].read(cx).text, "draft");
    });
}

#[test]
fn selected_question_scroll_and_removed_target() {
    let mut s = Session::sized(860., 480.);
    let (_, id) = s.ask(None);
    s.open_fixture_question();
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.questions.set_offset(point(px(0.), px(-30.)));
    });
    s.draw();
    let offset = s.state().scroll.questions;
    assert!(offset[1] < 0.);
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.questions.set_offset(point(px(0.), px(0.)));
    });
    s.side(Back);
    s.bounds("Switch queue");
    s.side(Back);
    assert_eq!(s.state().question, Some(id));
    assert_eq!(s.state().scroll.questions, offset);
    s.side(Forward);
    s.side(Forward);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().expect("model").questions.clear();
    });
    s.draw();
    assert_eq!(s.state().history_length, 4);
    s.side(Back);
    s.bounds("Switch queue");
    s.side(Back);
    assert_eq!(s.state().history_position, 0);
    assert_eq!(s.state().question, None);
    s.side(Forward);
    s.side(Forward);
    assert_eq!(s.state().screen, "Go");
}

#[test]
fn pull_ticket_document_and_close_keep_their_return_destinations() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.hit("Pull requests");
    s.draw();
    s.hit("pull row");
    let pull = s.state().selection.expect("selected pull");
    s.open_fixture_ticket("test-1.1");
    s.hit("brief.md");
    s.hit("Close");
    s.side(Back);
    assert_eq!(s.state().decisions, "Document");
    s.side(Back);
    assert_eq!(s.state().close_to.as_deref(), Some("PullReading"));
    s.side(Back);
    assert_eq!(s.state().selection, Some(pull));
    s.side(Forward);
    s.hit("Close");
    assert_eq!(s.state().screen, "Home");
    assert_eq!(s.state().decisions, "PullReading");
}

#[test]
fn go_is_not_a_visit_and_history_does_not_replay_it() {
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .expect("git")
            .success()
    );
    s.open_fixture_ticket("test-1.1");
    s.reader_action("Approve");
    s.side(Back);
    assert_eq!(s.state().history_position, 0);
    assert_eq!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .ready_go(None, None)
            .len(),
        1
    );
    s.side(Forward);
    s.reader_action("Remove approval");
    s.side(Back);
    s.side(Forward);
    for _ in 0..2 {
        ended_swipe(&mut s, Back);
        assert_eq!(s.state().history_position, 0);
        ended_swipe(&mut s, Forward);
        assert_eq!(s.state().history_position, 1);
    }
    assert_eq!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .ready_go(None, None)
            .len(),
        0
    );
    assert_eq!(s.state().history_length, 2);
    let writes = s.records().into_iter().filter(
        |r| matches!(&r.detail, Detail::Navigation(t) if t.event == "Go" || t.event == "Ungo"),
    );
    assert_eq!(writes.count(), 2);
}

#[test]
fn bounded_history_evicts_the_oldest_place() {
    let mut s = Session::open();
    s.shell.update(&mut s.app, |shell, _| {
        for _ in 0..105 {
            shell.request(Request::Send(docket_wire::Action::Triage));
            shell.request(Request::Send(docket_wire::Action::List));
        }
    });
    s.draw();
    let state = s.state();
    assert_eq!((state.history_length, state.history_position), (200, 199));
    s.side(Back);
    assert_eq!(s.state().tickets, "Triage");
}

#[test]
fn graph_reader_and_go_return_across_repos() {
    let mut s = Session::open();
    s.graph();
    let epic = s.state().epic.expect("epic");
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.hit("read go test-1.1");
    s.hit("beta");
    s.side(Back);
    assert_eq!(s.state().epic, Some(epic));
    assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
    assert_eq!(s.state().close_to.as_deref(), Some("Go"));
    s.hit("Close");
    assert_eq!(s.state().screen, "Go");
}

#[test]
fn side_buttons_retrace_reader_close_and_repo_switch() {
    let mut s = Session::open();
    s.hit("Hide decisions");
    s.open_fixture_ticket("test-1.1");
    s.hit("Close");
    s.hit("beta");
    s.side(Back);
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    assert_eq!(s.state().layout, "Focused");
    s.side(Back);
    assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
    assert_eq!(s.state().close_to.as_deref(), Some("Focused"));
    s.side(Forward);
    assert_eq!(s.state().ticket_selection, None);
    s.side(Forward);
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
}
