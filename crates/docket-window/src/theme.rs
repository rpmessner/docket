mod widgets;

/// Frame dimensions in logical pixels. The resize target occupies the entire gap.
impl Theme {
    const INSET: u32 = 6;
    const EDGE: u32 = 1;
    const GAP: u32 = 8;
    pub(super) const HALF_GAP: u32 = Self::GAP / 2;
    pub(super) const SPLIT_TRIM: u32 = Self::INSET + Self::HALF_GAP;
    pub(super) const BORDERS: u32 = Self::EDGE * 2;
    pub(super) const SINGLE_TRIM: u32 = Self::INSET * 2 + Self::BORDERS;
    pub(super) const HEADER_GUTTER: u32 = 10;
    pub(super) const TAB_PAD: u32 = 13;
    pub(super) const SNUG_TAB_PAD: u32 = 9;

    pub(super) fn well(self, root: gpui::Div) -> gpui::Div {
        use gpui::prelude::*;
        root.py(Self::inset()).bg(gpui::rgb(self.well))
    }
    pub(super) fn inset() -> gpui::Pixels {
        gpui::Pixels::from(f64::from(Self::INSET))
    }
    pub(super) fn gap() -> gpui::Pixels {
        gpui::Pixels::from(f64::from(Self::GAP))
    }
    pub(super) fn frame(self, d: gpui::Div, active: bool) -> gpui::Div {
        use gpui::prelude::*;
        d.rounded(gpui::px(9.))
            .border(gpui::Pixels::from(f64::from(Self::EDGE)))
            .border_color(gpui::rgb(if active { self.accent } else { self.border }))
    }
}
#[cfg(test)]
pub(crate) use widgets::pin_input_font;
pub(crate) use widgets::{Icon, font, mono, mono_cached, prose_fonts, ui_font};

#[cfg(test)]
const ROLES: &[(&str, &str, &str)] = &[
    (
        "Orange",
        "Needs you",
        "Counts, waiting decisions, warnings and idle time",
    ),
    ("Yellow", "Working", "Building, pending checks and retries"),
    (
        "Green",
        "Ready",
        "Ready, mergeable, connected and added lines",
    ),
    (
        "Red",
        "Stopped",
        "Blocked, failed, conflicts, sent back, errors and removed lines",
    ),
    (
        "Foreground blend",
        "Finished",
        "Closed, approved, delivered and completed progress",
    ),
    ("Muted", "Parked", "Backlog, draft and inactive work"),
    (
        "Accent",
        "Action",
        "Links, primary buttons, focus, selected filters and recommendations",
    ),
    ("Cyan", "Identity", "Project initial"),
];

#[derive(Clone, Copy)]
pub(super) struct Theme {
    pub background: u32,
    pub foreground: u32,
    pub accent: u32,
    pub surface: u32,
    pub chrome: u32,
    pub well: u32,
    pub needs_you: u32,
    pub identity: u32,
    pub border: u32,
    pub muted: u32,
    pub closed: u32,
    pub colors: [u32; 3],
    warning_tones: [u32; 2],
    pinned: bool,
}

#[derive(Clone, Copy)]
pub(super) enum WarningTone {
    Amber,
    Orange,
}

pub(super) struct WarningBanner {
    pub fill: u32,
    pub ink: u32,
    pub detail: u32,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            background: 0x001e_1e2e,
            foreground: 0x00cd_d6f4,
            accent: 0x0089_b4fa,
            surface: blend(0x001e_1e2e, 0x00cd_d6f4, 5),
            chrome: 0x0016_1622,
            well: 0x0010_1019,
            needs_you: 0x00f6_b6ab,
            identity: 0x0094_e2d5,
            border: 0x0045_475a,
            muted: 0,
            closed: 0,
            colors: [0x00f9_e2af, 0x00a6_e3a1, 0x00f3_8ba8],
            warning_tones: [0x00e5_a62e, 0x00ef_9857],
            pinned: false,
        }
        .with_hierarchy()
    }
}
impl Theme {
    /// Keep this palette in offscreen snapshots and appearance tests even when
    /// `HeadlessAppContext` reports macOS's default `WindowAppearance::Light`.
    pub(super) fn pinned(mut self) -> Self {
        self.pinned = true;
        self
    }

