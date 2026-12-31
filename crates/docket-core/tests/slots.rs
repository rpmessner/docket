//! The slot rule (docs/specs/build-slots.md): lifecycle table, the rank's
//! passes and tiers, and its inputs from loaded repositories.
#[cfg(test)]
mod tests {
    use docket_core::slots::{
        Grant, Job, JobKind, Lending, Occupied, ProjectSlots, Size, Slot, SlotSettings, TIERS,
        Tier, Why, rank,
    };
    use jiff::Timestamp;
    use proptest::prelude::*;
    use std::collections::{BTreeMap, BTreeSet};

    const ORDER: [&str; 3] = ["docket", "skills", "dotfiles"];

    fn at(seconds: i64) -> Timestamp {
        Timestamp::from_second(seconds).expect("instant")
    }

    fn job(ticket: &str, project: &str, kind: JobKind) -> Job {
        Job {
            ticket: ticket.into(),
            project: project.into(),
            kind,
            priority: 2,
            size: Size::Medium,
            go_at: at(0),
            unblocks: 0,
            first: None,
        }
    }

    fn new(ticket: &str, project: &str) -> Job {
        job(ticket, project, JobKind::New)
    }

    fn busy(ticket: &str, project: &str) -> Occupied {
        Occupied {
            ticket: ticket.into(),
            project: project.into(),
        }
    }

    fn settings(total: usize, parked: &[&str], lending: Lending) -> SlotSettings {
        SlotSettings {
            total,
            projects: ORDER
                .iter()
                .map(|name| ProjectSlots {
                    name: (*name).into(),
                    parked: parked.contains(name),
                    cap: None,
                })
                .collect(),
            lending,
        }
    }

    /// The prototype's settings: a shared limit plus one slot per unparked project.
    fn prototype(limit: usize, parked: &[&str]) -> SlotSettings {
        let unparked = ORDER.iter().filter(|p| !parked.contains(p)).count();
        settings(
            limit.checked_add(unparked).expect("small"),
            parked,
            Lending::Off,
        )
    }

    fn ids(grants: &[Grant]) -> Vec<(&str, Slot)> {
        grants.iter().map(|g| (g.ticket.as_str(), g.slot)).collect()
    }

    fn run(jobs: &[Job], occupied: &[Occupied], settings: &SlotSettings) -> Vec<Grant> {
        rank(jobs, occupied, settings, &BTreeSet::new(), &BTreeMap::new())
    }

    #[test]
    fn foreman_reads_the_queue_after_lapses_in_every_configured_project() {
        use docket_core::slots::{
            history::{Event, WaitLine},
            reading::{ManagedRuns, Seen, read_with_managed_runs},
        };
        let jobs = ORDER.map(|project| new(&format!("{project}-1"), project));
        let history = jobs
            .each_ref()
            .map(|job| WaitLine::new(at(60), Event::Lapsed, &job.project, &job.ticket, job.kind));
        let settings = settings(3, &[], Lending::On);
        let ids = BTreeSet::new();
        let reports = BTreeMap::new();
        let builds = BTreeMap::new();
        let seen = Seen {
            scheduling: None,
            now: at(61),
            settings: &settings,
            working: &ids,
            live_builds: &builds,
            running: &[],
            owner_stopped: &ids,
            startable: &jobs,
            specified: &ids,
            staying: &[],
            review: &[],
            done: &ids,
            reports: &reports,
            built: &ids,
            coordinator: None,
        };
        let projects = BTreeMap::new();
        let window =
            read_with_managed_runs(&history, &seen, None, &projects, ManagedRuns::default())
                .expect("window rank");
        assert_eq!(window.granted, []);
        let foreman = read_with_managed_runs(
            &history,
            &seen,
            None,
            &projects,
            ManagedRuns {
                coordinator: true,
                ..ManagedRuns::default()
            },
        )
        .expect("foreman rank");
        let acknowledged: BTreeSet<_> = foreman
            .lines
            .iter()
            .filter(|line| line.event == Event::Seen)
            .map(|line| line.project.as_str())
            .collect();
        assert_eq!(acknowledged, BTreeSet::from(ORDER));
        assert_eq!(foreman.granted.len(), 3);
    }

    // nwi.7's prototype tests, under the prototype's rule (lending off).

