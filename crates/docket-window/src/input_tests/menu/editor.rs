use super::*;
use crate::editor::Editor;
use crate::theme::Theme;
use docket_platform::{Appearance, KeyMap};
use gpui::EntityInputHandler;
use std::path::Path;

const DRAFT: &str = "Keep seven daily snapshots on the local drive before pruning.";
const ASK: &str = "Nightly snapshots currently retain 30 days on the local drive. Keeping seven daily snapshots cuts disk usage by three quarters while still covering a full work week.";

fn editor_center(s: &mut Session, editor: &Entity<Editor>) -> gpui::Point<gpui::Pixels> {
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            crate::editor::spot_bounds(w, editor, cx)
                .expect("editor spot bounds")
                .center()
        })
        .expect("window")
}

fn clipboard_text(s: &mut Session) -> Option<String> {
    s.app
        .update(|cx| docket_platform::paste_item(cx).and_then(|item| item.text()))
}

fn focus_and_set(
    s: &mut Session,
    editor: &Entity<Editor>,
    text: &str,
    selection: std::ops::Range<usize>,
) {
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.focus.focus(w, cx);
                e.text = text.to_owned();
                let start = e
                    .text
                    .get(..selection.start)
                    .map_or(0, |s| s.encode_utf16().count());
                let end = e
                    .text
                    .get(..selection.end)
                    .map_or(start, |s| s.encode_utf16().count());
                e.set_selected_text_range(start..end, w, cx);
            });
        })
        .expect("focus editor");
    s.draw();
}

#[test]
fn editor_menu_actions_enabled_states_and_focus_preservation() {
    let mut s = Session::sized(1198., 720.);
    let (_, id) = s.ask_with_evidence(None, "retention-policy.md");
    s.hit("Questions");
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());

    // 1. Empty field + empty clipboard: all 4 rows shown, none enabled, card evidence does NOT leak.
    focus_and_set(&mut s, &editor, "", 0..0);
    let pos = editor_center(&mut s, &editor);
    s.right_at(pos);
    s.assert_menu_stays_open("menu Paste");
    assert!(s.visible("menu Cut"));
    assert!(s.visible("menu Copy"));
    assert!(s.visible("menu Paste"));
    assert!(s.visible("menu Select All"));
    assert!(!s.visible("menu Open retention-policy.md"));
    // Clicking disabled rows or pressing Enter leaves menu open and editor untouched.
    s.hit("menu Paste");
    assert!(s.visible("menu Paste"));
    s.list_key("enter");
    assert!(s.visible("menu Paste"));
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            assert!(editor.read(cx).focus.is_focused(w));
            assert_eq!(editor.read(cx).text, "");
        })
        .unwrap();
    // Escape closes without mutating and keeps focus in the editor.
    s.list_key("escape");
    assert!(!s.visible("menu Paste"));
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            assert!(editor.read(cx).focus.is_focused(w));
        })
        .unwrap();

    // 2. Text present, caret at index 5 ("Keep |snapshots"), clipboard ready:
    // Cut & Copy disabled, Paste highlighted & inserts at caret.
    focus_and_set(&mut s, &editor, "Keep snapshots", 5..5);
    s.app
        .update(|cx| docket_platform::copy_text(cx, "seven daily "));
    s.right_at(pos);
    s.assert_menu_stays_open("menu Paste");
    // Clicking disabled Cut or Copy keeps menu open and does not overwrite clipboard.
    s.hit("menu Cut");
    assert!(s.visible("menu Paste"));
    assert_eq!(clipboard_text(&mut s).as_deref(), Some("seven daily "));
    s.hit("menu Copy");
    assert!(s.visible("menu Paste"));
    assert_eq!(clipboard_text(&mut s).as_deref(), Some("seven daily "));
    // Clicking Paste inserts at caret and closes menu.
    s.hit("menu Paste");
    assert!(!s.visible("menu Paste"));
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            assert!(editor.read(cx).focus.is_focused(w));
            assert_eq!(editor.read(cx).text, "Keep seven daily snapshots");
        })
        .unwrap();

    // 3. Selection ("seven daily "): Copy copies to clipboard without deleting.
    focus_and_set(&mut s, &editor, "Keep seven daily snapshots", 5..16);
    s.app
        .update(|cx| docket_platform::copy_text(cx, "unrelated"));
    s.right_at(pos);
    s.hit("menu Copy");
    assert_eq!(clipboard_text(&mut s).as_deref(), Some("seven daily"));
    assert_eq!(
        s.app.update(|cx| editor.read(cx).text.clone()),
        "Keep seven daily snapshots"
    );

    // 4. Selection ("seven daily "): Paste replaces the selection.
    s.app
        .update(|cx| docket_platform::copy_text(cx, "thirty nightly"));
    s.right_at(pos);
    s.hit("menu Paste");
    assert_eq!(
        s.app.update(|cx| editor.read(cx).text.clone()),
        "Keep thirty nightly snapshots"
    );

    // 5. Selection ("thirty nightly "): Cut copies to clipboard and removes it.
    focus_and_set(&mut s, &editor, "Keep thirty nightly snapshots", 5..20);
    s.right_at(pos);
    s.hit("menu Cut");
    assert_eq!(clipboard_text(&mut s).as_deref(), Some("thirty nightly "));
    assert_eq!(
        s.app.update(|cx| editor.read(cx).text.clone()),
        "Keep snapshots"
    );

    // 6. Select All selects entire field, then Copy puts all text on clipboard.
    s.right_at(pos);
    s.hit("menu Select All");
    s.app.update(|cx| assert!(editor.read(cx).has_selection()));
    s.right_at(pos);
    s.hit("menu Copy");
    assert_eq!(clipboard_text(&mut s).as_deref(), Some("Keep snapshots"));
}

