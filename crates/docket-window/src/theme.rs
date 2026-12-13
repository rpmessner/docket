use std::{env, path::PathBuf};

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
            muted: 0x00ba_c2de,
            closed: 0x006c_7086,
            colors: [0x00f9_e2af, 0x00a6_e3a1, 0x00f3_8ba8],
        }
    }
}
pub(super) fn path() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|h| h.join(".local/state")))
        .map(|p| p.join("omarchy/current/theme/colors.toml"))
}
impl Theme {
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
            muted: color("light_foreground", fallback.muted),
            closed: color("dark_foreground", fallback.closed),
            colors: [
                color("yellow", building),
                color("green", ready),
                color("red", blocked),
            ],
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_omarchy_colors_and_falls_back_on_invalid_hex() {
        let t = Theme::parse("accent='#010203'\nred='oops'\ngreen='#bb0011'");
        assert_eq!(t.accent, 0x0001_0203);
        assert_eq!(t.colors, [0x00f9_e2af, 0x00bb_0011, 0x00f3_8ba8]);
    }
}
