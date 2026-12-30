use super::{CHILD, LONG, Session, measure};
use crate::{input_tests::kit, theme::Theme};
use docket_core::question::{Action, Draft, Kind, Questions, State};
use docket_platform::Appearance;
use std::io::Write as _;

fn options() -> Vec<String> {
    ['A', 'B', 'C', 'D']
        .map(|c| format!("{c}{}", LONG.get(1..).unwrap()))
        .into()
}
fn card(width: u16, share: u8, kind: Kind, rec: Option<String>) -> (Session, Questions, String) {
    open_card(
        kit::sample(width, 1800., LONG),
        width,
        share,
        Draft {
            ticket: Some(CHILD.into()),
            pull: None,
            kind,
            title: LONG.into(),
            ask: "Choose a timetable.".into(),
            options: if matches!(kind, Kind::Choice | Kind::Multi) {
                options()
            } else {
                vec![]
            },
            recommendation: rec,
            evidence: vec![],
            asked_by: None,
        },
    )
}

fn open_card(mut s: Session, width: u16, share: u8, draft: Draft) -> (Session, Questions, String) {
    let root = s.dir.path().join("alpha");
    let store = Questions::open(&root).unwrap();
    let q = store.create(draft).unwrap();
    let id = q.header.id.clone();
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().unwrap();
        model.roots.insert(root.clone(), root.clone());
        model.questions.insert(root, vec![q]);
        shell.set_split(Some(share)).unwrap();
    });
    s.draw();
    if width == 658 {
        s.hit("Decisions");
    }
    s.hit("Questions");
    s.draw();
    (s, store, id)
}
fn harbour_question(width: u16) -> (Session, Questions, String) {
    let title = "Which legend should the harbour map use?";
    let (shell, dir) = kit::sample_shell(title);
    let app = gpui::HeadlessAppContext::with_platform(
        docket_platform::headless_text_system(),
        std::sync::Arc::new(()),
        docket_platform::current_headless_renderer,
    );
    open_card(
        Session::with_app(app, shell, dir, f32::from(width), 820.),
        width,
        65,
        Draft {
            ticket: Some(CHILD.into()),
            pull: None,
            kind: Kind::Choice,
            title: title.into(),
            ask: "The printed guide has room for one legend. Which version should we use?".into(),
            options: vec!["Symbols with text labels".into(), "Symbols only".into()],
            recommendation: Some("Symbols with text labels".into()),
            evidence: vec![CHILD.into()],
            asked_by: None,
        },
    )
}

#[test]
fn remote_secondary_actions_open_from_the_footer() {
    let (mut s, store, id) = harbour_question(1198);
    let question = store.show(&id).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.selected = Some("work_mac".into());
        shell.machines.fixture("connected", vec![question]);
    });
    s.draw();
    assert!(!s.visible("Ask for more evidence") && !s.visible("Not now"));
    let menu = format!("More actions for {id}");
    s.hit(&menu);
    let ask = s.bounds("menu Ask for more evidence");
    let later = s.bounds("menu Not now");
    assert!(ask.bottom() <= later.top() && later.bottom() <= s.bounds(&menu).top());
}