    pub(super) fn is_pinned(self) -> bool {
        self.pinned
    }

    pub(super) fn for_window(self, window: &gpui::Window) -> Self {
        self.for_source(docket_platform::THEME_SOURCE, window.appearance())
    }

    pub(super) fn for_source(
        self,
        source: docket_platform::ThemeSource,
        appearance: gpui::WindowAppearance,
    ) -> Self {
        self.for_appearance(source.appearance(appearance))
    }

    pub(super) fn for_appearance(self, appearance: Option<docket_platform::Appearance>) -> Self {
        if self.pinned {
            self
        } else {
            self.resolve(appearance)
        }
    }

    pub(super) fn resolve(self, appearance: Option<docket_platform::Appearance>) -> Self {
        use docket_platform::Appearance;
        use std::sync::LazyLock;
        static DARK: LazyLock<Theme> = LazyLock::new(Theme::default);
        static LIGHT: LazyLock<Theme> = LazyLock::new(|| {
            let background = 0x00ef_f1f5;
            let foreground = 0x0030_3446;
            Theme {
                background,
                foreground,
                accent: 0x0014_48a8,
                surface: blend(background, foreground, 5),
                border: 0x00bc_c5d6,
                chrome: 0x00e6_e9ef,
                well: 0x00dc_e0e8,
                needs_you: 0x00d8_4e2b,
                identity: 0x0004_a5e5,
                muted: 0,
                closed: 0,
                colors: [0x0083_4800, 0x0019_612d, 0x00ac_173c],
                warning_tones: [0x00df_8e1d, 0x00d8_4e2b],
                pinned: false,
            }
            .with_hierarchy()
        });
        match appearance {
            None => self,
            Some(Appearance::Dark) => *DARK,
            Some(Appearance::Light) => *LIGHT,
        }
    }

    /// Control edge meeting the 3:1 UI component contrast minimum against all pane fills.
    pub(crate) fn control_border(self) -> u32 {
        let fills = [
            self.background,
            self.surface,
            self.chrome,
            self.well,
            self.inset_fill(),
        ];
        (35..=100)
            .map(|percent| blend(self.background, self.foreground, percent))
            .find(|&edge| fills.iter().all(|&bg| contrast(edge, bg, 3.0)))
            .unwrap_or(self.foreground)
    }

    pub(crate) fn key_fill(self, fill: u32, percent: u32) -> u32 {
        blend(fill, self.on(fill), percent)
    }

    pub(crate) fn key_edge(self, fill: u32) -> u32 {
        let toward = if self.is_light() {
            self.on(self.background)
        } else {
            self.background
        };
        let surroundings = [
            self.background,
            self.surface,
            self.chrome,
            self.well,
            self.inset_fill(),
        ];
        (28..=45)
            .rev()
            .map(|n| blend(fill, toward, n))
            .find(|&edge| {
                contrast(edge, fill, 1.25) && surroundings.iter().all(|&bg| contrast(edge, bg, 3.0))
            })
            .unwrap_or_else(|| self.control_border())
    }

    /// Whether this palette has a light background relative to its foreground.
    pub(crate) fn is_light(self) -> bool {
        light(self.background) > light(self.foreground)
    }
    /// Neutral inset on a card. In light mode chrome nearly matches the card surface.
    pub(crate) fn inset_fill(self) -> u32 {
        if self.is_light() {
            self.background
        } else {
            self.chrome
        }
    }

    pub(crate) fn badge_hue(self, name: &str) -> u32 {
        const DARK_HUES: [u32; 6] = [
            0x0094_e2d5, // teal
            0x00cb_a6f7, // mauve
            0x00e5_c890, // ochre
            0x00a6_e3a1, // sage
            0x00f5_c2e7, // orchid
            0x0074_c7ec, // sky
        ];
        const LIGHT_HUES: [u32; 6] = [
            0x000e_7490, // deep teal
            0x006d_28d9, // deep purple
            0x0092_400e, // deep ochre
            0x0015_803d, // deep forest
            0x00a2_1caf, // deep plum
            0x0003_69a1, // deep cobalt
        ];
        let hash = name.bytes().fold(5381_u32, |h, b| {
            h.wrapping_mul(33).wrapping_add(u32::from(b))
        });
        let slot = usize::try_from(hash % 6).unwrap_or(0);
        let hues = if self.is_light() {
            &LIGHT_HUES
        } else {
            &DARK_HUES
        };
        hues.get(slot).copied().unwrap_or(self.identity)
    }

