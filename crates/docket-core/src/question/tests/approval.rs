//! Explicit-state check of decisions 18–21, using the actual record and replay code.
use super::super::review::{Comment, Decision, Next, Verdict};
use super::super::{Action, Draft, Effect, Kind, Question, Questions, State};
use super::{PR_42 as A, PR_420 as B};
use crate::Role;
use std::{collections::VecDeque, io::Write as _};

fn actions() -> Vec<Action> {
    vec![
        Action::Accept,
        Action::Write("no".into()),
        Action::Write("accept".into()),
        Action::Pick(vec!["accept".into()]),
        Action::Pick(vec!["accept".into(), "no".into()]),
        Action::SetAside,
        Action::RequestEvidence,
        Action::AddEvidence(vec![A.into()]),
        Action::AddEvidence(vec![B.into()]),
        Action::AddEvidence(vec!["notes.md".into()]),
        Action::Reopen,
        Action::Withdraw,
        verdict(Decision::Accept, Some(Next::File), vec![]),
        verdict(Decision::SendBack, None, vec![]),
        verdict(Decision::SendBack, None, vec!["notes.md"]),
        verdict(Decision::Accept, None, vec![A]),
    ]
}

fn verdict(decision: Decision, next: Option<Next>, notes: Vec<&str>) -> Action {
    Action::Review(Verdict {
        decision,
        next,
        comments: notes
            .into_iter()
            .map(|note| Comment {
                note: note.into(),
                section: "Summary".into(),
                text: "accept".into(),
            })
            .collect(),
    })
}

// Independent statement of the review rules: comments name reported evidence,
// and a send-back carries at least one.
fn review_ok(v: &Verdict, evidence: &[String]) -> bool {
    let comments = v.comments.iter().all(|c| evidence.contains(&c.note));
    comments
        && match v.decision {
            Decision::Accept => true,
            Decision::SendBack => v.next.is_none() && !v.comments.is_empty(),
        }
}

// Independent source: the question state table, not the machine's own step result.
fn expected(q: &Question, action: &Action, role: Option<Role>) -> Option<State> {
    use State::{Answered, NeedsEvidence, Open, SetAside, Withdrawn};
    let review = q.header.kind == Kind::Review;
    match (q.header.status, action, role) {
        (Open | SetAside | NeedsEvidence, Action::Withdraw, r) if !review || r.is_some() => {
            Some(Withdrawn)
        }
        (NeedsEvidence, Action::AddEvidence(_), _) => Some(Open),
        (_, _, None) => None,
        (Open | SetAside, Action::Accept, _) if q.header.kind == Kind::Confirm => Some(Answered),
        (Open | SetAside, Action::Write(_), _) if !review => Some(Answered),
        (Open | SetAside, Action::Review(v), _) if review && review_ok(v, &q.evidence) => {
            Some(Answered)
        }
        (Open | SetAside, Action::Pick(items), _)
            if q.header.kind == Kind::Multi
                || (q.header.kind == Kind::Choice && items.len() == 1) =>
        {
            Some(Answered)
        }
        (Open, Action::SetAside, _) => Some(SetAside),
        (Open | SetAside, Action::RequestEvidence, _) => Some(NeedsEvidence),
        (Answered, Action::Reopen, _) => Some(Open),
        _ => None,
    }
}

fn edge(q: &Question, action: &Action, role: Option<Role>) -> Option<Question> {
    let mut next = q.clone();
    let result = next.apply(action.clone(), role);
    let Some(status) = expected(q, action, role) else {
        assert!(result.is_err(), "{:?} -> {role:?} {action:?}", q.history);
        assert_eq!(&next, q);
        return None;
    };
    assert!(
        result
            .expect("legal action")
            .effects
            .contains(&Effect::Publish)
    );
    assert_eq!(next.header.status, status);
    assert_eq!(
        next.header.answer.as_ref(),
        (status == State::Answered).then_some(action)
    );
    assert_eq!(next.header.pull, q.header.pull);
    assert_eq!(next.header.kind, q.header.kind);
    let mut evidence = q.evidence.clone();
    if let Action::AddEvidence(items) = action {
        evidence.extend_from_slice(items);
    }
    assert_eq!(next.evidence, evidence);
    let decoded = Question::decode(&next.encode().expect("encode"));
    if q.header.pull.is_some() && [A, B].iter().all(|url| evidence.iter().any(|s| s == url)) {
        assert!(decoded.is_err(), "cannot publish a second pull");
        return None;
    }
    assert_eq!(decoded.expect("replay"), next);
    Some(next)
}

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const MOVED: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn approval_head_table() {
    let mut q = Question::create(
        "app-q-0000000000000001".into(),
        Draft {
            ticket: None,
            pull: Some(A.into()),
            title: "Merge?".into(),
            kind: Kind::Confirm,
            options: vec![],
            recommendation: None,
            asked_by: None,
            ask: A.into(),
            evidence: vec![],
        },
    )
    .expect("create");
    q.apply(Action::Accept, Some(Role::Owner)).expect("accept");
    for (recorded, current, merged, expected) in [
        (None, HEAD, false, false),
        (None, HEAD, true, true),
        (Some(HEAD), HEAD, false, true),
        (Some(HEAD), MOVED, false, false),
        (Some(HEAD), MOVED, true, false),
    ] {
        q.history.last_mut().expect("accept").head = recorded.map(String::from);
        let text = q.encode().expect("encode");
        let read = Question::decode(&text).expect("replay");
        assert_eq!(read.encode().expect("round trip"), text);
        assert_eq!(read.approves(A, current, merged), expected);
        assert!(!read.approves(B, current, merged));
    }
    let mut invalid = q.clone();
    invalid.history.last_mut().expect("accept").always = true;
    assert!(Question::decode(&invalid.encode().expect("encode")).is_err());
    q.apply(Action::Reopen, Some(Role::Owner)).expect("reopen");
    q.apply(Action::Accept, Some(Role::Owner))
        .expect("generic accept");
    assert!(!q.approves(A, HEAD, false));
}

