//! What the collision writer logs, and that a replay reads the same from a
//! history written by the current writer as from one written the way it was
//! before docket-nwi.60 (a line for every change of the verdict's detail).
//!
//! The "before" writer is `exact`: a line whenever anything but time and tip
//! changed. The "after" writer is the real [`collision_changes`].
#![allow(
    clippy::arithmetic_side_effects,
    clippy::format_push_string,
    clippy::large_enum_variant,
    clippy::print_stdout,
    reason = "a test fixture on small numbers that prints its measurement"
)]

use super::{Scores, collision_changes, collision_past, collision_waits, replay};
use crate::slots::{
    JobKind,
    collision::{
        Blocker, CollisionObservation, CollisionVerdict, Footprint, Missing, RosterMark, Target,
    },
    history::{Event as Line, WaitLine},
};
use jiff::Timestamp;
use std::collections::{BTreeMap, BTreeSet};

const TICKET: &str = "docket-a.1";

fn at(minutes: i64) -> Timestamp {
    Timestamp::from_second(1_700_000_000 + minutes * 60).unwrap()
}

fn target() -> Target {
    Target {
        repo: "example/docket".to_owned(),
        branch: "main".to_owned(),
    }
}

fn blockers(round: usize, count: usize) -> Vec<Blocker> {
    (0..count)
        .map(|n| Blocker {
            source: format!("docket-s.{n}"),
            head: Some(format!("{:040x}", round * 100 + n)),
            paths: BTreeSet::from([format!("crates/docket-window/src/file_{n}.rs")]),
        })
        .collect()
}

fn observation(verdict: CollisionVerdict, paths: &[&str]) -> CollisionObservation {
    CollisionObservation {
        target: Some(target()),
        tip: Some(format!("{:040x}", paths.len())),
        roster_at: None,
        footprint: Footprint::known(paths.iter().map(|p| (*p).to_owned()).collect()),
        handed_off_head: None,
        confirmed_overlaps: BTreeMap::new(),
        verdict,
    }
}

/// The same blocking sources, new heads: what every sibling push does.
fn overlap(round: usize) -> CollisionVerdict {
    CollisionVerdict::ExactOverlap {
        blockers: blockers(round, 35),
        unknown: blockers(round + 7, 35),
    }
}

fn no_roster() -> CollisionVerdict {
    CollisionVerdict::UnavailableRoster {
        missing: BTreeSet::from([Missing::PullRoster]),
    }
}

fn marks(at: Timestamp) -> BTreeMap<Target, RosterMark> {
    BTreeMap::from([(
        target(),
        RosterMark {
            target: target(),
            at,
            pulls: None,
        },
    )])
}

/// One event of the story: a read at `now` that observes `score` while the
/// newest roster mark is `mark` old, or a slot line.
enum Step {
    Observe(CollisionObservation, Timestamp),
    Slot(Line),
}

fn story() -> Vec<Step> {
    let mut steps = vec![Step::Slot(Line::Startable)];
    let mut minute = 1;
    let mut observe = |steps: &mut Vec<Step>, verdict, paths: &[&str], fresh: bool| {
        // A fresh roster is a minute old; a stale one stopped refreshing at minute 44.
        let mark = if fresh { at(minute - 1) } else { at(44) };
        steps.push(Step::Observe(observation(verdict, paths), mark));
        minute += 1;
    };
    // Sibling heads move and the roster flaps briefly; the footprint is steady.
    for round in 0..40 {
        let verdict = if round % 5 == 4 {
            no_roster()
        } else {
            overlap(round)
        };
        observe(&mut steps, verdict, &["a.rs"], true);
    }
    steps.push(Step::Slot(Line::Startable));
    // The footprint grows once: a change a replay reads.
    observe(&mut steps, overlap(41), &["a.rs", "b.rs"], true);
    for round in 42..44 {
        observe(&mut steps, overlap(round), &["a.rs", "b.rs"], true);
    }
    // The roster stops refreshing for a long spell.
    for _ in 44..60 {
        observe(&mut steps, no_roster(), &["a.rs", "b.rs"], false);
    }
    observe(&mut steps, overlap(60), &["a.rs", "b.rs"], true);
    steps.push(Step::Slot(Line::Granted));
    steps.push(Step::Slot(Line::Started));
    observe(&mut steps, CollisionVerdict::Clear, &["a.rs", "b.rs"], true);
    steps
}

