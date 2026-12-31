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
            model.roots.insert(path.clone(), path.clone());
            model.questions.insert(path, questions.to_vec());
            assert!(s.install(model, std::time::Instant::now(), cx));
        });
        self.draw();
    }
}

#[test]
fn answered_questions_do_not_add_to_open_attention() {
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
        s.hit("Needs you");
        s.hit("History");
        assert!(!s.visible("Questions 0"));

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
        s.bounds("Review desk");
        s.bounds(&format!("answer {answered_id}"));
        assert!(!s.visible("Questions 1"));
        s.hit("Open");
        s.bounds("Questions 1");
        s.bounds("Pull requests 1");
        s.assert_desk_count(2);
    }
}

fn seed_harbour_repo(repo_root: &std::path::Path) -> docket_core::Repository {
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

    docket_core::Repository::load(repo_root).unwrap()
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
                let listed = shell
                    .questions()
                    .iter()
                    .filter(|q| crate::answered::listed(q));
                assert_eq!(listed.count(), 109);
            });
            if width < 800. {
                s.hit("Decisions");
                s.draw();
            }
            s.hit("Needs you");
            s.bounds("Pull requests 2");
            s.hit("History");
            s.bounds("answer search");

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

fn withdrawn_fixture(s: &mut Session) -> (Vec<docket_core::question::Question>, String) {
    use docket_core::question::{Draft, Kind, Questions};
    let (_, open_id) = s.ask(None);
    let root = s.dir.path().join("alpha");
    for n in 2..=6 {
        let ticket = format!("test-1.{n}");
        let file = root.join("tickets").join(format!("{ticket}.md"));
        if !file.exists() {
            fs::File::create_new(file)
                .unwrap()
                .write_all(COMPLETE.replace("test-1", &ticket).as_bytes())
                .unwrap();
        }
    }
    fs::File::create_new(root.join("Winter timetable comparison.md"))
        .unwrap()
        .write_all(b"# Winter timetable comparison\n\nCompare the two cutoff dates.\n")
        .unwrap();
    let store = Questions::open(&root).unwrap();
    let create = |title: &str,
                  ticket: &str,
                  kind,
                  options: &[&str],
                  recommendation,
                  evidence: &[&str]| {
        store.create(Draft {
            ticket: Some(ticket.into()),
            pull: None,
            kind,
            title: title.into(),
            ask: "The printed winter timetable stays up until spring. When should the board hide the seasonal routes?".into(),
            recommendation,
            options: options.iter().map(|s| (*s).into()).collect(),
            evidence: evidence.iter().map(|s| (*s).into()).collect(),
            asked_by: None,
        }).unwrap()
    };
    let recommended = "On the first Monday in January";
    let choice = create(
        "When should off-season departures leave the board?",
        "test-1.3",
        Kind::Choice,
        &[recommended, "After the last sailing in December"],
        Some(recommended.into()),
        &["Winter timetable comparison.md"],
    );
    let mut withdrawn = store.respond(&choice, Action::Withdraw).unwrap().question;
    withdrawn.history.last_mut().unwrap().at = "2026-12-17T12:00:00Z".into();
    let id = withdrawn.header.id.clone();
    let mut open = store.show(&open_id).unwrap();
    open.header.recommendation = None;
    open.evidence.clear();
    let mut questions = vec![open, withdrawn];
    for (title, ticket, kind, action, day) in [
        (
            "Keep the late ferry?",
            "test-1.1",
            Kind::Confirm,
            Action::Accept,
            18,
        ),
        (
            "Label late sailings",
            "test-1.2",
            Kind::Text,
            Action::Write("Show next update time".into()),
            18,
        ),
        (
            "Which routes need maps?",
            "test-1.4",
            Kind::Text,
            Action::Write("Island routes".into()),
            16,
        ),
        (
            "Post Sunday hours?",
            "test-1.5",
            Kind::Confirm,
            Action::Accept,
            15,
        ),
        (
            "Print times in local time?",
            "test-1.6",
            Kind::Confirm,
            Action::Accept,
            14,
        ),
    ] {
        let q = create(title, ticket, kind, &[], None, &[]);
        let mut q = store.respond(&q, action).unwrap().question;
        q.header.answered = Some(format!("2026-12-{day}T12:00:00Z"));
        questions.push(q);
    }
    (questions, id)
}

fn withdrawn_session(
    width: f32,
    appearance: docket_platform::Appearance,
    with_open: bool,
) -> (Session, String) {
    let mut s = Session::sized(width, 720.).on_list();
    let (mut questions, id) = withdrawn_fixture(&mut s);
    if !with_open {
        questions.retain(|q| q.header.status != State::Open);
    }
    s.reload_answers(&questions);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.divider.share = 4500;
        shell.model.as_mut().unwrap().theme = crate::theme::Theme::default()
            .resolve(Some(appearance))
            .pinned();
        cx.notify();
    });
    s.draw();
    if width < 800. {
        s.hit("Decisions");
        s.draw();
    }
    (s, id)
}