fn explore(initial: Question) {
    let mut pending = VecDeque::from([initial]);
    let mut seen = Vec::new();
    while let Some(q) = pending.pop_front() {
        let h = &q.header;
        let named =
            [A, B].map(|url| h.pull.as_deref() == Some(url) || q.evidence.iter().any(|s| s == url));
        for (url, present) in [A, B].into_iter().zip(named) {
            let allowed = present
                && h.kind == Kind::Confirm
                && h.status == State::Answered
                && h.answer == Some(Action::Accept);
            assert!(!q.approves(url, HEAD, false));
            assert_eq!(q.approves(url, HEAD, true), allowed, "{url} after {q:?}");
        }
        // Check every incoming edge before collapsing equivalent continuations.
        let key = (h.status, h.answer.clone(), named);
        if !seen.contains(&key) {
            seen.push(key);
            for action in actions() {
                for role in [None, Some(Role::Owner)] {
                    pending.extend(edge(&q, &action, role));
                }
            }
        }
    }
}

// Exercise each predicate independently even where replay would reject the combination.
#[test]
fn merge_approval_predicate() {
    for row in super::TABLE {
        for &state in row.from {
            for kind in [
                Kind::Confirm,
                Kind::Choice,
                Kind::Multi,
                Kind::Text,
                Kind::Review,
            ] {
                for answer in std::iter::once(None).chain(actions().iter().map(Some)) {
                    assert_eq!(
                        state.accepted(kind, answer),
                        matches!(
                            (state, kind, answer),
                            (State::Answered, Kind::Confirm, Some(Action::Accept))
                        ),
                        "{state:?} {kind:?} {answer:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn merge_approval_closure() {
    for kind in [
        Kind::Confirm,
        Kind::Choice,
        Kind::Multi,
        Kind::Text,
        Kind::Review,
    ] {
        for pull in [None, Some(A)] {
            for evidence in [
                vec![],
                vec![A.into()],
                vec![B.into()],
                vec![A.into(), B.into()],
            ] {
                let valid = pull.is_none()
                    || (kind == Kind::Confirm && !evidence.iter().any(|s: &String| s == B));
                let draft = Draft {
                    ticket: pull.is_none().then(|| "app-1".into()),
                    pull: pull.map(String::from),
                    kind,
                    evidence,
                    title: "Merge?".into(),
                    ask: A.into(),
                    asked_by: None,
                    recommendation: Some("yes".into()),
                    options: vec!["accept".into(), "no".into()],
                };
                let q = Question::create("app-q-0000000000000001".into(), draft).expect("create");
                let decoded = Question::decode(&q.encode().expect("encode"));
                assert_eq!(decoded.is_ok(), valid);
                if valid {
                    assert_eq!(q.header.status, State::Open);
                    assert_eq!(q.header.answer, None);
                    explore(q);
                }
            }
        }
    }
    if let Some(root) = std::env::var_os("DOCKET_MERGE_CASES") {
        merge_file_oracle(&root);
    }
}

/// Batch oracle for the optional external check. A malformed list denies the whole repo.
fn merge_file_oracle(root: &std::ffi::OsStr) {
    for entry in std::fs::read_dir(root).expect("cases") {
        let path = entry.expect("case").path();
        let store = Questions::open(&path).expect("scratch repository");
        let verdict = match store.list() {
            Err(_) => "invalid",
            Ok(qs) if qs.iter().any(|q| q.approves(A, HEAD, false)) => "allow",
            Ok(_) => "deny",
        };
        writeln!(std::io::stdout(), "oracle {} {verdict}", path.display()).expect("verdict");
    }
}
