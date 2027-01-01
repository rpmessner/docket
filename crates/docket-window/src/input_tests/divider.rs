use super::*;

#[test]
fn split_commands_preserve_the_preference_when_clamped() {
    use docket_wire::{Action, Reply};
    let mut s = Session::open().on_list();
    for (percent, expected, x) in [
        (Some(45), 4500, 758.),
        (Some(70), 7000, 847.),
        (None, 6500, 787.),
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
    let mut s = Session::sized(1210., 480.);
    let (_, id) = s.ask(None);
    s.open_fixture_question();
    s.hit("List");
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.questions.set_offset(point(px(0.), px(-30.)));
    });
    s.draw();
    let before = s.state();
    assert!(before.scroll.questions[1] < 0.);
    s.open_fixture_ticket("test-1.1");
    s.press(787., 350.);
    s.drag_to(820.);
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position: point(px(985.), px(350.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(12.))),
        ..Default::default()
    }));
    s.release(820., 350.);
    assert_eq!(s.divider_x(), px(820.));
    let after = s.state();
    assert_eq!(after.ticket_selection.as_deref(), Some("test-1.1"));
    assert_eq!(after.decisions, "Ticket");
    s.hit("Close");
    let restored = s.state();
    assert_eq!(restored.question, Some(id));
    assert_eq!(restored.scroll.questions, before.scroll.questions);
}

#[test]
fn reader_escape_cancels_the_drag_before_closing_the_ticket() {
    for tab in ["List", "Graph"] {
        let mut s = Session::open();
        if tab == "Graph" {
            s.link_fixture_ticket();
        }
        s.hit(tab);
        s.open_fixture_ticket("test-1.1");
        s.press(787., 350.);
        s.drag_to(775.);
        assert_eq!(s.divider_x(), px(775.));
        s.list_key("escape");
        s.release(775., 350.);
        assert_eq!(s.divider_x(), px(787.));
        assert_eq!(s.state().layout, "SplitReading");
        s.list_key("f6");
        s.list_key("left");
        assert_eq!(s.divider_x(), px(777.));
        s.list_key("escape");
        assert_eq!(s.state().decisions, "Questions");
        assert_eq!(s.divider_x(), px(777.));
    }
}

#[test]
fn reading_from_focus_uses_and_restores_the_split() {
    let mut s = Session::open().on_list();
    s.hit("Hide decisions");
    s.open_fixture_ticket("test-1.1");
    assert_eq!(s.state().layout, "ReadingFromFocus");
    s.press(787., 350.);
    s.drag_to(775.);
    s.release(775., 350.);
    assert_eq!(s.divider_x(), px(775.));
    s.hit("Close");
    assert_eq!(s.state().layout, "Focused");
    s.hit("Show decisions");
    assert_eq!(s.divider_x(), px(775.));
}

impl Session {
    fn restart(mut self, width: f32) -> Self {
        let mut shell = Shell::empty(Some(Journal(self.dir.path().into())));
        shell.model = self.shell.update(&mut self.app, |s, _| s.model.take());
        Self::with_shell(shell, self.dir, width, 720.).on_list()
    }
    pub(super) fn drag_to(&mut self, x: f32) {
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
fn decision_strip_keeps_font_and_height_during_resize() {
    let mut s = Session::sized(1260., 720.).on_list();
    s.press(819., 350.);
    let mut baseline = None;
    for x in [769., 770., 771., 960.] {
        s.drag_to(x);
        assert_eq!(s.divider_x(), px(x));
        let font = s.app.update(|cx| cx.global::<Targets>().1["Review desk"]);
        assert_eq!(*baseline.get_or_insert(font), font);
        let header = s.bounds("Decision strip");
        for control in ["Review desk", "Switch queue", "History"] {
            let b = s.bounds(control);
            assert!(b.left() >= header.left() && b.right() <= header.right());
            assert!(b.bottom() <= header.bottom());
        }
    }
    s.release(960., 350.);
}

#[test]
fn desk_heading_stays_visible_across_scroll_drag_and_resize() {
    let mut s = Session::open().on_list();
    s.hit("Needs you");
    let position = s.bounds("Review desk").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(-40.), px(0.))),
        ..Default::default()
    }));
    s.draw();
    s.bounds("Review desk");
    assert!(!s.visible("‹"));
    assert!(!s.visible("›"));
    s.press(position.x.into(), position.y.into());
    let mut moved = position;
    moved.x -= px(35.);
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: moved,
        pressed_button: Some(MouseButton::Left),
        ..Default::default()
    }));
    s.draw();
    s.release(moved.x.into(), moved.y.into());
    s.bounds("Review desk");
    s.bounds("Switch queue");
    s.press(787., 350.);
    s.drag_to(840.);
    s.release(840., 350.);
    s.bounds("Review desk");
    assert!(!s.visible("‹"));
}

