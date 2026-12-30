use super::{
    BTreeMap, History, Project, RankInput, RankRequest, Reading, Refusal, ReportNeed, RosterMark,
    Target, Timestamp, WaitLine, collision, io, reading, report_rounds, whole_second,
};
use docket_core::slots::history::{Cursor, Revision};

/// Derived data owned by one window poll loop. The history lock and the fresh
/// Herdr snapshot still bracket every authoritative read, including hits.
#[derive(Default)]
pub(super) struct Poll {
    journal: Journal,
    last: Option<Settled>,
}

#[derive(Default)]
struct Journal {
    cursor: Cursor,
    derived: Derived,
}

#[derive(Default)]
struct Derived {
    revision: Option<Revision>,
    rosters: BTreeMap<Target, RosterMark>,
    reports: Vec<(String, ReportNeed)>,
}

impl Journal {
    fn read(&mut self, history: &History) -> io::Result<(&Derived, &[WaitLine])> {
        let (revision, lines) = self.cursor.read_versioned(history)?;
        if revision.is_none() || revision != self.derived.revision {
            self.derived = Derived {
                revision,
                rosters: collision::rosters(lines),
                reports: reading::report_tickets(lines, None)
                    .into_iter()
                    .map(|(id, need)| (id.to_owned(), need))
                    .collect(),
            };
        }
        Ok((&self.derived, lines))
    }
}

impl Poll {
    pub(super) fn before_git(
        &mut self,
        history: &History,
    ) -> io::Result<(&BTreeMap<Target, RosterMark>, usize)> {
        self.journal
            .read(history)
            .map(|(derived, lines)| (&derived.rosters, lines.len()))
    }

    pub(super) fn rank(
        &mut self,
        history: &History,
        projects: &[Project<'_>],
        input: RankInput,
    ) -> io::Result<Result<Reading, Refusal>> {
        let (derived, lines) = self.journal.read(history)?;
        let reports = report_rounds(
            derived
                .reports
                .iter()
                .map(|(id, need)| (id.as_str(), *need)),
            projects,
            &input.startable,
        );
        Ok(reuse_or_rank(
            &mut self.last,
            derived.revision,
            lines,
            input,
            reports,
            whole_second(Timestamp::now()),
        ))
    }
}

struct Settled {
    revision: Revision,
    input: RankInput,
    reports: BTreeMap<String, u64>,
    at: Timestamp,
    next_check: Timestamp,
    reading: Reading,
}

fn reuse_or_rank(
    last: &mut Option<Settled>,
    revision: Option<Revision>,
    history: &[WaitLine],
    input: RankInput,
    reports: BTreeMap<String, u64>,
    now: Timestamp,
) -> Result<Reading, Refusal> {
    if let Some(last) = last.as_ref()
        && revision == Some(last.revision)
        && last.at <= now
        && now < last.next_check
        && input == last.input
        && reports == last.reports
    {
        let mut reading = last.reading.clone();
        if let Some(evidence) = &mut reading.capacity_snapshot {
            evidence.set_observed_at(now);
        }
        return Ok(reading);
    }
    *last = None;
    let reading = input.rank(history, &reports, RankRequest::default(), now)?;
    // A rank which wrote lines has not yet read the new tail. Only reuse a
    // settled result, which also ensures grants and notices aren't replayed.
    if let Some(revision) = revision
        && reading.lines.is_empty()
    {
        let next_check = reading
            .granted
            .iter()
            .map(|g| g.expires)
            .chain(input.collision.values().filter_map(|project| {
                let at = project.git.roster.as_ref()?.at;
                Some(
                    at.checked_add(collision::ROSTER_FOR)
                        .and_then(|fresh_through| {
                            fresh_through.checked_add(jiff::SignedDuration::from_nanos(1))
                        })
                        .unwrap_or(Timestamp::MAX),
                )
            }))
            .filter(|deadline| *deadline > now)
            .min()
            .unwrap_or(Timestamp::MAX);
        *last = Some(Settled {
            revision,
            input,
            reports,
            at: now,
            next_check,
            reading: reading.clone(),
        });
    }
    Ok(reading)
}

#[cfg(test)]
mod tests {
    use super::*;
    use docket_core::slots::{
        Job, JobKind, ProjectSlots, Size, Slot, SlotSettings, history::Event,
        reading::CollisionProject,
    };

