//! The wait history (append-only JSON lines) and ranking on read
//! (docs/specs/build-slots.md, decisions 21 and 24, and the pack's flow
//! "A new start: Go to running to freed").
#[cfg(test)]
mod tests {
    use docket_core::slots::{
        Job, JobKind, Lending, Occupied, ProjectSlots, Size, Slot, SlotSettings, Tier, Why,
        history::{Event, History, WaitLine},
        notice,
        reading::{Reading, Seen, read},
    };
    use jiff::{Timestamp, tz::TimeZone};
    use std::{
        collections::BTreeSet,
        fs,
        io::Write,
        sync::{Arc, Barrier},
        thread,
        time::Duration,
    };

    fn at(text: &str) -> Timestamp {
        text.parse().expect("instant")
    }

    #[test]
    fn a_line_has_the_pack_shape() {
        let mut line = WaitLine::new(
            at("2026-12-19T14:22:05Z"),
            Event::Granted,
            "docket",
            "docket-abc",
            JobKind::FixRound,
        );
        line.slot = Some(Slot::Guaranteed);
        line.place = Some(1);
        line.why = Some(Why::Tier(Tier::Finishing));
        line.go_at = Some(at("2026-12-19T09:00:00Z"));
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"at":"2026-12-19T14:22:05Z","event":"granted","project":"docket","ticket":"docket-abc","job":"fix_round","slot":"guaranteed","place":1,"why":"finishing","go_at":"2026-12-19T09:00:00Z"}"#
        );
        let started = WaitLine {
            ungranted: true,
            ..WaitLine::new(
                at("2026-12-19T14:30:00Z"),
                Event::Started,
                "skills",
                "skills-1",
                JobKind::SelfBuild,
            )
        };
        assert_eq!(
            serde_json::to_string(&started).unwrap(),
            r#"{"at":"2026-12-19T14:30:00Z","event":"started","project":"skills","ticket":"skills-1","job":"self","ungranted":true}"#
        );
        let guarantee: WaitLine = serde_json::from_str(
            r#"{"at":"2026-12-19T14:22:05Z","event":"granted","project":"d","ticket":"d-1","job":"new","why":"guarantee"}"#,
        )
        .unwrap();
        assert_eq!(guarantee.why, Some(Why::Guarantee));
    }

    fn line(ticket: &str, event: Event) -> WaitLine {
        WaitLine::new(
            at("2026-12-19T10:00:00Z"),
            event,
            "docket",
            ticket,
            JobKind::New,
        )
    }

    #[test]
    fn appends_never_rewrite_and_a_cut_short_last_line_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path());
        assert!(history.read().unwrap().is_empty(), "no file is no history");
        history
            .append(&[line("docket-1", Event::Startable)])
            .unwrap();
        let before = fs::read(history.path()).unwrap();
        fs::OpenOptions::new()
            .append(true)
            .open(history.path())
            .unwrap()
            .write_all(br#"{"at":"2026-12-19T10:00:00Z","event":"wai"#)
            .unwrap();
        assert_eq!(
            history.read().unwrap(),
            [line("docket-1", Event::Startable)],
            "the cut-short line is skipped, not fatal"
        );
        history.append(&[line("docket-1", Event::Waiting)]).unwrap();
        let after = fs::read(history.path()).unwrap();
        assert!(after.starts_with(&before), "earlier bytes are untouched");
        assert_eq!(
            history.read().unwrap(),
            [
                line("docket-1", Event::Startable),
                line("docket-1", Event::Waiting)
            ],
            "the next append starts its own line"
        );
    }

    #[test]
    fn the_machine_lock_admits_one_reader_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path());
        let held = history.lock(Duration::ZERO).unwrap();
        let busy = history.lock(Duration::from_millis(20)).unwrap_err();
        assert!(busy.to_string().contains("slot lock"), "{busy}");
        drop(held);
        history.lock(Duration::ZERO).unwrap();
    }

    const ORDER: [&str; 3] = ["docket", "skills", "dotfiles"];

    fn settings(total: usize, parked: &[&str]) -> SlotSettings {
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
            lending: Lending::On,
        }
    }

    fn job(ticket: &str) -> Job {
        Job {
            ticket: ticket.into(),
            project: ticket.split_once('-').unwrap().0.into(),
            kind: JobKind::New,
            priority: 2,
            size: Size::Medium,
            go_at: at("2026-12-19T09:00:00Z"),
            unblocks: 0,
        }
    }

    /// What a reader sees, as owned data.
    #[derive(Clone, Default)]
    struct World {
        working: Vec<&'static str>,
        startable: Vec<&'static str>,
        staying: Vec<&'static str>,
        done: Vec<&'static str>,
        /// The project whose coordinator reads; none for the window.
        coordinator: Option<&'static str>,
    }

    fn read_at(now: &str, history: &[WaitLine], slots: &SlotSettings, world: &World) -> Reading {
        let working: BTreeSet<String> = world.working.iter().map(|id| (*id).into()).collect();
        let running: Vec<Occupied> = world
            .working
            .iter()
            .map(|id| Occupied {
                ticket: (*id).into(),
                project: id.split_once('-').unwrap().0.into(),
            })
            .collect();
        let startable: Vec<Job> = world.startable.iter().map(|id| job(id)).collect();
        let staying: Vec<Job> = world.staying.iter().map(|id| job(id)).collect();
        let done: BTreeSet<String> = world.done.iter().map(|id| (*id).into()).collect();
        read(
            history,
            &Seen {
                now: at(now),
                settings: slots,
                working: &working,
                running: &running,
                startable: &startable,
                staying: &staying,
                done: &done,
                coordinator: world.coordinator,
            },
        )
    }

    fn events(lines: &[WaitLine]) -> Vec<(&str, Event)> {
        lines
            .iter()
            .map(|line| (line.ticket.as_str(), line.event))
            .collect()
    }

    /// Pack flow "A new start: Go to running to freed": every event of this
    /// ticket's scope writes its line, each read appending only what changed.
    #[test]
    fn a_new_start_logs_startable_waiting_granted_started_and_freed() {
        let slots = settings(4, &[]);
        let mut history = Vec::new();
        let go = World {
            startable: vec!["docket-abc"],
            ..World::default()
        };
        let first = read_at("2026-12-19T10:00:00Z", &history, &slots, &go);
        assert_eq!(
            events(&first.lines),
            [
                ("docket-abc", Event::Startable),
                ("docket-abc", Event::Waiting),
                ("docket-abc", Event::Granted),
            ]
        );
        let granted = &first.lines[2];
        assert_eq!(
            (granted.slot, granted.place, granted.why, granted.go_at),
            (
                Some(Slot::Guaranteed),
                Some(1),
                Some(Why::Guarantee),
                Some(at("2026-12-19T09:00:00Z"))
            )
        );
        assert_eq!(first.lines[1].place, Some(1));
        assert_eq!(first.granted.len(), 1);
        assert_eq!(first.granted[0].expires, at("2026-12-19T10:10:00Z"));
        history.extend(first.lines);

        let again = read_at("2026-12-19T10:01:00Z", &history, &slots, &go);
        assert!(again.lines.is_empty(), "{:?}", again.lines);
        assert_eq!(again.granted[0].at, at("2026-12-19T10:00:00Z"));

        // The launcher opens the terminal: idle at first, then working.
        let starting = World {
            staying: vec!["docket-abc"],
            ..World::default()
        };
        let idle = read_at("2026-12-19T10:02:00Z", &history, &slots, &starting);
        assert!(idle.lines.is_empty(), "a starting terminal keeps its grant");
        let working = World {
            working: vec!["docket-abc"],
            ..World::default()
        };
        let started = read_at("2026-12-19T10:03:00Z", &history, &slots, &working);
        assert_eq!(events(&started.lines), [("docket-abc", Event::Started)]);
        assert!(!started.lines[0].ungranted);
        assert_eq!(started.granted, Vec::new());
        history.extend(started.lines);

        let ended = read_at("2026-12-19T11:00:00Z", &history, &slots, &World::default());
        assert_eq!(events(&ended.lines), [("docket-abc", Event::Freed)]);
        history.extend(ended.lines);
        let quiet = read_at("2026-12-19T11:01:00Z", &history, &slots, &World::default());
        assert!(quiet.lines.is_empty(), "{:?}", quiet.lines);
    }

    #[test]
    fn a_wait_or_grant_that_can_no_longer_wait_logs_left() {
        let slots = settings(3, &[]);
        let world = World {
            startable: vec!["docket-1", "docket-2", "docket-3", "docket-4"],
            ..World::default()
        };
        let history = read_at("2026-12-19T10:00:00Z", &[], &slots, &world).lines;
        let granted: Vec<&str> = history
            .iter()
            .filter(|line| line.event == Event::Granted)
            .map(|line| line.ticket.as_str())
            .collect();
        assert_eq!(granted, ["docket-1", "docket-2", "docket-3"]);
        let held = World {
            startable: vec!["docket-1", "docket-3"],
            ..World::default()
        };
        let next = read_at("2026-12-19T10:01:00Z", &history, &slots, &held);
        assert_eq!(
            events(&next.lines),
            [("docket-2", Event::Left), ("docket-4", Event::Left),],
            "a grant and a wait both leave; the freed slot has no one to take it"
        );
    }

    #[test]
    fn a_start_with_no_grant_counts_and_is_logged_ungranted() {
        let slots = settings(1, &[]);
        let world = World {
            working: vec!["skills-9"],
            startable: vec!["docket-1"],
            ..World::default()
        };
        let reading = read_at("2026-12-19T10:00:00Z", &[], &slots, &world);
        assert_eq!(
            events(&reading.lines),
            [
                ("docket-1", Event::Startable),
                ("docket-1", Event::Waiting),
                ("skills-9", Event::Started),
            ],
            "the one slot is running, so nothing is granted"
        );
        assert!(reading.lines[2].ungranted);
        assert_eq!(reading.waiting[0].place, 1);
    }

    /// Parking ends waits and releases grants; running builds still count.
    #[test]
    fn parking_releases_a_grant_and_its_running_builds_still_count() {
        let open = settings(4, &[]);
        let world = World {
            working: vec!["docket-run"],
            startable: vec!["docket-1", "docket-2", "skills-1", "skills-2"],
            ..World::default()
        };
        let mut history = read_at("2026-12-19T10:00:00Z", &[], &open, &world).lines;
        let granted: Vec<&str> = history
            .iter()
            .filter(|line| line.event == Event::Granted)
            .map(|line| line.ticket.as_str())
            .collect();
        assert_eq!(granted, ["skills-1", "docket-1", "docket-2"]);
        // Parked: docket's tickets are no longer startable (the reader drops them).
        let parked = settings(4, &["docket"]);
        let after = World {
            working: vec!["docket-run"],
            startable: vec!["skills-1", "skills-2"],
            ..World::default()
        };
        let reading = read_at("2026-12-19T10:05:00Z", &history, &parked, &after);
        assert_eq!(
            events(&reading.lines),
            [
                ("docket-1", Event::Left),
                ("docket-2", Event::Left),
                ("skills-2", Event::Granted),
            ],
            "docket-run still holds a slot: 4 total, 1 running, skills-1 granted, one free"
        );
        history.extend(reading.lines);
        assert_eq!(
            reading
                .granted
                .iter()
                .map(|grant| grant.ticket.as_str())
                .collect::<Vec<_>>(),
            ["skills-1", "skills-2"]
        );
    }

    #[test]
    fn waiting_jobs_report_their_place_and_who_is_ahead() {
        let slots = settings(1, &[]);
        let world = World {
            working: vec!["dotfiles-run"],
            startable: vec!["docket-1", "skills-1", "docket-2"],
            ..World::default()
        };
        let reading = read_at("2026-12-19T10:00:00Z", &[], &slots, &world);
        let line: Vec<(&str, usize, Vec<&str>)> = reading
            .waiting
            .iter()
            .map(|queued| {
                (
                    queued.ticket.as_str(),
                    queued.place,
                    queued
                        .ahead
                        .iter()
                        .map(|ahead| ahead.ticket.as_str())
                        .collect(),
                )
            })
            .collect();
        assert_eq!(
            line,
            [
                ("docket-1", 1, vec![]),
                ("skills-1", 2, vec!["docket-1"]),
                ("docket-2", 3, vec!["docket-1", "skills-1"]),
            ],
            "the guarantee pass serves each idle project before the tiers"
        );
    }

    #[test]
    fn a_done_or_terminal_less_stopped_build_waits_again_as_a_new_job() {
        let slots = settings(2, &[]);
        let history = vec![
            line("docket-1", Event::Granted),
            line("docket-1", Event::Started),
            line("docket-1", Event::Freed),
        ];
        let stopped = World {
            startable: vec!["docket-1"],
            ..World::default()
        };
        assert_eq!(
            events(&read_at("2026-12-19T11:00:00Z", &history, &slots, &stopped).lines),
            [
                ("docket-1", Event::Startable),
                ("docket-1", Event::Waiting),
                ("docket-1", Event::Granted),
            ],
            "interim until nwi.13: with no build terminal left it rejoins as a new start"
        );
        let running = &history[..2];
        assert_eq!(
            events(&read_at("2026-12-19T11:00:00Z", running, &slots, &stopped).lines),
            [
                ("docket-1", Event::Freed),
                ("docket-1", Event::Startable),
                ("docket-1", Event::Waiting),
                ("docket-1", Event::Granted),
            ],
            "a build whose terminal is gone is freed and rejoins in one read"
        );
        let idle_terminal = World {
            staying: vec!["docket-1"],
            ..World::default()
        };
        assert!(
            read_at("2026-12-19T11:00:00Z", &history, &slots, &idle_terminal)
                .lines
                .is_empty(),
            "a stopped build with an idle terminal waits for its coordinator's ask"
        );
        let closed_then_reopened = World {
            startable: vec!["docket-1"],
            done: vec!["docket-1"],
            ..World::default()
        };
        assert_eq!(
            events(
                &read_at(
                    "2026-12-19T11:00:00Z",
                    &history,
                    &slots,
                    &closed_then_reopened
                )
                .lines
            ),
            [
                ("docket-1", Event::Startable),
                ("docket-1", Event::Waiting),
                ("docket-1", Event::Granted),
            ]
        );
    }

    /// Two readers at once with one free slot record exactly one grant: each
    /// holds the machine lock across read, rank and append.
    #[test]
    fn two_readers_with_one_free_slot_record_one_grant() {
        let dir = tempfile::tempdir().unwrap();
        let start = Arc::new(Barrier::new(2));
        let readers: Vec<_> = (0..2)
            .map(|_| {
                let history = History::new(dir.path());
                let start = Arc::clone(&start);
                thread::spawn(move || {
                    start.wait();
                    let _held = history.lock(Duration::from_secs(10)).unwrap();
                    let lines = history.read().unwrap();
                    thread::sleep(Duration::from_millis(50));
                    let world = World {
                        working: vec!["skills-run", "dotfiles-run"],
                        startable: vec!["docket-1", "docket-2"],
                        ..World::default()
                    };
                    let reading =
                        read_at("2026-12-19T10:00:00Z", &lines, &settings(3, &[]), &world);
                    history.append(&reading.lines).unwrap();
                })
            })
            .collect();
        for reader in readers {
            reader.join().unwrap();
        }
        let grants = History::new(dir.path())
            .read()
            .unwrap()
            .into_iter()
            .filter(|line| line.event == Event::Granted)
            .count();
        assert_eq!(grants, 1);
    }

    /// One grant, read by two readers, is owed one notice; a lapse and re-grant
    /// is a new grant with a new time, owed its own notice.
    #[test]
    fn each_grant_is_owed_one_notice_and_a_regrant_after_a_lapse_another() {
        let slots = settings(4, &[]);
        let go = World {
            startable: vec!["docket-abc"],
            ..World::default()
        };
        let mut history = Vec::new();
        let first = read_at("2026-12-19T10:00:00Z", &history, &slots, &go);
        {
            let owed = notice::owed(&first.lines);
            assert_eq!(owed.len(), 1, "{:?}", first.lines);
            assert_eq!(
                notice::start_by(owed[0], &TimeZone::UTC).as_deref(),
                Some("10:10")
            );
        }
        history.extend(first.lines);

        // The window's read and a CLI read of the same grant: nothing new is written.
        let again = read_at("2026-12-19T10:01:00Z", &history, &slots, &go);
        assert!(notice::owed(&again.lines).is_empty(), "{:?}", again.lines);

        // Unused, the grant lapses and pauses the project until its coordinator
        // reads its grants; that read lifts the pause and grants the job again at 10:12.
        history.push(WaitLine::new(
            at("2026-12-19T10:10:00Z"),
            Event::Lapsed,
            "docket",
            "docket-abc",
            JobKind::New,
        ));
        let blocked = read_at("2026-12-19T10:11:00Z", &history, &slots, &go);
        assert!(
            notice::owed(&blocked.lines).is_empty(),
            "a paused project gets no grant: {:?}",
            blocked.lines
        );
        let reader = World {
            coordinator: Some("docket"),
            ..go
        };
        let regrant = read_at("2026-12-19T10:12:00Z", &history, &slots, &reader);
        let owed = notice::owed(&regrant.lines);
        assert_eq!(owed.len(), 1, "{:?}", regrant.lines);
        assert_eq!(
            notice::start_by(owed[0], &TimeZone::UTC).as_deref(),
            Some("10:22")
        );
    }

    #[test]
    fn a_seen_line_names_the_project_and_the_lapse_that_paused_it() {
        let seen = WaitLine::new(
            at("2026-12-19T14:40:00Z"),
            Event::Seen,
            "docket",
            "docket-abc",
            JobKind::New,
        );
        assert_eq!(
            serde_json::to_string(&seen).unwrap(),
            r#"{"at":"2026-12-19T14:40:00Z","event":"seen","project":"docket","ticket":"docket-abc","job":"new"}"#
        );
    }

    /// Pack flow "An unused grant lapses": granted at 14:22, no start; the read
    /// at 14:32 logs lapsed and grants the slot to the next job. The paused
    /// project gets nothing until its coordinator reads its grants.
    #[test]
    fn an_unused_grant_lapses_and_pauses_its_project_until_its_coordinator_reads() {
        let slots = settings(1, &[]);
        let both = World {
            startable: vec!["docket-abc", "skills-2"],
            ..World::default()
        };
        let mut history = read_at("2026-12-19T14:22:00Z", &[], &slots, &both).lines;
        assert_eq!(
            events(&history),
            [
                ("docket-abc", Event::Startable),
                ("docket-abc", Event::Waiting),
                ("skills-2", Event::Startable),
                ("skills-2", Event::Waiting),
                ("docket-abc", Event::Granted),
            ]
        );

        let early = read_at("2026-12-19T14:31:59Z", &history, &slots, &both);
        assert!(early.lines.is_empty(), "{:?}", early.lines);
        assert_eq!(early.granted[0].expires, at("2026-12-19T14:32:00Z"));

        // Docket's own coordinator reads at 14:32: the lapse is logged first, so
        // this read does not lift the pause it causes.
        let docket_reads = World {
            coordinator: Some("docket"),
            ..both
        };
        let lapsed = read_at("2026-12-19T14:32:00Z", &history, &slots, &docket_reads);
        assert_eq!(
            events(&lapsed.lines),
            [("docket-abc", Event::Lapsed), ("skills-2", Event::Granted)]
        );
        let line = &lapsed.lines[0];
        assert_eq!(
            (line.at, line.project.as_str(), line.go_at),
            (
                at("2026-12-19T14:32:00Z"),
                "docket",
                Some(at("2026-12-19T09:00:00Z"))
            )
        );
        assert_eq!(lapsed.granted[0].ticket, "skills-2");
        assert_eq!(lapsed.waiting[0].ticket, "docket-abc", "back to waiting");
        history.extend(lapsed.lines);

        // skills-2 runs, then stops: the slot is free, but docket is paused.
        let running = World {
            working: vec!["skills-2"],
            startable: vec!["docket-abc"],
            ..World::default()
        };
        history.extend(read_at("2026-12-19T14:35:00Z", &history, &slots, &running).lines);
        let stopped = World {
            startable: vec!["docket-abc"],
            staying: vec!["skills-2"],
            ..World::default()
        };
        let freed = read_at("2026-12-19T15:00:00Z", &history, &slots, &stopped);
        assert_eq!(events(&freed.lines), [("skills-2", Event::Freed)]);
        assert!(freed.granted.is_empty(), "paused: no grant");
        history.extend(freed.lines);

        for reader in [None, Some("skills")] {
            let other = World {
                coordinator: reader,
                ..stopped.clone()
            };
            let reading = read_at("2026-12-19T15:01:00Z", &history, &slots, &other);
            assert!(reading.lines.is_empty(), "{reader:?}: {:?}", reading.lines);
            assert!(reading.granted.is_empty(), "{reader:?} does not lift it");
        }

        let docket_reads = World {
            coordinator: Some("docket"),
            ..stopped
        };
        let seen = read_at("2026-12-19T15:02:00Z", &history, &slots, &docket_reads);
        assert_eq!(
            events(&seen.lines),
            [("docket-abc", Event::Seen), ("docket-abc", Event::Granted)]
        );
        assert_eq!(seen.lines[0].project, "docket");
        history.extend(seen.lines);
        let again = read_at("2026-12-19T15:03:00Z", &history, &slots, &docket_reads);
        assert!(
            again.lines.is_empty(),
            "seen once per pause: {:?}",
            again.lines
        );
    }

    /// Other projects rank as usual while one is paused, guarantee included.
    #[test]
    fn a_paused_project_gets_neither_its_guarantee_nor_a_shared_slot() {
        let slots = settings(3, &[]);
        let history = vec![WaitLine::new(
            at("2026-12-19T14:00:00Z"),
            Event::Lapsed,
            "docket",
            "docket-1",
            JobKind::New,
        )];
        let world = World {
            startable: vec!["docket-1", "docket-2", "skills-1"],
            ..World::default()
        };
        let reading = read_at("2026-12-19T14:10:00Z", &history, &slots, &world);
        assert_eq!(
            reading
                .granted
                .iter()
                .map(|grant| grant.ticket.as_str())
                .collect::<Vec<_>>(),
            ["skills-1"]
        );
        assert_eq!(reading.waiting.len(), 2);
    }

    /// A grant whose ticket can no longer wait leaves without pausing.
    #[test]
    fn a_grant_that_left_before_its_read_does_not_pause() {
        let slots = settings(2, &[]);
        let go = World {
            startable: vec!["docket-1"],
            ..World::default()
        };
        let history = read_at("2026-12-19T14:00:00Z", &[], &slots, &go).lines;
        let held = World {
            startable: vec!["docket-2"],
            ..World::default()
        };
        let reading = read_at("2026-12-19T14:20:00Z", &history, &slots, &held);
        assert_eq!(
            events(&reading.lines),
            [
                ("docket-1", Event::Left),
                ("docket-2", Event::Startable),
                ("docket-2", Event::Waiting),
                ("docket-2", Event::Granted),
            ]
        );
    }
}