#[test]
fn panel_edges_follow_the_active_side_and_reader() {
    let mut s = Session::sized(1198., 828.);
    let t = s.window_theme();
    for (hit, right) in [
        ("List", false),
        ("Questions", true),
        ("List", false),
        ("test-1.1", true),
    ] {
        s.hit(hit);
        let gap = s.bounds("Divider");
        assert_eq!(gap.size.width, px(8.));
        assert_eq!(gap.center().x, px(779.));
        let png = s.shell.update(&mut s.app, |shell, _| {
            shell.scale = 1.;
            shell.shot().unwrap()
        });
        let frame = image::load_from_memory(&png).unwrap().to_rgb8();
        let (left, right) = if right {
            (t.border, t.accent)
        } else {
            (t.accent, t.border)
        };
        let ticket_edge = u32::from(s.bounds("Ticket header").left()).saturating_sub(1);
        for (x, color) in [
            (ticket_edge, left),
            (774, left),
            (783, right),
            (1191, right),
        ]
        .into_iter()
        .chain((775..783).map(|x| (x, t.well)))
        {
            let [_, red, green, blue] = color.to_be_bytes();
            assert_eq!(
                frame.get_pixel(x, 400).0,
                [red, green, blue],
                "{hit} at {x}"
            );
        }
    }
}

#[test]
fn divider_drag_clamps_live_and_cancel_restores_start() {
    let mut s = Session::open().on_list();
    assert_eq!(s.divider_x(), px(787.));
    s.press(784., 350.);
    s.drag_to(772.);
    assert_eq!(s.divider_x(), px(775.));
    s.drag_to(20.);
    assert_eq!(s.divider_x(), px(758.));
    s.drag_to(1170.);
    assert_eq!(s.divider_x(), px(910.));
    s.list_key("escape");
    s.release(1170., 350.);
    assert_eq!(s.divider_x(), px(787.));
}

#[test]
fn divider_remembers_share_and_double_click_resets_it() {
    let mut s = Session::open().on_list();
    s.press(787., 350.);
    s.drag_to(847.);
    s.release(847., 350.);
    s.hit("Hide decisions");
    s.hit("Show decisions");
    assert_eq!(s.divider_x(), px(847.));
    let mut s = s.restart(800.);
    assert_eq!(s.state().layout, "NarrowTickets");
    let mut s = s.restart(1500.);
    assert_eq!(s.divider_x(), px(1050.));
    s.dispatch(PlatformInput::MouseDown(MouseDownEvent {
        position: point(px(1050.), px(350.)),
        click_count: 2,
        ..Default::default()
    }));
    s.release(1050., 350.);
    assert_eq!(s.divider_x(), px(975.));
    assert_eq!(s.restart(1210.).divider_x(), px(787.));
}

impl Session {
    fn rendered_split() -> Self {
        let app = HeadlessAppContext::with_platform(
            docket_platform::headless_text_system(),
            std::sync::Arc::new(()),
            docket_platform::current_headless_renderer,
        );
        let (shell, dir) = Session::fixture_shell();
        Self::with_app(app, shell, dir, 1198., 674.).on_list()
    }

    fn assert_resize_cursor(&mut self) {
        let state = self.app.update(|cx| cx.debug_state());
        assert_eq!(state["windows"][0]["cursor_style"], "ResizeColumn");
    }

