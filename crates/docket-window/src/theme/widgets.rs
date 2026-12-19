use super::Theme;
use gpui::{
    Animation, AnimationExt, App, Div, FontWeight, Transformation, div, prelude::*, px, radians,
    rgb,
};

// A capture creates its own GPUI app and text system, even in the same process.
struct UiFont(&'static str);
impl gpui::Global for UiFont {}

const GEIST: &[u8] = include_bytes!("../assets/Geist.ttf");

#[cfg(test)]
pub(crate) fn pin_input_font(cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![std::borrow::Cow::Borrowed(GEIST)])
        .expect("register bundled Geist for input tests");
    cx.set_global(UiFont("Geist"));
}

pub(crate) fn ui_font(cx: &App) -> &'static str {
    cx.try_global::<UiFont>()
        .map_or(".SystemUIFont", |font| font.0)
}

pub(crate) fn font(cx: &mut App) -> &'static str {
    let _: &str = mono(cx);
    if !cx.has_global::<UiFont>() {
        let loaded = docket_platform::bundled_ui_font().filter(|_| {
            cx.text_system()
                .add_fonts(vec![std::borrow::Cow::Borrowed(GEIST)])
                .is_ok()
        });
        cx.set_global(UiFont(loaded.unwrap_or(".SystemUIFont")));
    }
    cx.global::<UiFont>().0
}

// One full turn of the Building glyph, matched to the working indicator sampled
// in evidence/herdr-sample.md (a 10-frame cycle at ~80 ms per frame).
const BUILDING_TURN: std::time::Duration = std::time::Duration::from_millis(800);
// Frame cap for the turn: the window repaints at most this often while only
// Building glyphs animate. Each turn still takes BUILDING_TURN.
const BUILDING_FPS: f32 = 8.;

// The turn in ten steps of 36 degrees: (animation progress from, angle in radians).
// Literal values keep float arithmetic out of the window crate.
const BUILDING_POSES: [(f32, f32); 10] = [
    (0.0, 0.0),
    (0.1, 0.6283),
    (0.2, 1.2566),
    (0.3, 1.8850),
    (0.4, 2.5133),
    (0.5, std::f32::consts::PI),
    (0.6, 3.7699),
    (0.7, 4.3982),
    (0.8, 5.0265),
    (0.9, 5.6549),
];

// The Building glyph turns through gpui's synced animation: the phase comes from the
// app's shared clock, and gpui draws the starting pose under reduced motion, so the
// glyph stays still. A timed transform is only moved by gpui's frame loop, which a
// headless window never runs, so the turn could not be observed in a test.
fn building_turn(svg: gpui::Svg, progress: f32) -> gpui::Svg {
    let angle = BUILDING_POSES
        .iter()
        .rev()
        .find(|(from, _)| progress >= *from)
        .map_or(0.0, |(_, angle)| *angle);
    svg.with_transformation(Transformation::rotate(radians(angle)))
}

static PROSE_FONTS: std::sync::OnceLock<(&'static str, &'static str)> = std::sync::OnceLock::new();

pub(crate) fn mono(cx: &App) -> &'static str {
    prose_fonts(cx).0
}

pub(crate) fn mono_cached() -> &'static str {
    PROSE_FONTS.get().map_or("monospace", |(mono, _)| *mono)
}

pub(crate) fn prose_fonts(cx: &App) -> (&'static str, &'static str) {
    *PROSE_FONTS.get_or_init(|| docket_platform::prose_fonts(&cx.text_system().all_font_names()))
}

macro_rules! icons {
    ($($name:ident => $file:literal),+ $(,)?) => {
        #[derive(Clone, Copy)]
        pub(crate) enum Icon { $($name),+ }
        impl Icon {
            pub(crate) fn draw(self, size: f32, color: u32) -> gpui::Svg {
                let bytes: &[u8] = match self {
                    $(Self::$name => include_bytes!(concat!("../assets/",$file,".svg"))),+
                };
                gpui::svg().data(bytes).size(px(size)).flex_none().text_color(rgb(color))
            }
        }
    };
}
icons! {
    ZoomIn => "zoom-in", ZoomOut => "zoom-out", Scan => "scan",
    Check => "check", Down => "chevron-down", Left => "chevron-left", Right => "chevron-right",
    Approved => "circle-check", Files => "files", Document => "file-text",
    Branch => "git-branch", Conflict => "git-compare",
    Github => "github", Layers => "layers", Working => "loader-circle", Question => "messages-square",
    ExternalLink => "external-link", Pin => "pin", PinOff => "pin-off",
    Monitor => "monitor", Refresh => "refresh-cw", Server => "server", Square => "square",
    PanelRightClose => "panel-right-close", PanelRightOpen => "panel-right-open",
    Pen => "square-pen", Terminal => "terminal", Error => "x",
    Plus => "plus", Minus => "minus",
    Clipboard => "clipboard", Scissors => "scissors",
}

