use super::*;
use gpui::{EntityInputHandler, KeyDownEvent, Keystroke};

impl Session {
    pub(super) fn list_key(&mut self, key: &'static str) {
        self.dispatch(PlatformInput::KeyDown(KeyDownEvent {
            keystroke: Keystroke::parse(key).expect("key"),
            is_held: false,
            prefer_character_input: false,
        }));
        self.draw();
    }
    pub(super) fn type_search(&mut self, text: &str) {
        self.list_key("/");
        let editor = self.shell.update(&mut self.app, |s, _| {
            s.search.as_ref().expect("search").editor.clone()
        });
        self.app
            .update_window(self.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    assert!(input.focus.is_focused(w));
                    input.replace_text_in_range(None, text, w, cx);
                });
            })
            .expect("text");
        self.draw();
    }
}
#[test]
fn list_closed_filter_survives_install_and_is_saved_per_project() {
    use docket_core::column::{Actor, Change, Event, Run};
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    let template = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
    for i in 2..=7 {
        let id = format!("test-1.{i}");
        let ticket = template
            .replace("test-1", &id)
            .replace("parent: null", "parent: test-1");
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .expect("ticket")
            .write_all(ticket.as_bytes())
            .expect("write");
        docket_core::Repository::move_column(
            &root,
            &id,
            None,
            Change {
                actor: Actor::Owner,
                cause: Event::CloseWithoutDelivery,
                run: Run::Idle,
                public_reason: Some("Shipped"),
                at: jiff::Timestamp::now(),
            },
        )
        .expect("save Done card");
    }
    s.click_target("List");
    s.click_target("List status menu");
    for column in ["Backlog", "Ready", "In progress", "Review", "Blocked"] {
        s.click_target(&format!("List status {column}"));
    }
    s.list_key("escape");
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        for path in [s.dir.path().join("beta"), root] {
            model.add_repo(docket_core::Repository::load(&path).expect("repo"));
        }
        assert!(shell.install(model, std::time::Instant::now(), cx));
        assert!(!shell.list_contains("test-1.1"));
        shell.repo = 0;
        assert!(shell.list_contains("test-1.1"));
        shell.repo = 1;
    });
    s.draw();
    assert_eq!(s.state().screen, "List");
    s.shell.update(&mut s.app, |shell, _| {
        assert!(!shell.list_contains("test-1.1"));
        for i in 2..=7 {
            assert!(shell.list_contains(&format!("test-1.{i}")));
        }
    });
    s.type_search("test-1.7");
    s.hit("test-1.7");
    assert_eq!(s.state().selection.as_deref(), Some("test-1.7"));
}
impl Session {
    fn window_key(&mut self, key: &'static str) -> gpui::DispatchEventResult {
        self.app
            .update_window(self.handle.into(), |_, w, cx| {
                w.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: Keystroke::parse(key).expect("key"),
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                )
            })
            .expect("event")
    }
}

#[test]
fn command_window_shortcuts_work_when_the_focused_element_is_gone() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static QUIT: AtomicUsize = AtomicUsize::new(0);
    static HID: AtomicUsize = AtomicUsize::new(0);
    static MINIMIZED: AtomicUsize = AtomicUsize::new(0);

    let mut s = Session::open();
    // Focus a handle that is never painted so GPUI's dispatch path is the window root alone and
    // no listener on the shell runs; bind_shortcuts must still intercept window shortcuts.
    let detached = s.app.update(|cx| cx.focus_handle());
    // GPUI's test platform ignores quit and leaves hide and minimize unimplemented.
    s.app.update(|cx| {
        cx.set_global(docket_platform::KeyMap::Command);
        cx.set_global(crate::view::WindowOps {
            quit: |_| _ = QUIT.fetch_add(1, Ordering::SeqCst),
            hide: |_| _ = HID.fetch_add(1, Ordering::SeqCst),
            minimize: |_| _ = MINIMIZED.fetch_add(1, Ordering::SeqCst),
            ..crate::view::WindowOps::default()
        });
    });
    for key in ["cmd-h", "cmd-m", "cmd-q", "cmd-w"] {
        let unpainted = s
            .app
            .update_window(s.handle.into(), |_, w, cx| {
                detached.focus(w, cx);
                w.focused(cx).is_some_and(|h| !h.is_rendered(w))
            })
            .expect("focus");
        assert!(
            unpainted,
            "the regression needs focus on an unpainted handle ({key})"
        );
        let result = s.window_key(key);
        assert!(!result.propagate, "{key}");
        assert!(result.default_prevented, "{key}");
    }
    assert_eq!(QUIT.load(Ordering::SeqCst), 1);
    assert_eq!(HID.load(Ordering::SeqCst), 1);
    assert_eq!(MINIMIZED.load(Ordering::SeqCst), 1);
    assert!(s.app.update(|cx| cx.windows().is_empty()));
}