    pub(crate) fn badge_tinted(self, hue: u32) -> (u32, u32, u32) {
        let ink = (0..=100)
            .map(|p| blend(hue, self.foreground, p))
            .find(|&c| {
                let bg = blend(self.surface, c, 18);
                contrast(c, self.surface, 4.5)
                    && contrast(c, bg, 4.5)
                    && contrast(c, self.wash(self.accent, 14), 4.5)
            })
            .unwrap_or(self.foreground);
        let tint = blend(self.surface, ink, 18);
        let fill = if contrast(ink, tint, 4.5) {
            tint
        } else {
            self.surface
        };
        let edge = blend(self.surface, ink, 45);
        (fill, edge, ink)
    }

    fn with_hierarchy(mut self) -> Self {
        let ink = if contrast(self.foreground, self.background, 4.5) {
            self.foreground
        } else if contrast(0, self.background, 4.5) {
            0
        } else {
            0x00ff_ffff
        };
        self.foreground = ink;
        // A partial light palette can inherit the dark fallback card surface.
        if !contrast(ink, self.surface, 4.5) {
            self.surface = (0..=6)
                .rev()
                .map(|percent| blend(self.background, ink, percent))
                .find(|&card| contrast(ink, card, 4.5))
                .unwrap_or(self.background);
        }
        for base in [&mut self.chrome, &mut self.well, &mut self.border] {
            if !contrast(ink, *base, 4.5) {
                *base = self.background;
            }
        }
        let surfaces = [self.background, self.surface, self.chrome, self.well];
        let readable = |color| surfaces.iter().all(|&bg| contrast(color, bg, 4.5));
        // Resolve coloured inks once, including their use inside a tinted pill.
        let signal = |hue| {
            (0..=100)
                .map(|p| blend(hue, ink, p))
                .find(|&c| readable(c) && contrast(c, blend(self.surface, c, 15), 4.5))
                .unwrap_or(ink)
        };
        self.colors = self.colors.map(signal);
        self.needs_you = signal(self.needs_you);
        self.accent = signal(self.accent);
        let text_fills = [
            self.background,
            self.surface,
            self.chrome,
            self.well,
            self.inset_fill(),
            self.wash(self.accent, 15),
            self.wash(self.colors[0], 15),
            self.wash(self.colors[1], 15),
            self.wash(self.colors[2], 15),
            self.wash(self.needs_you, 15),
        ];
        let readable_all = |color| text_fills.iter().all(|&bg| contrast(color, bg, 4.5));
        self.muted = (72..=100)
            .map(|percent| blend(self.background, ink, percent))
            .find(|&color| readable_all(color))
            .unwrap_or(ink);
        self.closed = (85..=100)
            .map(|percent| blend(self.background, ink, percent))
            .find(|&color| color != self.accent && readable_all(color))
            .unwrap_or(self.muted);
        if self.closed == self.accent {
            // Only one readable ink: distinguish the status by one channel step.
            self.closed ^= 1;
        }
        self
    }

    pub(super) fn wash(self, hue: u32, percent: u32) -> u32 {
        let tint = blend(self.surface, hue, percent);
        if contrast(hue, tint, 4.5) && contrast(self.foreground, tint, 4.5) {
            tint
        } else {
            self.surface
        }
    }

    /// Tint with the unadjusted theme hue, then find readable ink for the banner and dot.
    pub(super) fn warning_banner(self, tone: WarningTone) -> WarningBanner {
        let [amber, orange] = self.warning_tones;
        let hue = match tone {
            WarningTone::Amber => amber,
            WarningTone::Orange => orange,
        };
        let (fill, target) = if self.is_light() {
            (blend(blend(self.background, 0x00ff_ffff, 60), hue, 20), 0)
        } else {
            (blend(self.background, hue, 14), 0x00ff_ffff)
        };
        let (fill, ink) = (0..=100)
            .map(|amount| blend(hue, target, amount))
            .find(|&ink| contrast(ink, fill, 4.5) && contrast(ink, self.background, 4.5))
            .map_or((self.background, self.foreground), |ink| (fill, ink));
        let detail = [self.muted, self.foreground, ink]
            .into_iter()
            .find(|&text| contrast(text, fill, 4.5))
            .unwrap_or(ink);
        WarningBanner { fill, ink, detail }
    }

