use super::*;

#[test]
fn split_commands_preserve_the_preference_when_clamped() {
    use docket_wire::{Action, Reply};
    let mut s = Session::open();
    for (percent, expected, x) in [
        (Some(45), 4500, 548.),
        (Some(60), 6000, 600.),
        (None, 6500, 650.),
    ] {
        let reply = s.shell.update(&mut s.app, |shell, _| {
            shell.request(Request::Send(Action::Split(percent))).0
        });
        assert!(matches!(reply, Reply::State(state) if state.split_basis_points == expected));
        s.draw();
        assert_eq!(s.divider_x(), px(x));
    }
}

#[test]
fn dragging_keeps_question_scroll_and_both_selections() {
    let mut s = Session::sized(1000., 480.);
    let (_, id) = s.ask(None);
    s.draw();
    s.hit("List");
    s.hit("test-1.1");
    s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(docket_wire::Action::Question(id.clone())));
        shell.scroll.questions.set_offset(point(px(0.), px(-30.)));
    });
    s.draw();
    let before = s.state();
    assert!(before.scroll.questions[1] < 0.);
    s.press(650., 350.);
    s.drag_to(680.);
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position: point(px(820.), px(350.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(12.))),
        ..Default::default()
    }));
    s.release(680., 350.);
    assert_eq!(s.divider_x(), px(680.));
    let after = s.state();
    assert_eq!(after.ticket_selection.as_deref(), Some("test-1.1"));
    assert_eq!(after.question, Some(id));
    assert_eq!(after.scroll.questions, before.scroll.questions);
}

impl Session {
    fn restart(mut self, width: f32) -> Self {
        let mut shell = Shell::empty(Some(Journal(self.dir.path().into())));
        shell.model = self.shell.update(&mut self.app, |s, _| s.model.take());
        Self::with_shell(shell, self.dir, width, 720.)
    }
    fn drag_to(&mut self, x: f32) {
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(x), px(350.)),
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }));
        self.draw();
    }
    fn divider_x(&mut self) -> gpui::Pixels {
        self.bounds("Divider").center().x
    }
}

#[test]
fn divider_drag_clamps_live_and_cancel_restores_start() {
    let mut s = Session::open();
    assert_eq!(s.divider_x(), px(650.));
    s.press(647., 350.);
    s.drag_to(597.);
    assert_eq!(s.divider_x(), px(600.));
    s.drag_to(20.);
    assert_eq!(s.divider_x(), px(548.));
    s.drag_to(970.);
    assert_eq!(s.divider_x(), px(700.));
    s.list_key("escape");
    s.release(970., 350.);
    assert_eq!(s.divider_x(), px(650.));
}

#[test]
fn divider_remembers_share_and_double_click_resets_it() {
    let mut s = Session::open();
    s.press(650., 350.);
    s.drag_to(600.);
    s.release(600., 350.);
    s.hit("Focus tickets");
    s.hit("Show decisions");
    assert_eq!(s.divider_x(), px(600.));
    let mut s = s.restart(800.);
    assert_eq!(s.state().layout, "NarrowTickets");
    let mut s = s.restart(1500.);
    assert_eq!(s.divider_x(), px(900.));
    s.dispatch(PlatformInput::MouseDown(MouseDownEvent {
        position: point(px(900.), px(350.)),
        click_count: 2,
        ..Default::default()
    }));
    s.release(900., 350.);
    assert_eq!(s.divider_x(), px(975.));
    assert_eq!(s.restart(1000.).divider_x(), px(650.));
}

#[test]
fn divider_keyboard_and_lost_pointer() {
    let mut s = Session::open();
    s.list_key("f6");
    s.list_key("left");
    assert_eq!(s.divider_x(), px(640.));
    s.list_key("right");
    assert_eq!(s.divider_x(), px(650.));
    s.press(650., 350.);
    s.drag_to(600.);
    s.dispatch(PlatformInput::MouseExited(gpui::MouseExitEvent::default()));
    s.draw();
    assert_eq!(s.divider_x(), px(650.));
}

#[test]
fn divider_refits_an_untouched_graph() {
    let mut s = Session::open();
    s.graph();
    let before = s.state().pan;
    s.press(650., 350.);
    s.drag_to(600.);
    s.release(600., 350.);
    assert_ne!(s.state().pan, before);
    assert!(
        !s.records()
            .iter()
            .any(|r| matches!(r.detail, Detail::Gesture(_)))
    );
}

#[test]
fn divider_and_graph_never_share_a_drag() {
    let mut s = Session::open();
    s.graph();
    s.press(200., 300.);
    s.drag_to(300.);
    s.drag_to(650.);
    s.release(650., 350.);
    assert_eq!(s.divider_x(), px(650.));
    let pan = s.state().pan;
    assert!(
        s.records()
            .iter()
            .any(|r| matches!(r.detail, Detail::DragEnd { .. }))
    );
    s.press(649., 350.);
    s.drag_to(599.);
    s.release(599., 350.);
    assert_eq!(s.divider_x(), px(600.));
    assert_eq!(s.state().pan, pan);
    assert_eq!(
        s.records()
            .iter()
            .filter(|r| matches!(r.detail, Detail::Gesture(_)))
            .count(),
        1
    );
}