fn paste_via_menu(s: &mut Session, editor: &Entity<Editor>, text: &str) {
    s.app.update(|cx| docket_platform::copy_text(cx, text));
    let pos = editor_center(s, editor);
    s.right_at(pos);
    s.hit("menu Paste");
    assert_eq!(s.app.update(|cx| editor.read(cx).text.clone()), text);
}

#[test]
fn editor_menu_opens_on_decision_and_backlog_editors() {
    // 1. Answer box
    {
        let mut s = Session::sized(1198., 720.);
        let (_, id) = s.ask(None);
        s.hit("Questions");
        let editor = s
            .shell
            .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
        paste_via_menu(&mut s, &editor, "answer paste");
    }

    // 2. Step Reason & Step Result editors
    {
        let mut s = Session::sized(1198., 900.);
        let alpha = s.dir.path().join("alpha");
        let store = docket_core::steps::Steps::open(&alpha).expect("steps");
        let step = store
            .create(
                Some("test-1.1"),
                "Check the new menu.",
                "Verify paste works.",
                None,
                "t99",
            )
            .expect("step");
        s.shell.update(&mut s.app, |shell, cx| {
            shell
                .model
                .as_mut()
                .expect("model")
                .steps
                .insert(alpha, vec![step]);
            cx.notify();
        });
        s.draw();
        s.hit("Your steps");
        s.hit("Cannot do");
        let reason = s
            .shell
            .update(&mut s.app, |shell, _| shell.steps.editor.clone().unwrap());
        paste_via_menu(&mut s, &reason, "blocked reason");

        s.hit("Cancel");
        s.hit("Add result");
        let result = s
            .shell
            .update(&mut s.app, |shell, _| shell.steps.editor.clone().unwrap());
        paste_via_menu(&mut s, &result, "step result");
    }

    // 3. Backlog park reason editor
    {
        let mut s = Session::sized(1198., 800.);
        s.hit("needs you alpha");
        s.row_action("test-1.1", "Move to Backlog");
        let editor = s
            .shell
            .update(&mut s.app, |shell, _| shell.backlog.editor.clone().unwrap());
        paste_via_menu(&mut s, &editor, "wait for review");
    }
}

