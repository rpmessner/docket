use gpui::NavigationDirection::{Back, Forward};
use gpui::{App, Keystroke, Modifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyMap {
    Control,
    Command,
}
impl gpui::Global for KeyMap {}

impl KeyMap {
    #[must_use]
    pub fn current(cx: &App) -> Self {
        let native = if cfg!(target_os = "macos") {
            Self::Command
        } else {
            Self::Control
        };
        cx.try_global::<Self>().copied().unwrap_or(native)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    SelectAll,
    Copy,
    Cut,
    Paste,
    History(gpui::NavigationDirection),
    Close,
    Quit,
    Hide,
    Minimize,
}

impl Shortcut {
    #[must_use]
    pub const fn is_window(self) -> bool {
        matches!(self, Self::Close | Self::Quit | Self::Hide | Self::Minimize)
    }
}

const BINDINGS: &[(KeyMap, &str, Shortcut)] = &[
    (KeyMap::Control, "a", Shortcut::SelectAll),
    (KeyMap::Control, "c", Shortcut::Copy),
    (KeyMap::Control, "x", Shortcut::Cut),
    (KeyMap::Control, "v", Shortcut::Paste),
    (KeyMap::Control, "left", Shortcut::History(Back)),
    (KeyMap::Control, "right", Shortcut::History(Forward)),
    (KeyMap::Command, "a", Shortcut::SelectAll),
    (KeyMap::Command, "c", Shortcut::Copy),
    (KeyMap::Command, "x", Shortcut::Cut),
    (KeyMap::Command, "v", Shortcut::Paste),
    (KeyMap::Command, "[", Shortcut::History(Back)),
    (KeyMap::Command, "]", Shortcut::History(Forward)),
    (KeyMap::Command, "w", Shortcut::Close),
    (KeyMap::Command, "q", Shortcut::Quit),
    (KeyMap::Command, "h", Shortcut::Hide),
    (KeyMap::Command, "m", Shortcut::Minimize),
];

#[must_use]
pub fn shortcut(cx: &App, key: &Keystroke) -> Option<Shortcut> {
    resolve(KeyMap::current(cx), key, false)
}

#[must_use]
pub fn remote_shortcut(cx: &App, key: &Keystroke) -> Option<Shortcut> {
    resolve(KeyMap::current(cx), key, true)
}

#[must_use]
pub fn shortcut_hint(cx: &App, action: Shortcut) -> Option<String> {
    shortcut_hint_for(KeyMap::current(cx), action)
}

/// The Command chord to show for this action in the native menu bar.
#[must_use]
pub fn mac_menu_binding(action: Shortcut) -> Option<String> {
    let key = key_for(KeyMap::Command, action)?;
    Some(format!("cmd-{key}"))
}

fn key_for(map: KeyMap, action: Shortcut) -> Option<&'static str> {
    BINDINGS
        .iter()
        .find_map(|&(target, key, bound)| (target == map && bound == action).then_some(key))
}

fn shortcut_hint_for(map: KeyMap, action: Shortcut) -> Option<String> {
    let key = match key_for(map, action)? {
        "left" => "Left".to_owned(),
        "right" => "Right".to_owned(),
        other => other.to_ascii_uppercase(),
    };
    let label = match (map, action) {
        (KeyMap::Command, _) => format!("⌘{key}"),
        (KeyMap::Control, Shortcut::History(_)) => format!("Alt+{key}"),
        (KeyMap::Control, _) => format!("Ctrl+{key}"),
    };
    Some(label)
}

fn resolve(map: KeyMap, key: &Keystroke, remote: bool) -> Option<Shortcut> {
    let &(_, _, action) = BINDINGS
        .iter()
        .find(|&&(target, name, _)| map == target && key.key == name)?;
    let matches = match (map, action) {
        (KeyMap::Command, _) => {
            key.modifiers
                == Modifiers {
                    platform: true,
                    ..Modifiers::default()
                }
        }
        // The remote picker historically permits additional modifiers with Alt.
        (KeyMap::Control, Shortcut::History(_)) if remote => key.modifiers.alt,
        (KeyMap::Control, Shortcut::History(_)) => {
            key.modifiers
                == Modifiers {
                    alt: true,
                    ..Modifiers::default()
                }
        }
        (KeyMap::Control, _) => key.modifiers.control,
    };
    matches.then_some(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn native_command_map_uses_the_clipboard_only_on_explicit_copy() {
        gpui::TestAppContext::single().update(|cx| {
            let action = |key| shortcut(cx, &Keystroke::parse(key).expect("key"));
            assert_eq!(action("cmd-c"), Some(Shortcut::Copy));
            assert_eq!(action("cmd-["), Some(Shortcut::History(Back)));
            assert_eq!(action("cmd-]"), Some(Shortcut::History(Forward)));
            assert_eq!(action("cmd-w"), Some(Shortcut::Close));
            assert_eq!(action("cmd-q"), Some(Shortcut::Quit));
            assert_eq!(action("cmd-h"), Some(Shortcut::Hide));
            assert_eq!(action("cmd-m"), Some(Shortcut::Minimize));
            assert_eq!(action("ctrl-c"), None);
            assert_eq!(action("alt-left"), None);
            crate::copy_text(cx, "🦀");
            crate::select_text(cx, "other");
            assert_eq!(crate::primary_text(cx), None);
            assert_eq!(
                crate::paste_item(cx).and_then(|i| i.text()).as_deref(),
                Some("🦀")
            );
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn native_control_map_keeps_modifier_rules() {
        gpui::TestAppContext::single().update(|cx| {
            let action = |key| shortcut(cx, &Keystroke::parse(key).expect("key"));
            assert_eq!(action("ctrl-a"), Some(Shortcut::SelectAll));
            assert_eq!(action("ctrl-shift-c"), Some(Shortcut::Copy));
            assert_eq!(action("ctrl-x"), Some(Shortcut::Cut));
            assert_eq!(action("ctrl-v"), Some(Shortcut::Paste));
            assert_eq!(action("alt-shift-left"), None);
            assert_eq!(action("cmd-w"), None);
            assert_eq!(action("cmd-q"), None);
            assert_eq!(action("cmd-h"), None);
            assert_eq!(action("cmd-m"), None);
        });
    }

    #[test]
    fn mac_menu_chords_resolve_to_the_same_keyboard_actions() {
        use super::super::{MAC_MENU_BAR, MenuEntry};

        let expected: &[(&str, &[(&str, &str)])] = &[
            (
                "docket",
                &[("Hide docket", "cmd-h"), ("", ""), ("Quit docket", "cmd-q")],
            ),
            (
                "Edit",
                &[
                    ("Cut", "cmd-x"),
                    ("Copy", "cmd-c"),
                    ("Paste", "cmd-v"),
                    ("Select All", "cmd-a"),
                ],
            ),
            (
                "Window",
                &[("Minimize", "cmd-m"), ("Close Window", "cmd-w")],
            ),
        ];
        gpui::TestAppContext::single().update(|cx| {
            assert_eq!(MAC_MENU_BAR.len(), expected.len());
            for ((menu, entries), (name, rows)) in MAC_MENU_BAR.iter().zip(expected) {
                assert_eq!(menu, name);
                assert_eq!(entries.len(), rows.len(), "{menu}");
                for (entry, &(label, chord)) in entries.iter().zip(*rows) {
                    match *entry {
                        MenuEntry::Separator => assert_eq!((label, chord), ("", "")),
                        MenuEntry::Action(text, action) => {
                            assert_eq!(text, label);
                            assert_eq!(mac_menu_binding(action).as_deref(), Some(chord));
                            let key = Keystroke::parse(chord).expect("menu chord");
                            cx.set_global(KeyMap::Command);
                            assert_eq!(shortcut(cx, &key), Some(action));
                            cx.set_global(KeyMap::Control);
                            assert_eq!(shortcut(cx, &key), None);
                        }
                    }
                }
            }
        });
    }

    #[test]
    fn shortcut_hints_read_platform_modifiers_from_bindings() {
        assert_eq!(
            shortcut_hint_for(KeyMap::Control, Shortcut::Cut).as_deref(),
            Some("Ctrl+X")
        );
        assert_eq!(
            shortcut_hint_for(KeyMap::Control, Shortcut::Copy).as_deref(),
            Some("Ctrl+C")
        );
        assert_eq!(
            shortcut_hint_for(KeyMap::Control, Shortcut::Paste).as_deref(),
            Some("Ctrl+V")
        );
        assert_eq!(
            shortcut_hint_for(KeyMap::Control, Shortcut::SelectAll).as_deref(),
            Some("Ctrl+A")
        );
        assert_eq!(
            shortcut_hint_for(KeyMap::Command, Shortcut::Cut).as_deref(),
            Some("⌘X")
        );
        assert_eq!(
            shortcut_hint_for(KeyMap::Command, Shortcut::Copy).as_deref(),
            Some("⌘C")
        );
        assert_eq!(
            shortcut_hint_for(KeyMap::Command, Shortcut::Paste).as_deref(),
            Some("⌘V")
        );
        assert_eq!(
            shortcut_hint_for(KeyMap::Command, Shortcut::SelectAll).as_deref(),
            Some("⌘A")
        );
        gpui::TestAppContext::single().update(|cx| {
            cx.set_global(KeyMap::Command);
            assert_eq!(shortcut_hint(cx, Shortcut::Paste).as_deref(), Some("⌘V"));
            cx.set_global(KeyMap::Control);
            assert_eq!(
                shortcut_hint(cx, Shortcut::Paste).as_deref(),
                Some("Ctrl+V")
            );
        });
    }
}
