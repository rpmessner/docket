use super::*;
#[test]
fn pan_is_in_screen_pixels_and_zoom_keeps_the_cursor_fixed() {
    let mut view = Camera::default();
    let card = point(300, 180);
    let cursor = point(224, 247);
    view.pan(card, cursor);
    assert_eq!(view.project(card), cursor);
    for _ in 0..40 {
        view.zoom(cursor, true);
        assert_eq!(view.project(card), cursor);
    }
    assert_eq!(view.percent, 300);
    let moved = point(254, 177);
    view.pan(cursor, moved);
    assert_eq!(view.project(card), moved);
    for _ in 0..40 {
        view.zoom(moved, false);
        assert_eq!(view.project(card), moved);
    }
    assert_eq!(view.percent, 25);
}

#[test]
fn graph_pinch_keeps_the_same_card_under_the_pointer_even_when_clamped() {
    let mut camera = Camera::default();
    let card = point(300, 180);
    let cursor = point(224, 247);
    camera.pan(card, cursor);
    for (delta, percent) in [(2000, 120), (-2500, 90), (30_000, 300), (-9500, 25)] {
        camera.pinch(cursor, delta);
        assert_eq!(camera.percent, percent);
        assert_eq!(camera.project(card), cursor);
    }
}

#[test]
fn fit_obeys_both_axes_and_zoom_limits() {
    let frame = point(800, 360);
    for (extent, percent) in [
        (point(300, 200), 100),
        (point(1600, 300), 50),
        (point(800, 900), 40),
        (point(4000, 2000), 25),
    ] {
        assert_eq!(Camera::fit(frame, extent).percent, percent);
    }
}

#[test]
fn opening_keeps_the_top_left_of_oversized_attention() {
    let top_left = point(350, 120);
    let camera = Camera::opening(
        point(800, 360),
        point(1200, 1000),
        Some((top_left, point(560, 800))),
    );
    assert_eq!(camera.percent, 65);
    assert_eq!(camera.project(top_left), point(0, 0));
}
