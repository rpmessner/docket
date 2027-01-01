use super::*;

#[test]
fn graph_pan_never_reaches_the_page_tracker() {
    use gpui::NavigationDirection::Back;
    let mut s = trackpad();
    let before = s.state();
    s.swipe(Back);
    assert_ne!(s.state().pan, before.pan);
    assert_eq!(s.state().history_position, before.history_position);
    s.click_target("List");
    let list = s.state().history_position;
    assert_ne!(list, before.history_position);
    s.swipe(Back);
    assert_eq!(s.state().history_position, before.history_position);
    assert_eq!(s.state().screen, "Graph");
}

fn trackpad() -> Session {
    let mut s = Session::open();
    s.graph();
    s.shell.update(&mut s.app, |shell, _| {
        shell.graph.controls = docket_platform::graph_input::Controls::Trackpad;
    });
    let position = s.bounds("Graph surface").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s
}

fn pinch(s: &mut Session, delta: f32) {
    let position = s.bounds("Graph surface").center();
    s.dispatch(PlatformInput::Pinch(gpui::PinchEvent {
        position,
        delta,
        ..Default::default()
    }));
}

#[test]
fn graph_pinch_matches_pointer_anchored_line_zoom_and_stops_at_limits() {
    let mut s = trackpad();
    let before = s.state();
    let position = s.bounds("Graph surface").center();
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(0., 1.)),
        ..Default::default()
    }));
    let wheel = s.state();
    assert_eq!(wheel.zoom, Some(110));
    assert_ne!(wheel.pan, before.pan);
    let mut other = trackpad();
    pinch(&mut other, 0.1);
    let after = other.state();
    assert_eq!((after.zoom, after.pan), (wheel.zoom, wheel.pan));
    for (delta, expected) in [(3., 300), (0.1, 300), (-1., 25), (-0.1, 25)] {
        pinch(&mut other, delta);
        let state = other.state();
        assert_eq!(state.zoom, Some(expected));
        assert_eq!(state.selection, before.selection);
        assert_eq!(state.history_position, before.history_position);
        assert_eq!(state.history_length, before.history_length);
    }
    for _ in 0..8 {
        pinch(&mut other, 0.005);
    }
    assert_eq!(other.state().zoom, Some(26));
}

#[test]
fn graph_pan_follows_signed_pixels_including_momentum_without_travel() {
    let mut s = trackpad();
    let before = s.state();
    let [x, y] = before.pan.expect("camera");
    let position = s.bounds("Graph surface").center();
    for (dx, dy, phase, expected) in [
        (
            -12.5,
            4.,
            gpui::TouchPhase::Started,
            [x.saturating_sub(1250), y.saturating_add(400)],
        ),
        (12.5, -4., gpui::TouchPhase::Moved, [x, y]),
        (0., 0., gpui::TouchPhase::Ended, [x, y]),
        (2., 0., gpui::TouchPhase::Moved, [x.saturating_add(200), y]),
        // A horizontal page-sized stroke still belongs to the canvas.
        (
            400.,
            0.,
            gpui::TouchPhase::Started,
            [x.saturating_add(40200), y],
        ),
        (
            0.,
            0.,
            gpui::TouchPhase::Ended,
            [x.saturating_add(40200), y],
        ),
    ] {
        s.dispatch(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(dx), px(dy))),
            touch_phase: phase,
            ..Default::default()
        }));
        let after = s.state();
        assert_eq!((after.zoom, after.pan), (before.zoom, Some(expected)));
        assert_eq!(after.selection, before.selection);
        assert_eq!(after.history_position, before.history_position);
        assert_eq!(after.history_length, before.history_length);
    }
}
