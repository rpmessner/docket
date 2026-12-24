//! The slot-wait report: a read-only summary of the wait history (spec decision
//! 24). Pure: no IO and no clock. It reads only history lines; Go marks, tickets
//! and Herdr are never consulted, so the report works after close.
//!
//! Measures, all in whole seconds:
//! - **Slot wait**: from a job entering the line (startable, waiting or
//!   lapsed) to its grant, per project and job kind.
//! - **Go to start**: from a started line's `go_at` to its `at`, per project and
//!   job kind. Later rounds on a ticket rank with the same Go time, so their
//!   figure runs from that Go.
//! - **Idle**: minutes with a free slot while some job was waiting. A slot is
//!   free when fewer tickets hold one than the total; the total is the one
//!   carried by the latest granted line that has it. Minutes before any such
//!   line are **unmeasured**, not idle.
//!
//! Median: the middle value, or the mean of the two middle values when the
//! count is even (rounded down to the second). p90: nearest rank, the value at
//! position ceil(0.9 × count) of the sorted samples.
use super::{
    JobKind,
    history::{Event, WaitLine},
};
use jiff::Timestamp;
use std::collections::{BTreeMap, BTreeSet};

/// The whole report, machine-wide.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub struct Report {
    /// One row per project and job kind with at least one sample, sorted.
    pub rows: Vec<Row>,
    pub idle: Idle,
}

/// One project and job kind.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Row {
    pub project: String,
    pub job: JobKind,
    pub slot_wait: Option<Stat>,
    pub go_to_start: Option<Stat>,
}

/// Median and p90 of one measure, in whole seconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Stat {
    pub count: usize,
    pub median_secs: i64,
    pub p90_secs: i64,
}

/// Machine-wide minutes, in whole seconds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub struct Idle {
    /// A free slot while some job waited, with the total known.
    pub idle_secs: i64,
    /// Some job waited while no total was known yet.
    pub unmeasured_secs: i64,
}

#[derive(Default)]
struct Samples {
    waits: Vec<i64>,
    starts: Vec<i64>,
}

/// Median and p90 of `values`, or `None` when there are none.
fn stat(mut values: Vec<i64>) -> Option<Stat> {
    values.sort_unstable();
    let count = values.len();
    let at = |index: usize| values.get(index).copied();
    let middle = count / 2;
    let median_secs = if count % 2 == 1 {
        at(middle)?
    } else {
        at(middle.checked_sub(1)?)?.midpoint(at(middle)?)
    };
    // ceil(0.9 × count) as a 1-based rank; an empty list has no rank 0.
    let rank = count.checked_mul(9)?.div_ceil(10);
    Some(Stat {
        count,
        median_secs,
        p90_secs: at(rank.checked_sub(1)?)?,
    })
}

/// Seconds from `earlier` to `later`, never negative.
fn secs_between(earlier: Timestamp, later: Timestamp) -> i64 {
    later.duration_since(earlier).as_secs().max(0)
}