    fn assert_gap(&mut self, ring: bool) {
        // The focus border insets the hit bounds, but the center stays put.
        let left = u32::from(self.divider_x()).saturating_sub(crate::theme::Theme::HALF_GAP);
        let scale = self
            .app
            .update_window(self.handle.into(), |_, w, _| w.scale_factor())
            .unwrap();
        let frame = docket_platform::headless_frame(&mut self.app, self.handle.into()).unwrap();
        let t = self.window_theme();
        let check = |x: gpui::Pixels, ink: u32| {
            let [_, red, green, blue] = ink.to_be_bytes();
            let pixel = frame.get_pixel(x.scale(scale).into(), px(350.).scale(scale).into());
            assert_eq!(pixel.0, [red, green, blue, 255], "{x:?}");
        };
        let ticket_edge = u32::from(self.bounds("Ticket header").left()).saturating_sub(1);
        check(gpui::Pixels::from(ticket_edge), t.accent);
        for offset in 0..8 {
            if !ring || matches!(offset, 0 | 7) {
                check(
                    gpui::Pixels::from(f64::from(left.saturating_add(offset))),
                    if ring { t.foreground } else { t.well },
                );
            }
        }
    }
}

#[test]
fn divider_hover_only_changes_the_cursor() {
    let mut s = Session::rendered_split();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(779.), px(350.)),
        ..Default::default()
    }));
    s.draw();
    s.assert_resize_cursor();
    s.assert_gap(false);
}

#[test]
fn divider_click_leaves_no_ring() {
    let mut s = Session::rendered_split();
    s.click(779., 350.);
    s.assert_gap(false);
}

#[test]
fn divider_drag_only_changes_the_cursor_and_width() {
    let mut s = Session::rendered_split();
    s.press(779., 350.);
    s.drag_to(769.);
    assert_eq!(s.divider_x(), px(769.));
    s.assert_resize_cursor();
    s.assert_gap(false);
}

#[test]
fn divider_release_saves_width_without_leaving_a_ring() {
    let mut s = Session::rendered_split();
    s.press(779., 350.);
    s.drag_to(769.);
    s.release(769., 350.);
    s.assert_gap(false);
    let mut s = s.restart(658.);
    assert_eq!(s.state().layout, "NarrowTickets");
    assert!(!s.visible("Divider"));
    assert_eq!(s.restart(1198.).divider_x(), px(769.));
}

#[test]
fn divider_keyboard_ring_is_distinct_from_the_active_edge() {
    for key in ["f6", "tab"] {
        let mut s = Session::rendered_split();
        if key == "tab" {
            s.list_key("f6");
            s.list_key("shift-tab");
            s.assert_gap(false);
        }
        s.list_key(key);
        s.assert_gap(true);
        s.list_key("left");
        assert_eq!(s.divider_x(), px(769.));
        s.list_key("right");
        assert_eq!(s.divider_x(), px(779.));
        s.press(779., 350.);
        s.drag_to(769.);
        s.list_key("escape");
        s.release(769., 350.);
        assert_eq!(s.divider_x(), px(779.));
    }
}

#[test]
fn divider_keyboard_and_lost_pointer() {
    let mut s = Session::open().on_list();
    s.list_key("f6");
    s.list_key("left");
    assert_eq!(s.divider_x(), px(777.));
    s.list_key("right");
    assert_eq!(s.divider_x(), px(787.));
    s.press(787., 350.);
    s.drag_to(775.);
    s.dispatch(PlatformInput::MouseExited(gpui::MouseExitEvent::default()));
    s.draw();
    assert_eq!(s.divider_x(), px(787.));
}

#[test]
fn divider_refits_an_untouched_graph() {
    let mut s = Session::open();
    s.graph();
    let before = s.state().pan;
    s.press(787., 350.);
    s.drag_to(775.);
    s.release(775., 350.);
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
    let surface = s.bounds("Graph surface");
    s.press(surface.center().x.into(), 300.);
    s.drag_to(480.);
    s.drag_to(787.);
    s.release(787., 350.);
    assert_eq!(s.divider_x(), px(787.));
    let pan = s.state().pan;
    assert!(
        s.records()
            .iter()
            .any(|r| matches!(r.detail, Detail::DragEnd { .. }))
    );
    s.press(786., 350.);
    s.drag_to(774.);
    s.release(774., 350.);
    assert_eq!(s.divider_x(), px(775.));
    assert_eq!(s.state().pan, pan);
    assert_eq!(
        s.records()
            .iter()
            .filter(|r| matches!(r.detail, Detail::Gesture(_)))
            .count(),
        1
    );
}