#[test]
fn editor_menu_opens_on_search_and_machine_editors() {
    // 4. Ticket list search editor
    {
        let mut s = Session::sized(1198., 720.);
        s.hit("List");
        s.list_key("/");
        let editor = s.shell.update(&mut s.app, |shell, _| {
            shell.search.as_ref().expect("search").editor.clone()
        });
        paste_via_menu(&mut s, &editor, "test-1");
    }

    // 5. Answered search editor
    {
        let mut s = Session::sized(1198., 720.);
        let (store, id) = s.ask(None);
        let answered = store
            .respond(
                &store.show(&id).expect("question"),
                docket_core::question::Action::Accept,
            )
            .expect("answer")
            .question;
        let root = s.dir.path().join("alpha");
        s.shell.update(&mut s.app, |shell, cx| {
            shell
                .model
                .as_mut()
                .expect("model")
                .questions
                .insert(root, vec![answered]);
            cx.notify();
        });
        s.draw();
        s.reveal("Answered", "›");
        s.hit("Answered");
        let editor = s.shell.update(&mut s.app, |shell, _| {
            shell.inbox.answers.editor.clone().unwrap()
        });
        paste_via_menu(&mut s, &editor, "snapshots");
    }

    // 6. Machine add form editors (name & address), plus Escape only closes menu
    {
        let mut s = Session::sized(1198., 720.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.strip_fixture(&["laptop"]);
        });
        s.draw();
        s.hit("Add machine");
        let name_ed = s
            .shell
            .update(&mut s.app, |shell, _| shell.add_editor(false));
        let addr_ed = s
            .shell
            .update(&mut s.app, |shell, _| shell.add_editor(true));
        let pos = editor_center(&mut s, &name_ed);
        s.right_at(pos);
        assert!(s.visible("menu Paste"));
        s.list_key("escape");
        assert!(!s.visible("menu Paste"));
        assert!(s.visible("Cancel"));
        paste_via_menu(&mut s, &name_ed, "studio");
        paste_via_menu(&mut s, &addr_ed, "studio.local");
    }
}

#[test]
fn editor_menu_click_outside_keyboard_unfocused_and_remote_machine() {
    // Click outside dismisses without pasting; keyboard Enter/Shift+F10 and unfocused paste work.
    {
        let mut s = Session::sized(1198., 720.);
        let (_, id) = s.ask(None);
        s.hit("Questions");
        let editor = s
            .shell
            .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
        s.app.update(|cx| docket_platform::copy_text(cx, "hello"));

        // Right-click while unfocused, then click outside: dismisses without pasting.
        let pos = editor_center(&mut s, &editor);
        s.right_at(pos);
        assert!(s.visible("menu Paste"));
        let outside = s.bounds("ask text").center();
        s.dispatch(PlatformInput::MouseDown(MouseDownEvent {
            position: outside,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }));
        s.dispatch(PlatformInput::MouseUp(MouseUpEvent {
            position: outside,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }));
        s.draw();
        assert!(!s.visible("menu Paste"));
        assert_eq!(s.app.update(|cx| editor.read(cx).text.clone()), "");

        // Right-click while unfocused and choose Paste: pastes and focuses the editor.
        s.right_at(pos);
        s.hit("menu Paste");
        s.app
            .update_window(s.handle.into(), |_, w, cx| {
                assert!(editor.read(cx).focus.is_focused(w));
                assert_eq!(editor.read(cx).text, "hello");
            })
            .unwrap();

        // Shift+F10 opens the menu on the focused editor, and Enter activates highlighted Paste.
        s.app.update(|cx| docket_platform::copy_text(cx, " world"));
        s.list_key("shift-f10");
        assert!(s.visible("menu Paste"));
        s.list_key("enter");
        assert!(!s.visible("menu Paste"));
        assert_eq!(
            s.app.update(|cx| editor.read(cx).text.clone()),
            "hello world"
        );
    }

    // Remote machine screen: editor menu works, non-editor right-click stays quiet, switch dismisses.
    {
        let mut s = Session::sized(1198., 920.);
        let (store, id) = s.ask(None);
        let mut q = store.show(&id).unwrap();
        q.ask = "Restore the last project?".into();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.selected = Some("work_mac".into());
            shell.machines.fixture("connected", vec![q]);
        });
        s.draw();
        let editor = s
            .app
            .update_window(s.handle.into(), |_, w, cx| {
                crate::editor::first_spot(w, cx).expect("remote answer editor")
            })
            .expect("window");

        // Right-click outside any editor on a remote screen does not open local menus.
        let outside = s.bounds("machine strip").center();
        s.right_at(outside);
        assert!(!s.visible("menu Paste"));
        assert!(!s.visible("menu Copy"));

        // Right-click inside the remote answer editor opens Full edit and pastes.
        paste_via_menu(&mut s, &editor, "remote paste");

        // Open the menu again, then click outside on Local: first click dismisses the menu
        // without switching; second click switches back to Local cleanly.
        let pos = editor_center(&mut s, &editor);
        s.right_at(pos);
        assert!(s.visible("menu Paste"));
        s.hit("Local machine");
        assert!(!s.visible("menu Paste"));
        s.hit("Local machine");
        assert!(!s.visible("machine strip"));
    }
}

