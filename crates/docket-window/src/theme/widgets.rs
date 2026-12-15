use super::Theme;
use gpui::{App, Div, FontWeight, div, prelude::*, px, rgb};

// A capture creates its own GPUI app and text system, even in the same process.
struct UiFont(&'static str);
impl gpui::Global for UiFont {}

pub(crate) fn font(cx: &mut App) -> &'static str {
    if !cx.has_global::<UiFont>() {
        let bytes = include_bytes!("../assets/Geist.ttf");
        let loaded = cx
            .text_system()
            .add_fonts(vec![std::borrow::Cow::Borrowed(bytes)])
            .is_ok();
        cx.set_global(UiFont(if loaded { "Geist" } else { ".SystemUIFont" }));
    }
    cx.global::<UiFont>().0
}

pub(crate) fn mono(cx: &App) -> &'static str {
    static MONO: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
    MONO.get_or_init(|| {
        let fonts = cx.text_system().all_font_names();
        [
            "JetBrains Mono",
            "JetBrainsMono Nerd Font",
            "DejaVu Sans Mono",
            "Liberation Mono",
            "Noto Sans Mono",
            "Menlo",
        ]
        .into_iter()
        .find(|name| fonts.iter().any(|f| f == name))
        .unwrap_or("monospace")
    })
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
    Check => "check", Down => "chevron-down", Left => "chevron-left", Right => "chevron-right",
    Approved => "circle-check", Files => "files", Document => "file-text",
    Branch => "git-branch", Conflict => "git-compare",
    Github => "github", Layers => "layers", Working => "loader-circle", Question => "messages-square",
    Monitor => "monitor", Refresh => "refresh-cw", Server => "server", Square => "square",
    Pen => "square-pen", Terminal => "terminal", Error => "x",
}

impl Theme {
    pub(crate) fn compact_button(
        self,
        id: impl Into<gpui::ElementId>,
        label: String,
        active: bool,
    ) -> gpui::Stateful<Div> {
        self.button(id, label, active)
            .min_h(px(28.))
            .h_auto()
            .max_w_full()
            .px_2()
            .py_1()
            .rounded(px(7.))
            .text_size(px(12.))
            .line_height(px(17.))
            .whitespace_normal()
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

    pub(crate) fn mark(self, name: &str) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(18.))
            .rounded(px(5.))
            .bg(rgb(self.identity))
            .text_color(rgb(self.on(self.identity)))
            .text_size(px(10.5))
            .font_weight(FontWeight::BOLD)
            .child(name.chars().take(1).collect::<String>())
    }

    pub(crate) fn spot(color: u32) -> Div {
        div().flex_none().size(px(7.)).rounded_full().bg(rgb(color))
    }

    pub(crate) fn state_mark(self, state: docket_core::graph::State) -> Div {
        let color = self.color(state);
        let slot = div().flex().items_center().justify_center().size(px(14.));
        if state == docket_core::graph::State::Building {
            slot.child(Icon::Working.draw(12., color))
        } else {
            slot.child(Self::spot(color))
        }
    }
}
