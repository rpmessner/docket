//! A forecast of an approval matches where the real ranker puts the ticket
//! once it is approved, and computing it changes nothing.
use docket_core::slots::{
    Job, JobKind, Occupied, ProjectSlots, Size, SlotSettings,
    reading::{Forecast, Reading, Seen, forecast, read_with_collisions},
};
use jiff::Timestamp;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-12-23T12:00:00Z";

    fn now() -> Timestamp {
        NOW.parse().unwrap()
    }

    fn settings(total: usize) -> SlotSettings {
        SlotSettings {
            total,
            projects: vec![ProjectSlots {
                name: "app".into(),
                parked: false,
                cap: None,
            }],
            ..SlotSettings::default()
        }
    }

    fn job(ticket: &str, go_at: &str) -> Job {
        Job {
            ticket: ticket.into(),
            project: "app".into(),
            kind: JobKind::New,
            priority: 2,
            size: Size::Medium,
            go_at: go_at.parse().unwrap(),
            unblocks: 0,
            first: None,
        }
    }

    /// Every input the read sees, owned.
    struct World {
        settings: SlotSettings,
        running: Vec<Occupied>,
        working: BTreeSet<String>,
        startable: Vec<Job>,
    }

    impl World {
        fn new(total: usize, running: &[&str], startable: Vec<Job>) -> Self {
            Self {
                settings: settings(total),
                running: running
                    .iter()
                    .map(|ticket| Occupied {
                        ticket: (*ticket).into(),
                        project: "app".into(),
                    })
                    .collect(),
                working: running.iter().map(|ticket| (*ticket).to_owned()).collect(),
                startable,
            }
        }

        fn with<T>(&self, startable: &[Job], f: impl FnOnce(&Seen<'_>) -> T) -> T {
            let live = BTreeMap::new();
            let none = BTreeSet::new();
            let reports = BTreeMap::new();
            f(&Seen {
                scheduling: None,
                now: now(),
                settings: &self.settings,
                working: &self.working,
                live_builds: &live,
                running: &self.running,
                owner_stopped: &none,
                startable,
                specified: &none,
                staying: &[],
                review: &[],
                done: &none,
                reports: &reports,
                built: &none,
                coordinator: None,
            })
        }

        fn read(&self, startable: &[Job]) -> Reading {
            self.with(startable, |seen| {
                read_with_collisions(&[], seen, None, &BTreeMap::new()).unwrap()
            })
        }

        fn forecast(&self, candidate: &Job) -> Option<Forecast> {
            let ticket = candidate.ticket.clone();
            self.with(&self.startable, |seen| {
                forecast(&[], seen, &BTreeMap::new(), std::slice::from_ref(candidate))
            })
            .remove(&ticket)
        }

        /// Where the real ranker puts `candidate` once it has Go at `NOW`.
        fn approved(&self, candidate: &Job) -> Forecast {
            let mut startable = self.startable.clone();
            startable.push(Job {
                go_at: now(),
                ..candidate.clone()
            });
            let reading = self.read(&startable);
            if reading.granted.iter().any(|g| g.ticket == candidate.ticket) {
                Forecast::Starts
            } else if let Some(row) = reading
                .waiting
                .iter()
                .find(|row| row.ticket == candidate.ticket)
            {
                Forecast::Place(row.place)
            } else {
                Forecast::Blocked
            }
        }
    }

    #[test]
    fn a_free_slot_forecasts_that_it_starts_at_once() {
        let world = World::new(2, &[], vec![]);
        let candidate = job("app-9", "2026-12-23T00:00:00Z");
        assert_eq!(world.approved(&candidate), Forecast::Starts);
        assert_eq!(world.forecast(&candidate), Some(Forecast::Starts));
    }

    #[test]
    fn a_busy_machine_forecasts_the_place_the_ranker_gives() {
        let world = World::new(
            1,
            &["app-1"],
            vec![
                job("app-2", "2026-12-22T00:00:00Z"),
                job("app-3", "2026-12-22T01:00:00Z"),
            ],
        );
        let candidate = job("app-9", "2026-12-23T00:00:00Z");
        assert_eq!(world.approved(&candidate), Forecast::Place(3));
        assert_eq!(world.forecast(&candidate), Some(Forecast::Place(3)));
    }

    #[test]
    fn a_ticket_the_ranker_cannot_admit_stays_blocked() {
        // No slot and no line: a parked project's ticket neither starts nor waits.
        let mut world = World::new(2, &[], vec![]);
        world.settings.projects[0].parked = true;
        let candidate = job("app-9", "2026-12-23T00:00:00Z");
        assert_eq!(world.approved(&candidate), Forecast::Blocked);
        assert_eq!(world.forecast(&candidate), Some(Forecast::Blocked));
    }

    #[test]
    fn an_already_approved_ticket_has_no_forecast() {
        let queued = job("app-2", "2026-12-22T00:00:00Z");
        let world = World::new(1, &["app-1"], vec![queued.clone()]);
        assert_eq!(world.forecast(&queued), None);
    }

    #[test]
    fn forecasting_reserves_nothing_and_leaves_the_real_read_unchanged() {
        let world = World::new(1, &[], vec![job("app-2", "2026-12-22T00:00:00Z")]);
        let before = world.read(&world.startable);
        let candidates: Vec<Job> = (5..9)
            .map(|n| job(&format!("app-{n}"), "2026-12-23T00:00:00Z"))
            .collect();
        let forecasts = world.with(&world.startable, |seen| {
            forecast(&[], seen, &BTreeMap::new(), &candidates)
        });
        assert_eq!(forecasts.len(), candidates.len());
        // Each hypothesis stands alone: none takes the place another is shown.
        assert!(
            forecasts
                .values()
                .all(|outcome| *outcome == Forecast::Place(1)),
            "{forecasts:?}"
        );
        let after = world.read(&world.startable);
        assert_eq!(before, after);
        assert_eq!(after.granted.len(), 1);
        assert!(after.forecast.is_empty());
    }
}