    #[test]
    fn total_is_limit_plus_unparked() {
        let mut queue: Vec<Job> = (0..10)
            .map(|i| Job {
                go_at: at(i),
                ..new(&format!("d{i}"), "docket")
            })
            .collect();
        queue.extend([new("s1", "skills"), new("f1", "dotfiles")]);
        for lending in [Lending::Off, Lending::On] {
            let g = run(&queue, &[], &settings(8, &[], lending));
            assert_eq!(g.len(), 8);
            let of = |slot| {
                g.iter()
                    .filter(|g| g.slot == slot)
                    .map(|g| g.ticket.as_str())
                    .collect::<Vec<_>>()
            };
            assert_eq!(of(Slot::Guaranteed), ["d0", "s1", "f1"]);
            assert_eq!(of(Slot::Shared), ["d1", "d2", "d3", "d4", "d5"]);
        }
    }

    #[test]
    fn running_first_build_holds_the_guaranteed_slot() {
        let g = run(
            &[new("s1", "skills"), new("d1", "docket")],
            &[busy("s0", "skills")],
            &prototype(1, &[]),
        );
        assert_eq!(ids(&g), [("d1", Slot::Guaranteed), ("s1", Slot::Shared)]);
    }

    #[test]
    fn urgent_new_work_waits_for_begun_work_in_the_shared_slot() {
        let slots = settings(4, &[], Lending::On);
        let occupied = [
            busy("d0", "docket"),
            busy("s0", "skills"),
            busy("f0", "dotfiles"),
            busy("s1", "skills"),
        ];
        let normal = [new("d1", "docket"), job("s2", "skills", JobKind::FixRound)];
        let control = run(&normal, &occupied[..3], &slots);
        assert_eq!(ids(&control), [("s2", Slot::Shared)]);
        let urgent = Job {
            priority: 0,
            ..new("f1", "dotfiles")
        };
        let queue = [normal[0].clone(), normal[1].clone(), urgent];
        assert_eq!(run(&queue, &occupied, &slots), []);
        let next = run(&queue, &occupied[..3], &slots);
        assert_eq!(ids(&next), [("s2", Slot::Shared)]);
        assert_eq!(next[0].why, Why::Tier(Tier::Finishing));
    }

    #[test]
    fn spare_goes_strictly_by_project_order() {
        let queue = [
            Job {
                priority: 1,
                ..new("s1", "skills")
            },
            Job {
                priority: 3,
                go_at: at(9),
                ..new("d1", "docket")
            },
        ];
        let occupied = [busy("d0", "docket"), busy("s0", "skills")];
        assert_eq!(
            ids(&run(&queue, &occupied, &prototype(1, &[]))),
            [("d1", Slot::Shared)]
        );
        // Lending on: dotfiles' idle slot goes to the next job.
        let lent = run(&queue, &occupied, &settings(4, &[], Lending::On));
        assert_eq!(ids(&lent), [("d1", Slot::Shared), ("s1", Slot::Lent)]);
    }

    #[test]
    fn finishing_beats_higher_project_and_unblockers() {
        let queue = [
            Job {
                unblocks: 4,
                ..new("d1", "docket")
            },
            job("f9", "dotfiles", JobKind::FixRound),
        ];
        let g = run(
            &queue,
            &[busy("d0", "docket"), busy("f0", "dotfiles")],
            &prototype(1, &["skills"]),
        );
        assert_eq!(ids(&g), [("f9", Slot::Shared)]);
    }

    #[test]
    fn unblocker_beats_project_order_and_higher_count_first() {
        let queue = [
            Job {
                priority: 1,
                ..new("d1", "docket")
            },
            Job {
                unblocks: 1,
                ..new("f1", "dotfiles")
            },
            Job {
                unblocks: 3,
                ..new("s1", "skills")
            },
        ];
        let occupied = [
            busy("d0", "docket"),
            busy("s0", "skills"),
            busy("f0", "dotfiles"),
        ];
        assert_eq!(
            ids(&run(&queue, &occupied, &prototype(2, &[]))),
            [("s1", Slot::Shared), ("f1", Slot::Shared)]
        );
    }

    #[test]
    fn design_round_ranks_like_new_start() {
        let queue = [
            Job {
                priority: 1,
                go_at: at(5),
                ..job("d2", "docket", JobKind::DesignRound)
            },
            new("d1", "docket"),
        ];
        let g = run(
            &queue,
            &[busy("d0", "docket")],
            &prototype(1, &["skills", "dotfiles"]),
        );
        assert_eq!(ids(&g), [("d2", Slot::Shared)]);
    }

