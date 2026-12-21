//! Translate GPUI input only for the graph canvas, not other scrollers.
use gpui::{PinchEvent, Pixels, Point, ScrollDelta, ScrollEvent, px};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controls {
    Wheel,
    Trackpad,
}

pub const NATIVE: Controls = if cfg!(target_os = "macos") {
    Controls::Trackpad
} else {
    Controls::Wheel
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    /// Relative magnification, in ten-thousandths of the current scale.
    Pinch {
        position: Point<Pixels>,
        basis_points: i64,
    },
    /// Signed screen translation in hundredths of a logical pixel.
    Pan(Point<i64>),
    Wheel {
        position: Point<Pixels>,
        inward: bool,
    },
}

fn scaled(value: f32, scale: f32) -> i64 {
    let magnitude = i64::from(u32::from(px(value.abs().mul_add(scale, 0.).round())));
    if value.is_sign_negative() {
        magnitude.saturating_neg()
    } else {
        magnitude
    }
}

impl Controls {
    #[must_use]
    pub fn pinch(self, event: &PinchEvent) -> Option<Input> {
        if self != Self::Trackpad || !event.delta.is_finite() {
            return None;
        }
        let basis_points = scaled(event.delta, 10_000.);
        (basis_points != 0).then_some(Input::Pinch {
            position: event.position,
            basis_points,
        })
    }

    #[must_use]
    pub fn scroll(self, event: &ScrollEvent) -> Option<Input> {
        if self == Self::Trackpad
            && let ScrollDelta::Pixels(delta) = event.delta
        {
            // AppKit has already applied the user's scroll direction, including momentum.
            let pan = delta.map(|v| scaled(v.into(), 100.));
            return (pan != Point::default()).then_some(Input::Pan(pan));
        }
        let dy = event.delta.pixel_delta(px(20.)).y;
        (dy != px(0.)).then_some(Input::Wheel {
            position: event.position,
            inward: dy > px(0.),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::point;

    #[test]
    fn graph_native_input() {
        let scroll = ScrollEvent {
            delta: ScrollDelta::Pixels(point(px(1.), px(-2.5))),
            ..Default::default()
        };
        let pinch = PinchEvent {
            delta: -0.1,
            ..Default::default()
        };
        #[cfg(target_os = "macos")]
        {
            assert_eq!(NATIVE.scroll(&scroll), Some(Input::Pan(point(100, -250))));
            assert_eq!(
                NATIVE.pinch(&pinch),
                Some(Input::Pinch {
                    position: pinch.position,
                    basis_points: -1000
                })
            );
        }
        #[cfg(not(target_os = "macos"))]
        {
            assert_eq!(
                NATIVE.scroll(&scroll),
                Some(Input::Wheel {
                    position: scroll.position,
                    inward: false
                })
            );
            assert_eq!(NATIVE.pinch(&pinch), None);
        }
    }
}