#[test]
fn editor_menu_shows_platform_modifier_hints() {
    let mut s = Session::sized(1198., 720.);
    let (_, id) = s.ask(None);
    s.hit("Questions");
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    focus_and_set(&mut s, &editor, "hello", 0..5);
    s.app.update(|cx| docket_platform::copy_text(cx, "world"));
    let pos = editor_center(&mut s, &editor);

    s.app.update(|cx| cx.set_global(KeyMap::Control));
    s.right_at(pos);
    assert!(s.visible("menu hint Ctrl+X"));
    assert!(s.visible("menu hint Ctrl+C"));
    assert!(s.visible("menu hint Ctrl+V"));
    assert!(s.visible("menu hint Ctrl+A"));
    s.list_key("escape");

    s.app.update(|cx| cx.set_global(KeyMap::Command));
    s.right_at(pos);
    assert!(s.visible("menu hint ⌘X"));
    assert!(s.visible("menu hint ⌘C"));
    assert!(s.visible("menu hint ⌘V"));
    assert!(s.visible("menu hint ⌘A"));
    s.list_key("escape");
}

fn shot_bytes(s: &mut Session) -> Vec<u8> {
    s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    })
}

fn write_shot(out: Option<&Path>, change: &str, name: &str, bytes: &[u8]) {
    if let Some(root) = out {
        let dir = root.join(change);
        fs::create_dir_all(&dir).expect("capture dir");
        docket_platform::save_capture(&dir.join(name), bytes).expect("save capture");
    }
}

