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
fn answered_tab_shows_a_muted_count_without_attention_badge() {
    use docket_platform::Appearance::{Dark, Light};
    for appearance in [Dark, Light] {
        let mut s = Session::sized(1198., 720.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
            cx.notify();
        });
        s.draw();
        s.reveal("Answered", "›");
        assert!(!s.visible("Answered count 0"));

        let (store, open_id) = s.ask(None);
        let (_, answered_id) = s.ask(None);
        let open = store.show(&open_id).unwrap();
        let answer = store
            .respond(&store.show(&answered_id).unwrap(), Action::Accept)
            .unwrap()
            .question;
        s.reload_answers(&[open, answer]);
        let repo_root = s.dir.path().join("alpha");
        s.shell.update(&mut s.app, |shell, cx| {
            crate::pulls::tests::seed_reviews(&mut shell.pulls, &repo_root, &["test-1"]);
            shell.model.as_mut().unwrap().theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
            cx.notify();
        });
        s.draw();
        s.reveal("Questions", "‹");
        s.assert_ink("Questions badge 1", |t| t.wash(t.needs_you, 15));
        s.reveal("Pull requests", "›");
        s.assert_ink("Pull requests badge 1", |t| t.wash(t.needs_you, 15));
        s.reveal("Work approvals", "›");
        s.assert_ink("Work approvals badge 1", |t| t.wash(t.needs_you, 15));
        s.reveal("Answered", "›");
        s.assert_ink("Answered count 1", |t| t.muted);
        s.assert_no_ink("Answered", |t| t.wash(t.needs_you, 15));

        s.hit("Answered");
        s.draw();
        s.assert_ink("Answered count 1", |t| t.muted);
        s.assert_no_ink("Answered", |t| t.wash(t.needs_you, 15));
    }
}

fn seed_harbour_repo(repo_root: &std::path::Path) -> docket_core::Repository {
    use docket_core::Role;
    let tickets = repo_root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    let url = "git@github.com:demo/harbour.git";
    for args in [vec!["init", "-q"], vec!["remote", "add", "origin", url]] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo_root)
                .status()
                .unwrap()
                .success()
        );
    }
    let put = |path, text: &str| {
        fs::File::create_new(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    put(repo_root.join("docket.toml"), "prefix='harbour'\n");
    let epic = COMPLETE
        .replace("test-1", "harbour-1")
        .replace("Read me", "Evening timetable updates")
        .replace("type: task", "type: epic");
    put(tickets.join("harbour-1.md"), &epic);

    for (id, title, status, parent) in [
        (
            "harbour-1.1",
            "Refresh pier departures on reconnect",
            "in_progress",
            Some("harbour-1"),
        ),
        (
            "harbour-1.2",
            "Keep evening ferry departures on the board",
            "open",
            Some("harbour-1"),
        ),
        (
            "harbour-2.1",
            "Show platform changes in station alerts",
            "open",
            Some("harbour-1"),
        ),
        ("harbour-3", "Archive seasonal timetables", "deferred", None),
        (
            "harbour-4",
            "Export weekly punctuality summary",
            "deferred",
            None,
        ),
    ] {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("status: open", &format!("status: {status}"));
        if let Some(p) = parent {
            text = text.replace("parent: null", &format!("parent: {p}"));
        }
        put(tickets.join(format!("{id}.md")), &text);
    }

    let go = repo_root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    for id in ["harbour-1", "harbour-1.1", "harbour-1.2", "harbour-2.1"] {
        put(go.join(id), r#"{"by":"owner","at":"2026-12-15T12:00:00Z"}"#);
    }

    let mut repo = docket_core::Repository::load(repo_root).unwrap();
    for id in ["harbour-3", "harbour-4"] {
        repo.keep_backlog(id, Some(Role::Owner)).unwrap();
    }
    repo
}

fn seed_harbour_questions(repo_root: &std::path::Path) -> Vec<docket_core::question::Question> {
    use docket_core::question::{Draft, Kind, Questions};
    let store = Questions::open(repo_root).unwrap();
    let waiting = store
        .create(Draft {
            ticket: Some("harbour-1.1".into()),
            pull: None,
            kind: Kind::Choice,
            title: "Retry cadence after pier feed drops".into(),
            ask: "How often should the departures board retry when the pier feed disconnects?"
                .into(),
            recommendation: Some("Every 15 seconds with backoff".into()),
            options: vec![
                "Every 15 seconds with backoff".into(),
                "Manual refresh only".into(),
            ],
            evidence: vec!["harbour-1.1".into()],
            asked_by: None,
        })
        .unwrap();
    let template_q = store
        .create(Draft {
            ticket: Some("harbour-1.2".into()),
            pull: None,
            kind: Kind::Confirm,
            title: "Confirm night ferry cutoff".into(),
            ask: "Keep the 23:30 cutoff for weekday ferries?".into(),
            recommendation: Some("Yes".into()),
            options: Vec::new(),
            evidence: vec!["harbour-1.2".into()],
            asked_by: None,
        })
        .unwrap();
    let answered_base = store.respond(&template_q, Action::Accept).unwrap().question;

    let mut questions = Vec::with_capacity(110);
    questions.push(waiting);
    for i in 0..109_usize {
        let mut q = answered_base.clone();
        q.header.id = format!("harbour-q-{i:016}");
        questions.push(q);
    }
    questions
}

#[test]
fn answered_tab_count_captures() {
    use docket_platform::Appearance::{Dark, Light};

    let Some(dir) = std::env::var_os("DOCKET_ANSWERED_COUNT_SHOTS") else {
        return;
    };
    let prefix = std::env::var("DOCKET_ANSWERED_COUNT_PREFIX").unwrap_or_else(|_| "after".into());
    let root = std::path::PathBuf::from(dir);
    fs::create_dir_all(&root).unwrap();

    for width in [658., 1198.] {
        for (theme_name, appearance) in [("dark", Dark), ("light", Light)] {
            let mut s = Session::sized(width, 780.);
            let repo_root = s.dir.path().join("harbour");
            let repo = seed_harbour_repo(&repo_root);
            let questions = seed_harbour_questions(&repo_root);

            let mut model = Model::default();
            model.add_repo(repo);
            model.questions.insert(repo_root.clone(), questions);
            model.theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();

            s.shell.update(&mut s.app, |shell, cx| {
                crate::pulls::tests::seed_reviews(
                    &mut shell.pulls,
                    &repo_root,
                    &["harbour-1.2", "harbour-2.1"],
                );
                shell.model = Some(model);
                cx.notify();
            });
            s.app.run_until_parked();
            s.draw();
            s.shell.update(&mut s.app, |shell, _| {
                assert_eq!(shell.answered_count(), 109);
            });
            if width < 800. {
                s.hit("Decisions");
                s.draw();
            }
            s.reveal("Answered", "›");
            s.draw();
            s.bounds("Pull requests badge 2");
            s.bounds("Answered");

            let bytes = s.shell.update(&mut s.app, |shell, cx| {
                shell.scale = 1.;
                shell.graph.capture_motion = Some(cx.reduce_motion());
                let (reply, bytes) = shell.request(Request::Shot);
                shell.graph.capture_motion = None;
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            let path = root.join(format!("{prefix}-{width:.0}-{theme_name}.png"));
            docket_platform::save_capture(&path, &bytes).unwrap();
        }
    }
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