    #[test]
    fn reused_rank_records_capacity_at_each_polls_time() {
        let scratch = tempfile::tempdir().expect("scratch");
        let history = History::new(scratch.path());
        let lock = history
            .lock(std::time::Duration::ZERO)
            .expect("machine lock");
        let mut last = None;
        for time in ["2026-12-20T10:00:00Z", "2026-12-20T10:00:03Z"] {
            let reading = reuse_or_rank(
                &mut last,
                Some(Revision::Missing),
                &[],
                RankInput {
                    collision: BTreeMap::from([("app".into(), CollisionProject::default())]),
                    ..RankInput::default()
                },
                BTreeMap::new(),
                time.parse().expect("poll time"),
            )
            .expect("rank");
            assert_eq!(reading.lines, []);
            history
                .append_capacity(
                    &lock,
                    &reading.capacity_snapshot.expect("capacity evidence"),
                )
                .expect("append evidence");
        }
        let run = std::fs::read_to_string(scratch.path().join("wait-capacity/2026-12-20.runs"))
            .expect("capacity run");
        assert_eq!(run.rsplit_once('\t').expect("run delta").1, "3");
    }

    fn check_expiry(slot: Slot) {
        let scratch = tempfile::tempdir().expect("scratch");
        let history = History::new(scratch.path());
        let at: Timestamp = "2026-12-20T10:00:00Z".parse().expect("timestamp");
        let mut grant = WaitLine::new(at, Event::Granted, "app", "app-1", JobKind::New);
        grant.slot = Some(slot);
        grant.scheduled_at = Some(at);
        let mut lines = vec![grant];
        if slot == Slot::Lent {
            let later = at
                .checked_add(jiff::SignedDuration::from_mins(1))
                .expect("later");
            let mut other = WaitLine::new(later, Event::Granted, "app", "app-2", JobKind::New);
            other.slot = Some(Slot::Guaranteed);
            other.scheduled_at = Some(at);
            lines.push(other);
        }
        history.append(&lines).expect("past grants");
        let mut journal = Journal::default();
        let (derived, lines) = journal.read(&history).expect("history");
        let settings = SlotSettings {
            total: 2,
            projects: ["app", "spare"]
                .into_iter()
                .map(|name| ProjectSlots {
                    name: name.into(),
                    parked: false,
                    cap: None,
                })
                .collect(),
            ..SlotSettings::default()
        };
        let startable: Vec<_> = lines
            .iter()
            .map(|line| Job {
                ticket: line.ticket.clone(),
                project: "app".into(),
                kind: JobKind::New,
                priority: 2,
                size: Size::default(),
                go_at: at,
                unblocks: 0,
                first: None,
            })
            .collect();
        let mut last = None;
        let mut rank = |now| {
            reuse_or_rank(
                &mut last,
                derived.revision,
                lines,
                RankInput {
                    settings: settings.clone(),
                    startable: startable.clone(),
                    scheduling: startable
                        .iter()
                        .map(|job| (job.ticket.clone(), at))
                        .collect(),
                    ..RankInput::default()
                },
                BTreeMap::new(),
                now,
            )
            .expect("rank")
        };
        let expires: Timestamp = "2026-12-20T10:10:00Z".parse().expect("expiry");
        for t in ["2026-12-20T10:09:57Z", "2026-12-20T10:09:59Z"] {
            let before = rank(t.parse().expect("before expiry"));
            assert_eq!(
                before.granted.first().expect("active grant").expires,
                expires
            );
            assert_eq!(before.lent, usize::from(slot == Slot::Lent));
            assert_eq!(before.lines, []);
        }
        let after = rank(expires);
        assert_eq!(after.granted.len(), usize::from(slot == Slot::Lent));
        assert_eq!(after.lent, 0);
        assert_eq!(after.lapsed.get("app-1"), Some(&expires));
        assert!(after.lines.iter().any(|line| line.event == Event::Lapsed));
    }

    #[test]
    fn reuse_stops_at_the_guaranteed_grants_expiry() {
        check_expiry(Slot::Guaranteed);
    }

    #[test]
    fn reuse_stops_at_the_lent_grants_expiry() {
        check_expiry(Slot::Lent);
    }
}
