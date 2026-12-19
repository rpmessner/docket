use super::{
    Comment, Decision, Drafts, Event, Next, State, TABLE, Verdict, holds_follow_up,
    holds_questions, stage, step, unreadable, waiting_review,
};
use crate::Role;
use crate::question::{Action, Header, Kind, Question, State as Status};

const NOTE: &str = "notes/research/live-delays.md";

fn review(ticket: &str, created: &str, status: Status) -> Question {
    Question {
        header: Header {
            id: format!("demo-q-{:0>16}", created.len()),
            ticket: Some(ticket.into()),
            pull: None,
            title: "How other ferry apps show live delays".into(),
            kind: Kind::Review,
            options: vec![],
            design_options: None,
            supersedes: None,
            recommendation: None,
            asked_by: None,
            status,
            created: created.into(),
            answered: None,
            answer: None,
        },
        ask: "Results from demo-1".into(),
        evidence: vec![NOTE.into()],
        history: vec![],
    }
}

fn comment(text: &str) -> Comment {
    Comment {
        note: NOTE.into(),
        section: "Summary".into(),
        text: text.into(),
    }
}

fn answered(mut q: Question, decision: Decision, comments: Vec<Comment>) -> Question {
    q.header.status = Status::Answered;
    q.header.answer = Some(Action::Review(Verdict {
        decision,
        next: None,
        comments,
    }));
    q
}

fn fresh() -> Question {
    let mut q = review("demo-1", "2026-12-18T10:00:00Z", Status::Open);
    q.header.id = "demo-q-0123456789abcdef".into();
    q
}

#[test]
fn every_state_event_pair_is_declared_once() {
    let mut seen = std::collections::BTreeSet::new();
    for row in TABLE {
        for from in row.from {
            assert!(seen.insert(format!("{from:?} {:?}", row.event)), "{row:?}");
        }
    }
    assert_eq!(seen.len(), 4 * 5);
}

#[test]
fn only_accept_closes_and_notifies_and_only_send_back_delivers() {
    use super::Effect;
    let accept = step(State::Waiting, Event::Accept).expect("accept");
    assert_eq!(accept.to, State::Accepted);
    assert_eq!(
        accept.effects,
        [Effect::CloseTicket, Effect::NotifyCoordinator]
    );
    let back = step(State::Waiting, Event::SendBack).expect("send back");
    assert_eq!(back.to, State::Revising);
    assert_eq!(back.effects, [Effect::DeliverComments]);
    for from in [State::Building, State::Revising, State::Accepted] {
        assert!(step(from, Event::Accept).is_err());
        assert!(step(from, Event::SendBack).is_err());
    }
    assert!(step(State::Waiting, Event::Report).is_err());
    assert!(step(State::Accepted, Event::Report).is_err());
}

#[test]
fn stage_folds_the_review_rounds() {
    let first = review("demo-1", "2026-12-18T10:00:00Z", Status::Open);
    assert_eq!(stage([], "demo-1"), State::Building);
    assert_eq!(stage([&first], "demo-1"), State::Waiting);
    let sent = answered(first.clone(), Decision::SendBack, vec![comment("Split it")]);
    assert_eq!(stage([&sent], "demo-1"), State::Revising);
    let second = review("demo-1", "2026-12-18T12:00:00Z", Status::Open);
    assert_eq!(stage([&second, &sent], "demo-1"), State::Waiting);
    let done = answered(second, Decision::Accept, vec![]);
    assert_eq!(stage([&sent, &done], "demo-1"), State::Accepted);
    let mut gone = first.clone();
    gone.header.status = Status::Withdrawn;
    assert_eq!(stage([&gone], "demo-1"), State::Building);
    assert_eq!(stage([&first], "demo-2"), State::Building);
}

#[test]
fn inconsistent_rounds_fail_closed() {
    let a = review("demo-1", "2026-12-18T10:00:00Z", Status::Open);
    let b = review("demo-1", "2026-12-18T10:00:00Z0", Status::Open);
    assert_eq!(stage([&a, &b], "demo-1"), State::Waiting);
    let accepted = answered(a, Decision::Accept, vec![]);
    let late = review("demo-1", "2026-12-18T11:00:00Z", Status::Open);
    assert_eq!(stage([&accepted, &late], "demo-1"), State::Waiting);
}

#[test]
fn open_review_holds_its_ticket_and_only_that_ticket() {
    let open = review("demo-1", "2026-12-18T10:00:00Z", Status::Open);
    let answered = answered(
        review("demo-2", "2026-12-18T10:00:00Z", Status::Open),
        Decision::Accept,
        vec![],
    );
    let all = [open.clone(), answered];
    assert_eq!(waiting_review(&all, "demo-1"), Some(&open));
    assert_eq!(waiting_review(&all, "demo-2"), None);
    assert_eq!(waiting_review(&all, "demo-3"), None);
}

