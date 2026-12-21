use super::super::{Action, Question, design_wait};

fn marked() -> crate::Ticket {
    let mut ticket =
        crate::parse(include_str!("../../../tests/fixtures/canonical.ticket")).unwrap();
    ticket.id = "test-1".into();
    ticket.labels = vec!["design".into()];
    ticket
}

fn reopened() -> Question {
    let mut q = Question::decode(&picked()).unwrap();
    q.apply(Action::Reopen, Some(crate::Role::Owner)).unwrap();
    q
}

#[test]
fn unknown_invalid_history_is_an_error() {
    assert!(Question::decode(&picked().replace(HASH, "bad")).is_err());
}

#[test]
fn missing_or_withdrawn_tail_blocks_an_old_pick() {
    assert_eq!(design_wait(&marked(), &[]).unwrap(), Some("missing"));
    let prior = Question::decode(&picked()).unwrap();
    let mut q = reopened();
    q.apply(Action::Withdraw, None).unwrap();
    q.header.id = "test-q-fedcba9876543210".into();
    q.header.supersedes = Some(prior.header.id.clone());
    assert_eq!(
        design_wait(&marked(), &[q, prior]).unwrap(),
        Some("missing")
    );
}

#[test]
fn incomplete_until_evidence_returns_to_pending() {
    let mut q = reopened();
    q.apply(Action::RequestEvidence, Some(crate::Role::Owner))
        .unwrap();
    assert_eq!(
        design_wait(&marked(), &[q.clone()]).unwrap(),
        Some("incomplete")
    );
    q.apply(Action::AddEvidence(vec!["test-1".into()]), None)
        .unwrap();
    assert_eq!(design_wait(&marked(), &[q]).unwrap(), Some("pending"));
}

#[test]
fn pending_when_reopened_or_set_aside() {
    let mut q = reopened();
    assert_eq!(
        design_wait(&marked(), &[q.clone()]).unwrap(),
        Some("pending")
    );
    q.apply(Action::SetAside, Some(crate::Role::Owner)).unwrap();
    assert_eq!(design_wait(&marked(), &[q]).unwrap(), Some("pending"));
}

#[test]
fn specified_look_does_not_clear_a_pending_pick() {
    let mut ticket = marked();
    ticket
        .body
        .push_str("\n## Visual change\nSpecified\n> Keep the old layout.\n");
    assert_eq!(design_wait(&ticket, &[]).unwrap(), None);
    let mut q = reopened();
    assert_eq!(design_wait(&ticket, &[q.clone()]).unwrap(), Some("pending"));
    q.apply(Action::SetAside, Some(crate::Role::Owner)).unwrap();
    assert_eq!(design_wait(&ticket, &[q]).unwrap(), Some("pending"));
}

#[test]
fn not_approved_by_text_or_empty_option() {
    for answer in [
        Action::Write("yes".into()),
        Action::Pick(vec!["Neither".into()]),
    ] {
        let mut q = reopened();
        q.apply(answer, Some(crate::Role::Owner)).unwrap();
        assert_eq!(design_wait(&marked(), &[q]).unwrap(), Some("not_approved"));
    }
}

#[test]
fn approved_pictured_pick_or_unmarked_uses_normal_pickup() {
    let q = Question::decode(&picked()).unwrap();
    assert_eq!(design_wait(&marked(), &[q]).unwrap(), None);
    let mut ticket = marked();
    ticket.labels = vec!["Design".into()];
    assert_eq!(design_wait(&ticket, &[]).unwrap(), None);
}

use super::DESIGN_IMAGE as IMAGE;
const HASH: &str = "28ccfbb35352839e09f6aa291e1f743353066940e546a1aac3bb2bac158e842d";

fn picked() -> String {
    r#"---
{"id":"test-q-0123456789abcdef","ticket":"test-1","title":"Design","kind":"design","options":["Blue","Neither"],"recommendation":null,"design_options":{"Blue":{"badge":["IMAGE"]},"Neither":{}},"asked_by":null,"status":"answered","created":"2026-01-01T00:00:00Z","answered":"2026-01-02T00:00:00Z","answer":{"pick":["Blue"]}}
---

Which badge?

## Evidence
- "IMAGE"

## History
- {"at":"2026-01-02T00:00:00Z","action":{"pick":["Blue"]},"by":"owner","proposal":"HASH"}
"#.replace("IMAGE", IMAGE).replace("HASH", HASH)
}

#[test]
fn copied_befores_keep_the_original_answer_hash() {
    let hash = "73088d3a03f2628659c3258aa07be1df50d9d7e0b26bb32dcd4209930747f38a";
    let [blue, copy, red] = ["b.png", "copy.png", "d.png"].map(|name| IMAGE.replace("a.png", name));
    let record = picked()
        .replace("Neither", "Red")
        .replace(HASH, hash)
        .replace(
            &format!(r#"["{IMAGE}"]}},"Red":{{}}"#),
            &format!(r#"["{IMAGE}","{blue}"]}},"Red":{{"badge":["{copy}","{red}"]}}"#),
        )
        .replace(
            &format!("- \"{IMAGE}\""),
            &format!("- \"{IMAGE}\"\n- \"{blue}\"\n- \"{copy}\"\n- \"{red}\""),
        );
    let q = Question::decode(&record).expect("historical pairs");
    let verdict = q.verdict(true).expect("replay");
    assert_eq!(verdict.proposal, hash);
    assert!(verdict.design_approved);
}

#[test]
fn legacy_questions_still_reject_design_metadata_even_null() {
    let text = include_str!("../../../../../questions/docket-q-a803719ba89b740d.md");
    for field in ["design_options", "supersedes"] {
        let bad = text.replacen('{', &format!("{{\"{field}\":null,"), 1);
        assert!(Question::decode(&bad).is_err());
    }
}

#[test]
fn replay_owner_pick_bound_to_canonical_proposal() {
    let q = Question::decode(&picked()).expect("valid design pick");
    assert!(!q.approves(IMAGE, HASH, true));
    let verdict = q.verdict(true).expect("current");
    assert!(verdict.design_approved);
    assert_eq!(verdict.approved_option.as_deref(), Some("Blue"));
    assert_eq!(verdict.proposal, HASH);
    assert!(!q.verdict(false).expect("superseded").design_approved);
    for bad in [
        picked().replace("owner", "agent"),
        picked().replace("\"by\":\"owner\",", ""),
        picked().replace("Which", "What"),
        picked().replace(HASH, "old"),
        picked().replace("a.png", "b.png"),
    ] {
        assert!(Question::decode(&bad).is_err());
    }
}
