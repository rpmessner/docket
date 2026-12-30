use super::Theme;
use docket_core::graph::State;
use gpui::{App, Div, FontWeight, div, prelude::*, px, rgb};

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

// gpui phase-locks every timed transformation to one app clock, paints the SVG once
// and moves it without a re-render. Under reduced motion gpui draws the starting
// pose, so the glyph stays still.
fn building_turn() -> gpui::TimedTransformation {
    gpui::TimedTransformation::rotation(BUILDING_TURN, gpui::Transformation::default())
        .with_max_fps(BUILDING_FPS)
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
    Approved => "circle-check", Files => "files", Document => "file-text", Clock => "clock",
    Branch => "git-branch", Conflict => "git-compare",
    Github => "github", Layers => "layers", Working => "loader-circle", Question => "messages-square",
    ExternalLink => "external-link", Pin => "pin", PinOff => "pin-off", PinFilled => "pin-filled",
    Archive => "archive", Settings => "settings", Grip => "grip-vertical", Restore => "archive-restore",
    Monitor => "monitor", Refresh => "refresh-cw", Server => "server", Square => "square",
    ServerOff => "server-off",
    PanelRightClose => "panel-right-close", PanelRightOpen => "panel-right-open",
    Pen => "square-pen", Terminal => "terminal", Error => "x",
    Plus => "plus", Minus => "minus", Pause => "pause",
    Clipboard => "clipboard", Scissors => "scissors", Info => "info",
}

impl Theme {
    pub(crate) fn filter(self, label: &'static str, active: bool) -> gpui::Stateful<Div> {
        crate::kit::control(
            self,
            label,
            label.into(),
            crate::kit::Kind::Secondary,
            self.accent,
            active.into(),
        )
        .tab_stop(false)
        .h(px(22.))
        .px(px(7.))
        .rounded(px(6.))
        .text_size(px(11.5))
        .when(!active, |d| d.text_color(rgb(self.muted)))
        .when(active, |d| d.border_color(rgb(self.accent)))
    }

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

    pub(crate) fn color(self, state: State) -> u32 {
        let [building, ready, blocked] = self.colors;
        match state {
            State::Blocked => blocked,
            State::Ready => ready,
            State::Building => building,
            State::Stalled => self.needs_you,
            State::Closed => self.closed,
        }
    }

    pub(crate) fn state_mark_sized(self, state: State, size: f32) -> Div {
        Self::state_mark_colored(state, self.color(state), size)
    }

    pub(crate) fn state_mark_colored(state: State, color: u32, size: f32) -> Div {
        const READY_RING: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="7.5" fill="none" stroke="currentColor" stroke-width="2.8"/></svg>"#;
        const BLOCKED_SLASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.6"/><line x1="6.4" y1="6.4" x2="17.6" y2="17.6" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/></svg>"#;
        const STALLED_BARS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M5 4h4v16H5zm10 0h4v16h-4z"/></svg>"#;
        const DONE_DOT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="5.2" fill="currentColor"/></svg>"#;
        let slot = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(size));
        if state == State::Building {
            return slot.child(
                Icon::Working
                    .draw(size, color)
                    .with_timed_transformation(building_turn()),
            );
        }
        let bytes = match state {
            State::Ready => READY_RING,
            State::Blocked => BLOCKED_SLASH,
            State::Stalled => STALLED_BARS,
            State::Closed | State::Building => DONE_DOT,
        };
        slot.child(
            gpui::svg()
                .data(bytes)
                .size(px(size))
                .flex_none()
                .text_color(rgb(color)),
        )
    }

    pub(crate) fn state_mark(self, state: State) -> Div {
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
    use super::{BUILDING_FPS, BUILDING_TURN, building_turn};
    use gpui::{TimedTransformation, Transformation};

    #[test]
    fn building_turn_is_a_sampled_full_turn_not_a_static_pose() {
        // Matches the 800 ms cycle in evidence/herdr-sample.md.
        assert_eq!(BUILDING_TURN.as_millis(), 800);
        assert!((BUILDING_FPS - 8.).abs() < f32::EPSILON);
        assert_ne!(
            building_turn(),
            <TimedTransformation as From<Transformation>>::from(Transformation::default())
        );
    }
}
