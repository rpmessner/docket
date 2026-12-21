mod pictures;

use super::Session;
use docket_core::{Repository, Role, message, question, steps};
use docket_platform::Appearance;
use std::{fs::File, io::Write};

fn desk(width: f32, height: f32, appearance: Appearance) -> Session {
    let mut s = Session::sized(width, height);
    for title in [
        "Keep offline drafts for 30 days?",
        "Which search row should we use?",
        "Who should get the weekly digest?",
    ] {
        drop(s.ask_named(None, "test-1.1", title, "test-1.1", "Yes"));
    }
    let (store, done) = s.ask_named(
        None,
        "test-1.1",
        "Use a shorter invite link?",
        "test-1.1",
        "Yes",
    );
    let answered = store
        .respond(&store.show(&done).unwrap(), question::Action::Accept)
        .unwrap()
        .question;
    let root = s.dir.path().join("alpha");
    seed_work(&root);
    let mail = message::Messages::open(&root).unwrap();
    for (title, read) in [
        ("Invite test results", true),
        ("Offline sync notes are ready", false),
    ] {
        let row = mail
            .file(message::Draft {
                author: "Finch".into(),
                title: title.into(),
                body: "Ready to read.".into(),
                asked: None,
                ticket: Some("test-1.1".into()),
                evidence: vec![],
            })
            .unwrap();
        if read {
            mail.change(&row, message::Action::Open, Some(Role::Owner))
                .unwrap();
        }
    }
    s.shell.update(&mut s.app, |shell, cx| {
        crate::pulls::tests::seed_ledger_pulls(&mut shell.pulls, &root);
        shell.live = Some(std::collections::BTreeSet::from(["test-2".into()]));
        let model = shell.model.as_mut().unwrap();
        *model.repos.first_mut().unwrap() = Repository::load(&root).unwrap().into();
        model.theme = crate::theme::Theme::default()
            .resolve(Some(appearance))
            .pinned();
        let questions = model.questions.get_mut(&root).unwrap();
        questions.retain(|q| q.header.id != done);
        let mockup = questions
            .iter_mut()
            .find(|q| q.header.title.starts_with("Which search"))
            .unwrap();
        mockup.header.kind = question::Kind::Design;
        mockup.header.options = vec!["Compact".into(), "Wide".into()];
        mockup.header.design_options = Some(
            serde_json::from_str(
                r#"{"Compact":{"row":["compact.png"]},"Wide":{"row":["wide.png"]}}"#,
            )
            .unwrap(),
        );
        questions.push(answered);
        model.messages.insert(root.clone(), mail.list().unwrap());
        model.steps.insert(
            root,
            vec![
                steps::OwnerStep {
                    ticket: Some("test-4".into()),
                    ..owner_step("Check the invite on a phone", "test-s1", steps::State::Open)
                },
                owner_step("Check the example report", "test-s2", steps::State::Done),
            ],
        );
        cx.notify();
    });
    s.draw();
    s
}

fn seed_work(root: &std::path::Path) {
    let pending = root.join("tickets/test-1.1.md");
    let text = std::fs::read_to_string(&pending)
        .unwrap()
        .replace("Read me", "Add a print layout for reports");
    File::create(pending)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    for (id, title) in [
        ("test-2", "Sync notes when back online"),
        ("test-3", "Document the invite flow"),
        ("test-4", "Revise the export checklist"),
    ] {
        let ticket = super::COMPLETE
            .replace("test-1", id)
            .replace("Read me", title);
        File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
        Repository::load(root)
            .unwrap()
            .edit_go(id, true, Some(Role::Owner))
            .unwrap();
    }
}

fn owner_step(instruction: &str, id: &str, state: steps::State) -> steps::OwnerStep {
    steps::OwnerStep {
        id: id.into(),
        repo: "alpha".into(),
        ticket: Some("test-1.1".into()),
        instruction: instruction.into(),
        then: "Review the results.".into(),
        copy: None,
        evidence: vec![],
        result: None,
        asked_by: "Finch".into(),
        created: "2026-12-15T20:05:00Z".into(),
        state,
        reason: None,
        resolved: (state == steps::State::Done).then(|| "2026-12-16T20:05:00Z".into()),
        remote_id: None,
        details: None,
    }
}

fn shot(s: &mut Session, key: &str, side: &str) {
    if let Some(root) = std::env::var_os("DOCKET_NEEDS_YOU_SHOTS") {
        let dir = std::path::PathBuf::from(root).join(key);
        std::fs::create_dir_all(&dir).unwrap();
        s.save_offscreen_fixture(&dir, side);
        std::fs::rename(
            dir.join(format!("offscreen-fixture-{side}.png")),
            dir.join(format!("{side}.png")),
        )
        .unwrap();
    }
}

