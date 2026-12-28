//! Replays docket-nwi.7's week through the real rank. The fixture is trimmed
//! from the prototype's timeline by `fixtures/slots/trim.py`, which also records
//! the prototype's grants. Times are integer microseconds.
#[cfg(test)]
mod tests {
    use docket_core::slots::{
        Job, JobKind, Lending, Occupied, ProjectSlots, Size, Slot, SlotSettings,
        inputs::{Waiters, unblock_count},
        rank,
    };
    use jiff::Timestamp;
    use serde::Deserialize;
    use std::{
        cmp::Reverse,
        collections::{BTreeMap, BTreeSet, BinaryHeap},
    };

    const DAY: i64 = 86_400_000_000;
    const TOTAL: usize = 8;

    #[derive(Deserialize)]
    struct Fixture {
        window: [i64; 2],
        order: Vec<String>,
        tickets: BTreeMap<String, Ticket>,
        jobs: Vec<Record>,
        prototype_grants: Vec<(i64, usize, String)>,
    }

    #[derive(Deserialize)]
    struct Ticket {
        priority: u8,
        blocked_by: Vec<String>,
        closed: Option<i64>,
        created: Option<i64>,
        go: Option<i64>,
    }

    #[derive(Clone, Deserialize)]
    struct Record {
        id: usize,
        ticket: String,
        project: String,
        kind: String,
        start: i64,
        end: i64,
        prev: Option<usize>,
        first: bool,
    }

    fn kind(text: &str) -> JobKind {
        match text {
            "new" => JobKind::New,
            "design_round" => JobKind::DesignRound,
            "fix_round" => JobKind::FixRound,
            "resume" => JobKind::Resume,
            "after_pick" => JobKind::AfterPick,
            "step_up" => JobKind::StepUp,
            other => panic!("unknown job kind {other}"),
        }
    }

    fn add(a: i64, b: i64) -> i64 {
        a.checked_add(b).expect("time in range")
    }

    fn sub(a: i64, b: i64) -> i64 {
        a.checked_sub(b).expect("time in range")
    }

    fn instant(micros: i64) -> Timestamp {
        Timestamp::from_microsecond(micros).expect("instant")
    }

    struct World {
        fixture: Fixture,
        /// Effective Go: the later of the mark and the ticket's filing day.
        go: BTreeMap<String, i64>,
        waiters: Waiters,
    }

    fn world() -> World {
        let fixture: Fixture =
            serde_json::from_str(include_str!("fixtures/slots/replay.json")).expect("fixture");
        let go = fixture
            .tickets
            .iter()
            .filter_map(|(id, t)| {
                t.go.map(|g| (id.clone(), t.created.map_or(g, |c| g.max(c))))
            })
            .collect();
        let mut waiters = Waiters::new();
        for (id, t) in &fixture.tickets {
            for blocker in &t.blocked_by {
                waiters
                    .entry(blocker.clone())
                    .or_default()
                    .insert(id.clone());
            }
        }
        World {
            fixture,
            go,
            waiters,
        }
    }

    /// (job, our grant, the prototype's grant), each as (time, slot).
    type Moved = (usize, Option<(i64, Slot)>, (i64, Slot));

    #[derive(Default)]
    struct Run {
        start: BTreeMap<usize, i64>,
        eligible: BTreeMap<usize, i64>,
        grants: Vec<(i64, usize, Slot)>,
        idle: i64,
    }

    #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
    enum Kind {
        Fixed,
        Eligible,
        End,
    }