#[test]
fn withdrawn_history_is_out_of_questions() {
    let (mut s, _) = withdrawn_session(1198., docket_platform::Appearance::Dark, true);
    s.hit("Needs you");
    s.bounds("Questions 1");
    assert!(!s.visible("decision When should off-season departures leave the board?"));
    s.hit("Questions");
    s.draw();
    assert!(
        !s.visible("recommendation"),
        "withdrawn recommendation leaked into Questions"
    );
}

fn assert_withdrawn_header(s: &mut Session, id: &str, wraps: bool) {
    let row = s.bounds(&format!("answer {id}"));
    let title = s.bounds(&format!("answer title {id}"));
    assert_eq!(
        title.left(),
        row.left(),
        "the withdrawn title starts at the list edge"
    );
    assert_eq!(
        title.size.height > px(23.),
        wraps,
        "unexpected title wrapping"
    );
    let mut right = title.right();
    for label in [
        format!("answer subject {id}"),
        "withdrawn status".into(),
        "withdrawal date".into(),
        "withdrawn chevron".into(),
    ] {
        let meta = s.bounds(&label);
        assert!(
            meta.left() >= right,
            "{label} must follow the previous cell"
        );
        assert!(meta.right() <= row.right(), "{label} overflowed the row");
        assert!(meta.top() >= title.top());
        assert!(
            u32::from(meta.bottom()) <= u32::from(title.top()).saturating_add(23),
            "{label} left the first line"
        );
        right = meta.right();
    }
}

#[test]
fn withdrawn_ledger_renders_compact_expanded_and_filtered_in_both_sizes_and_themes() {
    use docket_platform::Appearance::{Dark, Light};
    for (width, appearance) in [(1408., Dark), (658., Light), (1408., Light), (658., Dark)] {
        let (mut s, id) = withdrawn_session(width, appearance, true);
        let withdrawn = format!("answer {id}");
        s.hit("History");
        s.draw();
        s.hit("All");
        s.draw();
        assert_eq!(s.answer_rows().len(), 6);
        let y = s.bounds(&withdrawn).top();
        let rows = s.answer_rows();
        assert_eq!(rows.iter().filter(|r| s.bounds(r).top() < y).count(), 2);
        let following: Vec<_> = rows.iter().filter(|r| s.bounds(r).top() > y).collect();
        assert_eq!(following.len(), 3);
        let next = following.iter().min_by_key(|r| s.bounds(r).top()).unwrap();
        let next_top = s.bounds(next).top();
        assert_withdrawn_header(&mut s, &id, false);
        assert!(s.bounds("All").left() < s.bounds("Withdrawn").left());
        assert!(s.bounds("Withdrawn").left() < s.bounds("No merges").left());
        s.bounds("withdrawn status");
        for label in [
            "withdrawn option",
            "withdrawn recommendation",
            "withdrawn evidence",
        ] {
            assert!(!s.visible(label), "{label} visible in the compact row");
        }

        s.hit(&withdrawn);
        s.draw();
        assert_withdrawn_header(&mut s, &id, false);
        let option = s.bounds("withdrawn recommended option");
        let recommendation = s.bounds("withdrawn recommendation");
        assert!(option.right() <= recommendation.left());
        assert!(recommendation.center().y >= option.top());
        assert!(recommendation.center().y <= option.bottom());
        s.bounds("withdrawn option");
        s.bounds("withdrawn evidence");
        assert!(!s.visible("Change answer"));
        assert!(
            s.bounds(next).top() > next_top,
            "expanded details must push later rows down"
        );

        s.hit("withdrawn evidence");
        s.draw();
        let (mode, error) = s.shell.update(&mut s.app, |shell, _| {
            (shell.desk.decision, shell.inbox.error.clone())
        });
        assert_eq!(mode, crate::State::Evidence, "{error:?}");
        s.hit("Back to question");
        s.draw();
        s.bounds("withdrawn evidence");
        s.hit(&withdrawn);
        s.draw();
        kit::key(&mut s, "enter");
        s.bounds("withdrawn evidence");
        kit::key(&mut s, "space");
        assert!(!s.visible("withdrawn evidence"));
        s.hit("Withdrawn");
        s.draw();
        assert_eq!(s.answer_rows(), std::slice::from_ref(&withdrawn));
        assert_withdrawn_header(&mut s, &id, false);
        assert!(!s.visible("withdrawn evidence"));
        s.hit("No merges");
        s.draw();
        assert!(s.visible(&withdrawn));
    }
}

