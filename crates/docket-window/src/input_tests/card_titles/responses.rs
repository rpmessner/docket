use super::{CHILD, LONG, Session, measure};
use crate::input_tests::kit;
use docket_core::question::{Action, Draft, Kind, Questions, State};

fn options() -> Vec<String> {
    ['A', 'B', 'C', 'D']
        .map(|c| format!("{c}{}", LONG.get(1..).unwrap()))
        .into()
}
fn card(width: u16, share: u8, kind: Kind, rec: Option<String>) -> (Session, Questions, String) {
    let mut s = kit::sample(width, 1800., LONG);
    let root = s.dir.path().join("alpha");
    let store = Questions::open(&root).unwrap();
    let q = store
        .create(Draft {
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
        })
        .unwrap();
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
            s.hit(last);
            let picks = if kind == Kind::Multi {
                assert_eq!(store.show(&id).unwrap().header.status, State::Open);
                s.hit(first);
                s.hit("Send choices");
                vec![first.clone(), last.clone()]
            } else {
                vec![last.clone()]
            };
            assert_eq!(
                store.show(&id).unwrap().header.answer,
                Some(Action::Pick(picks))
            );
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
        assert_eq!(
            store.show(&id).unwrap().header.status,
            expected,
            "tab count {tabs}"
        );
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
