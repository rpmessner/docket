//! Native application menus.

use docket_platform::{MAC_MENU_BAR, MenuEntry, Shortcut, mac_menu_binding};
use gpui::{
    Action, App, KeyBinding, KeyBindingContextPredicate, KeyDownEvent, Keystroke, Menu, MenuItem,
    PlatformInput,
};
use std::io;

#[derive(Clone, Copy, PartialEq)]
struct MenuCommand(Shortcut);

impl Action for MenuCommand {
    fn boxed_clone(&self) -> Box<dyn Action> {
        Box::new(*self)
    }

    fn partial_eq(&self, other: &dyn Action) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }

    fn name(&self) -> &'static str {
        Self::name_for_type()
    }

    fn name_for_type() -> &'static str {
        "menu_bar::MenuCommand"
    }

    #[expect(
        clippy::disallowed_types,
        reason = "GPUI requires this parameter for Action::build; this menu-only action rejects all JSON"
    )]
    fn build(_: serde_json::Value) -> gpui::Result<Box<dyn Action>> {
        Err(io::Error::other("native menu commands cannot be built from JSON").into())
    }
}

pub(super) fn install(cx: &mut App) -> io::Result<()> {
    let menus = MAC_MENU_BAR
        .iter()
        .map(|&(name, entries)| {
            let items = entries
                .iter()
                .map(|entry| match *entry {
                    MenuEntry::Action(label, shortcut) => item(cx, label, shortcut),
                    MenuEntry::Separator => Ok(MenuItem::separator()),
                })
                .collect::<io::Result<Vec<_>>>()?;
            Ok(Menu::new(name).items(items))
        })
        .collect::<io::Result<Vec<_>>>()?;
    cx.on_action::<MenuCommand>(|action, cx| run(*action, cx));
    cx.set_menus(menus);
    Ok(())
}

fn item(cx: &mut App, label: &'static str, shortcut: Shortcut) -> io::Result<MenuItem> {
    let action = MenuCommand(shortcut);
    let chord = mac_menu_binding(shortcut)
        .ok_or_else(|| io::Error::other(format!("missing shortcut for {label}")))?;
    // GPUI shows this binding in the native menu even though no view has this context.
    // Keep keyboard input in Docket's existing shortcut handlers.
    let context = KeyBindingContextPredicate::parse("DocketNativeMenu")
        .map_err(|err| io::Error::other(err.to_string()))?;
    let binding = KeyBinding::load(
        &chord,
        action.boxed_clone(),
        Some(context.into()),
        false,
        None,
        cx,
    )
    .map_err(|err| io::Error::other(err.to_string()))?;
    cx.bind_keys([binding]);
    Ok(MenuItem::action(label, action))
}

fn run(action: MenuCommand, cx: &mut App) {
    match action.0 {
        Shortcut::Hide => cx.hide(),
        Shortcut::Quit => cx.quit(),
        Shortcut::Cut
        | Shortcut::Copy
        | Shortcut::Paste
        | Shortcut::SelectAll
        | Shortcut::Minimize
        | Shortcut::Close => {
            let key = cx
                .key_bindings()
                .borrow()
                .bindings_for_action(&action)
                .next()
                .and_then(|binding| binding.keystrokes().first())
                .map(|key| key.inner().clone());
            if let Some(key) = key {
                dispatch_key(key, cx);
            }
        }
        Shortcut::History(_) => {}
    }
}

fn dispatch_key(key: Keystroke, cx: &mut App) {
    if let Some(window) = cx.active_window() {
        // GPUI dispatches menu actions with the active window already borrowed.
        cx.defer(move |cx| {
            drop(window.update(cx, |_, window, cx| {
                window.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: key,
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                );
            }));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{OperatingSystem, OwnedMenuItem};

    #[test]
    fn menu_command_cannot_be_built_from_json() {
        for json in ["null", "{}", r#"{"action":"Quit"}"#] {
            let value = serde_json::from_str(json).expect("valid JSON fixture");
            assert!(MenuCommand::build(value).is_err());
        }
    }

    #[gpui::test]
    fn close_menu_item_runs_the_window_shortcut(cx: &mut gpui::TestAppContext) {
        cx.add_empty_window()
            .update(|window, _| window.activate_window());
        cx.update(|cx| {
            assert!(cx.active_window().is_some());
            cx.set_global(docket_platform::KeyMap::Command);
            crate::Shell::bind_shortcuts(cx);
            install(cx).expect("install menus");
            let menus = cx.get_menus().expect("native menus installed");
            let window_menu = menus
                .iter()
                .find(|menu| menu.name == "Window")
                .expect("Window menu");
            let close = window_menu
                .items
                .iter()
                .find_map(|item| {
                    if let OwnedMenuItem::Action { name, action, .. } = item
                        && name == "Close Window"
                    {
                        Some(action.as_ref())
                    } else {
                        None
                    }
                })
                .expect("Close Window item");
            cx.dispatch_action(close);
        });
        cx.update(|cx| {
            assert!(
                cx.windows().is_empty(),
                "Close Window did not close the window"
            );
        });
    }

    #[gpui::test]
    fn menu_installation_uses_shared_bindings(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            install(cx).expect("install menus");
            let menus = cx.get_menus().expect("native menus installed");
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let rows = menus
                .iter()
                .map(|menu| {
                    let items = menu
                        .items
                        .iter()
                        .map(|item| match item {
                            OwnedMenuItem::Action { name, action, .. } => {
                                let mut bindings = keymap.bindings_for_action(action.as_ref());
                                let binding = bindings.next().expect("menu has its shortcut");
                                assert!(bindings.next().is_none());
                                assert!(
                                    !binding.predicate().expect("display-only binding").eval(&[])
                                );
                                assert!(cx.is_action_available(action.as_ref()));
                                let [key] = binding.keystrokes() else {
                                    panic!("expected a single keystroke for {name}");
                                };
                                format!("{name}: {}", key.unparse(OperatingSystem::Mac))
                            }
                            OwnedMenuItem::Separator => "—".to_owned(),
                            OwnedMenuItem::Submenu(_) | OwnedMenuItem::SystemMenu(_) => {
                                panic!("unexpected native menu item");
                            }
                        })
                        .collect::<Vec<_>>();
                    (menu.name.as_ref(), items)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                rows,
                [
                    (
                        "docket",
                        vec!["Hide docket: cmd-h", "—", "Quit docket: cmd-q"]
                    ),
                    (
                        "Edit",
                        vec![
                            "Cut: cmd-x",
                            "Copy: cmd-c",
                            "Paste: cmd-v",
                            "Select All: cmd-a"
                        ]
                    ),
                    ("Window", vec!["Minimize: cmd-m", "Close Window: cmd-w"]),
                ]
                .map(|(menu, items)| (
                    menu,
                    items.into_iter().map(str::to_owned).collect::<Vec<_>>()
                )),
            );
        });
    }
}
