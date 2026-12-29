//! Writes from the inbox against scratch stores: the view drives the same shared owner operations
//! the window uses, and every claim is read back from the store.
use super::{
    Event, State, View,
    data::{Item, Record, Snapshot},
    write::{self, Boundary, Done, Intent, Notice},
};
use docket_core::{
    question::{Action, Draft, Kind, Questions, State as QState},
    steps::{State as StepState, Steps},
};
use std::{
    fs,
    io::Write as _,
    path::Path,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

#[derive(Clone, Default)]
struct Switch {
    proved: Arc<AtomicBool>,
    checks: Arc<AtomicUsize>,
}
impl Boundary for Switch {
    fn proved(&self, _: &Path) -> bool {
        self.checks.fetch_add(1, Ordering::SeqCst);
        self.proved.load(Ordering::SeqCst)
    }
}

fn put(path: &Path, value: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(value.as_bytes())
        .unwrap();
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let git = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(git.status.success());
    fs::create_dir(dir.path().join("tickets")).unwrap();
    put(&dir.path().join("docket.toml"), "prefix = 'app'\n");
    put(
        &dir.path().join("tickets/app-1.md"),
        "---\nid: app-1\ntitle: Release\ntype: task\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-20\nclosed: null\nclose_reason: null\n---\n",
    );
    dir
}

fn ask(root: &Path, kind: Kind, options: &[&str]) -> docket_core::question::Question {
    Questions::open(root)
        .unwrap()
        .create(Draft {
            ticket: Some("app-1".into()),
            pull: None,
            kind,
            title: "Release name".into(),
            ask: "What should it say?".into(),
            options: options.iter().map(|o| (*o).to_owned()).collect(),
            recommendation: None,
            asked_by: None,
            evidence: vec![],
        })
        .unwrap()
}

fn open_step(root: &Path) -> docket_core::steps::OwnerStep {
    Steps::open(root)
        .unwrap()
        .create(
            Some("app-1"),
            "Check export",
            "Tell the coordinator",
            None,
            "t1",
        )
        .unwrap()
}

/// A view opened on the one item, with the boundary switch in the given state.
fn opened(root: &Path, record: Record, proved: bool) -> (View, Switch) {
    let switch = Switch::default();
    switch.proved.store(proved, Ordering::SeqCst);
    let mut view = View::with_boundary(Box::new(switch.clone()));
    let mut snapshot = Snapshot::default();
    snapshot.items.push(Item::new(root, "app", record));
    view.settle(snapshot);
    assert_eq!(view.state, State::Queue);
    view.apply(Event::Open);
    assert_eq!(view.state, State::Detail);
    (view, switch)
}

fn answer(root: &Path, id: &str) -> docket_core::question::Question {
    Questions::open(root).unwrap().show(id).unwrap()
}

/// Run the job the way the loop does and settle the view with its result.
fn send(view: &mut View) -> Done {
    assert_eq!(view.state, State::Saving);
    let job = view.job.take().expect("a send needs a job");
    let done = write::execute(&job);
    view.finish(&done);
    done
}

#[test]
fn an_unproved_boundary_refuses_every_write_and_calls_no_writer() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Confirm, &[]);
    let id = q.header.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), false);
    for key in ['a', 't', 'p', '1'] {
        view.press(key);
        assert_eq!(view.state, State::Detail);
        assert_eq!(view.banner.as_deref(), Some("Owner access required"));
        assert!(view.job.is_none());
    }
    let (mut view, _) = opened(
        dir.path(),
        Record::Step(Box::new(open_step(dir.path()))),
        false,
    );
    for key in ['d', 'c'] {
        view.press(key);
        assert_eq!(view.state, State::Detail);
        assert_eq!(view.banner.as_deref(), Some("Owner access required"));
    }
    assert_eq!(answer(dir.path(), &id).header.status, QState::Open);
    assert_eq!(
        Steps::open(dir.path()).unwrap().list().unwrap()[0].state,
        StepState::Open
    );
}

#[test]
fn a_confirm_answer_needs_a_separate_review_and_send() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Confirm, &[]);
    let id = q.header.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('a');
    assert_eq!(view.state, State::Review);
    assert_eq!(view.intent, Some(Intent::Accept));
    assert_eq!(answer(dir.path(), &id).header.status, QState::Open);
    // Other keys, Enter and refresh neither send nor leave the review.
    for key in ['a', 'd', 'y', '1'] {
        view.press(key);
    }
    view.apply(Event::Open);
    assert_eq!(view.state, State::Review);
    assert!(view.job.is_none());
    view.press('s');
    assert_eq!(view.state, State::Saving);
    // One send only: a second confirmation while saving builds nothing.
    view.press('s');
    view.apply(Event::Confirm);
    assert!(matches!(send(&mut view), Done::Saved(_)));
    let saved = answer(dir.path(), &id);
    assert_eq!(saved.header.status, QState::Answered);
    assert_eq!(saved.header.answer, Some(Action::Accept));
    assert_eq!(view.state, State::Queue);
    assert!(view.banner.as_deref().unwrap().starts_with("Answer saved"));
}

