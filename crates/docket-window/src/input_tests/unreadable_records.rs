use super::{Model, Session, TextTargets};
use docket_core::question::{Draft, Kind, Questions};
use std::{fs, io::Write as _, path::Path};

fn write(path: &Path, text: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn question(store: &Questions, ticket: &str, title: &str) -> String {
    store
        .create(Draft {
            ticket: Some(ticket.into()),
            pull: None,
            title: title.into(),
            kind: Kind::Confirm,
            options: Vec::new(),
            recommendation: Some("yes".into()),
            asked_by: None,
            ask: "Check the room before publishing.".into(),
            evidence: Vec::new(),
        })
        .unwrap()
        .header
        .id
}

fn session(width: f32, broken_question: bool) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    write(&root.join("docket.toml"), "prefix = 'test'\n");
    write(
        &root.join("tickets/test-1.2.md"),
        &super::COMPLETE
            .replace("test-1", "test-1.2")
            .replace("Read me", "Keep this ticket readable"),
    );
    let store = Questions::open(&root).unwrap();
    question(&store, "test-1.2", "The readable question");
    if broken_question {
        let id = question(&store, "test-1.1", "The unreadable question");
        let path = root.join(format!(".git/docket/questions/{id}.md"));
        let raw = fs::read_to_string(&path).unwrap();
        write(
            &path,
            &raw.replacen("\"id\":", "\"future_field\": true,\n  \"id\":", 1),
        );
    } else {
        let hold = root.join(".git/docket/hold/test-1.1");
        fs::create_dir_all(hold.parent().unwrap()).unwrap();
        write(
            &hold,
            r#"{"reason":"Wait","waits_on":"owner","by":"t1","at":"2026-12-14T00:00:00Z","approved_at":"2026-12-14T00:00:00Z","future_field":true}"#,
        );
    }
    let config = dir.path().join("config.toml");
    write(
        &config,
        &format!("repos = [{root:?}]\nnotifications = false\n"),
    );
    shell.model = Some(Model::read(&config));
    Session::with_shell(shell, dir, width, 800.)
}

#[test]
fn unreadable_hold_has_one_blocked_card_and_the_same_reader_reason() {
    for width in [1198., 658.] {
        let mut s = session(width, false);
        assert!(s.visible("board test-1.1 · Its hold can't be read"));
        assert!(s.visible("test-1.2"));
        s.hit("test-1.1");
        s.draw();
        assert!(s.visible("Reader status Blocked"));
        assert!(s.visible("reader status reason"));
        assert!(!s.visible("reader footer"));
        assert!(
            !s.app
                .update(|cx| cx.global::<TextTargets>().0.contains_key("No blockers"))
        );
    }
}

#[test]
fn unreadable_step_is_marked_without_actions_beside_a_usable_step() {
    use docket_core::steps::Steps;
    for width in [1198., 658.] {
        let (mut shell, dir) = Session::fixture_shell();
        let root = dir.path().join("alpha");
        write(&root.join("docket.toml"), "prefix = 'test'\n");
        let store = Steps::open(&root).unwrap();
        let create = |instruction| {
            store
                .create(None, instruction, "Publish", None, "t1")
                .unwrap()
        };
        let good = create("Check the captions");
        let bad = create("Check the maps");
        let path = root.join(format!(".git/docket/steps/{}.json", bad.id));
        let text = fs::read_to_string(&path).unwrap();
        write(
            &path,
            &text.replacen("\"id\":", "\"future_field\": true, \"id\":", 1),
        );
        let config = dir.path().join("config.toml");
        write(
            &config,
            &format!("repos = [{root:?}]\nnotifications = false\n"),
        );
        shell.model = Some(Model::read(&config));
        let mut s = Session::with_shell(shell, dir, width, 800.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.activate(crate::Event::ShowSteps, None, cx);
        });
        s.draw();
        assert!(s.visible(&format!("step unreadable {}", bad.id)));
        assert!(s.visible(&format!("Done {}", good.id)));
        assert!(s.visible(&format!("Cannot do {}", good.id)));
        assert!(!s.visible(&format!("Done {}", bad.id)));
        assert!(!s.visible(&format!("Cannot do {}", bad.id)));
    }
}

#[test]
fn unreadable_question_keeps_the_readable_question_in_the_queue() {
    for width in [1198., 658.] {
        let mut s = session(width, true);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.activate(crate::Event::ShowQuestions, None, cx);
        });
        s.draw();
        assert!(s.visible("question unreadable test-1.1"));
        assert_eq!(s.state().waiting_by_repo.values().sum::<usize>(), 1);
        assert!(s.visible("Accept"));
    }
}