    #[test]
    fn parked_projects_get_nothing_and_their_builds_use_the_limit() {
        let queue = [
            new("s1", "skills"),
            new("d1", "docket"),
            Job {
                go_at: at(1),
                ..new("d2", "docket")
            },
        ];
        // An unconfigured project's build still running.
        let occupied = [busy("x0", "games")];
        assert_eq!(
            ids(&run(&queue, &occupied, &prototype(1, &["skills"]))),
            [("d1", Slot::Guaranteed)]
        );
        let lent = run(&queue, &occupied, &settings(3, &["skills"], Lending::On));
        assert_eq!(ids(&lent), [("d1", Slot::Guaranteed), ("d2", Slot::Lent)]);
    }

    #[test]
    fn guarantee_order_when_short_of_slots() {
        // Two unconfigured builds overrun the limit of 1, so one of 3 slots is free.
        let last = BTreeMap::from([("docket".into(), at(50)), ("skills".into(), at(10))]);
        for lending in [Lending::Off, Lending::On] {
            let g = rank(
                &[new("d1", "docket"), new("s1", "skills")],
                &[busy("x0", "games"), busy("x1", "games")],
                &settings(3, &["dotfiles"], lending),
                &BTreeSet::new(),
                &last,
            );
            assert_eq!(ids(&g), [("s1", Slot::Guaranteed)]);
        }
    }

    #[test]
    fn nothing_to_start_leaves_guaranteed_slot_idle_only_without_lending() {
        let queue = [new("d1", "docket")];
        let occupied = [busy("d0", "docket")];
        assert_eq!(run(&queue, &occupied, &prototype(0, &[])), []);
        let lent = run(&queue, &occupied, &settings(3, &[], Lending::On));
        assert_eq!(ids(&lent), [("d1", Slot::Lent)]);
    }

    // The real rule.

    #[test]
    fn begun_work_beats_a_new_p0_for_the_shared_slot() {
        let begun = job("docket-1", "docket", JobKind::FixRound);
        let urgent = Job {
            priority: 0,
            ..new("skills-1", "skills")
        };
        let grants = run(
            &[urgent, begun],
            &[busy("docket-0", "docket"), busy("skills-0", "skills")],
            &settings(3, &["dotfiles"], Lending::On),
        );
        assert_eq!(ids(&grants), [("docket-1", Slot::Shared)]);
    }

    #[test]
    fn tiers_are_exactly_the_spec_order() {
        assert_eq!(
            TIERS,
            [
                Tier::Finishing,
                Tier::First,
                Tier::Unblocker,
                Tier::UnblockCount,
                Tier::ProjectOrder,
                Tier::Priority,
                Tier::Size,
                Tier::TimeSinceGo,
                Tier::TicketId,
            ]
        );
    }

    fn edit(mut job: Job, change: impl FnOnce(&mut Job)) -> Job {
        change(&mut job);
        job
    }