    pub(crate) fn picker_fill(self, percent: u32) -> u32 {
        let fill = self.wash(self.accent, percent);
        if contrast(self.muted, fill, 4.5) {
            fill
        } else {
            self.wash(self.accent, 15)
        }
    }

    pub(super) fn on(self, fill: u32) -> u32 {
        if contrast(self.background, fill, 4.5) {
            self.background
        } else if contrast(0, fill, 4.5) {
            0
        } else {
            0x00ff_ffff
        }
    }

    pub(super) fn parse(text: &str) -> Self {
        let fallback = Self::default();
        let Ok(values) = toml::from_str::<toml::Table>(text) else {
            return fallback;
        };
        let color = |key: &str, default| {
            let Some(hex) = values
                .get(key)
                .and_then(toml::Value::as_str)
                .and_then(|v| v.strip_prefix('#'))
                .filter(|v| v.len() == 6)
            else {
                return default;
            };
            u32::from_str_radix(hex, 16).unwrap_or(default)
        };
        let [building, ready, blocked] = fallback.colors;
        let background = color("background", fallback.background);
        let foreground = color("foreground", fallback.foreground);
        Self {
            background,
            foreground,
            accent: color("accent", fallback.accent),
            surface: blend(background, foreground, 5),
            chrome: color("dark_background", background),
            well: color("darker_background", background),
            needs_you: color("orange", fallback.needs_you),
            identity: color("cyan", fallback.identity),
            border: color("selection", fallback.border),
            colors: [
                color("yellow", building),
                color("green", ready),
                color("red", blocked),
            ],
            warning_tones: [
                color("yellow", fallback.warning_tones[0]),
                color("orange", fallback.warning_tones[1]),
            ],
            ..fallback
        }
        .with_hierarchy()
    }
}

fn blend(background: u32, ink: u32, percent: u32) -> u32 {
    let channel = |a: u8, b: u8| {
        let base = u32::from(a).saturating_mul(100_u32.saturating_sub(percent));
        let sum = base.saturating_add(u32::from(b).saturating_mul(percent));
        u8::try_from(sum / 100).unwrap_or(u8::MAX)
    };
    let [_, r, g, b] = background.to_be_bytes();
    let [_, red, green, blue] = ink.to_be_bytes();
    u32::from_be_bytes([0, channel(r, red), channel(g, green), channel(b, blue)])
}

// WCAG relative luminance, offset by 0.05 for contrast comparisons.
fn light(rgb: u32) -> f64 {
    let [_, r, g, b] = rgb.to_be_bytes();
    let linear = |v: u8| {
        let c = f64::from(v).mul_add(255_f64.recip(), 0.);
        if c <= 0.04045 {
            c.mul_add(12.92_f64.recip(), 0.)
        } else {
            c.mul_add(1., 0.055)
                .mul_add(1.055_f64.recip(), 0.)
                .powf(2.4)
        }
    };
    linear(r).mul_add(
        0.2126,
        linear(g).mul_add(0.7152, linear(b).mul_add(0.0722, 0.05)),
    )
}

