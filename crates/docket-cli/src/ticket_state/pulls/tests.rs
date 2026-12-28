use super::*;
use docket_core::ticket_state::{self, Build, Facts, Herdr, Stage, State, Turn, Wait};

fn at(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn listed(number: u64, id: &str, head: &str, opened: &str, conflict: bool) -> OpenPull {
    let mergeable = if conflict { "CONFLICTING" } else { "MERGEABLE" };
    serde_json::from_str(&format!(r#"{{"number":{number},"title":"{id}","url":"https://github.com/rpmessner/skills/pull/{number}","headRefName":"feat/{id}-fixture","headRefOid":"{head}","baseRefName":"main","createdAt":"{opened}","body":"","isDraft":false,"statusCheckRollup":[],"mergeable":"{mergeable}"}}"#)).unwrap()
}

#[test]
fn december_26_saved_prs_replay_as_approved_five_hours_ago() {
    // Historical heads and stages: the four skills loop logs. Open times:
    // the coordinator's GitHub extract. Approval times: docket-aub.1 records
    // all four in 16:40:30–45 UTC. Use the upper bound, not invented per-PR times.
    // That report also identifies #398 as conflicting, and the reading at 21:35–39 UTC.
    // At 21:41 all were still open (the first merge in the extract was at 22:06:39).
    let approved = at("2026-12-26T16:40:45Z");
    let now = at("2026-12-26T21:41:00Z");
    for (number, id, head, opened, stage, turn) in [
        (
            386,
            "sk-xr6.108",
            "f3bc9050a8e8840e5c330eb404fc7d9f25af7e70",
            "2026-12-25T22:09:42Z",
            Stage::Integrate,
            Turn::Working,
        ),
        (
            396,
            "sk-04s.4",
            "e14ce6ada25ae2e1b8f3928b2c770a8ae5fb3338",
            "2026-12-26T07:13:17Z",
            Stage::MergeApproval,
            Turn::Ended,
        ),
        (
            397,
            "sk-xr6.112",
            "39085cec9f3d19ed0817219526b08b3376a87a35",
            "2026-12-26T07:27:44Z",
            Stage::MergeApproval,
            Turn::Ended,
        ),
        (
            398,
            "sk-4v2.2",
            "470a201d4082546869ad19ad135ba03d98ccd35f",
            "2026-12-26T07:56:00Z",
            Stage::MergeApproval,
            Turn::Ended,
        ),
    ] {
        let pr = listed(number, id, head, opened, number == 398);
        let mut rows = Rows::default();
        rows.add(&pr, Ok(Allowed::Owner(approved))).unwrap();
        rows.by_ticket.insert(id.into(), pr.metadata.url.clone());
        let hold = matches!(number, 396 | 397).then_some(pr.metadata.url.as_str());
        let pull = rows.ticket(id, hold);
        let answer = ticket_state::decide(
            &Facts {
                stage: Some(stage),
                pull,
                approved: true,
                herdr: Herdr::Fresh(Some(Build { turn, check: None })),
                ..Facts::default()
            },
            now,
        );
        assert_eq!(answer.state, Some(State::Stuck), "{id}");
        assert!(answer.cause.is_none(), "{id}");
        let mut text = Vec::new();
        super::super::write_reason(&mut text, &answer, now).unwrap();
        let expected = if number == 398 {
            "Approved 5 h ago (conflict)"
        } else {
            "Approved 5 h ago"
        };
        assert_eq!(String::from_utf8(text).unwrap(), expected, "{id}");
    }
}

#[test]
fn forge_failure_keeps_the_last_head_age_and_wait_decision() {
    let now = at("2026-12-26T21:41:00Z");
    let later = at("2026-12-26T21:45:00Z");
    let mut reader = Reader::default();
    assert_eq!(
        reader
            .refresh(now, || Err(()))
            .observation(now)
            .last_observed_at,
        None
    );
    let old_head = listed(1, "sk-1", &"a".repeat(40), "2026-12-26T17:00:00Z", false);
    let fresh = reader.refresh(now, || {
        let mut rows = Rows::default();
        rows.add(&old_head, Ok(Allowed::Owner(at("2026-12-26T19:43:00Z"))))?;
        rows.by_ticket
            .insert("sk-1".into(), old_head.metadata.url.clone());
        Ok(Some(rows))
    });
    assert_eq!(fresh.observation(now).status, "fresh");
    let last = reader.refresh(later, || Err(()));
    let observation = last.observation(later);
    assert_eq!(
        (
            observation.status,
            observation.last_observed_at,
            observation.age_seconds
        ),
        ("last", Some(now), Some(240))
    );
    let (pull, pull_as_of) = last.facts("sk-1", None);
    assert_eq!(
        ticket_state::decide(
            &Facts {
                pull,
                pull_as_of,
                ..Facts::default()
            },
            later
        )
        .state,
        Some(State::FinishingUp)
    );
    let new_head = listed(1, "sk-1", &"b".repeat(40), "2026-12-26T17:00:00Z", false);
    let fresh = reader.refresh(later, || {
        let mut rows = Rows::default();
        rows.add(&new_head, Err(Verdict::Stale.into()))?;
        rows.by_ticket
            .insert("sk-1".into(), new_head.metadata.url.clone());
        Ok(Some(rows))
    });
    let (pull, _) = fresh.facts("sk-1", None);
    assert_eq!(
        pull,
        Pull::Waiting {
            url: &new_head.metadata.url
        }
    );
    let answer = ticket_state::decide(
        &Facts {
            pull,
            wait: Some(Wait {
                explanation: "An unrelated owner step",
                cause: ticket_state::Cause::Step { id: "sk-s-1" },
                since: None,
            }),
            ..Facts::default()
        },
        later,
    );
    assert_eq!(answer.reason, Some("An unrelated owner step"));
}
