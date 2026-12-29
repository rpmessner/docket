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

fn check_secondary_actions(s: &mut Session, appearance: Appearance, name: &str) -> Vec<String> {
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().theme = Theme::default().resolve(Some(appearance)).pinned();
    });
    s.draw();
    // The snapshot renderer can choose different fonts. Sample the same frame as the bounds.
    let frame = image::DynamicImage::ImageRgba8(
        docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap(),
    );
    if let Some(dir) = std::env::var_os("DOCKET_QUESTION_ACTION_SHOTS") {
        let path = std::path::PathBuf::from(dir).join(format!("{name}.png"));
        let mut png = std::io::Cursor::new(Vec::new());
        frame.write_to(&mut png, image::ImageFormat::Png).unwrap();
        docket_platform::save_capture(&path, png.get_ref()).unwrap();
    }
    let frame = frame.into_rgb8();
    let ask = s.bounds("Ask for more evidence");
    let later = s.bounds("Not now");
    let light = appearance == Appearance::Light;
    let light_edge = [124, 127, 140];
    let card = [229, 231, 236];
    let dark_fill = [38, 39, 55];
    let (want_edge, want_fill) = if light {
        (light_edge, [210, 213, 219])
    } else {
        (dark_fill, dark_fill)
    };
    let mut failures = Vec::new();
    for (label, bounds) in [("Ask for more evidence", ask), ("Not now", later)] {
        let x = u32::from(bounds.center().x);
        let top = u32::from(bounds.top().ceil()).saturating_sub(u32::from(light));
        let edge = frame.get_pixel(x, top).0;
        let fill = frame.get_pixel(x, top.saturating_add(4)).0;
        if edge != want_edge || fill != want_fill {
            failures.push(format!(
                "{name} {label}: edge {edge:?}, fill {fill:?}; expected {want_edge:?}, {want_fill:?}"
            ));
        }
    }
    let y = u32::from(ask.center().y);
    let between: Vec<_> = (u32::from(ask.right().ceil())..u32::from(later.left().ceil()))
        .map(|x| frame.get_pixel(x, y).0)
        .collect();
    let want_between = if light {
        &[light_edge, card, card, card, card, card, card, light_edge][..]
    } else {
        &[[22, 22, 34]; 2][..]
    };
    if between != want_between {
        failures.push(format!(
            "{name}: between button interiors {between:?}, expected {want_between:?}"
        ));
    }
    failures
}

#[test]
fn secondary_actions_at_rest() {
    let mut failures = Vec::new();
    for width in [1198, 658] {
        let (mut s, _, _) = harbour_question(width);
        for (tone, appearance) in [("dark", Appearance::Dark), ("light", Appearance::Light)] {
            failures.extend(check_secondary_actions(
                &mut s,
                appearance,
                &format!("{tone}-{width}"),
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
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
        assert_eq!(send.top(), always.top());
        assert!(send.right() <= always.left());
        if width == 1198 {
            let focus = s.shell.read_with(&s.app, |shell, cx| {
                shell.inbox.editors.get(&id).unwrap().read(cx).focus.clone()
            });
            s.app
                .update_window(s.handle.into(), |_, w, cx| focus.focus(w, cx))
                .unwrap();
            for key in ["tab", "tab", "space"] {
                kit::key(&mut s, key);
            }
            assert_eq!(store.show(&id).unwrap().header.status, State::Open);
            kit::key(&mut s, "shift-tab");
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
            let send = s.bounds("Send answer");
            let ask = s.bounds("Ask for more evidence");
            let later = s.bounds("Not now");
            assert!(send.right() < ask.left() || send.bottom() <= ask.top());
            assert!(ask.right() < later.left() && later.right() < frame.right());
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
    for (tabs, expected) in [
        (0, State::Answered),
        (1, State::Answered),
        (2, State::NeedsEvidence),
        (3, State::SetAside),
    ] {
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
        assert_eq!(recorded.header.status, expected, "tab count {tabs}");
        assert!(!recorded.has_standing_answer());
    }
}
#[test]
fn regrouped_fallback_and_actions() {
    for (kind, rec, button, state) in [
        (Kind::Confirm, Some("Proceed"), "Accept", State::Answered),
        (
            Kind::Choice,
            Some("Ask a colleague"),
            "Ask for more evidence",
            State::NeedsEvidence,
        ),
        (Kind::Multi, None, "Not now", State::SetAside),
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