fn slot(event: Line, now: Timestamp) -> WaitLine {
    let mut line = WaitLine::new(now, event, "docket", TICKET, JobKind::New);
    if event == Line::Granted {
        line.grant_id = Some(1);
    }
    line
}

/// The before writer: a line on any change other than time and tip.
fn exact(before: &CollisionObservation, now: &CollisionObservation) -> bool {
    before.target == now.target
        && before.footprint == now.footprint
        && before.handed_off_head == now.handed_off_head
        && before.confirmed_overlaps == now.confirmed_overlaps
        && before.verdict == now.verdict
}

fn write(current: bool) -> Vec<WaitLine> {
    let mut history: Vec<WaitLine> = Vec::new();
    let mut minute = 0;
    for step in story() {
        minute += 1;
        let now = at(minute);
        match step {
            Step::Slot(event) => history.push(slot(event, now)),
            Step::Observe(score, mark) if current => {
                let scores: Scores = BTreeMap::from([(TICKET.to_owned(), (JobKind::New, score))]);
                let lines = collision_changes(
                    &history,
                    &[],
                    &BTreeMap::new(),
                    now,
                    scores,
                    &BTreeMap::new(),
                    &marks(mark),
                );
                history.extend(lines);
            }
            Step::Observe(score, _) => {
                let prior = history
                    .iter()
                    .rev()
                    .find_map(|line| line.collision.as_ref());
                if prior.is_none_or(|before| !exact(before, &score)) {
                    let mut line =
                        WaitLine::new(now, Line::Collision, "docket", TICKET, JobKind::New);
                    line.collision = Some(Box::new(score));
                    history.push(line);
                }
            }
        }
    }
    history
}

fn bytes(history: &[WaitLine]) -> usize {
    history
        .iter()
        .map(|line| serde_json::to_string(line).unwrap().len() + 1)
        .sum()
}

fn collisions(history: &[WaitLine]) -> usize {
    history
        .iter()
        .filter(|line| line.event == Line::Collision)
        .count()
}

/// What a replay reads of the observations and of the history around them.
fn seen_by_replay(history: &[WaitLine]) -> String {
    let key = |o: &CollisionObservation| {
        format!(
            "{:?}|{:?}|{:?}|{:?}",
            o.target, o.footprint, o.handed_off_head, o.confirmed_overlaps
        )
    };
    let mut out = String::new();
    let mut latest: Option<&CollisionObservation> = None;
    for line in history {
        if line.event == Line::Startable {
            out.push_str(&format!("before-startable {:?}\n", latest.map(key)));
        }
        if let Some(o) = &line.collision {
            latest = Some(o);
        }
    }
    out.push_str(&format!("latest {:?}\n", latest.map(key)));
    let past = collision_past(history, &[], &BTreeMap::new());
    let journal = &past[TICKET];
    out.push_str(&format!(
        "past latest={:?} before_round={:?} handoff={:?} last_start={}\n",
        journal.latest.map(key),
        journal.before_round.map(key),
        journal.handoff.map(key),
        journal.last_start_index.is_some(),
    ));
    let replayed = replay(history);
    let record = &replayed.records[TICKET];
    out.push_str(&format!(
        "record {:?} {:?} {:?} {:?} {:?}\n",
        record.state, record.job, record.granted, record.grant_id, record.place
    ));
    out.push_str(&format!(
        "waits {:?} starts {:?}\n",
        collision_waits(history),
        replayed.starts
    ));
    out
}

#[test]
fn a_replay_reads_the_same_from_the_smaller_history() {
    assert_eq!(seen_by_replay(&write(false)), seen_by_replay(&write(true)));
}

#[test]
fn sibling_head_moves_and_brief_roster_flaps_write_far_less() {
    let before = write(false);
    let after = write(true);
    // Logged: first sight, the footprint growth, the long roster outage once,
    // and the verdicts after it. Not logged: head churn and brief roster flaps.
    println!(
        "collision lines {} -> {}, bytes {} -> {}",
        collisions(&before),
        collisions(&after),
        bytes(&before),
        bytes(&after)
    );
    assert!(collisions(&before) > 40);
    assert!(collisions(&after) <= 6, "{}", collisions(&after));
    assert!(bytes(&after) * 20 < bytes(&before));
}

