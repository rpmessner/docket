use super::*;
use docket_core::question::{Action, State};
use gpui::{
    EntityInputHandler,
    NavigationDirection::{Back, Forward},
};

impl Session {
    fn enter_answer_query(&mut self, text: &str) {
        let editor = self.shell.update(&mut self.app, |s, _| {
            s.inbox.answers.editor.clone().unwrap()
        });
        self.app
            .update_window(self.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    assert!(input.focus.is_focused(w));
                    input.replace_text_in_range(None, text, w, cx);
                });
            })
            .unwrap();
        self.draw();
    }
    fn answer_rows(&mut self) -> Vec<String> {
        self.app.update(|cx| {
            cx.global::<Targets>()
                .0
                .keys()
                .filter(|k| k.starts_with("answer test-"))
                .cloned()
                .collect()
        })
    }
    fn reload_answers(&mut self, questions: &[docket_core::question::Question]) {
        let path = self.dir.path().join("alpha");
        self.shell.update(&mut self.app, |s, cx| {
            let mut model = Model::default();
            model.add_repo(docket_core::Repository::load(&path).unwrap());
            model.questions.insert(path, questions.to_vec());
            assert!(s.install(model, std::time::Instant::now(), cx));
        });
        self.draw();
    }
}

#[test]
fn answered_tab_shows_a_count_pill() {
    let mut s = Session::sized(1198., 720.);
    let (store, id) = s.ask(None);
    let answer = store
        .respond(&store.show(&id).unwrap(), Action::Accept)
        .unwrap()
        .question;
    s.reload_answers(&[answer]);
    s.reveal("Answered", "›");
    s.assert_ink("Answered", |t| t.wash(t.needs_you, 15));
}

#[test]
fn answer_filter_clicks() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 689.);
        let (store, id) = s.ask(None);
        let answer = store
            .respond(&store.show(&id).unwrap(), Action::Accept)
            .unwrap()
            .question;
        let merge = store
            .approve_pull("https://github.com/demo/alpha/pull/932".into(), HEAD)
            .unwrap();
        let mut choice = answer.clone();
        choice.header.kind = docket_core::question::Kind::Choice;
        choice.header.id = "test-q-0000000000000001".into();
        let mut text = answer.clone();
        text.header.kind = docket_core::question::Kind::Text;
        text.header.id = "test-q-0000000000000002".into();
        let rows = [&choice, &answer, &text, &merge].map(|q| format!("answer {}", q.header.id));
        s.reload_answers(&[answer.clone(), merge.clone()]);
        if width < 800. {
            s.hit("Decisions");
            s.draw();
        }
        s.reveal("Answered", "›");
        s.hit("Answered");
        s.draw();
        projects::capture(&mut s, &format!("{width}-Answered"));
        s.reload_answers(&[answer, merge, choice, text]);
        for (label, row) in [
            "Multiple choice",
            "Approvals",
            "Written answers",
            "Merge approvals",
        ]
        .into_iter()
        .zip(rows)
        {
            s.hit(label);
            s.draw();
            assert_eq!(s.answer_rows(), [row]);
        }
        s.hit("All");
        s.draw();
        assert_eq!(s.answer_rows().len(), 4);
        s.hit("No merges");
        s.draw();
        assert_eq!(s.answer_rows().len(), 3);
    }
}

#[test]
fn filters_and_search_are_not_history_visits() {
    let mut s = Session::open();
    let (store, id) = s.ask(None);
    let answer = store
        .respond(
            &store.show(&id).unwrap(),
            Action::Write("Use terrain".into()),
        )
        .unwrap()
        .question;
    let merge = store
        .approve_pull("https://github.com/demo/alpha/pull/932".into(), HEAD)
        .unwrap();
    let approval = format!("answer {}", merge.header.id);
    s.reload_answers(&[answer, merge]);
    s.reveal("Answered", "›");
    s.hit("Answered");
    s.draw();
    let visits = s.state().history_length;
    let row = format!("answer {id}");
    assert_eq!(s.answer_rows(), std::slice::from_ref(&row));
    s.hit("Merge approvals");
    s.draw();
    assert_eq!(s.answer_rows(), std::slice::from_ref(&approval));
    s.hit("All");
    s.draw();
    assert_eq!(s.answer_rows().len(), 2);
    s.hit("answer search");
    s.enter_answer_query("932");
    assert_eq!(s.answer_rows(), [approval]);
    for query in ["READY", "publish", "terrain", "test-1.1"] {
        s.list_key("escape");
        assert_eq!(s.answer_rows().len(), 2);
        s.list_key("/");
        s.enter_answer_query(query);
        assert_eq!(s.answer_rows(), std::slice::from_ref(&row));
    }
    s.enter_answer_query("missing");
    s.bounds("no answers found");
    assert_eq!(s.state().history_length, visits);
}