#[test]
fn single_and_multi_choice_answers_pick_the_listed_options() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Choice, &["red", "blue"]);
    let id = q.header.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('3');
    assert_eq!(view.state, State::Detail, "there is no third option");
    view.press('2');
    assert_eq!(view.intent, Some(Intent::Pick(vec!["blue".into()])));
    view.press('s');
    send(&mut view);
    assert_eq!(
        answer(dir.path(), &id).header.answer,
        Some(Action::Pick(vec!["blue".into()]))
    );

    let q = ask(dir.path(), Kind::Multi, &["a", "b", "c"]);
    let id = q.header.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('p');
    assert_eq!(view.state, State::Detail, "nothing is marked yet");
    for key in ['3', '1', '2', '2'] {
        view.press(key);
    }
    view.press('p');
    assert_eq!(
        view.intent,
        Some(Intent::Pick(vec!["a".into(), "c".into()]))
    );
    view.press('s');
    send(&mut view);
    assert_eq!(
        answer(dir.path(), &id).header.answer,
        Some(Action::Pick(vec!["a".into(), "c".into()]))
    );
}

#[test]
fn text_alternative_is_offered_to_choices_and_never_to_confirms_or_designs() {
    let dir = repo();
    for (kind, options, offered) in [
        (Kind::Choice, &["x", "y"][..], true),
        (Kind::Multi, &["x", "y"][..], true),
        (Kind::Text, &[][..], true),
        (Kind::Confirm, &[][..], false),
    ] {
        let q = ask(dir.path(), kind, options);
        let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
        view.press('t');
        assert_eq!(view.state == State::Compose, offered, "{kind:?}");
    }
    // A pictured question exists only on the desktop; the view treats it by kind.
    let mut design = ask(dir.path(), Kind::Choice, &["x", "y"]);
    design.header.kind = Kind::Design;
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(design)), true);
    for key in ['a', 't', '1', 'p'] {
        view.press(key);
        assert_eq!(view.state, State::Detail);
    }
}

#[test]
fn composed_text_with_action_words_and_newlines_submits_nothing_until_confirmed() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Text, &[]);
    let id = q.header.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('t');
    assert_eq!(view.state, State::Compose);
    let text = "s\nsend it\n\x1b[2Jd c a\n";
    assert!(view.type_text(text));
    assert_eq!(view.state, State::Compose);
    assert!(view.job.is_none());
    assert_eq!(
        view.text, "s\nsend it\n[2Jd c a\n",
        "controls are dropped, newlines kept"
    );
    assert_eq!(answer(dir.path(), &id).header.status, QState::Open);
    view.submit();
    assert_eq!(view.state, State::Review);
    assert_eq!(answer(dir.path(), &id).header.status, QState::Open);
    view.press('s');
    send(&mut view);
    assert_eq!(
        answer(dir.path(), &id).header.answer,
        Some(Action::Write("s\nsend it\n[2Jd c a\n".into()))
    );
}

#[test]
fn a_blank_answer_or_reason_is_refused_before_the_review() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Text, &[]);
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('t');
    view.type_text("  \n ");
    view.submit();
    assert_eq!(view.state, State::Compose);
    assert_eq!(view.banner.as_deref(), Some("Write an answer first."));

    let (mut view, _) = opened(
        dir.path(),
        Record::Step(Box::new(open_step(dir.path()))),
        true,
    );
    view.press('c');
    view.submit();
    assert_eq!(view.state, State::Compose);
    assert_eq!(view.banner.as_deref(), Some("A reason is required."));
}

#[test]
fn a_step_is_done_with_or_without_a_result_and_cannot_do_keeps_its_reason() {
    let dir = repo();
    let step = open_step(dir.path());
    let id = step.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Step(Box::new(step)), true);
    view.press('d');
    view.type_text("12 rows");
    view.submit();
    assert_eq!(view.intent, Some(Intent::Done(Some("12 rows".into()))));
    assert_eq!(
        Steps::open(dir.path()).unwrap().show(&id).unwrap().state,
        StepState::Open
    );
    view.press('s');
    send(&mut view);
    let saved = Steps::open(dir.path()).unwrap().show(&id).unwrap();
    assert_eq!(
        (saved.state, saved.result.as_deref()),
        (StepState::Done, Some("12 rows"))
    );
    assert_eq!(
        view.banner
            .as_deref()
            .map(|b| b.starts_with("Step marked done")),
        Some(true)
    );

    let step = open_step(dir.path());
    let id = step.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Step(Box::new(step)), true);
    view.press('d');
    view.submit();
    assert_eq!(view.intent, Some(Intent::Done(None)));
    view.apply(Event::Back);
    view.press('c');
    view.type_text("Export unavailable");
    view.submit();
    view.press('s');
    send(&mut view);
    let saved = Steps::open(dir.path()).unwrap().show(&id).unwrap();
    assert_eq!(saved.state, StepState::CannotDo);
    assert!(
        view.banner
            .as_deref()
            .unwrap()
            .starts_with("Cannot do saved")
    );
}

