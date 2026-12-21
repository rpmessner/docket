//! Edge scroll cues for vertically scrolling panes.
use crate::theme::Theme;
use gpui::{
    Bounds, Div, ListState, Pixels, ScrollHandle, UniformListScrollHandle, canvas, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px, rgba, size,
};

const TOP_FADE_HEIGHT: u32 = 14;
const BOTTOM_FADE_HEIGHT: u32 = 28;
const BOTTOM_SHADOW_HEIGHT: u32 = 10;
const HANDLE_WIDTH: u32 = 36;
const HANDLE_HEIGHT: u32 = 3;
const HANDLE_BOTTOM_OFFSET: u32 = 7;
const MIN_HANDLE_HEIGHT: u32 = 10;
const MIN_HANDLE_WIDTH: u32 = 12;
/// Overflow below this many pixels is rounding, not content: no cue.
const MIN_OVERFLOW: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Edges {
    pub(crate) top: bool,
    pub(crate) bottom: bool,
}

fn px_u32(n: u32) -> Pixels {
    Pixels::from(f64::from(n))
}

pub(crate) fn edges(max_y: u32, offset_y: Pixels) -> Edges {
    if max_y < MIN_OVERFLOW {
        return Edges {
            top: false,
            bottom: false,
        };
    }
    let scrolled_y = if offset_y < px(0.) {
        u32::from(offset_y.abs())
    } else {
        0
    };
    Edges {
        top: scrolled_y > 0,
        bottom: scrolled_y < max_y,
    }
}

pub(crate) fn handle_rect(bounds: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    let vw = u32::from(bounds.size.width);
    let vh = u32::from(bounds.size.height);
    if vh < MIN_HANDLE_HEIGHT || vw < MIN_HANDLE_WIDTH {
        return None;
    }
    let bar_w = HANDLE_WIDTH.min(vw);
    let x = u32::from(bounds.left()).saturating_add(vw.saturating_sub(bar_w) / 2);
    let y = u32::from(bounds.bottom()).saturating_sub(HANDLE_BOTTOM_OFFSET);
    Some(Bounds::new(
        point(px_u32(x), px_u32(y)),
        size(px_u32(bar_w), px_u32(HANDLE_HEIGHT)),
    ))
}

fn paint_fade(
    window: &mut gpui::Window,
    bounds: Bounds<Pixels>,
    bg: u32,
    height: u32,
    at_top: bool,
) {
    let vh = u32::from(bounds.size.height);
    let h = height.min(vh);
    let y = if at_top {
        u32::from(bounds.top())
    } else {
        u32::from(bounds.bottom()).saturating_sub(h)
    };
    let rect = Bounds::new(
        point(bounds.left(), px_u32(y)),
        size(bounds.size.width, px_u32(h)),
    );
    let transparent = rgba(bg << 8);
    let solid = rgba((bg << 8) | 0xf0);
    let gradient = if at_top {
        linear_gradient(
            180.,
            linear_color_stop(solid, 0.),
            linear_color_stop(transparent, 1.),
        )
    } else {
        linear_gradient(
            180.,
            linear_color_stop(transparent, 0.),
            linear_color_stop(solid, 1.),
        )
    };
    window.paint_quad(fill(rect, gradient));
}

fn paint_bottom_cue(window: &mut gpui::Window, bounds: Bounds<Pixels>, bg: u32, t: Theme) {
    paint_fade(window, bounds, bg, BOTTOM_FADE_HEIGHT, false);
    let vh = u32::from(bounds.size.height);
    let shadow_h = BOTTOM_SHADOW_HEIGHT.min(vh);
    let shadow_y = u32::from(bounds.bottom()).saturating_sub(shadow_h);
    let shadow_rect = Bounds::new(
        point(bounds.left(), px_u32(shadow_y)),
        size(bounds.size.width, px_u32(shadow_h)),
    );
    let dark_tint = if t.is_light() {
        0x0000_0016_u32
    } else {
        0x0000_0040_u32
    };
    let shadow = linear_gradient(
        180.,
        linear_color_stop(rgba(0), 0.),
        linear_color_stop(rgba(dark_tint), 1.),
    );
    window.paint_quad(fill(shadow_rect, shadow));

    if let Some(bar_rect) = handle_rect(bounds) {
        window.paint_quad(fill(bar_rect, rgba((t.muted << 8) | 0xaa)).corner_radii(px(1.5)));
    }
}