fn written(minutes: &[(i64, CollisionVerdict, Timestamp)]) -> Vec<WaitLine> {
    let mut history = Vec::new();
    for (minute, verdict, mark) in minutes {
        let scores: Scores = BTreeMap::from([(
            TICKET.to_owned(),
            (JobKind::New, observation(verdict.clone(), &["a.rs"])),
        )]);
        let lines = collision_changes(
            &history,
            &[],
            &BTreeMap::new(),
            at(*minute),
            scores,
            &BTreeMap::new(),
            &marks(*mark),
        );
        history.extend(lines);
    }
    history
}

fn kinds(history: &[WaitLine]) -> Vec<&'static str> {
    history
        .iter()
        .filter_map(|line| line.collision.as_ref())
        .map(|o| match o.verdict {
            CollisionVerdict::Clear => "clear",
            CollisionVerdict::ExactOverlap { .. } => "overlap",
            CollisionVerdict::UnknownFootprint { .. } => "unknown",
            CollisionVerdict::UnavailableRoster { .. } => "unavailable",
        })
        .collect()
}

#[test]
fn an_unavailable_roster_is_logged_once_and_only_after_five_minutes() {
    // The last roster mark was good until minute 5. The spell began there.
    let mark = at(0);
    let history = written(&[
        (1, overlap(1), at(0)),
        (6, no_roster(), mark),  // spell is 1 minute old
        (9, no_roster(), mark),  // 4 minutes old
        (11, no_roster(), mark), // 6 minutes old: logged
        (12, no_roster(), mark), // already logged: not again
        (20, no_roster(), mark),
    ]);
    assert_eq!(kinds(&history), ["overlap", "unavailable"]);
    assert_eq!(history[1].at, at(11));
}

#[test]
fn a_brief_unavailable_spell_between_two_equal_verdicts_writes_nothing() {
    let history = written(&[
        (1, overlap(1), at(0)),
        (7, no_roster(), at(0)),
        (8, overlap(8), at(7)),
    ]);
    assert_eq!(kinds(&history), ["overlap"]);
}

#[test]
fn a_verdict_after_a_logged_outage_is_logged() {
    let history = written(&[
        (1, overlap(1), at(0)),
        (12, no_roster(), at(0)),
        (13, overlap(13), at(12)),
    ]);
    assert_eq!(kinds(&history), ["overlap", "unavailable", "overlap"]);
}

#[test]
fn a_new_blocking_source_or_kind_is_logged_but_new_heads_are_not() {
    let fewer = CollisionVerdict::ExactOverlap {
        blockers: blockers(3, 34),
        unknown: blockers(3, 35),
    };
    let history = written(&[
        (1, overlap(1), at(0)),
        (2, overlap(2), at(1)),
        (3, fewer, at(2)),
        (4, CollisionVerdict::Clear, at(3)),
    ]);
    assert_eq!(kinds(&history), ["overlap", "overlap", "clear"]);
}

#[test]
fn a_written_verdict_keeps_sources_only_and_its_start_permission() {
    let written = observation(overlap(3), &["a.rs"]).compacted();
    let CollisionVerdict::ExactOverlap { blockers, unknown } = &written.verdict else {
        panic!("kind changed");
    };
    assert_eq!(blockers.len(), 35);
    assert_eq!(unknown.len(), 35);
    assert!(
        blockers
            .iter()
            .chain(unknown)
            .all(|b| b.head.is_none() && b.paths.is_empty())
    );
    let blocked = CollisionVerdict::UnknownFootprint {
        candidate: true,
        blockers: blockers_of(),
    };
    assert!(!blocked.compacted().permits_start());
    let alone = CollisionVerdict::UnknownFootprint {
        candidate: true,
        blockers: Vec::new(),
    };
    assert!(alone.compacted().permits_start());
}

fn blockers_of() -> Vec<Blocker> {
    blockers(1, 3)
}