#[test]
fn answer_always_form() {
    for (width, appearance, name) in [
        (1198_u16, Appearance::Dark, "1198-dark"),
        (658, Appearance::Light, "658-light"),
    ] {
        let (mut shell, dir) = Session::fixture_shell();
        let root = dir.path().join("alpha");
        std::fs::File::create_new(root.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = 'test'\n")
            .unwrap();
        let store = Questions::open(&root).unwrap();
        let question = store
            .create(Draft {
                ticket: Some("test-1.1".into()),
                pull: None,
                kind: Kind::Text,
                title: "Exports for the station team".into(),
                ask: "Which file format should we use for the timetable?".into(),
                options: vec![],
                recommendation: None,
                evidence: vec![],
                asked_by: None,
            })
            .unwrap();
        let id = question.header.id.clone();
        let model = shell.model.as_mut().unwrap();
        model.theme = Theme::default().resolve(Some(appearance));
        model.questions.insert(root, vec![question]);
        let mut s = Session::with_shell(shell, dir, f32::from(width), 790.);
        if width == 658 {
            s.hit("Decisions");
        }
        s.hit("Questions");
        s.shell.update(&mut s.app, |shell, cx| {
            shell
                .inbox
                .editors
                .get(&id)
                .unwrap()
                .update(cx, |editor, _| {
                    editor.text =
                        "Use CSV so the station team can open it in a spreadsheet.".into();
                });
        });
        s.draw();
        assert!(s.visible("Send answer"));
        assert!(s.visible("Always give this answer"));
        if let Some(path) = std::env::var_os("DOCKET_ANSWER_FORM_CAPTURE") {
            let path = std::path::PathBuf::from(path).join(name);
            std::fs::create_dir_all(&path).unwrap();
            s.save_offscreen_fixture(path, "answer-always");
        }
        let send = s.bounds("Send answer");
        let always = s.bounds("Always give this answer");
        assert!(always.bottom() <= send.top());
        assert!(s.bounds(&format!("More actions for {id}")).right() < send.left());
        if width == 1198 {
            let focus = s.shell.read_with(&s.app, |shell, cx| {
                shell.inbox.editors.get(&id).unwrap().read(cx).focus.clone()
            });
            s.app
                .update_window(s.handle.into(), |_, w, cx| focus.focus(w, cx))
                .unwrap();
            for key in ["tab", "space", "tab", "tab", "tab"] {
                kit::key(&mut s, key);
            }
            assert_eq!(store.show(&id).unwrap().header.status, State::Open);
            kit::key(&mut s, "enter");
        } else {
            s.hit("Always give this answer");
            assert_eq!(store.show(&id).unwrap().header.status, State::Open);
            s.hit("Send answer");
        }
        assert!(store.show(&id).unwrap().has_standing_answer());
    }
}

#[test]
fn written_answer_button_stays_in_place_until_ready_to_send() {
    use gpui::{EntityInputHandler, MouseMoveEvent, PlatformInput};

    let (mut s, store, id) = card(1198, 65, Kind::Text, None);
    let empty = s.bounds("Send answer");
    let frame = s.bounds("measured question");
    let position = empty.center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.wait(1000);
    s.draw();
    let tip = s.bounds("Tooltip Write an answer first.");
    assert!(
        tip.bottom() < empty.top(),
        "tooltip overlaps Send answer: {tip:?}"
    );
    assert!(frame.contains(&tip.origin) && frame.contains(&tip.bottom_right()));
    s.hit("Send answer");
    assert_eq!(store.show(&id).unwrap().header.status, State::Open);
    assert!(
        s.shell
            .read_with(&s.app, |shell, _| shell.inbox.card_error(&id).is_none())
    );

    let editor = s
        .shell
        .read_with(&s.app, |shell, _| shell.inbox.editors[&id].clone());
    let replace = |s: &mut Session, range, text| {
        s.app
            .update_window(s.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    input.focus.focus(w, cx);
                    input.replace_text_in_range(Some(range), text, w, cx);
                });
            })
            .unwrap();
        s.draw();
    };
    replace(&mut s, 0..0, "Later");
    let ready = s.bounds("Send answer");
    assert_eq!(ready.origin, empty.origin);
    assert_eq!(ready.size.width, empty.size.width);
    assert_eq!(s.bounds("measured question"), frame);
    replace(&mut s, 0..5, "");
    assert_eq!(s.bounds("Send answer"), empty);
    s.hit("Send answer");
    assert_eq!(store.show(&id).unwrap().header.status, State::Open);

    replace(&mut s, 0..0, "Now");
    s.hit("Send answer");
    assert_eq!(
        store.show(&id).unwrap().header.answer,
        Some(Action::Write("Now".into()))
    );
}

