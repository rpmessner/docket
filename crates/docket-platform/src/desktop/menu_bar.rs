use super::Shortcut;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuEntry {
    Action(&'static str, Shortcut),
    Separator,
}

/// Docket's own macOS menu entries. `AppKit` supplies its system entries separately.
pub const MAC_MENU_BAR: &[(&str, &[MenuEntry])] = &[
    (
        "docket",
        &[
            MenuEntry::Action("Hide docket", Shortcut::Hide),
            MenuEntry::Separator,
            MenuEntry::Action("Quit docket", Shortcut::Quit),
        ],
    ),
    (
        "Edit",
        &[
            MenuEntry::Action("Cut", Shortcut::Cut),
            MenuEntry::Action("Copy", Shortcut::Copy),
            MenuEntry::Action("Paste", Shortcut::Paste),
            MenuEntry::Action("Select All", Shortcut::SelectAll),
        ],
    ),
    (
        "Window",
        &[
            MenuEntry::Action("Minimize", Shortcut::Minimize),
            MenuEntry::Action("Close Window", Shortcut::Close),
        ],
    ),
];