/// Read the whole history. Lines must be in file order, which is time order.
#[must_use]
pub fn report(history: &[WaitLine]) -> Report {
    let mut samples: BTreeMap<(String, JobKind), Samples> = BTreeMap::new();
    // Ticket → when it began waiting for a slot.
    let mut waiting: BTreeMap<&str, Timestamp> = BTreeMap::new();
    let mut occupied: BTreeSet<&str> = BTreeSet::new();
    let mut total: Option<usize> = None;
    let mut idle = Idle::default();
    let mut clock: Option<Timestamp> = None;

    for line in history {
        if line.event == Event::Collision {
            continue;
        }
        if let Some(previous) = clock {
            let secs = secs_between(previous, line.at);
            if !waiting.is_empty() {
                match total {
                    None => idle.unmeasured_secs = idle.unmeasured_secs.saturating_add(secs),
                    Some(total) if occupied.len() < total => {
                        idle.idle_secs = idle.idle_secs.saturating_add(secs);
                    }
                    Some(_) => {}
                }
            }
        }
        clock = Some(line.at);
        let ticket = line.ticket.as_str();
        match line.event {
            Event::Startable | Event::Waiting => {
                waiting.entry(ticket).or_insert(line.at);
            }
            Event::Lapsed | Event::Revoked | Event::LaunchFailed => {
                occupied.remove(ticket);
                waiting.entry(ticket).or_insert(line.at);
            }
            Event::Granted => {
                if let Some(since) = waiting.remove(ticket) {
                    samples
                        .entry((line.project.clone(), line.job))
                        .or_default()
                        .waits
                        .push(secs_between(since, line.at));
                }
                occupied.insert(ticket);
                if let Some(granted_total) = line.total {
                    total = Some(granted_total);
                }
            }
            Event::Started => {
                waiting.remove(ticket);
                if line.ungranted || line.continued {
                    occupied.insert(ticket);
                }
                if let Some(go_at) = line.go_at.filter(|_| !line.continued) {
                    samples
                        .entry((line.project.clone(), line.job))
                        .or_default()
                        .starts
                        .push(secs_between(go_at, line.at));
                }
            }
            Event::Freed => {
                occupied.remove(ticket);
                if line.withdrawn {
                    waiting.remove(ticket);
                }
            }
            Event::Left => {
                waiting.remove(ticket);
                occupied.remove(ticket);
            }
            Event::Seen | Event::Collision | Event::Redeemed | Event::OwnerPaused => {}
        }
    }

    let rows = samples
        .into_iter()
        .map(|((project, job), samples)| Row {
            project,
            job,
            slot_wait: stat(samples.waits),
            go_to_start: stat(samples.starts),
        })
        .collect();
    Report { rows, idle }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slots::Slot;

    /// Minutes after 10:00 UTC on 2026-12-19.
    fn at(minutes: i64) -> Timestamp {
        "2026-12-19T10:00:00Z"
            .parse::<Timestamp>()
            .expect("instant")
            .checked_add(jiff::SignedDuration::from_mins(minutes))
            .expect("instant")
    }

    fn line(minutes: i64, event: Event, project: &str, ticket: &str, job: JobKind) -> WaitLine {
        WaitLine::new(at(minutes), event, project, ticket, job)
    }

    fn granted(minutes: i64, project: &str, ticket: &str, job: JobKind, total: usize) -> WaitLine {
        WaitLine {
            slot: Some(Slot::Shared),
            total: Some(total),
            ..line(minutes, Event::Granted, project, ticket, job)
        }
    }

    fn started(
        minutes: i64,
        project: &str,
        ticket: &str,
        job: JobKind,
        go_minutes: i64,
    ) -> WaitLine {
        WaitLine {
            go_at: Some(at(go_minutes)),
            ..line(minutes, Event::Started, project, ticket, job)
        }
    }

    /// Hand count, in minutes after 10:00. Total 2 from minute 4, 3 from minute 13.
    ///
    /// | ticket   | project | job    | wait      | Go → start        |
    /// | a1       | docket  | new    | 0 → 4 = 4 | go 0 → start 5 = 5 |
    /// | b1       | skills  | new    | 2 → 6 = 4 | go -3 → start 7 = 10 |
    /// | a2       | docket  | resume | 8 → 13 = 5 | go -20 → start 14 = 34 |
    /// | d1       | docket  | new    | 17 → 18 = 1 | go 10 → start 18 = 8 |
    ///
    /// Docket/new waits 4 and 1: median 2.5 min, p90 4 min. Its starts 5 and 8:
    /// median 6.5 min, p90 8 min.
    ///
    /// Idle (free slot, work waiting, total known): [4,5) 1 · [5,6) 1 · [12,13) 1
    /// · [16,17) 1 · [17,18) 1 · [18,20) 2 = 7 min. Unmeasured (no total yet,
    /// work waiting): [0,4) = 4 min. c1 waits 16 and leaves at 20 with no grant.
    fn fixture() -> Vec<WaitLine> {
        vec![
            line(0, Event::Startable, "docket", "docket-a1", JobKind::New),
            line(0, Event::Waiting, "docket", "docket-a1", JobKind::New),
            line(2, Event::Startable, "skills", "skills-b1", JobKind::New),
            line(2, Event::Waiting, "skills", "skills-b1", JobKind::New),
            granted(4, "docket", "docket-a1", JobKind::New, 2),
            started(5, "docket", "docket-a1", JobKind::New, 0),
            granted(6, "skills", "skills-b1", JobKind::New, 2),
            started(7, "skills", "skills-b1", JobKind::New, -3),
            line(8, Event::Startable, "docket", "docket-a2", JobKind::Resume),
            line(8, Event::Waiting, "docket", "docket-a2", JobKind::Resume),
            line(12, Event::Freed, "docket", "docket-a1", JobKind::New),
            granted(13, "docket", "docket-a2", JobKind::Resume, 3),
            started(14, "docket", "docket-a2", JobKind::Resume, -20),
            line(15, Event::Freed, "skills", "skills-b1", JobKind::New),
            line(16, Event::Startable, "docket", "docket-c1", JobKind::New),
            line(17, Event::Startable, "docket", "docket-d1", JobKind::New),
            line(17, Event::Waiting, "docket", "docket-d1", JobKind::New),
            granted(18, "docket", "docket-d1", JobKind::New, 3),
            started(18, "docket", "docket-d1", JobKind::New, 10),
            line(20, Event::Left, "docket", "docket-c1", JobKind::New),
        ]
    }

    fn stat_of(report: &Report, project: &str, job: JobKind) -> (Option<Stat>, Option<Stat>) {
        let row = report
            .rows
            .iter()
            .find(|row| row.project == project && row.job == job)
            .expect("row");
        (row.slot_wait, row.go_to_start)
    }

    #[test]
    fn the_fixture_matches_the_hand_count() {
        let report = report(&fixture());
        let (docket_new_wait, docket_new_start) = stat_of(&report, "docket", JobKind::New);
        assert_eq!(
            docket_new_wait,
            Some(Stat {
                count: 2,
                median_secs: 150,
                p90_secs: 240,
            })
        );
        assert_eq!(
            docket_new_start,
            Some(Stat {
                count: 2,
                median_secs: 390,
                p90_secs: 480,
            })
        );
        let (skills_wait, skills_start) = stat_of(&report, "skills", JobKind::New);
        assert_eq!(
            skills_wait,
            Some(Stat {
                count: 1,
                median_secs: 240,
                p90_secs: 240,
            })
        );
        assert_eq!(
            skills_start,
            Some(Stat {
                count: 1,
                median_secs: 600,
                p90_secs: 600,
            })
        );
        let (resume_wait, resume_start) = stat_of(&report, "docket", JobKind::Resume);
        assert_eq!(resume_wait.map(|s| s.median_secs), Some(300));
        assert_eq!(resume_start.map(|s| s.median_secs), Some(2040));
        assert_eq!(
            report.idle,
            Idle {
                idle_secs: 420,
                unmeasured_secs: 240,
            }
        );
    }

    #[test]
    fn a_withdrawn_wait_does_not_count_as_idle_demand() {
        let job = JobKind::FixRound;
        let history = [
            granted(0, "docket", "docket-1", JobKind::New, 1),
            line(1, Event::Waiting, "docket", "docket-2", job),
            WaitLine {
                withdrawn: true,
                ..line(2, Event::Freed, "docket", "docket-2", job)
            },
            line(3, Event::Freed, "docket", "docket-1", JobKind::New),
            line(4, Event::Waiting, "docket", "docket-2", job),
            granted(5, "docket", "docket-2", job, 1),
        ];
        let report = report(&history);
        assert_eq!(report.idle.idle_secs, 60);
        assert_eq!(stat_of(&report, "docket", job).0.unwrap().median_secs, 60);
    }

    #[test]
    fn a_continued_launch_occupies_the_slot_without_a_second_start_sample() {
        let job = JobKind::New;
        let history = [
            line(0, Event::Waiting, "docket", "docket-a1", job),
            granted(1, "docket", "docket-a1", job, 1),
            started(2, "docket", "docket-a1", job, 0),
            line(2, Event::Freed, "docket", "docket-a1", job),
            line(3, Event::Waiting, "docket", "docket-a2", job),
            WaitLine {
                continued: true,
                ..started(4, "docket", "docket-a1", job, 0)
            },
            line(6, Event::Freed, "docket", "docket-a1", job),
        ];
        let result = report(&history);
        assert_eq!(
            stat_of(&result, "docket", job).1,
            Some(Stat {
                count: 1,
                median_secs: 120,
                p90_secs: 120
            }),
        );
        assert_eq!(result.idle.idle_secs, 60);
    }

    #[test]
    fn a_line_without_a_total_is_unmeasured_not_idle() {
        let old = WaitLine {
            total: None,
            ..granted(4, "docket", "docket-a1", JobKind::New, 2)
        };
        let history = vec![
            line(0, Event::Waiting, "docket", "docket-a1", JobKind::New),
            old,
        ];
        assert_eq!(
            report(&history).idle,
            Idle {
                idle_secs: 0,
                unmeasured_secs: 240,
            }
        );
    }

    #[test]
    fn a_stat_of_an_odd_count_takes_the_middle_and_p90_by_nearest_rank() {
        assert_eq!(
            stat(vec![300, 60, 120]),
            Some(Stat {
                count: 3,
                median_secs: 120,
                p90_secs: 300,
            })
        );
        assert_eq!(stat(Vec::new()), None);
    }

    #[test]
    fn a_history_without_lines_has_no_rows() {
        assert_eq!(report(&[]), Report::default());
    }
}