#[test]
fn only_research_that_is_not_accepted_holds_follow_up() {
    let fixture = include_str!("../../../tests/fixtures/canonical.ticket");
    let mut ticket = crate::parse(fixture).expect("ticket");
    ticket.labels = vec![super::RESEARCH.into()];
    for state in [State::Building, State::Waiting, State::Revising] {
        assert!(holds_follow_up(&ticket, state), "{state:?}");
    }
    assert!(!holds_follow_up(&ticket, State::Accepted));
    ticket.labels = vec!["wayfinder:map".into()];
    assert!(!holds_follow_up(&ticket, State::Waiting));
    assert!(holds_questions(State::Waiting) && holds_questions(State::Revising));
    assert!(!holds_questions(State::Building) && !holds_questions(State::Accepted));
}

#[test]
fn send_back_needs_a_comment_on_a_reported_note() {
    let notes = [NOTE.to_owned()];
    let back = |comments, next| Verdict {
        decision: Decision::SendBack,
        next,
        comments,
    };
    assert!(!back(vec![], None).valid(&notes));
    assert!(back(vec![comment("Split it")], None).valid(&notes));
    assert!(!back(vec![comment("Split it")], Some(Next::Park)).valid(&notes));
    assert!(!back(vec![comment("  ")], None).valid(&notes));
    let mut elsewhere = comment("Split it");
    elsewhere.note = "notes/other.md".into();
    assert!(!back(vec![elsewhere], None).valid(&notes));
    let accept = Verdict {
        decision: Decision::Accept,
        next: Some(Next::File),
        comments: vec![],
    };
    assert!(accept.valid(&notes));
}

#[test]
fn agents_cannot_finish_or_dismiss_a_review() {
    let verdict = Action::Review(Verdict {
        decision: Decision::Accept,
        next: None,
        comments: vec![],
    });
    for action in [verdict, Action::Withdraw, Action::Write("ok".into())] {
        assert!(fresh().apply(action.clone(), None).is_err(), "{action:?}");
    }
    let mut q = fresh();
    q.apply(Action::RequestEvidence, Some(Role::Owner))
        .expect("owner asks for the note");
    q.apply(
        Action::AddEvidence(vec!["notes/research/delay-feeds.md".into()]),
        None,
    )
    .expect("a build may add a note");
    assert!(
        fresh()
            .apply(Action::Write("ok".into()), Some(Role::Owner))
            .is_err()
    );
    assert!(fresh().apply(Action::Withdraw, Some(Role::Owner)).is_ok());
}

#[test]
fn an_owner_verdict_replays_and_an_unsigned_one_does_not() {
    let mut q = fresh();
    q.apply(
        Action::Review(Verdict {
            decision: Decision::SendBack,
            next: None,
            comments: vec![comment("Split ferries out of this table")],
        }),
        Some(Role::Owner),
    )
    .expect("owner sends back");
    let text = q.encode().expect("encode");
    assert_eq!(Question::decode(&text).expect("decode"), q);
    assert!(text.contains("\"send_back\""), "{text}");
    let unsigned = text.replace(",\"by\":\"owner\"", "");
    assert_ne!(unsigned, text);
    assert!(Question::decode(&unsigned).is_err());
}

#[test]
fn notes_must_be_readable_files_in_the_checkout() {
    let dir = tempfile::tempdir().expect("dir");
    std::fs::create_dir_all(dir.path().join("notes/research")).expect("notes");
    std::io::Write::write_all(
        &mut std::fs::File::create(dir.path().join(NOTE)).expect("note"),
        b"# Live delays\n",
    )
    .expect("note");
    let notes = [
        NOTE.to_owned(),
        "notes/research/delay-feeds.md".to_owned(),
        "https://example.com/x".to_owned(),
        "demo-1".to_owned(),
    ];
    assert_eq!(
        unreadable(dir.path(), &notes),
        ["notes/research/delay-feeds.md"]
    );
}

#[test]
fn drafts_live_in_the_common_dir_until_cleared() {
    let dir = tempfile::tempdir().expect("dir");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir.path())
            .status()
            .expect("git")
            .success()
    );
    let drafts = Drafts::open(dir.path()).expect("drafts");
    let id = "demo-q-0123456789abcdef";
    assert_eq!(drafts.load(id).expect("empty"), []);
    drafts.save(id, &[comment("Split it")]).expect("save");
    assert!(
        dir.path()
            .join(".git/docket/review")
            .join(format!("{id}.json"))
            .is_file()
    );
    assert_eq!(drafts.load(id).expect("load"), [comment("Split it")]);
    drafts.save(id, &[]).expect("clear");
    assert_eq!(drafts.load(id).expect("cleared"), []);
    assert!(drafts.save("../escape", &[]).is_err());
}
