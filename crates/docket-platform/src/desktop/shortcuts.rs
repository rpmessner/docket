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
    fn command_map_resolves_hide_minimize_close_and_quit() {
        gpui::TestAppContext::single().update(|cx| {
            cx.set_global(KeyMap::Command);
            let action = |key| shortcut(cx, &Keystroke::parse(key).expect("key"));
            assert_eq!(action("cmd-w"), Some(Shortcut::Close));
            assert_eq!(action("cmd-q"), Some(Shortcut::Quit));
            assert_eq!(action("cmd-h"), Some(Shortcut::Hide));
            assert_eq!(action("cmd-m"), Some(Shortcut::Minimize));
            assert!(Shortcut::Close.is_window());
            assert!(Shortcut::Quit.is_window());
            assert!(Shortcut::Hide.is_window());
            assert!(Shortcut::Minimize.is_window());
            assert!(!Shortcut::Copy.is_window());
            assert_eq!(action("ctrl-q"), None);
            assert_eq!(action("cmd-shift-h"), None);
        });
    }
}