fn contrast(a: u32, b: u32, minimum: f64) -> bool {
    let (x, y) = (light(a), light(b));
    x.max(y) >= minimum.mul_add(x.min(y), 0.)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_theme_survives_system_appearance_in_headless_windows() {
        use docket_platform::{Appearance::Dark, ThemeSource::System};
        use gpui::WindowAppearance;
        let dark = Theme::default().resolve(Some(Dark));
        // Unpinned dark is replaced by LIGHT under macOS's ThemeSource::System when
        // HeadlessAppContext reports WindowAppearance::Light (chrome = 0xe6e9ef,
        // inset_fill = 0xeff1f5).
        let unpinned = dark.for_source(System, WindowAppearance::Light);
        assert_eq!(unpinned.chrome, 0x00e6_e9ef);
        assert_eq!(unpinned.inset_fill(), unpinned.background);
        let pinned = dark.pinned().for_source(System, WindowAppearance::Light);
        assert_eq!(pinned.chrome, dark.chrome);
        assert_eq!(pinned.inset_fill(), dark.chrome);
    }

    #[test]
    fn live_appearance_replaces_cached_colors_but_file_themes_stay_put() {
        use docket_platform::Appearance::{Dark, Light};
        let file = Theme::parse("background='#123456'");
        assert_eq!(file.resolve(None).background, 0x0012_3456);
        let light = file.resolve(Some(Light));
        assert_eq!(
            (light.background, light.foreground),
            (0x00ef_f1f5, 0x0030_3446)
        );
        let dark = light.resolve(Some(Dark));
        assert_eq!(dark.background, 0x001e_1e2e);
        assert_eq!(dark.foreground, 0x00cd_d6f4);
        assert_eq!(dark.resolve(Some(Light)).background, light.background);
    }

    #[test]
    fn secondary_text_is_readable_and_quieter_than_titles() {
        for (t, step) in [
            (Theme::default(), 1.4),
            (
                Theme::default().resolve(Some(docket_platform::Appearance::Light)),
                1.4,
            ),
            (
                Theme::parse(
                    "background='#101820'\nforeground='#fafafa'\nlighter_background='#222830'\nlight_foreground='#fafafa'\nblue='#619ffe'\naccent='#619ffe'",
                ),
                1.4,
            ),
            // #4c4f69 on tinted fills has only ~5.3:1 total budget, so clearing 4.5:1
            // on every fill leaves muted quieter by ~1.14x rather than 1.4x.
            (
                Theme::parse(
                    "background='#eff1f5'\nforeground='#4c4f69'\nlighter_background='#e6e9ef'\nlight_foreground='#dddddd'\nblue='#1e66f5'\naccent='#1e66f5'",
                ),
                1.1,
            ),
        ] {
            for bg in [t.background, t.surface, t.wash(t.accent, 15)] {
                assert!(contrast(t.muted, bg, 4.5));
                assert!(contrast(t.closed, bg, 4.5));
            }
            assert!(contrast(t.foreground, t.muted, step));
            assert_ne!(t.closed, t.accent);
        }
    }

    #[test]
    fn partial_light_theme_keeps_card_metadata_readable() {
        let t = Theme::parse("background='#ffffff'\nforeground='#111111'");
        assert!(contrast(t.muted, t.surface, 4.5));
        assert!(contrast(t.muted, t.background, 4.5));
    }

    #[test]
    fn narrow_contrast_budget_prioritizes_legibility() {
        let t = Theme::parse("background='#777777'\nforeground='#888888'\naccent='#000000'");
        assert!(contrast(t.muted, t.background, 4.5));
        assert!(contrast(t.muted, t.surface, 4.5));
        assert_ne!(t.closed, t.accent);
    }

    #[test]
    fn reads_omarchy_colors_and_falls_back_on_invalid_hex() {
        let t = Theme::parse("accent='#010203'\nred='oops'\ngreen='#bb0011'");
        let [building, ready, blocked] = t.colors;
        assert_eq!(building, 0x00f9_e2af);
        assert_eq!(blocked, Theme::default().colors[2]);
        assert_ne!(ready, Theme::default().colors[1]);
        assert!(contrast(t.accent, t.surface, 4.5));
    }

    #[test]
    fn role_table_matches_the_spec() {
        let table = ROLES
            .iter()
            .map(|(source, role, uses)| format!("    | {source} | {role} | {uses} |"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            include_str!("../../../docs/specs/docket.md")
                .contains(&format!("| --- | --- | --- |\n{table}\n\n"))
        );
    }

    #[test]
    fn signal_ink_is_readable_on_system_appearance_and_file_palettes() {
        for theme in [
            Theme::default(),
            Theme::default().resolve(Some(docket_platform::Appearance::Light)),
            Theme::parse("background='#ffffff'\nforeground='#202030'"),
            Theme::parse(
                "background='#eff1f5'\nforeground='#4c4f69'\nyellow='#df8e1d'\norange='#d84e2b'\ngreen='#40a02b'\nred='#d20f39'\naccent='#1e66f5'",
            ),
        ] {
            for hue in theme
                .colors
                .into_iter()
                .chain([theme.accent, theme.needs_you, theme.closed])
            {
                for bg in [
                    theme.background,
                    theme.surface,
                    theme.chrome,
                    theme.wash(hue, 15),
                ] {
                    assert!(contrast(hue, bg, 4.5), "{hue:x} on {bg:x}");
                }
            }
            for fill in [theme.accent, theme.identity] {
                assert!(contrast(theme.on(fill), fill, 4.5));
            }
        }
    }

    #[test]
    fn warning_banners_keep_warm_distinct_fills_and_readable_ink() {
        for theme in [
            Theme::default(),
            Theme::default().resolve(Some(docket_platform::Appearance::Light)),
        ] {
            let amber = theme.warning_banner(WarningTone::Amber);
            let orange = theme.warning_banner(WarningTone::Orange);
            assert_ne!(amber.fill, orange.fill);
            assert_ne!(amber.ink, orange.ink);
            for banner in [amber, orange] {
                let [_, red, _, blue] = banner.fill.to_be_bytes();
                assert!(red > blue, "expected a warm fill, got #{:06x}", banner.fill);
                assert!(contrast(banner.ink, theme.background, 4.5));
                assert!(contrast(banner.ink, banner.fill, 4.5));
                assert!(contrast(banner.detail, banner.fill, 4.5));
            }
        }
    }

    #[test]
    fn contrast_minimums_hold_across_default_light_and_low_contrast_themes() {
        let themes = [
            ("default-dark", Theme::default()),
            (
                "default-light",
                Theme::default().resolve(Some(docket_platform::Appearance::Light)),
            ),
            (
                "low-contrast-grey",
                Theme::parse("background='#777777'\nforeground='#888888'\naccent='#000000'"),
            ),
            (
                "low-contrast-slate",
                Theme::parse("background='#282a36'\nforeground='#7b8098'\naccent='#5c74a8'"),
            ),
        ];
        for (name, t) in themes {
            let text_fills = [
                t.background,
                t.surface,
                t.chrome,
                t.well,
                t.inset_fill(),
                t.wash(t.accent, 15),
                t.wash(t.colors[0], 15),
                t.wash(t.colors[1], 15),
                t.wash(t.colors[2], 15),
                t.wash(t.needs_you, 15),
                t.picker_fill(14),
                t.picker_fill(20),
            ];
            for bg in text_fills {
                assert!(
                    contrast(t.muted, bg, 4.5),
                    "{name}: muted {:06x} failed 4.5:1 on {bg:06x}",
                    t.muted
                );
                assert!(
                    contrast(t.foreground, bg, 4.5),
                    "{name}: foreground {:06x} failed 4.5:1 on {bg:06x}",
                    t.foreground
                );
                assert!(
                    contrast(t.closed, bg, 4.5),
                    "{name}: closed {:06x} failed 4.5:1 on {bg:06x}",
                    t.closed
                );
            }
            for hue in t.colors.into_iter().chain([t.accent, t.needs_you]) {
                for bg in [
                    t.background,
                    t.surface,
                    t.chrome,
                    t.well,
                    t.inset_fill(),
                    t.wash(hue, 15),
                ] {
                    assert!(
                        contrast(hue, bg, 4.5),
                        "{name}: signal {hue:06x} failed 4.5:1 on {bg:06x}"
                    );
                }
            }
            assert_key_ink_contrast(name, t);
            for (part, edge) in [
                ("secondary key, field and tab", t.control_border()),
                ("primary key", t.key_edge(t.accent)),
            ] {
                for bg in [t.background, t.surface, t.chrome, t.well, t.inset_fill()] {
                    assert!(
                        contrast(edge, bg, 3.0),
                        "{name}: {part} edge {edge:06x} failed 3:1 on {bg:06x}"
                    );
                }
            }
            for bg in [t.background, t.chrome] {
                assert!(
                    contrast(t.accent, bg, 3.0),
                    "{name}: active tab marker {:06x} failed 3:1 on {bg:06x}",
                    t.accent
                );
            }
        }
    }

    fn assert_key_ink_contrast(name: &str, t: Theme) {
        let fills = [
            ("key", t.foreground, t.surface),
            ("key hover/press", t.foreground, t.wash(t.accent, 20)),
            ("busy key", t.foreground, t.wash(t.colors[0], 10)),
            ("primary", t.on(t.accent), t.accent),
            (
                "primary hover",
                t.on(t.key_fill(t.accent, 8)),
                t.key_fill(t.accent, 8),
            ),
            (
                "primary press",
                t.on(t.key_fill(t.accent, 16)),
                t.key_fill(t.accent, 16),
            ),
        ];
        for (part, ink, fill) in fills {
            assert!(
                contrast(ink, fill, 4.5),
                "{name}: {part} text {ink:06x} failed 4.5:1 on {fill:06x}"
            );
        }
    }

    #[test]
    fn repo_monograms_distinguish_shared_prefix_names() {
        for (name, expected) in [
            ("docket", "DC"),
            ("dotfiles", "DT"),
            ("dockyard", "DC"),
            ("dotcraft", "DT"),
            ("skyline", "SK"),
            ("herald", "HR"),
            ("form-bench", "FB"),
            ("skills", "SK"),
            ("herdr", "HR"),
            ("docForge", "DF"),
            ("app_api", "AA"),
            ("oa", "OA"),
            ("a", "A"),
            ("", ""),
            ("--", ""),
        ] {
            assert_eq!(Theme::monogram(name), expected, "monogram for {name:?}");
        }
    }

    #[test]
    fn repo_badge_hues_are_deterministic_and_meet_aa_contrast() {
        use gpui::Styled;
        let themes = [
            ("default-dark", Theme::default()),
            (
                "default-light",
                Theme::default().resolve(Some(docket_platform::Appearance::Light)),
            ),
            (
                "low-contrast-grey",
                Theme::parse("background='#777777'\nforeground='#888888'\naccent='#000000'"),
            ),
            (
                "low-contrast-slate",
                Theme::parse("background='#282a36'\nforeground='#7b8098'\naccent='#5c74a8'"),
            ),
        ];
        for (theme_name, t) in themes {
            assert_ne!(
                t.badge_hue("docket"),
                t.badge_hue("dotfiles"),
                "{theme_name}: docket and dotfiles must not share a badge hue"
            );
            assert_ne!(
                t.badge_hue("dockyard"),
                t.badge_hue("dotcraft"),
                "{theme_name}: dockyard and dotcraft must not share a badge hue"
            );
            for repo in [
                "docket",
                "dotfiles",
                "dockyard",
                "dotcraft",
                "skyline",
                "herald",
                "form-bench",
                "skills",
                "herdr",
            ] {
                let hue = t.badge_hue(repo);
                assert_eq!(hue, t.badge_hue(repo), "{theme_name}: deterministic hue");
                let (fill, edge, ink) = t.badge_tinted(hue);
                assert_ne!(
                    fill, edge,
                    "{theme_name} {repo}: tinted fill and edge differ"
                );
                assert!(
                    contrast(ink, fill, 4.5),
                    "{theme_name} {repo}: ink {ink:06x} on fill {fill:06x}"
                );
                assert!(
                    contrast(ink, t.surface, 4.5),
                    "{theme_name} {repo}: ink {ink:06x} on surface {:06x}",
                    t.surface
                );
                assert!(
                    contrast(ink, t.wash(t.accent, 14), 4.5),
                    "{theme_name} {repo}: ink {ink:06x} on active wash"
                );
                let mut mark = t.mark(repo);
                assert_eq!(
                    mark.style().background,
                    Some(gpui::Fill::Color(gpui::rgb(fill).into())),
                    "{theme_name} {repo}: mark uses tinted fill"
                );
                assert_eq!(
                    mark.style().border_color,
                    Some(gpui::rgb(edge).into()),
                    "{theme_name} {repo}: mark uses tinted edge"
                );
                assert_eq!(
                    mark.style().text.color,
                    Some(gpui::rgb(ink).into()),
                    "{theme_name} {repo}: mark uses AA ink"
                );
                assert_eq!(
                    mark.style().size.width,
                    Some(gpui::px(22.).into()),
                    "{theme_name} {repo}: mark width is 22px"
                );
            }
        }
    }
}