#[test]
fn editor_menu_full_edit_captures() {
    let out = std::env::var_os("DOCKET_EDIT_MENU_SHOTS").map(std::path::PathBuf::from);
    let caret = DRAFT.len()..DRAFT.len();
    let selection = 5..26; // "seven daily snapshots"
    let cases = [
        (
            "ready-dark-1198",
            1198_u16,
            Appearance::Dark,
            caret.clone(),
            true,
        ),
        (
            "ready-light-1198",
            1198,
            Appearance::Light,
            caret.clone(),
            true,
        ),
        ("ready-dark-658", 658, Appearance::Dark, caret.clone(), true),
        (
            "empty-dark-1198",
            1198,
            Appearance::Dark,
            caret.clone(),
            false,
        ),
        ("empty-light-658", 658, Appearance::Light, caret, false),
        (
            "selected-dark-1198",
            1198,
            Appearance::Dark,
            selection.clone(),
            true,
        ),
        (
            "selected-light-658",
            658,
            Appearance::Light,
            selection,
            true,
        ),
    ];

    for (change, width, appearance, range, has_clipboard) in cases {
        let mut s = Session::sized(f32::from(width), 720.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        let (_, id) = s.ask_named(
            None,
            "test-1.1",
            "Keep seven daily snapshots locally?",
            "test-1.1",
            "Keep seven daily snapshots",
        );
        let root = s.dir.path().join("alpha");
        s.shell.update(&mut s.app, |shell, cx| {
            let model = shell.model.as_mut().expect("model");
            model.theme = Theme::default().resolve(Some(appearance)).pinned();
            if let Some(q) = model
                .questions
                .get_mut(&root)
                .and_then(|qs| qs.iter_mut().find(|q| q.header.id == id))
            {
                q.ask = ASK.into();
                q.evidence = vec!["retention-policy.md".into()];
            }
            cx.notify();
        });
        if width == 658 && s.visible("Decisions") {
            s.hit("Decisions");
        }
        s.hit("Questions");
        let editor = s
            .shell
            .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
        focus_and_set(&mut s, &editor, DRAFT, range);
        if has_clipboard {
            s.app.update(|cx| {
                docket_platform::copy_text(cx, "Prune anything older than seven days.");
            });
        }

        let before = shot_bytes(&mut s);
        write_shot(out.as_deref(), change, "before.png", &before);

        let bounds = s
            .app
            .update_window(s.handle.into(), |_, w, cx| {
                crate::editor::spot_bounds(w, &editor, cx).expect("editor spot bounds")
            })
            .expect("window");
        let pos = point(bounds.right() - px(16.), bounds.top() + px(12.));
        s.right_at(pos);
        s.assert_menu_stays_open("menu Paste");
        assert!(s.visible("menu Cut"));
        assert!(s.visible("menu Copy"));
        assert!(s.visible("menu Select All"));
        assert!(!s.visible("menu Open retention-policy.md"));

        let after = shot_bytes(&mut s);
        write_shot(out.as_deref(), change, "after.png", &after);
        assert_ne!(before, after, "{change} before and after must differ");
    }
}

#[test]
fn editor_menu_opens_from_the_drawn_field_edges() {
    // The spot must match the drawn field: a right-click 2px inside its top or bottom edge
    // opens the field menu, not the card's evidence menu.
    let mut s = Session::sized(1600., 1000.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let (_, id) = s.ask(None);
    s.hit("Questions");
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    let field = s.bounds("editor field");
    for y in [field.top() + px(2.), field.bottom() - px(2.)] {
        let p = point(field.center().x, y);
        s.right_at(p);
        s.assert_menu_stays_open("menu Paste");
        assert!(!s.visible("menu Open test-1.1"), "evidence menu at {p:?}");
        s.list_key("escape");
    }
    assert_eq!(s.app.update(|cx| editor.read(cx).text.clone()), "");

    // The card's evidence menu still opens outside the field.
    let outside = s.bounds("ask text").center();
    s.right_at(outside);
    assert!(s.visible("menu Open test-1.1"));
    s.list_key("escape");

    // The list search field has the same drawn-edge geometry.
    let mut s = Session::sized(1198., 720.);
    s.hit("List");
    s.list_key("/");
    let search = s.shell.update(&mut s.app, |shell, _| {
        shell.search.as_ref().expect("search").editor.clone()
    });
    let field = s.bounds("editor field");
    let p = point(field.center().x, field.top() + px(2.));
    s.right_at(p);
    s.assert_menu_stays_open("menu Paste");
    assert!(!s.visible("menu Open test-1.1"));
    s.list_key("escape");
    assert_eq!(s.app.update(|cx| search.read(cx).text.clone()), "");
}
