#[derive(Clone, Copy)]
pub(super) struct Theme {
    pub background: u32,
    pub foreground: u32,
    pub accent: u32,
    pub surface: u32,
    pub border: u32,
    pub muted: u32,
    pub closed: u32,
    pub colors: [u32; 3],
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            background: 0x001e_1e2e,
            foreground: 0x00cd_d6f4,
            accent: 0x0089_b4fa,
            surface: 0x0031_3244,
            border: 0x0045_475a,
            muted: 0,
            closed: 0,
            colors: [0x00f9_e2af, 0x00a6_e3a1, 0x00f3_8ba8],
        }
        .with_hierarchy()
    }
}
impl Theme {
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
        let readable =
            |color| contrast(color, self.background, 4.5) && contrast(color, self.surface, 4.5);
        // Start two thirds of the way to ink. Move closer on lower-contrast themes.
        self.muted = (65..=100)
            .map(|percent| blend(self.background, ink, percent))
            .find(|&color| readable(color))
            .unwrap_or(ink);
        self.closed = (85..=100)
            .map(|percent| blend(self.background, ink, percent))
            .find(|&color| color != self.accent && readable(color))
            .unwrap_or(self.muted);
        if self.closed == self.accent {
            // Only one readable ink: distinguish the status by one channel step.
            self.closed ^= 1;
        }
        self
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
        Self {
            background: color("background", fallback.background),
            foreground: color("foreground", fallback.foreground),
            accent: color("accent", fallback.accent),
            surface: color("lighter_background", fallback.surface),
            border: color("selection", fallback.border),
            colors: [
                color("yellow", building),
                color("green", ready),
                color("red", blocked),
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
    fn secondary_text_is_readable_and_quieter_than_titles() {
        for t in [
            Theme::default(),
            Theme::parse(
                "background='#101820'\nforeground='#fafafa'\nlighter_background='#222830'\nlight_foreground='#fafafa'\nblue='#619ffe'\naccent='#619ffe'",
            ),
            Theme::parse(
                "background='#eff1f5'\nforeground='#4c4f69'\nlighter_background='#e6e9ef'\nlight_foreground='#dddddd'\nblue='#1e66f5'\naccent='#1e66f5'",
            ),
        ] {
            for bg in [t.background, t.surface] {
                assert!(contrast(t.muted, bg, 4.5));
                assert!(contrast(t.closed, bg, 4.5));
            }
            assert!(contrast(t.foreground, t.muted, 1.4));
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
        assert_eq!(t.accent, 0x0001_0203);
        assert_eq!(t.colors, [0x00f9_e2af, 0x00bb_0011, 0x00f3_8ba8]);
    }
}