#[test]
fn withdrawn_ledger_uses_its_compact_row_beside_the_sidebar() {
    let (mut s, id) = withdrawn_session(1198., docket_platform::Appearance::Dark, false);
    s.hit("History");
    s.hit("Withdrawn");
    let title = s.bounds(&format!("answer title {id}"));
    let subject = s.bounds(&format!("answer subject {id}"));
    assert!(subject.top() >= title.bottom());
    let row = s.bounds(&format!("answer {id}"));
    for label in ["withdrawn status", "withdrawal date", "withdrawn chevron"] {
        assert!(row.contains(&s.bounds(label).center()));
    }
}

#[test]
fn withdrawn_ledger_wraps_only_a_long_title() {
    let (mut s, id) = withdrawn_session(658., docket_platform::Appearance::Light, true);
    let mut questions = s.app.update(|cx| s.shell.read(cx).questions().to_vec());
    let title = "When should off-season departures leave the board, and what should replace the seasonal routes until spring?";
    questions
        .iter_mut()
        .find(|q| q.header.id == id)
        .unwrap()
        .header
        .title = title.into();
    s.reload_answers(&questions);
    s.reveal("Answered", "›");
    s.hit("Answered");
    s.draw();
    s.hit("Withdrawn");
    s.draw();
    assert_withdrawn_header(&mut s, &id, true);
}

#[test]
fn narrow_withdrawn_row_stacks_title_over_facts() {
    let (mut s, id) = withdrawn_session(1198., docket_platform::Appearance::Dark, true);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.divider.share = 7500;
        cx.notify();
    });
    s.draw();
    s.hit("History");
    s.draw();
    s.hit("All");
    s.draw();
    let width = s.app.update(|cx| s.shell.read(cx).decision_width());
    assert!(width < 500, "fixture must be a narrow panel, got {width}");
    let row = s.bounds(&format!("answer {id}"));
    let title = s.bounds(&format!("answer title {id}"));
    assert!(
        title.size.width > px(150.),
        "the title gets the row width, not {:?}",
        title.size.width
    );
    assert_eq!(title.size.height, px(22.), "the title is one cut line");
    assert_eq!(row.size.height, px(60.), "two lines make a 60 px row");
    let chevron = s.bounds("withdrawn chevron");
    assert!(
        chevron.top() >= title.top() && chevron.bottom() <= title.bottom(),
        "the chevron rides the title line"
    );
    assert!(chevron.right() <= row.right());
    for label in [
        format!("answer subject {id}"),
        "withdrawn status".into(),
        "withdrawal date".into(),
    ] {
        let meta = s.bounds(&label);
        assert!(
            meta.top() >= title.bottom(),
            "{label} sits on the second line"
        );
        assert!(meta.right() <= row.right(), "{label} overflowed the row");
    }
}

#[test]
fn withdrawn_history_does_not_require_an_answer() {
    let mut s = Session::sized(658., 720.);
    let (mut questions, id) = withdrawn_fixture(&mut s);
    questions.retain(|q| q.header.status == State::Withdrawn);
    s.reload_answers(&questions);
    s.hit("Decisions");
    s.draw();
    s.hit("Needs you");
    s.hit("Done");
    assert!(!s.visible("Questions 1"));
    s.hit("Answered");
    s.draw();
    assert_eq!(s.answer_rows(), [format!("answer {id}")]);
    s.hit("answer search");
    s.enter_answer_query("off-season departures");
    assert_eq!(s.answer_rows(), [format!("answer {id}")]);
}

#[test]
fn capture_withdrawn_ledger() {
    use docket_platform::Appearance::{Dark, Light};
    let Some(dir) = std::env::var_os("DOCKET_LEDGER_SHOTS") else {
        return;
    };
    let before = std::env::var_os("DOCKET_LEDGER_BEFORE").is_some();
    let capture = |s: &mut Session, key: &str| {
        let root = std::path::Path::new(&dir).join(key);
        fs::create_dir_all(&root).unwrap();
        let bytes = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(Request::Shot);
            shell.graph.capture_motion = None;
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        let name = if before { "before.png" } else { "after.png" };
        docket_platform::save_capture(&root.join(name), &bytes).unwrap();
    };
    for (width, theme, appearance) in [(1198., "dark", Dark), (658., "light", Light)] {
        let (mut empty, _) = withdrawn_session(width, appearance, false);
        empty.reveal("Questions", "‹");
        empty.hit("Questions");
        empty.draw();
        capture(&mut empty, &format!("questions-{width:.0}-{theme}"));
        drop(empty);
        let (mut s, id) = withdrawn_session(width, appearance, true);
        s.reveal("Answered", "›");
        s.hit("Answered");
        s.draw();
        s.hit("All");
        s.draw();
        capture(&mut s, &format!("compact-{width:.0}-{theme}"));
        if !before {
            s.hit(&format!("answer {id}"));
            s.draw();
        }
        capture(&mut s, &format!("expanded-{width:.0}-{theme}"));
        if !before {
            s.hit(&format!("answer {id}"));
            s.draw();
            s.hit("Withdrawn");
            s.draw();
        }
        capture(&mut s, &format!("filtered-{width:.0}-{theme}"));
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
