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
fn board_filters_survive_install_and_more_opens_all_closed_children() {
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    let template = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
    for i in 2..=7 {
        let id = format!("test-1.{i}");
        let ticket = template
            .replace("test-1", &id)
            .replace("parent: null", "parent: test-1")
            .replace("status: open", "status: closed")
            .replace("closed: null", "closed: 2026-12-13")
            .replace("close_reason: null", "close_reason: shipped");
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .expect("ticket")
            .write_all(ticket.as_bytes())
            .expect("write");
    }
    s.hit("Show Done");
    s.draw();
    s.hit("List");
    s.draw();
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        for path in [s.dir.path().join("beta"), root] {
            model.add_repo(docket_core::Repository::load(&path).expect("repo"));
        }
        assert!(shell.install(model, std::time::Instant::now(), cx));
        assert!(
            shell
                .filters()
                .board
                .visible(docket_core::graph::State::Closed)
        );
        shell.repo = 0;
        assert!(
            !shell
                .filters()
                .board
                .visible(docket_core::graph::State::Closed)
        );
        shell.repo = 1;
    });
    s.draw();
    s.hit("Board");
    s.draw();
    s.hit("View all");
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
#[test]
fn command_window_shortcuts_work_with_nothing_focused() {
    use std::sync::atomic::{AtomicBool, Ordering};

    static HID: AtomicBool = AtomicBool::new(false);
    static MINIMIZED: AtomicBool = AtomicBool::new(false);
    HID.store(false, Ordering::SeqCst);
    MINIMIZED.store(false, Ordering::SeqCst);

    let mut s = Session::sized(1200., 800.);
    // GPUI's TestPlatform leaves hide() and minimize() unimplemented!();
    // overriding those two hooks confirms cmd-h and cmd-m reach the window interceptor without focus.
    s.app.update(|cx| {
        cx.set_global(docket_platform::KeyMap::Command);
        cx.set_global(crate::view::WindowOps {
            hide: |_| HID.store(true, Ordering::SeqCst),
            minimize: |_| MINIMIZED.store(true, Ordering::SeqCst),
            ..crate::view::WindowOps::default()
        });
    });
    // Focus an unmounted handle so dispatch_path collapses to [root_node_id()]
    // (the same state after closing a focused editor/popover or when no view holds focus).
    let _detached = s
        .app
        .update_window(s.handle.into(), |_, w, cx| {
            let detached = cx.focus_handle();
            detached.focus(w, cx);
            detached
        })
        .expect("focus");
    for key in ["cmd-q", "cmd-h", "cmd-m", "cmd-w"] {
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
        assert!(!result.propagate, "{key} should be handled without focus");
        assert!(result.default_prevented, "{key} should prevent default");
    }
    assert!(HID.load(Ordering::SeqCst), "cmd-h should hide");
    assert!(MINIMIZED.load(Ordering::SeqCst), "cmd-m should minimize");
    assert!(s.app.update(|cx| cx.windows().is_empty()));
}

#[test]
fn command_history_and_selection_copy_work_without_focus() {
    let mut s = Session::sized(1200., 800.);
    s.app.update(|cx| {
        cx.set_global(docket_platform::KeyMap::Command);
        docket_platform::copy_text(cx, "before");
    });
    let start = s.text_at("Read me", 0);
    let end = s.text_at("Read me", 6);
    s.select_text(start, end);
    // Focus an unmounted handle so dispatch_path collapses to [root_node_id()].
    let _detached = s
        .app
        .update_window(s.handle.into(), |_, w, cx| {
            let detached = cx.focus_handle();
            detached.focus(w, cx);
            detached
        })
        .expect("focus");
    s.list_key("cmd-c");
    assert_eq!(s.clipboard().as_deref(), Some("Read m"));
    s.hit("Timeline");
    let _detached = s
        .app
        .update_window(s.handle.into(), |_, w, cx| {
            let detached = cx.focus_handle();
            detached.focus(w, cx);
            detached
        })
        .expect("focus");
    s.list_key("cmd-[");
    assert_eq!(s.state().tickets, "Dashboard");
    s.list_key("cmd-]");
    assert_eq!(s.state().tickets, "Timeline");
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
    s.hit("Board");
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