#[test]
fn a_concurrent_desktop_change_wins_and_the_phone_writes_nothing() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Text, &[]);
    let id = q.header.id.clone();
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q.clone())), true);
    view.press('t');
    view.type_text("phone answer");
    view.submit();
    // The desktop answers while the phone sits in review.
    Questions::open(dir.path())
        .unwrap()
        .respond(&q, Action::Write("desktop answer".into()))
        .unwrap();
    view.press('s');
    let Done::Refused(reason) = send(&mut view) else {
        panic!("a stale write must be refused");
    };
    assert_ne!(reason, "");
    assert_eq!(
        answer(dir.path(), &id).header.answer,
        Some(Action::Write("desktop answer".into()))
    );
    assert_eq!(view.state, State::Queue);
    assert!(view.banner.as_deref().unwrap().starts_with("Not saved"));
}

#[test]
fn a_changed_item_drops_the_draft_instead_of_retargeting_it() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Text, &[]);
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('t');
    view.type_text("half an answer");
    view.settle(Snapshot::default());
    assert_eq!(view.state, State::Queue);
    assert!(view.text.is_empty() && view.draft.is_none() && view.intent.is_none());
}

#[test]
fn losing_the_boundary_before_send_clears_the_confirmation() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Confirm, &[]);
    let id = q.header.id.clone();
    let (mut view, switch) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('a');
    assert_eq!(view.state, State::Review);
    switch.proved.store(false, Ordering::SeqCst);
    let (_, read) = view.press('s');
    assert_eq!(view.state, State::Queue);
    assert!(read, "the queue is read again");
    assert!(view.job.is_none() && view.intent.is_none());
    assert_eq!(view.banner.as_deref(), Some("Owner access required"));
    assert_eq!(answer(dir.path(), &id).header.status, QState::Open);
}

#[test]
fn an_undelivered_notice_still_saves_exactly_one_record() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Confirm, &[]);
    let id = q.header.id.clone();
    let before = answer(dir.path(), &id).history.len();
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('a');
    view.press('s');
    let job = view.job.take().unwrap();
    // The recipient is unreachable, so the notice cannot be delivered.
    assert_eq!(write::execute(&job), Done::Saved(Notice::NotDelivered));
    view.finish(&Done::Saved(Notice::NotDelivered));
    assert_eq!(answer(dir.path(), &id).history.len(), before + 1);
    assert_eq!(
        view.banner.as_deref(),
        Some("Answer saved; notice not delivered")
    );
}

#[test]
fn an_unknown_outcome_asks_for_a_record_check_and_the_view_returns_to_the_queue() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Confirm, &[]);
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('a');
    view.press('s');
    view.job.take();
    view.finish(&Done::Unknown);
    assert_eq!(view.state, State::Queue);
    assert_eq!(
        view.banner.as_deref(),
        Some("Check the record before trying again")
    );
}

#[test]
fn nothing_but_the_save_result_leaves_saving() {
    for event in [
        Event::Settled,
        Event::Invalidated,
        Event::Open,
        Event::Back,
        Event::Up,
        Event::Down,
        Event::Refresh,
        Event::Edit,
        Event::Prepare,
        Event::Confirm,
        Event::Revoked,
    ] {
        let moved = super::step(State::Saving, event).map(|next| next.to);
        assert!(
            matches!(moved, Err(_) | Ok(State::Saving)),
            "{event:?} left Saving"
        );
    }
    assert_eq!(
        super::step(State::Saving, Event::Saved).unwrap().to,
        State::Queue
    );
    assert_eq!(
        super::step(State::Saving, Event::Failed).unwrap().to,
        State::Queue
    );
}

#[test]
fn a_refresh_while_saving_keeps_the_record_in_flight() {
    let dir = repo();
    let q = ask(dir.path(), Kind::Confirm, &[]);
    let (mut view, _) = opened(dir.path(), Record::Question(Box::new(q)), true);
    view.press('a');
    view.press('s');
    assert_eq!(view.state, State::Saving);
    assert!(!view.settle(Snapshot::default()));
    assert_eq!(view.snapshot.items.len(), 1);
    assert_eq!(view.apply(Event::Refresh), (false, false));
}