fn paint_edges(window: &mut gpui::Window, bounds: Bounds<Pixels>, state: Edges, bg: u32, t: Theme) {
    if u32::from(bounds.size.height) == 0 {
        return;
    }
    if state.top {
        paint_fade(window, bounds, bg, TOP_FADE_HEIGHT, true);
    }
    if state.bottom {
        paint_bottom_cue(window, bounds, bg, t);
    }
}

fn paint_for(
    window: &mut gpui::Window,
    bounds: Bounds<Pixels>,
    handle: &ScrollHandle,
    bg: u32,
    t: Theme,
) {
    paint_edges(
        window,
        bounds,
        edges(u32::from(handle.max_offset().y), handle.offset().y),
        bg,
        t,
    );
}

pub(crate) fn wrap_fitted(
    content: impl IntoElement,
    handle: &ScrollHandle,
    bg: u32,
    t: Theme,
) -> Div {
    let handle = handle.clone();
    div()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .child(content)
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| paint_for(window, bounds, &handle, bg, t),
            )
            .absolute()
            .inset_0(),
        )
}

pub(crate) fn wrap(content: impl IntoElement, handle: &ScrollHandle, bg: u32, t: Theme) -> Div {
    wrap_fitted(content, handle, bg, t).flex_1()
}

pub(crate) fn wrap_list(
    content: impl IntoElement,
    handle: &UniformListScrollHandle,
    bg: u32,
    t: Theme,
) -> Div {
    let handle = handle.clone();
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(content)
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let base = handle.0.borrow().base_handle.clone();
                    paint_for(window, bounds, &base, bg, t);
                },
            )
            .absolute()
            .inset_0(),
        )
}

pub(crate) fn wrap_variable_list(
    content: impl IntoElement,
    state: &ListState,
    bg: u32,
    t: Theme,
) -> Div {
    let state = state.clone();
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(content)
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let edges = edges(
                        u32::from(state.max_offset_for_scrollbar().y),
                        state.scroll_px_offset_for_scrollbar().y,
                    );
                    paint_edges(window, bounds, edges, bg, t);
                },
            )
            .absolute()
            .inset_0(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fitting_pane_shows_neither_edge() {
        assert_eq!(
            edges(0, px(0.)),
            Edges {
                top: false,
                bottom: false,
            }
        );
    }

    #[test]
    fn sub_pixel_overflow_counts_as_fitting() {
        // On macOS at 2x, a list that fits can settle 1.5px taller than its pane.
        for max_y in [1, MIN_OVERFLOW - 1] {
            assert_eq!(
                edges(max_y, px(0.)),
                Edges {
                    top: false,
                    bottom: false,
                }
            );
        }
        assert_eq!(
            edges(MIN_OVERFLOW, px(0.)),
            Edges {
                top: false,
                bottom: true,
            }
        );
    }

    #[test]
    fn overflowing_pane_tracks_top_middle_and_bottom_scroll_positions() {
        assert_eq!(
            edges(120, px(0.)),
            Edges {
                top: false,
                bottom: true,
            }
        );
        assert_eq!(
            edges(120, px(-40.)),
            Edges {
                top: true,
                bottom: true,
            }
        );
        assert_eq!(
            edges(120, px(-120.)),
            Edges {
                top: true,
                bottom: false,
            }
        );
        assert_eq!(
            edges(120, px(-140.)),
            Edges {
                top: true,
                bottom: false,
            }
        );
    }

    #[test]
    fn handle_mark_centers_near_bottom_and_clamps_small_panes() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(200.), px(300.)));
        assert_eq!(
            handle_rect(bounds),
            Some(Bounds::new(point(px(92.), px(313.)), size(px(36.), px(3.))))
        );

        let narrow = Bounds::new(point(px(10.), px(20.)), size(px(20.), px(300.)));
        assert_eq!(
            handle_rect(narrow),
            Some(Bounds::new(point(px(10.), px(313.)), size(px(20.), px(3.))))
        );

        let tiny_h = Bounds::new(point(px(10.), px(20.)), size(px(200.), px(9.)));
        assert_eq!(handle_rect(tiny_h), None);

        let tiny_w = Bounds::new(point(px(10.), px(20.)), size(px(11.), px(300.)));
        assert_eq!(handle_rect(tiny_w), None);
    }
}
