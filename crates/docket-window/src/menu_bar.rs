//! Native application menus.

use docket_platform::{MAC_MENU_BAR, MenuEntry, Shortcut, mac_menu_binding};
use gpui::{
    Action, AnyWindowHandle, App, KeyBinding, KeyBindingContextPredicate, KeyDownEvent, Keystroke,
    Menu, MenuItem, PlatformInput,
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
    let window = match action.0 {
        Shortcut::Hide => return cx.hide(),
        Shortcut::Quit => return cx.quit(),
        Shortcut::Cut | Shortcut::Copy | Shortcut::Paste | Shortcut::SelectAll => {
            cx.active_window()
        }
        Shortcut::Minimize | Shortcut::Close => window_menu_target(cx),
        Shortcut::History(_) => None,
    };
    let Some(window) = window else { return };
    let key = cx
        .key_bindings()
        .borrow()
        .bindings_for_action(&action)
        .next()
        .and_then(|binding| binding.keystrokes().first())
        .map(|key| key.inner().clone());
    if let Some(key) = key {
        dispatch_key(window, key, cx);
    }
}

fn window_menu_target(cx: &App) -> Option<AnyWindowHandle> {
    // After unhide, AppKit can have an ordered window but no main window.
    cx.active_window()
        .or_else(|| cx.window_stack()?.into_iter().next())
        .or_else(|| match cx.windows().as_slice() {
            [only] => Some(*only),
            _ => None,
        })
}

fn dispatch_key(window: AnyWindowHandle, key: Keystroke, cx: &mut App) {
    // GPUI can dispatch menu actions with the active window already borrowed.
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
            install_menu_for_test(cx);
            press_menu_item(cx, "Window", "Close Window");
        });
        cx.update(|cx| {
            assert!(
                cx.windows().is_empty(),
                "Close Window did not close the window"
            );
        });
    }

    #[gpui::test]
    fn close_menu_item_closes_the_only_window_without_a_key_window(cx: &mut gpui::TestAppContext) {
        let window = cx.add_empty_window();
        window.update(|window, _| window.activate_window());
        window.deactivate_window();
        cx.update(|cx| {
            assert!(cx.active_window().is_none());
            assert_eq!(cx.windows().len(), 1);
            install_menu_for_test(cx);
            press_menu_item(cx, "Window", "Close Window");
        });
        cx.update(|cx| {
            assert!(cx.windows().is_empty(), "Close Window left the window open");
        });
    }

    #[gpui::test]
    fn minimize_menu_item_reaches_the_only_window_without_a_key_window(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::sync::atomic::{AtomicUsize, Ordering};

        static MINIMIZED: AtomicUsize = AtomicUsize::new(0);
        let window = cx.add_empty_window();
        window.update(|window, _| window.activate_window());
        window.deactivate_window();
        cx.update(|cx| {
            assert!(cx.active_window().is_none());
            assert_eq!(cx.windows().len(), 1);
            cx.set_global(crate::view::WindowOps {
                minimize: |_| _ = MINIMIZED.fetch_add(1, Ordering::SeqCst),
                ..crate::view::WindowOps::default()
            });
            install_menu_for_test(cx);
            press_menu_item(cx, "Window", "Minimize");
        });
        assert_eq!(MINIMIZED.load(Ordering::SeqCst), 1);
    }

    fn install_menu_for_test(cx: &mut App) {
        cx.set_global(docket_platform::KeyMap::Command);
        crate::Shell::bind_shortcuts(cx);
        install(cx).expect("install menus");
    }

    fn press_menu_item(cx: &mut App, menu_name: &str, item_name: &str) {
        let menus = cx.get_menus().expect("native menus installed");
        let menu = menus
            .iter()
            .find(|menu| menu.name == menu_name)
            .expect("menu");
        let item = menu
            .items
            .iter()
            .find_map(|item| {
                if let OwnedMenuItem::Action { name, action, .. } = item
                    && name == item_name
                {
                    Some(action.as_ref())
                } else {
                    None
                }
            })
            .expect("menu item");
        cx.dispatch_action(item);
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