#[test]
fn regrouped_options() {
    for (width, share) in [(1000, 99), (658, 50), (1198, 65)] {
        for kind in [Kind::Multi, Kind::Choice] {
            let opts = options();
            let mut chosen = opts.iter();
            let first = chosen.next().unwrap();
            let last = chosen.next_back().unwrap();
            let (mut s, store, id) = card(width, share, kind, Some(last.clone()));
            measure(&mut s, "title slot", LONG, true);
            measure(&mut s, "question number", CHILD, false);
            assert!(s.bounds("question number").right() < s.bounds("question needs you").left());
            assert!(!s.visible("recommendation slot"));
            let frame = s.bounds("measured question");
            let mut bottom = s.bounds("ask text").bottom();
            for opt in &opts {
                assert_eq!(opt.len(), 160);
                let row = s.bounds(opt);
                assert!(
                    row.left() > frame.left() && row.right() < frame.right() && row.top() >= bottom
                );
                bottom = row.bottom();
                measure(&mut s, opt, opt, false);
            }
            assert!(s.bounds(last).contains(&s.bounds("Recommended").origin));
            assert!(!s.visible("Send answer"));
            assert!(!s.visible("Ask for more evidence") && !s.visible("Not now"));
            assert!(s.bounds(&format!("More actions for {id}")).right() < frame.right());
            if kind == Kind::Choice {
                assert!(s.bounds("Always give this answer").bottom() <= s.bounds(first).top());
                s.hit("Always give this answer");
            }
            s.hit(last);
            let picks = if kind == Kind::Multi {
                assert_eq!(store.show(&id).unwrap().header.status, State::Open);
                s.hit(first);
                s.hit("Send choices");
                vec![first.clone(), last.clone()]
            } else {
                vec![last.clone()]
            };
            let recorded = store.show(&id).unwrap();
            assert_eq!(recorded.header.answer, Some(Action::Pick(picks)));
            assert_eq!(recorded.has_standing_answer(), kind == Kind::Choice);
        }
    }
}
#[test]
fn regrouped_keyboard() {
    for tabs in [0, 1] {
        let (mut s, store, id) = card(658, 50, Kind::Choice, None);
        let focus = s.shell.update(&mut s.app, |shell, cx| {
            shell.inbox.editors.get(&id).unwrap().update(cx, |e, _| {
                e.text = "Later".into();
                e.focus.clone()
            })
        });
        s.app
            .update_window(s.handle.into(), |_, w, cx| focus.focus(w, cx))
            .unwrap();
        s.draw();
        if tabs == 0 {
            kit::key(&mut s, "shift-tab");
            kit::key(&mut s, "space");
            assert_eq!(
                store.show(&id).unwrap().header.answer,
                Some(Action::Pick(vec![options().pop().unwrap()]))
            );
            continue;
        }
        for key in ["shift-tab", "tab"] {
            kit::key(&mut s, key);
        }
        assert!(
            s.app
                .update_window(s.handle.into(), |_, w, _| focus.is_focused(w))
                .unwrap()
        );
        for _ in 0..tabs {
            kit::key(&mut s, "tab");
        }
        kit::key(&mut s, "enter");
        let recorded = store.show(&id).unwrap();
        assert_eq!(recorded.header.answer, Some(Action::Write("Later".into())));
        assert!(!recorded.has_standing_answer());
    }
}
#[test]
fn standalone_confirm_swaps_accept_for_send_and_keeps_the_recommendation_in_the_menu() {
    for (width, share) in [(1198, 65), (1000, 99), (658, 50)] {
        let (mut s, store, id) = card(width, share, Kind::Confirm, Some("Proceed".into()));
        let menu = format!("More actions for {id}");
        assert!(s.bounds(&menu).right() < s.bounds("Accept").left());
        assert!(!s.visible("Send answer") && !s.visible("Not now"));
        let focus = s.shell.update(&mut s.app, |shell, cx| {
            shell.inbox.editors[&id].update(cx, |e, _| {
                e.text = "   ".into();
                e.focus.clone()
            })
        });
        s.app
            .update_window(s.handle.into(), |_, w, cx| focus.focus(w, cx))
            .unwrap();
        s.draw();
        assert!(s.visible("Accept"));
        s.shell.update(&mut s.app, |shell, cx| {
            shell.inbox.editors[&id].update(cx, |e, _| e.text = "Later".into());
        });
        s.draw();
        assert!(s.bounds(&menu).right() < s.bounds("Send answer").left());
        assert!(!s.visible("Accept"));
        s.bounds("Open chat");
        kit::key(&mut s, "tab"); // Chat
        kit::key(&mut s, "tab"); // ⋯
        kit::key(&mut s, "down");
        let panel = s.bounds(&format!("row menu {id}"));
        let frame = s.bounds("measured question");
        assert!(
            frame.contains(&panel.origin) && frame.contains(&panel.bottom_right()),
            "{width}/{share}: menu {panel:?} escaped {frame:?}"
        );
        assert!(panel.bottom() < s.bounds(&menu).top());
        s.bounds("menu Accept the recommendation");
        kit::key(&mut s, "escape");
        assert!(!s.visible("menu Accept the recommendation"));
        kit::key(&mut s, "down");
        let answer = if width == 658 {
            kit::key(&mut s, "tab"); // Close the menu and focus Send answer.
            assert!(!s.visible("menu Accept the recommendation"));
            Action::Write("Later".into())
        } else {
            Action::Accept
        };
        kit::key(&mut s, "enter");
        assert_eq!(store.show(&id).unwrap().header.answer, Some(answer));
    }
}

#[test]
fn regrouped_fallback_and_actions() {
    for (kind, rec, button, state) in [
        (Kind::Confirm, Some("Proceed"), "Accept", State::Answered),
        (
            Kind::Choice,
            Some("Ask a colleague"),
            "menu Ask for more evidence",
            State::NeedsEvidence,
        ),
        (Kind::Multi, None, "menu Not now", State::SetAside),
        (Kind::Text, None, "Send answer", State::Answered),
    ] {
        let (mut s, store, id) = card(658, 50, kind, rec.map(String::from));
        assert_eq!(s.visible("recommendation slot"), rec.is_some());
        assert_eq!(
            s.visible("Always give this answer"),
            matches!(kind, Kind::Text | Kind::Choice)
        );
        if kind == Kind::Text {
            s.shell.update(&mut s.app, |shell, cx| {
                shell
                    .inbox
                    .editors
                    .get(&id)
                    .unwrap()
                    .update(cx, |e, _| e.text = "Later".into());
            });
            s.draw();
        }
        if button.starts_with("menu ") {
            s.hit(&format!("More actions for {id}"));
        }
        s.hit(button);
        let h = store.show(&id).unwrap().header;
        assert_eq!(
            h.status,
            state,
            "{button}: {:?}",
            s.shell.update(&mut s.app, |shell, _| shell
                .inbox
                .card_error(&id)
                .map(String::from))
        );
        if kind == Kind::Text {
            assert_eq!(h.answer, Some(Action::Write("Later".into())));
        }
        if kind == Kind::Confirm {
            assert_eq!(h.answer, Some(Action::Accept));
        }
    }
}
