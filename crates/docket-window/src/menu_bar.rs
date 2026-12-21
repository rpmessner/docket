//! Native application menus.

use docket_platform::{Shortcut, mac_menu_binding};
use gpui::{
    Action, App, KeyBinding, KeyBindingContextPredicate, KeyDownEvent, Keystroke, Menu, MenuItem,
    PlatformInput,
};
use std::io;

gpui::actions!(
    menu_bar,
    [Hide, Quit, Cut, Copy, Paste, SelectAll, Minimize, Close]
);

pub(super) fn install(cx: &mut App) -> io::Result<()> {
    let menus = [
        Menu::new("docket").items(vec![
            item(cx, "Hide docket", Hide, Shortcut::Hide, |_, cx| cx.hide())?,
            MenuItem::separator(),
            item(cx, "Quit docket", Quit, Shortcut::Quit, |_, cx| cx.quit())?,
        ]),
        Menu::new("Edit").items(vec![
            item(cx, "Cut", Cut, Shortcut::Cut, dispatch_key)?,
            item(cx, "Copy", Copy, Shortcut::Copy, dispatch_key)?,
            item(cx, "Paste", Paste, Shortcut::Paste, dispatch_key)?,
            item(
                cx,
                "Select All",
                SelectAll,
                Shortcut::SelectAll,
                dispatch_key,
            )?,
        ]),
        Menu::new("Window").items(vec![
            item(cx, "Minimize", Minimize, Shortcut::Minimize, dispatch_key)?,
            item(cx, "Close Window", Close, Shortcut::Close, dispatch_key)?,
        ]),
    ];
    cx.set_menus(menus);
    Ok(())
}

fn item<A: Action>(
    cx: &mut App,
    label: &'static str,
    action: A,
    shortcut: Shortcut,
    run: impl Fn(Keystroke, &mut App) + 'static,
) -> io::Result<MenuItem> {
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
    let [key] = binding.keystrokes() else {
        return Err(io::Error::other(format!(
            "expected one keystroke for {label}"
        )));
    };
    let key = key.inner().clone();
    cx.bind_keys([binding]);
    cx.on_action::<A>(move |_, cx| run(key.clone(), cx));
    Ok(MenuItem::action(label, action))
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
            )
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