#[test]
fn five_hundred_answers_keep_the_visible_range_through_reload_and_travel() {
    let mut s = Session::open();
    let (store, id) = s.ask(None);
    let q = store
        .respond(&store.show(&id).unwrap(), Action::Accept)
        .unwrap()
        .question;
    let questions: Vec<_> = (0..500)
        .map(|i| {
            let mut item = q.clone();
            item.header.id = format!("test-q-{i:016x}");
            item
        })
        .collect();
    s.reload_answers(&questions);
    s.reveal("Answered", "›");
    s.hit("Answered");
    s.draw();
    let first = s.answer_rows();
    assert!((5..40).contains(&first.len()));
    let position = s.bounds(&first[3]).center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-1453.))),
        ..Default::default()
    }));
    s.draw();
    let rows = s.answer_rows();
    assert_ne!(first, rows);
    let before = s.bounds(&rows[4]);
    s.reload_answers(&questions);
    assert_eq!(s.bounds(&rows[4]), before);
    s.hit(&rows[4]);
    s.draw();
    s.hit("Back to list");
    s.draw();
    assert_eq!(s.bounds(&rows[4]), before);
    s.side(Forward);
    s.bounds("Change answer");
    s.side(Back);
    assert_eq!(s.bounds(&rows[4]), before);
    s.side(Back);
    s.side(Forward);
    assert_eq!(s.bounds(&rows[4]), before);
}

#[test]
fn answered_views_at_both_widths() {
    let Some(dir) = std::env::var_os("DOCKET_ANSWER_SHOTS") else {
        return;
    };
    let root = std::path::Path::new(&dir);
    let questions = docket_core::question::Questions::open(&root.join("atlas"))
        .unwrap()
        .list()
        .unwrap();
    let open: Vec<_> = questions
        .iter()
        .filter(|q| q.header.status == State::Open)
        .cloned()
        .collect();
    let id = &questions
        .iter()
        .find(|q| q.header.title == "Route colours")
        .unwrap()
        .header
        .id;
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 900.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        let shot = |s: &mut Session, state: &str| {
            s.save_offscreen_fixture(root, &format!("ans-final-{state}-{width}"));
        };
        let load = |s: &mut Session, rows: &[docket_core::question::Question]| {
            let path = root.join("atlas");
            let mut model = Model::default();
            model.add_repo(docket_core::Repository::load(&path).unwrap());
            model.questions.insert(path, rows.to_vec());
            s.shell.update(&mut s.app, |shell, cx| {
                assert!(shell.install(model, std::time::Instant::now(), cx));
            });
            s.draw();
        };
        load(&mut s, &open);
        if width < 860. {
            s.hit("Decisions");
            s.draw();
        }
        s.reveal("Answered", "›");
        s.hit("Answered");
        s.draw();
        shot(&mut s, "empty");
        load(&mut s, &questions);
        shot(&mut s, "list");
        s.hit("answer search");
        s.enter_answer_query("route");
        shot(&mut s, "search");
        s.hit(&format!("answer {id}"));
        s.draw();
        shot(&mut s, "opened");
        s.hit("Back to list");
        s.draw();
        s.list_key("escape");
        s.hit("answer search");
        s.enter_answer_query("rail stations");
        s.bounds("no answers found");
        shot(&mut s, "no-match");
    }
}

#[test]
fn answer_detail_is_a_visit_and_change_answer_returns_to_questions() {
    let mut s = Session::open();
    let (store, id) = s.ask(None);
    s.hit("Questions");
    s.draw();
    s.hit("Accept");
    // The user can open the row before the receipt in Questions finishes leaving.
    s.draw();
    assert_eq!(s.state().decisions, "Questions");
    s.reveal("Answered", "›");
    s.hit("Answered");
    s.draw();
    assert_eq!(s.state().decisions, "Answered");
    s.hit(&format!("answer {id}"));
    s.draw();
    assert_eq!(s.state().question.as_deref(), Some(id.as_str()));
    s.bounds("Change answer");
    s.hit("Back to list");
    s.draw();
    assert_eq!(s.state().question, None);
    s.side(Forward);
    assert_eq!(s.state().question.as_deref(), Some(id.as_str()));
    s.side(Back);
    s.side(Back);
    assert_eq!(s.state().decisions, "Questions");
    s.side(Forward);
    s.side(Forward);
    s.hit("Change answer");
    s.draw();
    assert_eq!(store.show(&id).unwrap().header.status, State::Open);
    assert_eq!(s.state().decisions, "Questions");
    s.hit("Accept");
    assert_eq!(store.show(&id).unwrap().header.answer, Some(Action::Accept));
}