    /// For each tier: a winner better on that tier, equal above it and worse on
    /// every tier below it, against one free slot with no project hungry.
    fn tier_cases() -> [(Tier, Job, Job); 11] {
        // Better, then worse, on every tier below Finishing.
        let best = || Job {
            unblocks: 3,
            priority: 1,
            size: Size::Small,
            go_at: at(0),
            ..new("d-1", "docket")
        };
        let worst = || Job {
            priority: 4,
            size: Size::Large,
            go_at: at(99),
            ..new("d-9", "skills")
        };
        // The loser from tier 4 down: in the lower project, no unblocks.
        let below = || edit(best(), |j| (j.project, j.unblocks) = ("skills".into(), 0));
        [
            (
                Tier::Finishing,
                edit(worst(), |j| j.kind = JobKind::FixRound),
                edit(best(), |j| (j.first, j.priority) = (Some(1), 0)),
            ),
            (
                Tier::First,
                edit(worst(), |j| j.first = Some(1)),
                edit(best(), |j| (j.first, j.priority) = (Some(2), 0)),
            ),
            (
                Tier::First,
                edit(worst(), |j| j.first = Some(2)),
                edit(best(), |j| j.priority = 0),
            ),
            (
                Tier::Unblocker,
                edit(worst(), |j| j.unblocks = 1),
                edit(best(), |j| j.unblocks = 0),
            ),
            (
                Tier::UnblockCount,
                edit(worst(), |j| j.unblocks = 3),
                edit(best(), |j| j.unblocks = 1),
            ),
            (
                Tier::ProjectOrder,
                edit(worst(), |j| j.project = "docket".into()),
                below(),
            ),
            (
                Tier::Priority,
                edit(worst(), |j| j.priority = 1),
                edit(below(), |j| j.priority = 3),
            ),
            (
                Tier::Size,
                edit(worst(), |j| (j.priority, j.size) = (1, Size::Medium)),
                edit(below(), |j| j.size = Size::Large),
            ),
            (
                Tier::TimeSinceGo,
                edit(worst(), |j| {
                    (j.priority, j.size, j.go_at) = (1, Size::Small, at(1));
                }),
                edit(below(), |j| j.go_at = at(2)),
            ),
            (
                Tier::TicketId,
                edit(worst(), |j| {
                    (j.ticket, j.priority, j.size, j.go_at) = ("d-2".into(), 1, Size::Small, at(0));
                }),
                edit(below(), |j| j.ticket = "d-3".into()),
            ),
            // Later tiers order finishing work too.
            (
                Tier::Priority,
                edit(best(), |j| (j.kind, j.priority) = (JobKind::Resume, 1)),
                edit(best(), |j| {
                    (j.kind, j.priority, j.first) = (JobKind::FixRound, 2, Some(1));
                }),
            ),
        ]
    }

    #[test]
    fn each_tier_outranks_every_later_one() {
        let cases = tier_cases();
        let occupied = [busy("d0", "docket"), busy("s0", "skills")];
        let mut seen = Vec::new();
        for (tier, winner, loser) in cases {
            let loser = Job {
                ticket: if loser.ticket == winner.ticket {
                    "d-5".into()
                } else {
                    loser.ticket
                },
                ..loser
            };
            for queue in [[winner.clone(), loser.clone()], [loser, winner.clone()]] {
                let g = rank(
                    &queue,
                    &occupied,
                    &settings(3, &["dotfiles"], Lending::On),
                    &BTreeSet::new(),
                    &BTreeMap::new(),
                );
                assert_eq!(g.len(), 1, "{tier:?}");
                assert_eq!(g[0].ticket, winner.ticket, "{tier:?}");
                assert_eq!(g[0].why, Why::Tier(tier), "{tier:?}");
            }
            seen.push(tier);
        }
        seen.dedup();
        assert_eq!(seen[..TIERS.len()], TIERS);
    }

    #[test]
    fn more_unparked_projects_than_the_total_go_longest_waiting_first() {
        let projects = ["a", "b", "c", "d"];
        let mut slots = settings(2, &[], Lending::On);
        slots.projects = projects
            .iter()
            .map(|name| ProjectSlots {
                name: (*name).into(),
                parked: false,
                cap: None,
            })
            .collect();
        assert_eq!(slots.shared(), 0);
        let queue: Vec<Job> = projects.iter().map(|p| new(&format!("{p}-1"), p)).collect();
        let last = BTreeMap::from([
            ("a".into(), at(30)),
            ("b".into(), at(10)),
            ("c".into(), at(20)),
        ]);
        let g = rank(&queue, &[], &slots, &BTreeSet::new(), &last);
        // d never started, so it has waited longest; then b.
        assert_eq!(
            ids(&g),
            [("d-1", Slot::Guaranteed), ("b-1", Slot::Guaranteed)]
        );
    }

    #[test]
    fn reclaiming_a_lent_slot_goes_before_finishing_work_elsewhere() {
        // Docket holds its own slot, the shared one and both lent ones; one freed.
        let occupied = [
            busy("d0", "docket"),
            busy("d1", "docket"),
            busy("d2", "docket"),
        ];
        let finishing = job("d9", "docket", JobKind::FixRound);
        let waiting = new("s1", "skills");
        let urgent = Job {
            priority: 0,
            ..new("d10", "docket")
        };
        let queue = [finishing, waiting, urgent];
        let slots = settings(4, &[], Lending::On);
        let g = run(&queue, &occupied, &slots);
        assert_eq!(ids(&g), [("s1", Slot::Guaranteed)]);
        assert_eq!(g[0].why, Why::Guarantee);
        let next = run(
            &queue,
            &[
                occupied[0].clone(),
                occupied[1].clone(),
                busy("s1", "skills"),
            ],
            &slots,
        );
        assert_eq!(ids(&next), [("d9", Slot::Lent)]);
    }

