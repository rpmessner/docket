use docket_core::{
    Repository,
    column::{Actor, Change, Column, Event, Run, step},
};
use std::{fs, process::Command};

#[test]
fn the_flow_accepts_only_listed_destinations() {
    use Column::{Backlog as B, Blocked as W, Done as D, InProgress as I, Ready as R, Review as V};
    use Event::{
        ClearWait, CloseWithoutDelivery, Complete, FixNow, HandOff, PickUp, PickUpReview, PutAside,
        QueueFix, Reopen, Schedule, ScheduleBlocked, Wait,
    };
    let states = [B, R, I, V, W, D];
    for (event, expected) in [
        (Schedule, [Some(R), None, None, None, None, None]),
        (ScheduleBlocked, [Some(W), None, None, None, None, None]),
        (PickUp, [None, Some(I), None, None, None, None]),
        (PickUpReview, [None, Some(V), None, None, None, None]),
        (HandOff, [None, None, Some(V), None, None, None]),
        (Complete, [None, None, Some(D), Some(D), None, None]),
        (FixNow, [None, None, None, Some(I), None, None]),
        (QueueFix, [None, None, None, Some(R), None, None]),
        (Wait, [None, Some(W), Some(W), Some(W), None, None]),
        (ClearWait, [None, None, None, None, Some(R), None]),
        (PutAside, [None, Some(B), Some(B), Some(B), Some(B), None]),
        (
            CloseWithoutDelivery,
            [Some(D), Some(D), Some(D), Some(D), Some(D), None],
        ),
        (Reopen, [None, None, None, None, None, Some(B)]),
    ] {
        for (from, to) in states.into_iter().zip(expected) {
            assert_eq!(
                step(from, event).ok().map(|next| next.to),
                to,
                "{from:?} + {event:?}"
            );
        }
    }
}

#[test]
fn saves_the_actor_and_cause_without_changing_the_markdown_or_legacy_status() {
    let temp = tempfile::tempdir().expect("temp repo");
    let root = temp.path();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .expect("git")
            .success()
    );
    fs::create_dir(root.join("tickets")).expect("tickets dir");
    let markdown = root.join("tickets/test-1.md");
    let legacy = include_str!("fixtures/canonical.ticket");
    fs::write(&markdown, legacy).expect("legacy ticket");
    let change = |cause, actor, run, public_reason, time: &str| Change {
        cause,
        actor,
        run,
        public_reason,
        at: time.parse().expect("timestamp"),
    };
    let at = "2026-12-29T00:00:00Z";
    let later = "2026-12-29T00:01:00Z";
    let newest = "2026-12-29T00:02:00Z";
    let move_it = |expected, change| Repository::move_column(root, "test-1", expected, change);
    assert!(
        move_it(
            None,
            change(Event::Schedule, Actor::Coordinator, Run::Idle, None, at)
        )
        .is_err()
    );
    assert!(
        move_it(
            None,
            change(Event::ScheduleBlocked, Actor::Owner, Run::Idle, None, at)
        )
        .is_err()
    );
    let ready = move_it(
        None,
        change(Event::Schedule, Actor::Owner, Run::Idle, None, at),
    )
    .expect("ready");
    assert!(
        move_it(
            None,
            change(Event::Schedule, Actor::Owner, Run::Idle, None, at)
        )
        .is_err()
    );
    assert!(
        move_it(
            Some(&ready),
            change(Event::PickUp, Actor::Owner, Run::Idle, None, later)
        )
        .is_err()
    );
    let started = move_it(
        Some(&ready),
        change(Event::PickUp, Actor::Foreman, Run::Running, None, later),
    )
    .expect("in progress");
    assert!(
        move_it(
            Some(&started),
            change(Event::PutAside, Actor::Owner, Run::Running, None, newest)
        )
        .is_err()
    );
    assert!(
        move_it(
            Some(&started),
            change(
                Event::CloseWithoutDelivery,
                Actor::Owner,
                Run::Running,
                Some("No longer needed"),
                newest
            )
        )
        .is_err()
    );
    let saved = move_it(
        Some(&started),
        change(
            Event::PutAside,
            Actor::Owner,
            Run::StopAcknowledged,
            None,
            newest,
        ),
    )
    .expect("put aside");
    assert_eq!(
        fs::read_to_string(&markdown).expect("ticket unchanged"),
        legacy
    );
    let repo = Repository::load(root).expect("re-read");
    let ticket = repo.get("test-1").expect("ticket");
    assert_eq!(ticket.column(), Column::Backlog);
    assert_eq!(ticket.column_move(), Some(&saved));
    assert_eq!(
        serde_json::to_value(saved).expect("encode"),
        serde_json::json!({
            "from": "in_progress", "column": "backlog", "cause": "put_aside", "actor": "owner", "at": newest
        })
    );
    Repository::note(root, "test-1", "tester", "Legacy edit").expect("edit");
    assert_eq!(
        Repository::load(root)
            .expect("load after edit")
            .get("test-1")
            .expect("ticket")
            .column_move(),
        ticket.column_move()
    );
}
