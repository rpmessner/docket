use super::*;
use gpui::EntityInputHandler;

#[test]
fn stale_focus_after_project_click_keeps_answered_search_slash_and_escape_working() {
    let mut s = Session::sized(1198., 720.);
    let (store, id) = s.ask(None);
    let answered = store
        .respond(
            &store.show(&id).expect("question"),
            docket_core::question::Action::Accept,
        )
        .expect("answer")
        .question;
    let beta = s.dir.path().join("beta");
    s.shell.update(&mut s.app, |shell, cx| {
        shell
            .model
            .as_mut()
            .expect("model")
            .questions
            .insert(beta, vec![answered]);
        cx.notify();
    });
    s.draw();

    // Put beta on Answered, switch to alpha, then return via beta's tab (which leaves
    // focus on the inactive tab's anonymous handle once beta becomes active).
    s.click_target("List");
    s.hit("beta");
    if s.visible("Open Review desk") {
        s.click_target("List");
    }
    s.reveal("Answered", "›");
    s.hit("Answered");
    s.draw();
    s.bounds("answer search");
    s.hit("alpha");
    s.hit("beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert_eq!(s.state().tickets, "List");
    s.bounds("answer search");

    s.list_key("/");
    let editor = s.shell.update(&mut s.app, |shell, _| {
        shell.inbox.answers.editor.clone().expect("answer search")
    });
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                assert!(
                    input.focus.is_focused(w),
                    "/ after project click should focus the answer search editor"
                );
                input.replace_text_in_range(None, "missing", w, cx);
            });
        })
        .expect("type answer query");
    s.draw();
    assert!(s.visible("no answers found"));

    // Leave focus stale again while the search query is active, then verify Escape clears it.
    s.hit("alpha");
    s.hit("beta");
    s.list_key("escape");
    assert!(!s.visible("no answers found"));
    assert!(s.visible(&format!("answer {id}")));
}

#[test]
fn stale_focus_keeps_text_selection_copy_and_escape_working() {
    for (keymap, copy_key) in [
        (docket_platform::KeyMap::Control, "ctrl-c"),
        (docket_platform::KeyMap::Command, "cmd-c"),
    ] {
        let mut s = Session::sized(1198., 720.);
        s.hit("List");
        let (_, id) = s.ask(None);
        s.draw();
        s.app.update(|cx| {
            cx.set_global(keymap);
            docket_platform::copy_text(cx, "unchanged");
        });
        let start = s.list_fixture_title_at(0);
        let end = s.list_fixture_title_at(6);
        s.select_text(start, end);

        // Move focus to the waiting question's editor without clicking, then remove that
        // question so the focused handle is no longer painted while text stays selected.
        let editor = s
            .shell
            .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
        s.app
            .update_window(s.handle.into(), |_, w, cx| {
                editor.read(cx).focus.clone().focus(w, cx);
            })
            .expect("focus editor");
        s.draw();
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().expect("model").questions.clear();
            cx.notify();
        });
        s.draw();

        s.list_key(copy_key);
        assert_eq!(s.clipboard().as_deref(), Some("Read m"), "{copy_key}");

        s.list_key("escape");
        s.app
            .update(|cx| docket_platform::copy_text(cx, "unchanged"));
        s.list_key(copy_key);
        assert_eq!(
            s.clipboard().as_deref(),
            Some("unchanged"),
            "Escape with stale focus should clear text selection ({copy_key})"
        );
    }
}

fn with_beta_badge() -> Session {
    let mut s = Session::open().on_list();
    s.ask(None);
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    s.shell.update(&mut s.app, |shell, _| {
        let questions = &mut shell.model.as_mut().unwrap().questions;
        let fixture = questions.remove(&alpha).unwrap();
        questions.insert(beta, fixture);
    });
    s.draw();
    s
}

#[test]
fn badge_click_keeps_history_keys_working() {
    for (keymap, back, forward) in [
        (docket_platform::KeyMap::Control, "alt-left", "alt-right"),
        (docket_platform::KeyMap::Command, "cmd-[", "cmd-]"),
    ] {
        let mut s = with_beta_badge();
        s.app.update(|cx| cx.set_global(keymap));
        assert_eq!(s.state().repo.as_deref(), Some("alpha"));
        s.hit("needs you beta");
        assert_eq!(s.state().repo.as_deref(), Some("beta"));

        s.list_key(back);
        assert_eq!(s.state().repo.as_deref(), Some("alpha"), "{back}");

        s.list_key(forward);
        assert_eq!(s.state().repo.as_deref(), Some("beta"), "{forward}");
    }
}

#[test]
fn badge_click_keeps_tab_navigation_working() {
    let mut s = with_beta_badge();
    s.hit("needs you beta");
    let before = s
        .app
        .update_window(s.handle.into(), |_, w, cx| {
            let focused = w.focused(cx).expect("reclaimed focus");
            assert!(
                focused.is_rendered(w),
                "focus after badge click should be painted"
            );
            focused
        })
        .expect("focus before tab");

    s.list_key("tab");
    let after = s
        .app
        .update_window(s.handle.into(), |_, w, cx| {
            let focused = w.focused(cx).expect("focus after tab");
            assert!(focused.is_rendered(w));
            focused
        })
        .expect("focus after tab");
    assert_ne!(after, before, "Tab after badge click should move focus");
}

#[test]
fn stale_editor_focus_in_list_keeps_slash_search_working() {
    let mut s = Session::sized(1198., 720.);
    let (_, id) = s.ask(None);
    s.hit("Questions");
    s.hit("List");
    s.draw();

    // Focus the waiting question's editor, then answer it so that editor disappears.
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.read(cx).focus.clone().focus(w, cx);
        })
        .expect("focus editor");
    s.draw();
    s.hit("Accept");
    s.draw();

    s.list_key("/");
    let search_editor = s.shell.update(&mut s.app, |shell, _| {
        shell.search.as_ref().expect("list search").editor.clone()
    });
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            search_editor.update(cx, |input, cx| {
                assert!(
                    input.focus.is_focused(w),
                    "/ after focused editor disappears should focus List search"
                );
                input.replace_text_in_range(None, "missing", w, cx);
            });
        })
        .expect("type list search");
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        assert!(!shell.list_contains("test-1.1"));
    });

    s.list_key("escape");
    s.shell.update(&mut s.app, |shell, _| {
        assert!(shell.list_contains("test-1.1"));
    });
}

#[test]
fn painted_text_editor_keeps_focus_and_editing() {
    let mut s = Session::open();
    s.hit("List");
    s.list_key("/");
    s.draw();
    let editor = s.shell.update(&mut s.app, |shell, _| {
        shell.search.as_ref().expect("search").editor.clone()
    });
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                assert!(input.focus.is_focused(w));
                assert!(input.focus.is_rendered(w));
                input.replace_text_in_range(None, "test-1.1", w, cx);
            });
        })
        .expect("edit");
    s.draw();
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            assert!(editor.read(cx).focus.is_focused(w));
            assert_eq!(editor.read(cx).text, "test-1.1");
        })
        .expect("still focused");
}