    #[test]
    fn a_project_uses_its_guaranteed_slot_for_its_begun_job() {
        let queue = [
            job("d1", "docket", JobKind::FixRound),
            Job {
                priority: 0,
                ..new("d2", "docket")
            },
        ];
        let g = run(&queue, &[], &settings(1, &[], Lending::On));
        assert_eq!(ids(&g), [("d1", Slot::Guaranteed)]);
    }

    #[test]
    fn promoting_a_whole_priority_band_keeps_its_order() {
        let occupied = [busy("d0", "docket"), busy("s0", "skills")];
        let slots = settings(7, &["dotfiles"], Lending::On);
        let control = [
            new("s1", "skills"),
            new("d1", "docket"),
            job("s2", "skills", JobKind::FixRound),
            edit(new("s3", "skills"), |j| j.unblocks = 1),
        ];
        let before = run(&control, &occupied, &slots);
        assert_eq!(
            ids(&before),
            [
                ("s2", Slot::Shared),
                ("s3", Slot::Shared),
                ("d1", Slot::Shared),
                ("s1", Slot::Shared)
            ]
        );
        let mut mixed = control.to_vec();
        mixed.push(edit(new("s4", "skills"), |j| j.priority = 0));
        let after = run(&mixed, &occupied, &slots);
        assert_eq!(after[0], before[0]);
        assert_eq!(after[1].ticket, "s4");
        assert_eq!(after[2..], before[1..]);
        let urgent = control.map(|j| edit(j, |j| j.priority = 0));
        assert_eq!(run(&urgent, &occupied, &slots), before);
    }

    #[test]
    fn paused_projects_get_no_grant() {
        let queue = [new("d1", "docket"), new("s1", "skills")];
        let paused = BTreeSet::from(["docket".to_owned()]);
        let g = rank(
            &queue,
            &[],
            &settings(8, &[], Lending::On),
            &paused,
            &BTreeMap::new(),
        );
        assert_eq!(ids(&g), [("s1", Slot::Guaranteed)]);
    }

    #[test]
    fn caps_apply_after_the_guarantee() {
        let mut slots = settings(8, &[], Lending::On);
        slots.projects[0].cap = Some(1);
        let queue = [
            new("d1", "docket"),
            new("d2", "docket"),
            new("s1", "skills"),
        ];
        let g = run(&queue, &[], &slots);
        assert_eq!(
            ids(&g),
            [("d1", Slot::Guaranteed), ("s1", Slot::Guaranteed)]
        );
        // A cap of 0 pauses the project, guarantee included (docket-q-77502238506bfe38).
        slots.projects[0].cap = Some(0);
        assert_eq!(ids(&run(&queue[..1], &[], &slots)), []);
    }

    #[test]
    fn a_job_already_holding_a_slot_is_not_granted_again() {
        let queue = [
            new("d1", "docket"),
            new("d1", "docket"),
            new("d2", "docket"),
        ];
        let g = run(
            &queue,
            &[busy("d1", "docket")],
            &settings(8, &[], Lending::On),
        );
        assert_eq!(ids(&g), [("d2", Slot::Shared)]);
        assert_eq!(g[0].why, Why::Room);
    }