#[test]
fn control_keys_do_not_close_or_quit() {
    let mut s = Session::open();
    for key in ["ctrl-q", "ctrl-w", "ctrl-h", "ctrl-m"] {
        assert!(!s.window_key(key).default_prevented, "{key}");
    }
    assert!(s.app.update(|cx| !cx.windows().is_empty()));
}

#[test]
fn command_close_and_quit_reach_the_window_from_search() {
    let mut s = Session::open();
    s.hit("List");
    s.type_search("text");
    s.app
        .update(|cx| cx.set_global(docket_platform::KeyMap::Command));
    for key in ["cmd-q", "cmd-w"] {
        let result = s
            .app
            .update_window(s.handle.into(), |_, w, cx| {
                w.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: Keystroke::parse(key).expect("key"),
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                )
            })
            .expect("event");
        // GPUI's test platform ignores application quit; close removes the window.
        assert!(result.default_prevented, "{key}");
    }
    assert!(s.app.update(|cx| cx.windows().is_empty()));
}

#[test]
fn command_editing_round_trips_unicode_without_copying_on_selection() {
    let mut s = Session::open();
    s.app.update(|cx| {
        cx.set_global(docket_platform::KeyMap::Command);
        docket_platform::copy_text(cx, "before");
    });
    s.hit("List");
    s.type_search("café 🦀");
    s.list_key("cmd-a");
    s.list_key("ctrl-x");
    assert_eq!(s.clipboard().as_deref(), Some("before"));
    s.list_key("cmd-c");
    assert_eq!(s.clipboard().as_deref(), Some("café 🦀"));
    s.app.update(|cx| docket_platform::copy_text(cx, "other"));
    s.list_key("cmd-x");
    assert_eq!(s.clipboard().as_deref(), Some("café 🦀"));
    let editor = s.shell.update(&mut s.app, |shell, _| {
        shell.search.as_ref().expect("search").editor.clone()
    });
    s.app.update(|cx| assert_eq!(editor.read(cx).text, ""));
    s.list_key("cmd-v");
    s.app
        .update(|cx| assert_eq!(editor.read(cx).text, "café 🦀"));
}

#[test]
fn control_editing_ignores_command_shortcuts() {
    let mut s = Session::open();
    s.hit("List");
    s.type_search("π");
    s.list_key("ctrl-a");
    s.list_key("cmd-x");
    s.list_key("ctrl-c");
    assert_eq!(s.clipboard().as_deref(), Some("π"));
    s.list_key("ctrl-x");
    s.list_key("ctrl-v");
    s.list_key("ctrl-v");
    s.shell.update(&mut s.app, |shell, cx| {
        assert_eq!(
            shell.search.as_ref().expect("search").editor.read(cx).text,
            "ππ"
        );
    });
}

#[test]
fn list_search_is_private_and_keyboard_opens_a_result() {
    let mut s = Session::open();
    s.hit("List");
    s.draw();
    assert_eq!(s.state().screen, "List");
    s.type_search("private-query");
    s.hit("Home");
    s.draw();
    s.hit("List");
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        assert!(!shell.list_contains("test-1.1"));
    });
    let records = s.records();
    assert!(
        records
            .iter()
            .any(|r| matches!(r.detail, Detail::Search { results: 0 }))
    );
    assert!(!format!("{records:?}").contains("private-query"));
    s.list_key("escape");
    s.type_search("READ test-1.1");
    s.list_key("enter");
    assert_eq!(s.state().selection.as_deref(), Some("test-1.1"));
    s.list_key("escape");
    assert_eq!(s.state().screen, "List");
    s.list_key("enter");
    assert_eq!(s.state().selection.as_deref(), Some("test-1.1"));
    s.hit("Close");
    assert_eq!(s.state().screen, "List");
}
