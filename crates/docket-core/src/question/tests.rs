use super::{Action, Effect, Event, Kind, State, TABLE, step};

// Prefix-related pull fixtures shared with the verify-merge skill.
const PR_42: &str = "https://github.com/example/project/pull/42";
const PR_420: &str = "https://github.com/example/project/pull/420";

mod approval;
mod design;
const DESIGN_IMAGE: &str = "https://github.com/demo/alpha/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/test-1/badge/a.png?raw=true";

#[test]
fn existing_files_round_trip_byte_for_byte() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../questions");
    for entry in std::fs::read_dir(dir).expect("questions") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let text = std::fs::read_to_string(path).expect("question");
            let q = super::Question::decode(&text).expect("read");
            assert_eq!(q.encode().expect("write"), text);
        }
    }
}

#[test]
fn paired_card_keeps_its_old_shape_and_checks_the_full_revision() {
    use super::{Draft, Question};
    let mut q = Question::create(
        "app-q-0000000000000001".into(),
        Draft {
            ticket: Some("app-1".into()),
            pull: None,
            title: "Export format".into(),
            kind: Kind::Text,
            options: vec![],
            recommendation: None,
            asked_by: None,
            ask: "Which format?".into(),
            evidence: vec![],
        },
    )
    .expect("question");
    q.apply_with_scope(
        Action::Write("Use CSV".into()),
        Some(crate::Role::Owner),
        true,
    )
    .expect("standing answer");
    let stored = Question::decode(&q.encode().expect("encode")).expect("replay");
    assert!(stored.has_standing_answer());
    let standing = crate::remote::Card::new(stored).expect("paired card");
    assert_eq!(
        standing.version,
        crate::remote::version(&q).expect("stored revision")
    );

    q.history.last_mut().expect("answer").always = false;
    let ordinary = crate::remote::Card::new(q).expect("paired card");
    assert_ne!(standing.version, ordinary.version);
    assert_eq!(standing.question, ordinary.question);
    assert!(
        !serde_json::to_string(&standing)
            .expect("paired JSON")
            .contains("\"always\"")
    );
}

#[test]
fn pull_instead_of_ticket_requires_confirm_and_matching_evidence() {
    let text = include_str!("../../../../questions/docket-q-a803719ba89b740d.md");
    let mut q = super::Question::decode(text).expect("fixture");
    let url = "https://github.com/demo/alpha/pull/7";
    q.header.kind = Kind::Confirm;
    q.evidence = vec![url.into()];
    let original = q.encode().expect("encode");
    let line = original
        .lines()
        .find(|s| s.contains("\"ticket\":"))
        .expect("ticket");
    let pull = format!("  \"pull\": \"{url}\",");
    let record = original.replace(line, &pull);
    assert!(super::Question::decode(&record).is_ok());
    for bad in [
        original.replace(line, ""),
        original.replace(line, &format!("{line}\n{pull}")),
        record.replace("\"confirm\"", "\"text\""),
        record.replacen(url, "https://github.com/demo/alpha/pull/8", 1),
    ] {
        assert!(super::Question::decode(&bad).is_err());
    }
}

#[test]
fn all_pairs_and_exactly_the_spec_edges() {
    let mut allowed = 0_usize;
    for row in TABLE {
        for &from in row.from {
            assert_eq!(step(from, row.event), row.result);
            if row.result.is_ok() {
                allowed = allowed.saturating_add(1);
            }
        }
    }
    assert_eq!(allowed, 11);
    for (from, event, to) in [
        (State::Absent, Event::Create, State::Open),
        (State::Open, Event::SetAside, State::SetAside),
        (State::Open, Event::Answer, State::Answered),
        (State::SetAside, Event::Answer, State::Answered),
        (State::Open, Event::RequestEvidence, State::NeedsEvidence),
        (
            State::SetAside,
            Event::RequestEvidence,
            State::NeedsEvidence,
        ),
        (State::NeedsEvidence, Event::AddEvidence, State::Open),
        (State::Answered, Event::Reopen, State::Open),
        (State::Open, Event::Withdraw, State::Withdrawn),
        (State::NeedsEvidence, Event::Withdraw, State::Withdrawn),
        (State::SetAside, Event::Withdraw, State::Withdrawn),
    ] {
        assert_eq!(step(from, event).expect("allowed").to, to);
    }
}
#[test]
fn no_deletion_and_every_answer_appends() {
    for row in TABLE {
        if let Ok(next) = row.result {
            assert_ne!(next.to, State::Absent);
            if next.to == State::Answered {
                assert!(next.effects.contains(&Effect::RecordAnswer));
            }
        }
    }
}
#[test]
fn agent_cannot_answer() {
    for state in [State::Open, State::SetAside] {
        assert!(step(state, Event::AgentAnswer).is_err());
    }
}
#[test]
fn publication_precedes_notification() {
    assert_eq!(
        step(State::Open, Event::Answer).expect("answer").effects,
        [Effect::RecordAnswer, Effect::Publish, Effect::Notify]
    );
}
#[test]
fn approval_needs_current_explicit_confirm_acceptance() {
    let answered = step(State::Open, Event::Answer).expect("answer").to;
    assert!(answered.accepted(Kind::Confirm, Some(&Action::Accept)));
    assert!(!answered.accepted(Kind::Text, Some(&Action::Accept)));
    assert!(!answered.accepted(Kind::Confirm, Some(&Action::Write("accept".into()))));
    assert!(!State::Open.accepted(Kind::Confirm, Some(&Action::Accept)));
}
#[test]
fn change_requires_reopen_and_notification() {
    assert!(step(State::Answered, Event::Answer).is_err());
    let next = step(State::Answered, Event::Reopen).expect("change");
    assert_eq!(next.to, State::Open);
    assert_eq!(
        next.effects,
        [Effect::ClearAnswer, Effect::Publish, Effect::Notify]
    );
}
#[test]
fn withdrawn_is_final() {
    assert!(step(State::Withdrawn, Event::Answer).is_err());
}