    fn world() -> impl Strategy<Value = (Vec<Job>, Vec<Occupied>, SlotSettings, BTreeSet<String>)> {
        let names = ["docket", "skills", "dotfiles", "games"];
        let kinds = [
            JobKind::New,
            JobKind::DesignRound,
            JobKind::FixRound,
            JobKind::Resume,
            JobKind::StepUp,
            JobKind::AfterPick,
            JobKind::SelfBuild,
        ];
        (
            prop::collection::vec((0..4_usize, 0..7_usize, 0..3_u8, 0..3_u32, 0..5_i64), 0..10),
            prop::collection::vec(0..4_usize, 0..8),
            0..10_usize,
            prop::collection::vec((any::<bool>(), prop::option::of(0..3_usize)), 3),
            prop::collection::vec(any::<bool>(), 4),
        )
            .prop_map(move |(jobs, occupied, total, projects, paused)| {
                let jobs = jobs
                    .into_iter()
                    .enumerate()
                    .map(|(i, (p, k, priority, unblocks, go))| Job {
                        priority,
                        unblocks,
                        first: None,
                        go_at: at(go),
                        ..job(&format!("w-{i}"), names[p], kinds[k])
                    })
                    .collect();
                let occupied = occupied
                    .into_iter()
                    .enumerate()
                    .map(|(i, p)| busy(&format!("o-{i}"), names[p]))
                    .collect();
                let settings = SlotSettings {
                    total,
                    projects: projects
                        .into_iter()
                        .zip(ORDER)
                        .map(|((parked, cap), name)| ProjectSlots {
                            name: name.into(),
                            parked,
                            cap,
                        })
                        .collect(),
                    lending: Lending::On,
                };
                let paused = names
                    .iter()
                    .zip(paused)
                    .filter(|(_, p)| *p)
                    .map(|(n, _)| (*n).to_owned())
                    .collect();
                (jobs, occupied, settings, paused)
            })
    }

    proptest! {
        #[test]
        fn the_spec_rules_hold((jobs, occupied, settings, paused) in world()) {
            let grants = rank(&jobs, &occupied, &settings, &paused, &BTreeMap::new());
            let config = |project: &str| settings.projects.iter().find(|p| p.name == project);
            let eligible = |job: &Job| {
                config(&job.project).is_some_and(|p| !p.parked) && !paused.contains(&job.project)
            };
            let mut held: BTreeMap<&str, usize> = BTreeMap::new();
            for slot in &occupied {
                let n = held.entry(slot.project.as_str()).or_default();
                *n = n.saturating_add(1);
            }
            for grant in &grants {
                let n = held.entry(grant.project.as_str()).or_default();
                *n = n.saturating_add(1);
            }
            let capped = |job: &Job| {
                config(&job.project)
                    .and_then(|p| p.cap)
                    .is_some_and(|cap| held.get(job.project.as_str()).copied().unwrap_or(0) >= cap)
            };
            let granted: BTreeSet<&str> = grants.iter().map(|g| g.ticket.as_str()).collect();
            let left: Vec<&Job> = jobs
                .iter()
                .filter(|j| eligible(j) && !granted.contains(j.ticket.as_str()))
                .collect();

            // Never over the total.
            prop_assert!(grants.len() <= settings.total.saturating_sub(occupied.len()));
            // No free slot while an eligible job waits.
            if occupied.len().saturating_add(grants.len()) < settings.total {
                prop_assert!(left.iter().all(|j| capped(j)));
            }
            // Paused and parked projects get nothing; held tickets are never granted again.
            let allowed = grants.iter().all(|g| {
                jobs.iter().any(|j| j.ticket == g.ticket && eligible(j))
                    && !occupied.iter().any(|o| o.ticket == g.ticket)
            });
            prop_assert!(allowed);
            // The guarantee pass comes first, and serves every hungry project
            // before any shared grant.
            let first_shared = grants.iter().position(|g| g.slot != Slot::Guaranteed);
            if let Some(first) = first_shared {
                prop_assert!(grants[first..].iter().all(|g| g.slot != Slot::Guaranteed));
                let hungry: BTreeSet<&str> = jobs
                    .iter()
                    .filter(|j| eligible(j) && !occupied.iter().any(|o| o.project == j.project))
                    // A cap of 0 pauses the project, guarantee included.
                    .filter(|j| config(&j.project).and_then(|p| p.cap) != Some(0))
                    .map(|j| j.project.as_str())
                    .collect();
                let served: BTreeSet<&str> = grants[..first].iter().map(|g| g.project.as_str()).collect();
                prop_assert_eq!(hungry, served);
            }
            // Outside the guarantee pass, no new start while finishing work waits.
            if grants.iter().any(|g| g.slot != Slot::Guaranteed && !g.kind.finishing()) {
                prop_assert!(!left.iter().any(|j| j.kind.finishing() && !capped(j)));
            }
            // Pure: input order and repetition do not change the result.
            let mut reversed = jobs.clone();
            reversed.reverse();
            prop_assert_eq!(rank(&reversed, &occupied, &settings, &paused, &BTreeMap::new()), grants);
        }
    }
}