fn open_ledger(s: &mut Session, key: &str) {
    if !s.visible("Needs you") {
        if key == "done-dark" {
            s.reveal("Answered", "›");
            s.hit("Answered");
        } else {
            s.hit("Inbox");
        }
        s.draw();
        shot(s, key, "before");
    }
    assert!(
        s.visible("Needs you"),
        "the waiting decisions need one visible tab"
    );
    s.hit("Needs you");
    s.draw();
}

#[test]
fn wide_dark_opens_to_one_ordered_ledger() {
    let mut s = desk(1198., 786., Appearance::Dark);
    open_ledger(&mut s, "wide-dark");
    shot(&mut s, "wide-dark", "after");
    s.bounds("Needs you badge 7");
    s.bounds("Needs you unread");
    for pair in [
        "Pull requests 2",
        "Questions 3",
        "Your steps 1",
        "Go approvals 1",
        "To read 2",
    ]
    .windows(2)
    {
        assert!(s.bounds(pair[0]).top() < s.bounds(pair[1]).top());
    }
    assert!(!s.visible("Inbox"));
    assert!(!s.visible("Work approvals"));
}

#[test]
fn compact_light_keeps_metadata_below_the_title() {
    let mut s = desk(880., 756., Appearance::Light);
    open_ledger(&mut s, "compact-light");
    shot(&mut s, "compact-light", "after");
    let title = s.bounds("decision title Keep offline drafts for 30 days?");
    let project = s.bounds("decision project Keep offline drafts for 30 days?");
    assert!(title.bottom() <= project.top());
    assert!(s.visible("Queue order"));
}

#[test]
fn done_lists_outcomes_without_counting_them_as_waiting() {
    let mut s = desk(1198., 786., Appearance::Dark);
    open_ledger(&mut s, "done-dark");
    s.hit("Done");
    s.draw();
    shot(&mut s, "done-dark", "after");
    s.bounds("Needs you badge 7");
    assert!(!s.visible("decision title Use a shorter invite link?"));
    s.bounds("decision title Check the example report");
    s.bounds("Go approvals 3");
    s.bounds("decision title Sync notes when back online");
    s.bounds("decision title Document the invite flow");
    s.bounds("decision title Revise the export checklist");
    assert!(!s.visible("decision title Check the invite on a phone"));
    assert!(!s.visible("Answered"));
}

#[test]
fn go_reader_in_all_projects_only_approves_the_selected_checkout() {
    let mut s = Session::sized(1198., 786.);
    s.hit("All projects tab");
    s.bounds("Needs you badge 2");
    s.hit("decision beta test-1.1");
    assert!(s.state().all_projects);
    s.hit("mark go test-1.1");
    s.bounds("Undo");
    let load = |project: &str| Repository::load(&s.dir.path().join(project)).unwrap();
    assert!(load("alpha").go_source("test-1.1").is_none());
    assert!(load("beta").go_source("test-1.1").is_some());
    s.hit("Back to list");
    s.bounds("Needs you badge 1");
    s.hit("Done");
    s.bounds("decision beta test-1.1");
    assert!(!s.visible("decision alpha test-1.1"));
}

#[test]
fn opening_a_question_replaces_the_ledger_until_back() {
    let mut s = desk(1198., 786., Appearance::Dark);
    s.hit("Needs you");
    s.click_target("Switch queue");
    s.click_target("desk queue Questions");
    s.hit("decision Keep offline drafts for 30 days?");
    s.bounds("Accept");
    assert!(!s.visible("decision Who should get the weekly digest?"));
    s.hit("Back to list");
    s.bounds("decision Who should get the weekly digest?");
    assert!(!s.visible("decision Check the invite on a phone"));
}

#[test]
fn wide_desk_keeps_the_queue_beside_the_open_item() {
    let mut s = desk(1758., 854., Appearance::Dark);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.set_split(Some(1)).unwrap();
        cx.notify();
    });
    s.draw();
    s.hit("decision Keep offline drafts for 30 days?");
    let accept = s.bounds("Accept");
    let next = "decision Who should get the weekly digest?";
    assert!(s.visible(next), "opening the reader removed the wide queue");
    assert!(s.bounds(next).right() <= accept.left());
}

#[test]
fn history_opens_answered_questions_in_one_click() {
    let mut s = desk(658., 760., Appearance::Light);
    s.hit("Decisions");
    assert!(s.visible("History"), "no one-click entry to History");
    s.click_target("History");
    s.bounds("answer search");
    assert!(s.visible("Answered questions"));
}