    struct Sim<'a> {
        world: &'a World,
        jobs: BTreeMap<usize, &'a Record>,
        events: BinaryHeap<Reverse<(i64, usize, Kind, usize)>>,
        seq: usize,
        running: BTreeMap<usize, i64>,
        last_start: BTreeMap<String, Timestamp>,
        started: BTreeSet<&'a str>,
        run: Run,
    }

    impl Sim<'_> {
        fn push(&mut self, at: i64, kind: Kind, id: usize) {
            self.events.push(Reverse((at, self.seq, kind, id)));
            self.seq = self.seq.checked_add(1).expect("sequence");
        }

        fn fixed(&self, job: &Record) -> bool {
            job.start < self.world.fixture.window[0]
                || !self.world.fixture.order.contains(&job.project)
        }

        // The prototype's "early" eligibility: Go, then the last blocker's close,
        // never later than the actual start.
        fn eligibility(&self, job: &Record) -> i64 {
            let Some(&go) = self.world.go.get(&job.ticket).filter(|g| **g <= job.start) else {
                return job.start;
            };
            let mut at = go;
            let blockers = self
                .world
                .fixture
                .tickets
                .get(&job.ticket)
                .map_or(&[][..], |t| &t.blocked_by[..]);
            for blocker in blockers {
                if let Some(closed) = self
                    .world
                    .fixture
                    .tickets
                    .get(blocker)
                    .and_then(|t| t.closed)
                    && closed > at
                {
                    at = closed;
                }
            }
            if at > job.start { job.start } else { at }
        }

        fn begin(&mut self, id: usize, at: i64) {
            let job = self.jobs[&id];
            let end = add(at, sub(job.end, job.start));
            self.run.start.insert(id, at);
            self.running.insert(id, end);
            self.last_start.insert(job.project.clone(), instant(at));
            self.started.insert(job.ticket.as_str());
            self.push(end, Kind::End, id);
        }

        fn waiting(
            &self,
            queue: &BTreeMap<usize, &Record>,
            at: i64,
        ) -> (Vec<Job>, BTreeMap<String, usize>) {
            let mut by_ticket = BTreeMap::new();
            let jobs = queue
                .iter()
                .map(|(&id, job)| {
                    assert!(
                        by_ticket.insert(job.ticket.clone(), id).is_none(),
                        "one job per ticket"
                    );
                    let kind = kind(&job.kind);
                    Job {
                        ticket: job.ticket.clone(),
                        project: job.project.clone(),
                        kind,
                        priority: self
                            .world
                            .fixture
                            .tickets
                            .get(&job.ticket)
                            .map_or(2, |t| t.priority),
                        size: Size::Medium,
                        go_at: instant(
                            self.world
                                .go
                                .get(&job.ticket)
                                .copied()
                                .unwrap_or(self.run.eligible[&id]),
                        ),
                        first: None,
                        unblocks: if kind.finishing() {
                            0
                        } else {
                            unblock_count(
                                &self.world.waiters,
                                |w| self.waiter_counts(w, at),
                                &job.ticket,
                            )
                        },
                    }
                })
                .collect();
            (jobs, by_ticket)
        }

        fn occupied(&self) -> Vec<Occupied> {
            self.running
                .keys()
                .map(|id| Occupied {
                    ticket: self.jobs[id].ticket.clone(),
                    project: self.jobs[id].project.clone(),
                })
                .collect()
        }

        fn waiter_counts(&self, waiter: &str, at: i64) -> bool {
            self.world.go.get(waiter).is_some_and(|g| *g <= at)
                && self
                    .world
                    .fixture
                    .tickets
                    .get(waiter)
                    .and_then(|t| t.closed)
                    .is_none_or(|c| c > at)
                && !self.started.contains(waiter)
        }
    }

    fn simulate(world: &World, lending: Lending) -> Run {
        let fixture = &world.fixture;
        let [w0, w1] = fixture.window;
        let mut sim = Sim {
            world,
            jobs: fixture.jobs.iter().map(|j| (j.id, j)).collect(),
            events: BinaryHeap::new(),
            seq: 0,
            running: BTreeMap::new(),
            last_start: BTreeMap::new(),
            started: BTreeSet::new(),
            run: Run::default(),
        };
        let mut nexts: BTreeMap<usize, Vec<&Record>> = BTreeMap::new();
        for job in &fixture.jobs {
            if let Some(prev) = job.prev.filter(|p| sim.jobs.contains_key(p)) {
                nexts.entry(prev).or_default().push(job);
            }
        }
        for job in &fixture.jobs {
            if sim.fixed(job) {
                sim.push(job.start, Kind::Fixed, job.id);
                continue;
            }
            let follows = job.prev.is_some() && !job.first;
            if follows && job.prev.is_some_and(|p| sim.jobs.contains_key(&p)) {
                continue;
            }
            let at = if follows {
                job.start
            } else {
                sim.eligibility(job)
            };
            sim.run.eligible.insert(job.id, at);
            sim.push(at, Kind::Eligible, job.id);
        }
        let settings = SlotSettings {
            total: TOTAL,
            projects: fixture
                .order
                .iter()
                .map(|name| ProjectSlots {
                    name: name.clone(),
                    parked: false,
                    cap: None,
                })
                .collect(),
            lending,
        };
        let mut queue: BTreeMap<usize, &Record> = BTreeMap::new();
        while let Some(&Reverse((at, ..))) = sim.events.peek() {
            if at > add(w1, 3 * DAY) {
                break;
            }
            while let Some(&Reverse((next, _, kind, id))) = sim.events.peek() {
                if next != at {
                    break;
                }
                sim.events.pop();
                match kind {
                    Kind::Fixed => sim.begin(id, sim.jobs[&id].start),
                    Kind::Eligible => {
                        queue.insert(id, sim.jobs[&id]);
                    }
                    Kind::End => {
                        sim.running.remove(&id);
                        let job = sim.jobs[&id];
                        for follow in nexts.get(&id).into_iter().flatten() {
                            if sim.fixed(follow) || follow.first {
                                continue;
                            }
                            let ready = add(at, sub(follow.start, job.end).max(0));
                            sim.run.eligible.insert(follow.id, ready);
                            sim.push(ready, Kind::Eligible, follow.id);
                        }
                    }
                }
            }
            let (jobs, by_ticket) = sim.waiting(&queue, at);
            let occupied = sim.occupied();
            let grants = rank(
                &jobs,
                &occupied,
                &settings,
                &BTreeSet::new(),
                &sim.last_start,
            );
            for grant in grants {
                let id = by_ticket[&grant.ticket];
                queue.remove(&id);
                sim.begin(id, at);
                sim.run.grants.push((at, id, grant.slot));
            }
            if !queue.is_empty() && sim.running.len() < TOTAL && (w0..w1).contains(&at) {
                let next = sim.events.peek().map_or(at, |Reverse((t, ..))| *t);
                sim.run.idle = add(sim.run.idle, sub(next.min(w1), at).max(0));
            }
        }
        sim.run
    }

    /// The prototype's percentile (linear interpolation), times ten, in microseconds.
    fn p90_times_ten(mut xs: Vec<i64>) -> i64 {
        xs.sort_unstable();
        let last = xs.len().checked_sub(1).expect("values");
        let k = last.checked_mul(9).expect("rank");
        let (lo, rem) = (k / 10, k % 10);
        let hi = lo.saturating_add(1).min(last);
        let rem = i64::try_from(rem).expect("small");
        add(
            xs[lo].checked_mul(10).expect("range"),
            sub(xs[hi], xs[lo]).checked_mul(rem).expect("range"),
        )
    }

    /// Rounded to `unit` (in tenths of a microsecond scale), half up.
    fn rounded(times_ten: i64, unit: i64) -> i64 {
        add(times_ten, unit.checked_div(2).expect("unit"))
            .checked_div(unit)
            .expect("unit")
    }

    fn go_to_start_hundredths(world: &World, run: &Run, project: &str) -> i64 {
        let [w0, w1] = world.fixture.window;
        let waits: Vec<i64> = world
            .fixture
            .jobs
            .iter()
            .filter(|j| j.first && j.project == project)
            .filter(|j| {
                world.fixture.tickets[&j.ticket]
                    .go
                    .is_some_and(|mark| (w0..w1).contains(&mark))
            })
            .filter_map(|j| Some(sub(*run.start.get(&j.id)?, world.go[&j.ticket]).max(0)))
            .collect();
        // Hundredths of an hour: 36 s, times ten.
        rounded(p90_times_ten(waits), 360_000_000)
    }

    fn slot_wait_p90_times_ten(world: &World, run: &Run, project: &str) -> i64 {
        let [w0, w1] = world.fixture.window;
        let waits = run
            .eligible
            .iter()
            .filter(|(id, at)| {
                (w0..w1).contains(*at)
                    && world
                        .fixture
                        .jobs
                        .iter()
                        .any(|j| j.id == **id && j.project == project)
            })
            .filter_map(|(id, at)| Some(sub(*run.start.get(id)?, *at)))
            .collect();
        p90_times_ten(waits)
    }

    // docket-nwi.28: P0 dot-yoq starts ahead of docket-dnc.37.19, delaying dot-ieu too.
    // Tier 8 orders ticket IDs naturally, as docket's Go queue does; the
    // prototype compared them bytewise (docket-xg4.10 before docket-xg4.3).
    // Siblings of epic docket-xg4 share one Go clock, so only that tie-break
    // separates them. The docket grants queued behind them shift with it:
    // docket-iim's build after its pick and the later rounds of xg4.4, .11 and .14.
    // Coordinator decision, docket-nwi.9: natural order replaces "the
    // prototype's grants"; these are every grant that moved.
    // (job, ticket, our grant, prototype grant, slot), times in microseconds.
    const MOVED: [(usize, &str, i64, i64, Slot); 19] = [
        (
            199,
            "docket-dnc.37.19",
            1_797_215_535_906_000,
            1_797_215_514_303_000,
            Slot::Shared,
        ),
        (
            198,
            "dot-yoq",
            1_797_215_514_303_000,
            1_797_215_535_906_000,
            Slot::Shared,
        ),
        (
            195,
            "dot-ieu",
            1_797_215_643_558_000,
            1_797_215_665_161_000,
            Slot::Shared,
        ),
        (
            686,
            "docket-xg4.10",
            1_797_546_578_883_570,
            1_797_545_118_592_000,
            Slot::Shared,
        ),
        (
            687,
            "docket-xg4.11",
            1_797_546_625_078_000,
            1_797_545_130_958_570,
            Slot::Shared,
        ),
        (
            631,
            "docket-iim",
            1_797_545_646_974_000,
            1_797_545_621_958_000,
            Slot::Shared,
        ),
        (
            682,
            "docket-xg4.3",
            1_797_545_118_592_000,
            1_797_545_668_681_570,
            Slot::Shared,
        ),
        (
            673,
            "docket-xg4.4",
            1_797_545_130_958_570,
            1_797_545_695_601_028,
            Slot::Shared,
        ),
        (
            675,
            "docket-xg4.5",
            1_797_545_695_601_028,
            1_797_545_733_896_949,
            Slot::Shared,
        ),
        (
            691,
            "docket-xg4.23",
            1_797_546_298_459_000,
            1_797_546_197_063_570,
            Slot::Shared,
        ),
        (
            683,
            "docket-xg4.6",
            1_797_545_733_896_949,
            1_797_546_273_443_000,
            Slot::Shared,
        ),
        (
            684,
            "docket-xg4.7",
            1_797_546_059_323_570,
            1_797_546_514_123_028,
            Slot::Shared,
        ),
        (
            685,
            "docket-xg4.8",
            1_797_546_514_123_028,
            1_797_546_523_682_570,
            Slot::Shared,
        ),
        (
            689,
            "docket-xg4.12",
            1_797_546_647_515_949,
            1_797_546_623_966_028,
            Slot::Shared,
        ),
        (
            674,
            "docket-xg4.4",
            1_797_546_241_128_949,
            1_797_546_713_560_949,
            Slot::Shared,
        ),
        (
            679,
            "docket-xg4.14",
            1_797_546_675_265_028,
            1_797_546_780_675_000,
            Slot::Shared,
        ),
        (
            690,
            "docket-xg4.13",
            1_797_547_047_620_028,
            1_797_547_033_683_028,
            Slot::Shared,
        ),
        (
            680,
            "docket-xg4.14",
            1_797_547_564_608_028,
            1_797_547_670_018_000,
            Slot::Shared,
        ),
        (
            688,
            "docket-xg4.11",
            1_797_559_413_925_000,
            1_797_557_919_805_570,
            Slot::Guaranteed,
        ),
    ];

    #[test]
    fn lending_off_matches_the_prototype_except_for_p0_and_the_id_tie_break() {
        let world = world();
        let run = simulate(&world, Lending::Off);
        let expected: Vec<(i64, usize, Slot)> = world
            .fixture
            .prototype_grants
            .iter()
            .map(|(at, id, slot)| {
                let slot = match slot.as_str() {
                    "guaranteed" => Slot::Guaranteed,
                    "spare" => Slot::Shared,
                    other => panic!("unknown slot {other}"),
                };
                (*at, *id, slot)
            })
            .collect();
        // The prototype adds float seconds, so its times can be 1 µs off the exact ones.
        let ours: BTreeMap<usize, (i64, Slot)> = run
            .grants
            .iter()
            .map(|(at, id, slot)| (*id, (*at, *slot)))
            .collect();
        let differences: Vec<Moved> = expected
            .iter()
            .filter_map(|&(at, id, slot)| {
                let mine = ours.get(&id).copied();
                mine.is_none_or(|(my_at, my_slot)| my_slot != slot || sub(my_at, at).abs() > 1)
                    .then_some((id, mine, (at, slot)))
            })
            .collect();
        let pinned: Vec<Moved> = MOVED
            .iter()
            .map(|&(id, ticket, mine, theirs, slot)| {
                assert_eq!(
                    world
                        .fixture
                        .jobs
                        .iter()
                        .find(|j| j.id == id)
                        .map(|j| j.ticket.as_str()),
                    Some(ticket)
                );
                (id, Some((mine, slot)), (theirs, slot))
            })
            .collect();
        assert_eq!(differences, pinned);
        assert_eq!(run.grants.len(), expected.len());
        let projects = ["docket", "skills", "dotfiles"];
        // Go → start p90, hours: docket 0.91, skills 1.20, dotfiles 0.80.
        let p90: Vec<i64> = projects
            .iter()
            .map(|p| go_to_start_hundredths(&world, &run, p))
            .collect();
        assert_eq!(p90, [91, 120, 80]);
        // Slot-wait p90, minutes: 4.9, 1.4 and 10.2 (dotfiles was 10.5 before P0).
        let waits: Vec<i64> = projects
            .iter()
            .map(|p| rounded(slot_wait_p90_times_ten(&world, &run, p), 60_000_000))
            .collect();
        assert_eq!(waits, [49, 14, 102]);
        // Idle slots with work waiting: 305.6 minutes (the prototype: 305.3).
        assert_eq!(
            rounded(run.idle.checked_mul(10).expect("range"), 60_000_000),
            3056
        );
    }

    #[test]
    fn lending_on_leaves_no_slot_idle_while_work_waits() {
        let world = world();
        let run = simulate(&world, Lending::On);
        assert_eq!(run.idle, 0);
        assert!(run.grants.iter().any(|(.., slot)| *slot == Slot::Lent));
        let projects = ["docket", "skills", "dotfiles"];
        let waits: Vec<i64> = projects
            .iter()
            .map(|p| rounded(slot_wait_p90_times_ten(&world, &run, p), 60_000_000))
            .collect();
        let p90: Vec<i64> = projects
            .iter()
            .map(|p| go_to_start_hundredths(&world, &run, p))
            .collect();
        // Slot-wait p90, tenths of a minute: docket 0.0 (below the bar of 4.9),
        // skills 0.0, dotfiles 9.7. Go → start p90 is unchanged.
        assert_eq!(waits, [0, 0, 97]);
        assert_eq!(p90, [91, 120, 80]);
    }
}