impl Theme {
    pub(crate) fn pill(self, color: u32) -> Div {
        div()
            .flex()
            .items_center()
            .flex_none()
            .h(px(18.))
            .px(px(6.))
            .rounded(px(5.))
            .text_size(px(10.5))
            .line_height(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(rgb(self.wash(color, 15)))
            .text_color(rgb(color))
    }

    pub(crate) fn monogram(name: &str) -> String {
        let mut parts = name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|part| !part.is_empty());
        let Some(first) = parts.next() else {
            return String::new();
        };
        let mut chars = first.chars();
        let Some(lead) = chars.next() else {
            return String::new();
        };
        let second = if let Some(next_part) = parts.next() {
            next_part.chars().next()
        } else {
            let tail: Vec<char> = chars.collect();
            tail.iter()
                .copied()
                .find(|c| c.is_uppercase())
                .or_else(|| {
                    tail.iter()
                        .copied()
                        .find(|c| !matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u'))
                })
                .or_else(|| tail.first().copied())
        };
        let mut out = String::new();
        out.push(lead.to_ascii_uppercase());
        if let Some(ch) = second {
            out.push(ch.to_ascii_uppercase());
        }
        out
    }

    pub(crate) fn mark(self, name: &str) -> Div {
        let (fill, edge, ink) = self.badge_tinted(self.badge_hue(name));
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(22.))
            .h(px(18.))
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(edge))
            .bg(rgb(fill))
            .text_color(rgb(ink))
            .text_size(px(9.5))
            .font_weight(FontWeight::BOLD)
            .child(Self::monogram(name))
    }

    pub(crate) fn spot(color: u32) -> Div {
        div().flex_none().size(px(7.)).rounded_full().bg(rgb(color))
    }

    pub(crate) fn state_mark_sized(self, state: docket_core::graph::State, size: f32) -> Div {
        Self::state_mark_colored(state, self.color(state), size)
    }

    pub(crate) fn state_mark_colored(
        state: docket_core::graph::State,
        color: u32,
        size: f32,
    ) -> Div {
        const READY_RING: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="7.5" fill="none" stroke="currentColor" stroke-width="2.8"/></svg>"#;
        const BLOCKED_SLASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.6"/><line x1="6.4" y1="6.4" x2="17.6" y2="17.6" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/></svg>"#;
        const DONE_DOT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="5.2" fill="currentColor"/></svg>"#;
        let slot = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(size));
        if state == docket_core::graph::State::Building {
            return slot.child(
                Icon::Working.draw(size, color).with_animation(
                    "building-turn",
                    Animation::new(BUILDING_TURN)
                        .repeat_synced()
                        .with_max_fps(BUILDING_FPS),
                    building_turn,
                ),
            );
        }
        let bytes = match state {
            docket_core::graph::State::Ready => READY_RING,
            docket_core::graph::State::Blocked => BLOCKED_SLASH,
            docket_core::graph::State::Closed | docket_core::graph::State::Building => DONE_DOT,
        };
        slot.child(
            gpui::svg()
                .data(bytes)
                .size(px(size))
                .flex_none()
                .text_color(rgb(color)),
        )
    }

    pub(crate) fn state_mark(self, state: docket_core::graph::State) -> Div {
        self.state_mark_sized(state, 13.).size(px(14.))
    }

    pub(crate) fn ticket_id_style(self, d: Div, clickable: bool, cx: &App) -> Div {
        d.text_size(px(12.))
            .font_family(mono(cx))
            .text_color(rgb(if clickable { self.accent } else { self.muted }))
    }

    pub(crate) fn ticket_id_cached(self, d: Div, clickable: bool) -> Div {
        d.text_size(px(12.))
            .font_family(mono_cached())
            .text_color(rgb(if clickable { self.accent } else { self.muted }))
    }

    pub(crate) fn ticket_id(self, id: String, clickable: bool, cx: &App) -> Div {
        self.ticket_id_style(div().flex_none(), clickable, cx)
            .child(id)
    }

    pub(crate) fn count_bracket(count: usize) -> String {
        format!("({count})")
    }

    pub(crate) fn waiting_count(self, count: usize, label: &str) -> Div {
        if count > 0 {
            self.pill(self.needs_you).child(format!("{count} {label}"))
        } else {
            self.waiting_count_zero(&format!("0 {label}"))
        }
    }

    pub(crate) fn waiting_count_zero(self, label: &str) -> Div {
        div().text_color(rgb(self.muted)).child(label.to_owned())
    }
}

#[cfg(test)]
mod building_turn_tests {
    use super::{BUILDING_FPS, BUILDING_POSES, BUILDING_TURN};

    #[test]
    fn building_turn_is_a_sampled_full_turn_not_a_static_pose() {
        // Matches the 800 ms cycle in evidence/herdr-sample.md.
        assert_eq!(BUILDING_TURN.as_millis(), 800);
        assert!((BUILDING_FPS - 8.).abs() < f32::EPSILON);
        // Ten steps, each a distinct angle, starting at rest.
        assert_eq!(BUILDING_POSES[0], (0.0, 0.0));
        assert_eq!(BUILDING_POSES.len(), 10);
        assert!(BUILDING_POSES.windows(2).all(|pair| pair[0].1 < pair[1].1));
    }
}
