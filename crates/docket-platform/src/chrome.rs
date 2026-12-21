use gpui::{TitlebarOptions, WindowBounds, WindowOptions};

#[must_use]
pub fn window_options(bounds: WindowBounds) -> WindowOptions {
    WindowOptions {
        app_id: Some(String::from("docket")),
        window_bounds: Some(bounds),
        // Absent or transparent bars let AppKit extend content under the controls.
        titlebar: Some(TitlebarOptions {
            title: Some("docket".into()),
            appears_transparent: false,
            traffic_light_position: None,
        }),
        ..WindowOptions::default()
    }
}

struct FontPolicy {
    platform: &'static str,
    bundled_ui: Option<&'static str>,
    code: &'static [&'static str],
    prose: &'static [&'static str],
    code_fallback: &'static str,
}

const FONTS: &[FontPolicy] = &[
    FontPolicy {
        platform: "macos",
        bundled_ui: None,
        code: &["Menlo", "Monaco", "Courier"],
        // GPUI resolves its system alias directly, not via installed family names.
        prose: &[],
        code_fallback: "Menlo",
    },
    FontPolicy {
        platform: "linux",
        bundled_ui: Some("Geist"),
        code: &[
            "JetBrains Mono",
            "JetBrainsMono Nerd Font",
            "DejaVu Sans Mono",
            "Liberation Mono",
            "Noto Sans Mono",
            "Menlo",
        ],
        prose: &["Liberation Sans", "Noto Sans", "DejaVu Sans"],
        code_fallback: "monospace",
    },
];

fn policy(platform: &str) -> Option<&'static FontPolicy> {
    FONTS.iter().find(|row| row.platform == platform)
}

/// None keeps GPUI's system UI family without registering a bundled face.
#[must_use]
pub fn bundled_ui_font() -> Option<&'static str> {
    policy(std::env::consts::OS)?.bundled_ui
}

/// Code and body families, in that order, for the host's installed fonts.
#[must_use]
pub fn prose_fonts(installed: &[String]) -> (&'static str, &'static str) {
    families(std::env::consts::OS, installed)
}

fn families(platform: &str, installed: &[String]) -> (&'static str, &'static str) {
    let Some(policy) = policy(platform) else {
        return ("monospace", ".SystemUIFont");
    };
    let first = |names: &'static [&'static str]| {
        names
            .iter()
            .copied()
            .find(|name| installed.iter().any(|f| f == name))
    };
    (
        first(policy.code).unwrap_or(policy.code_fallback),
        policy
            .bundled_ui
            .filter(|name| installed.iter().any(|f| f == name))
            .or_else(|| first(policy.prose))
            .unwrap_or(".SystemUIFont"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, px, size};

    #[test]
    fn mac_prose_matches_chrome_even_with_linux_fonts_installed() {
        let installed = [
            "Geist",
            "JetBrainsMono Nerd Font",
            "Menlo",
            "Liberation Sans",
        ]
        .map(String::from);
        assert_eq!(policy("macos").and_then(|p| p.bundled_ui), None);
        let (mono, body) = families("macos", &installed);
        assert_eq!(body, gpui::TextStyle::default().font_family.as_ref());
        assert_eq!(mono, "Menlo");
    }

    #[test]
    fn missing_menlo_uses_an_installed_system_monospace() {
        assert_eq!(
            families("macos", &["Monaco".into()]),
            ("Monaco", ".SystemUIFont")
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn host_uses_system_fonts_without_nerd_fonts() {
        let installed = ["DejaVu Sans Mono", "Noto Sans", "Menlo"].map(String::from);
        assert_eq!(bundled_ui_font(), None);
        assert_eq!(prose_fonts(&installed), ("Menlo", ".SystemUIFont"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn host_keeps_linux_preferences_and_fallbacks() {
        assert_eq!(bundled_ui_font(), Some("Geist"));
        let installed = [
            "Menlo",
            "Noto Sans",
            "Liberation Sans",
            "JetBrainsMono Nerd Font",
        ]
        .map(String::from);
        assert_eq!(
            prose_fonts(&installed),
            ("JetBrainsMono Nerd Font", "Liberation Sans")
        );
        let preferred = [
            "Geist",
            "JetBrains Mono",
            "JetBrainsMono Nerd Font",
            "Noto Sans",
        ]
        .map(String::from);
        assert_eq!(prose_fonts(&preferred), ("JetBrains Mono", "Geist"));
        assert_eq!(prose_fonts(&[]), ("monospace", ".SystemUIFont"));
    }

    #[test]
    fn native_bar_keeps_the_title_and_controls_outside_content() {
        let bounds = |width| Bounds::new(gpui::Point::default(), size(px(width), px(800.)));
        for state in [
            WindowBounds::Windowed(bounds(658.)),
            WindowBounds::Windowed(bounds(1198.)),
            WindowBounds::Fullscreen(bounds(1198.)),
        ] {
            let options = window_options(state);
            assert_eq!(options.window_bounds, Some(state));
            assert!(options.is_resizable && options.is_minimizable && options.is_movable);
            assert!(!options.app_owns_titlebar_drag);
            assert!(options.titlebar.is_some_and(|bar| {
                !bar.appears_transparent
                    && bar.traffic_light_position.is_none()
                    && bar.title.as_deref() == Some("docket")
            }));
        }
    }
}