#[test]
fn previewing_a_design_choice_does_not_publish_before_confirm() {
    let mut s = desk(658., 854., Appearance::Light);
    pictures::seed_questions(&mut s);
    let store = question::Questions::open(&s.dir.path().join("alpha")).unwrap();
    let question = store
        .list()
        .unwrap()
        .into_iter()
        .find(|q| q.header.title == "How should the forecast read?")
        .unwrap();
    let id = question.header.id;
    s.hit("Decisions");
    s.hit("decision How should the forecast read?");
    assert!(
        !s.visible("Send answer"),
        "the pick footer has a second submit"
    );
    if s.bounds("Neither").bottom() > s.bounds("review desk actions").top() {
        s.scroll_at(320., -405.);
    }
    assert!(s.bounds("Neither").bottom() <= s.bounds("review desk actions").top());
    s.hit("Neither");
    assert_eq!(
        store.show(&id).unwrap().header.status,
        question::State::Open,
        "selecting a preview published the design pick"
    );
    s.hit("Confirm pick");
    assert_eq!(
        store.show(&id).unwrap().header.answer,
        Some(question::Action::Pick(vec!["Neither".into()]))
    );
}

#[test]
fn changing_an_answer_shows_the_previous_answer_in_the_open_desk() {
    let mut s = desk(658., 760., Appearance::Light);
    let root = s.dir.path().join("alpha");
    let store = question::Questions::open(&root).unwrap();
    let answered = store
        .list()
        .unwrap()
        .into_iter()
        .find(|q| q.header.status == question::State::Answered)
        .unwrap();
    s.hit("Decisions");
    s.hit("History");
    s.hit(&format!("answer {}", answered.header.id));
    s.hit("Change answer");
    assert!(
        s.visible("previous answer"),
        "the reopened question looks like a new ask"
    );
    s.bounds("Accept");
    assert_eq!(
        store.show(&answered.header.id).unwrap().header.status,
        question::State::Open
    );
}

#[test]
fn a_set_aside_question_leaves_the_open_queue_and_count() {
    let mut s = Session::sized(658., 760.);
    let title = "Choose the platform label";
    let (store, id) = s.ask_named(None, "test-1.1", title, "test-1.1", "Yes");
    s.hit("Decisions");
    s.hit(&format!("decision {title}"));
    s.hit("Not now");
    assert_eq!(
        store.show(&id).unwrap().header.status,
        question::State::SetAside
    );
    s.hit("Back to list");
    assert!(
        !s.visible(&format!("decision {title}")),
        "Set aside still appears in Open"
    );
    assert!(
        !s.visible("Needs you badge 2"),
        "Set aside still counts in Open"
    );
    s.hit("History");
    s.hit("Set aside");
    s.wait(1201);
    s.wait(201);
    s.hit(&format!("decision {title}"));
    s.bounds("Accept");
    assert!(!s.visible("Not now"));
    assert!(
        !s.visible("question needs you"),
        "a set-aside reader still asks for attention"
    );
}

#[test]
fn checking_pulls_does_not_show_a_zero_count() {
    let mut s = Session::sized(658., 760.);
    s.hit("Decisions");
    s.choose_desk_queue("Pull requests");
    assert!(
        !s.visible("Pull requests · 0"),
        "zero is not known while the feed loads"
    );
}

#[test]
fn step_reader_resolves_only_the_checked_out_record() {
    let mut s = Session::sized(1198., 786.);
    let alpha_root = s.dir.path().join("alpha");
    let beta_root = s.dir.path().join("beta");
    let alpha = steps::Steps::open(&alpha_root).unwrap();
    let beta = steps::Steps::open(&beta_root).unwrap();
    let instruction = "Check the invite on a phone";
    for store in [&alpha, &beta] {
        store
            .create(None, instruction, "Review", None, "t99")
            .unwrap();
    }
    let picked = beta.list().unwrap().remove(0);
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        model.steps.insert(alpha_root, alpha.list().unwrap());
        model.steps.insert(beta_root, vec![picked.clone()]);
        cx.notify();
    });
    s.draw();
    s.hit("All projects tab");
    s.hit(&format!("decision beta {}", picked.id));
    s.hit(&format!("Done {}", picked.id));
    assert_eq!(alpha.list().unwrap()[0].state, steps::State::Open);
    assert_eq!(beta.list().unwrap()[0].state, steps::State::Done);
    assert!(s.state().all_projects);
}

#[test]
fn pull_reader_approves_the_current_head() {
    use crate::pulls::tests::{HEAD, SAMPLE, stub};
    let mut s = Session::sized(1198., 786.);
    let (store, _) = s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, crate::Shell::start_pulls);
    s.draw();
    s.draw();
    s.hit("decision Rebuild index");
    s.hit("Approve");
    super::assert_approved(&store, "https://github.com/demo/alpha/pull/7", HEAD);
}

#[test]
fn age_order_flattens_the_waiting_decisions() {
    let mut s = desk(1198., 786., Appearance::Dark);
    s.hit("Needs you");
    assert!(!s.visible("Pull requests badge 2"));
    assert!(s.bounds("Pull requests 2").top() < s.bounds("Go approvals 1").top());
    s.hit("By age");
    assert!(!s.visible("Pull requests 2"));
    assert!(s.bounds("To read 2").top() > s.bounds("decision Check the invite on a phone").top());
    assert!(
        s.bounds("decision alpha test-1.1").top()
            < s.bounds("decision Check the invite on a phone").top()
    );
}
