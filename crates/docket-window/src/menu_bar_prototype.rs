//! Throwaway native menu bar for the docket-e8q design round.

use docket_platform::{KeyMap, Shortcut, shortcut_key};
use gpui::{
    Action, App, KeyBinding, KeyBindingContextPredicate, KeyDownEvent, Keystroke, Menu, MenuItem,
    PlatformInput,
};

gpui::actions!(
    menu_bar_prototype,
    [Hide, Quit, Cut, Copy, Paste, SelectAll, Minimize, Close]
);

pub(super) fn install(cx: &mut App) {
    let menus = [
        Menu::new("docket").items(vec![
            item(cx, "Hide docket", Hide, Shortcut::Hide, App::hide),
            MenuItem::separator(),
            item(cx, "Quit docket", Quit, Shortcut::Quit, App::quit),
        ]),
        Menu::new("Edit").items(vec![
            window_item(cx, "Cut", Cut, Shortcut::Cut),
            window_item(cx, "Copy", Copy, Shortcut::Copy),
            window_item(cx, "Paste", Paste, Shortcut::Paste),
            window_item(cx, "Select All", SelectAll, Shortcut::SelectAll),
        ]),
        Menu::new("Window").items(vec![
            window_item(cx, "Minimize", Minimize, Shortcut::Minimize),
            window_item(cx, "Close Window", Close, Shortcut::Close),
        ]),
    ];
    cx.set_menus(menus);
}

fn item<A: Action>(
    cx: &mut App,
    label: &'static str,
    action: A,
    shortcut: Shortcut,
    run: impl Fn(&App) + 'static,
) -> MenuItem {
    register(cx, &action, shortcut, move |_, cx| run(cx));
    MenuItem::action(label, action)
}

fn window_item<A: Action>(
    cx: &mut App,
    label: &'static str,
    action: A,
    shortcut: Shortcut,
) -> MenuItem {
    register(cx, &action, shortcut, |key, cx| {
        if let Some(window) = cx.active_window() {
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
    });
    MenuItem::action(label, action)
}

fn register<A: Action>(
    cx: &mut App,
    action: &A,
    shortcut: Shortcut,
    run: impl Fn(Keystroke, &mut App) + 'static,
) {
    let Some(key) = shortcut_key(KeyMap::Command, shortcut) else {
        return;
    };
    let binding = format!("cmd-{key}");
    // GPUI shows the binding even when its context is inactive. Leave keyboard dispatch to nm3.
    let Ok(context) = KeyBindingContextPredicate::parse("DocketNativeMenuPrototype") else {
        return;
    };
    let Ok(display_binding) = KeyBinding::load(
        &binding,
        action.boxed_clone(),
        Some(context.into()),
        false,
        None,
        cx,
    ) else {
        return;
    };
    let Some(key) = display_binding
        .keystrokes()
        .first()
        .map(|k| k.inner().clone())
    else {
        return;
    };
    cx.bind_keys([display_binding]);
    cx.on_action::<A>(move |_, cx| run(key.clone(), cx));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn menu_installation_uses_shared_bindings(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            install(cx);
            let menus = cx.get_menus().unwrap();
            assert_eq!(
                menus
                    .iter()
                    .map(|menu| menu.name.as_ref())
                    .collect::<Vec<_>>(),
                ["docket", "Edit", "Window"],
            );
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let mut rows = Vec::new();
            for menu in &menus {
                for item in &menu.items {
                    if let gpui::OwnedMenuItem::Action { name, action, .. } = item {
                        let mut bindings = keymap.bindings_for_action(action.as_ref());
                        let binding = bindings.next().unwrap();
                        assert!(bindings.next().is_none());
                        assert!(!binding.predicate().unwrap().eval(&[]));
                        assert!(cx.is_action_available(action.as_ref()));
                        let key = binding.keystrokes().first().unwrap();
                        rows.push((name.as_ref(), key.unparse(gpui::OperatingSystem::Mac)));
                    }
                }
            }
            assert_eq!(
                rows.iter()
                    .map(|(name, key)| (*name, key.as_str()))
                    .collect::<Vec<_>>(),
                [
                    ("Hide docket", "cmd-h"),
                    ("Quit docket", "cmd-q"),
                    ("Cut", "cmd-x"),
                    ("Copy", "cmd-c"),
                    ("Paste", "cmd-v"),
                    ("Select All", "cmd-a"),
                    ("Minimize", "cmd-m"),
                    ("Close Window", "cmd-w"),
                ],
            );
        });
    }
}
