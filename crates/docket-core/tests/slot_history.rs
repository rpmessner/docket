//! The wait history (append-only JSON lines) and ranking on read
//! (docs/specs/build-slots.md, decisions 21 and 24, and the pack's flow
//! "A new start: Go to running to freed").
#[cfg(test)]
mod tests {
    use docket_core::slots::{
        Job, JobKind, Lending, Occupied, ProjectSlots, Size, Slot, SlotSettings, Tier, Why,
        history::{Cursor, Event, History, WaitLine},
        lifecycle, notice,
        reading::{Action, Reading, Refusal, Seen, Standing, UNGRANTED, act_on, read, standings},
    };
    use jiff::{Timestamp, tz::TimeZone};
    use std::{
        collections::{BTreeMap, BTreeSet},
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
    fn cursor_replaces_a_provisional_tail_when_more_bytes_arrive() {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path());
        let mut cursor = Cursor::default();
        assert_eq!(cursor.read(&history).unwrap(), []);
        let first = line("docket-1", Event::Startable);
        let second = line("docket-2", Event::Waiting);
        history.append(std::slice::from_ref(&first)).unwrap();
        let json = serde_json::to_string(&second).unwrap();
        let (start, tail) = json.split_at(32);
        let mut writer = fs::OpenOptions::new()
            .append(true)
            .open(history.path())
            .unwrap();
        writer.write_all(start.as_bytes()).unwrap();
        assert_eq!(cursor.read(&history).unwrap(), std::slice::from_ref(&first));
        writer.write_all(tail.as_bytes()).unwrap();
        assert_eq!(
            cursor.read(&history).unwrap(),
            [first.clone(), second.clone()]
        );
        let third = line("docket-2", Event::Granted);
        history.append(std::slice::from_ref(&third)).unwrap();
        assert_eq!(cursor.read(&history).unwrap(), [first, second, third]);
    }

    #[test]
    fn cursor_does_not_retain_lines_from_a_replaced_or_truncated_history() {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path());
        let mut cursor = Cursor::default();
        let old = line("docket-1", Event::Granted);
        history.append(std::slice::from_ref(&old)).unwrap();
        assert_eq!(cursor.read(&history).unwrap(), [old]);
        let replacement = line("docket-replaced", Event::Seen);
        let staged = tempfile::tempdir_in(dir.path()).unwrap();
        let incoming = History::new(staged.path());
        incoming.append(std::slice::from_ref(&replacement)).unwrap();
        fs::rename(incoming.path(), history.path()).unwrap();
        assert_eq!(cursor.read(&history).unwrap(), [replacement]);
        fs::File::create(history.path()).unwrap();
        assert_eq!(cursor.read(&history).unwrap(), []);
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
        live_builds: Vec<&'static str>,
        startable: Vec<&'static str>,
        /// Design rounds that may join.
        design: Vec<&'static str>,
        staying: Vec<&'static str>,
        review: Vec<&'static str>,
        done: Vec<&'static str>,
        built: Vec<&'static str>,
        /// The project whose coordinator reads; none for the window.
        coordinator: Option<&'static str>,
    }

    fn read_at(now: &str, history: &[WaitLine], slots: &SlotSettings, world: &World) -> Reading {
        act_at(now, history, slots, world, None).unwrap()
    }

    fn act_at(
        now: &str,
        history: &[WaitLine],
        slots: &SlotSettings,
        world: &World,
        action: Option<Action<'_>>,
    ) -> Result<Reading, Refusal> {
        let ids =
            |list: &[&str]| -> BTreeSet<String> { list.iter().map(|id| (*id).into()).collect() };
        let working = ids(&world.working);
        let live_builds = ids(&world.live_builds)
            .into_iter()
            .chain(working.iter().cloned())
            .map(|id| (id, None))
            .collect();
        let running: Vec<Occupied> = world
            .working
            .iter()
            .map(|id| Occupied {
                ticket: (*id).into(),
                project: id.split_once('-').unwrap().0.into(),
            })
            .collect();
        let startable: Vec<Job> = world
            .startable
            .iter()
            .map(|id| job(id))
            .chain(world.design.iter().map(|id| Job {
                kind: JobKind::DesignRound,
                ..job(id)
            }))
            .collect();
        let staying: Vec<Job> = world.staying.iter().map(|id| job(id)).collect();
        let review: Vec<Job> = world.review.iter().map(|id| job(id)).collect();
        let done = ids(&world.done);
        let built = ids(&world.built);
        let seen = Seen {
            now: at(now),
            settings: slots,
            working: &working,
            live_builds: &live_builds,
            running: &running,
            startable: &startable,
            specified: &BTreeSet::new(),
            staying: &staying,
            review: &review,
            done: &done,
            reports: &BTreeMap::new(),
            built: &built,
            coordinator: world.coordinator,
        };
        match action {
            None => Ok(read(history, &seen)),
            Some(action) => act_on(history, &seen, action),
        }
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
    fn a_stopped_design_round_uses_its_grant_on_the_expiry_read() {
        let slots = settings(1, &[]);
        let mut history = read_at(
            "2026-12-19T10:00:00Z",
            &[],
            &slots,
            &World {
                design: vec!["docket-design"],
                ..World::default()
            },
        )
        .lines;
        let stopped = World {
            live_builds: vec!["docket-design"],
            staying: vec!["docket-design"],
            ..World::default()
        };
        let seen = read_at("2026-12-19T10:10:00Z", &history, &slots, &stopped);
        assert_eq!(
            events(&seen.lines),
            [
                ("docket-design", Event::Started),
                ("docket-design", Event::Freed),
            ]
        );
        assert_eq!(seen.granted, Vec::new());
        history.extend(seen.lines);
        let next = read_at("2026-12-19T10:11:00Z", &history, &slots, &stopped);
        assert!(next.lines.is_empty(), "{:?}", next.lines);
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

    /// The finishing ask replaced nwi.11's interim rule: a stopped build waits
    /// for its coordinator's ask, terminal or not. Only a done build's ticket
    /// waits again by itself, as a new job.
    #[test]
    fn a_stopped_build_waits_for_its_coordinators_ask() {
        let slots = settings(2, &[]);
        let history = vec![
            line("docket-1", Event::Granted),
            line("docket-1", Event::Started),
            line("docket-1", Event::Freed),
        ];
        let no_terminal = World {
            startable: vec!["docket-1"],
            ..World::default()
        };
        assert!(
            read_at("2026-12-19T11:00:00Z", &history, &slots, &no_terminal)
                .lines
                .is_empty(),
            "a stopped build with no terminal left does not rejoin as a new start"
        );
        let running = &history[..2];
        assert_eq!(
            events(&read_at("2026-12-19T11:00:00Z", running, &slots, &no_terminal).lines),
            [("docket-1", Event::Freed)],
            "a build whose terminal is gone is freed and waits for the ask"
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

    fn ask(ticket: &str, job: JobKind) -> Action<'_> {
        Action::Ask { ticket, job }
    }

    #[test]
    fn a_finishing_ask_on_a_ticket_with_no_build_is_refused() {
        let slots = settings(4, &[]);
        let world = World {
            startable: vec!["docket-abc"],
            ..World::default()
        };
        let refused = act_at(
            "2026-12-19T10:00:00Z",
            &[],
            &slots,
            &world,
            Some(ask("docket-abc", JobKind::FixRound)),
        )
        .unwrap_err();
        assert_eq!(refused, Refusal::NoBuild);
        assert_eq!(
            refused.message("docket-abc"),
            "No build exists for docket-abc; it starts as new work when granted."
        );
        assert_eq!(
            act_at(
                "2026-12-19T10:00:00Z",
                &[],
                &slots,
                &world,
                Some(ask("docket-abc", JobKind::New))
            )
            .unwrap_err(),
            Refusal::NotFinishing
        );
    }

    /// Spec acceptance "Guarantee and order": a dotfiles fix round goes before
    /// a docket new start, and the round sent into the live terminal counts.
    #[test]
    fn an_asked_fix_round_goes_first_and_counts_when_sent_into_its_live_terminal() {
        // Total 4: every project's guaranteed slot is busy, one shared slot is free.
        let slots = settings(4, &[]);
        let stopped = vec![
            WaitLine::new(
                at("2026-12-19T09:00:00Z"),
                Event::Started,
                "dotfiles",
                "dotfiles-fix",
                JobKind::New,
            ),
            WaitLine::new(
                at("2026-12-19T09:30:00Z"),
                Event::Freed,
                "dotfiles",
                "dotfiles-fix",
                JobKind::New,
            ),
        ];
        let world = World {
            working: vec!["docket-run", "skills-run", "dotfiles-run"],
            startable: vec!["docket-new"],
            staying: vec!["dotfiles-fix"],
            ..World::default()
        };
        let mut history = stopped;
        let asked = act_at(
            "2026-12-19T10:00:00Z",
            &history,
            &slots,
            &world,
            Some(ask("dotfiles-fix", JobKind::FixRound)),
        )
        .unwrap();
        // The running builds' first read logs them started (the history starts at install).
        let shown: Vec<(&str, Event, JobKind)> = asked
            .lines
            .iter()
            .filter(|line| line.event != Event::Started)
            .map(|line| (line.ticket.as_str(), line.event, line.job))
            .collect();
        assert_eq!(
            shown,
            [
                ("docket-new", Event::Startable, JobKind::New),
                ("docket-new", Event::Waiting, JobKind::New),
                ("dotfiles-fix", Event::Startable, JobKind::FixRound),
                ("dotfiles-fix", Event::Waiting, JobKind::FixRound),
                ("dotfiles-fix", Event::Granted, JobKind::FixRound),
            ],
            "the finishing tier puts it ahead of docket-new"
        );
        assert_eq!(
            asked.lines.last().unwrap().why,
            Some(Why::Tier(Tier::Finishing))
        );
        assert_eq!(asked.waiting[0].ticket, "docket-new");
        history.extend(asked.lines);
        let again = act_at(
            "2026-12-19T10:01:00Z",
            &history,
            &slots,
            &world,
            Some(ask("dotfiles-fix", JobKind::FixRound)),
        );
        assert_eq!(
            again.unwrap_err(),
            Refusal::Queued(lifecycle::State::Granted)
        );

        // The coordinator sends the round into the idle terminal: it starts on its grant.
        let sent = World {
            working: vec!["docket-run", "skills-run", "dotfiles-run", "dotfiles-fix"],
            startable: vec!["docket-new"],
            ..World::default()
        };
        let started = read_at("2026-12-19T10:02:00Z", &history, &slots, &sent);
        assert_eq!(events(&started.lines), [("dotfiles-fix", Event::Started)]);
        assert!(!started.lines[0].ungranted);
        assert_eq!(started.lines[0].job, JobKind::FixRound);
        assert!(
            started
                .ungranted
                .iter()
                .all(|run| run.ticket != "dotfiles-fix"),
            "the round started on its grant; only builds older than the history are ungranted"
        );
    }

    #[test]
    fn a_build_seen_outside_the_history_or_in_review_may_be_asked_for() {
        let slots = settings(4, &[]);
        let in_review = World {
            review: vec!["docket-pr"],
            done: vec!["docket-pr"],
            built: vec!["docket-pr"],
            ..World::default()
        };
        let asked = act_at(
            "2026-12-19T10:00:00Z",
            &[],
            &slots,
            &in_review,
            Some(ask("docket-pr", JobKind::FixRound)),
        )
        .unwrap();
        assert_eq!(asked.granted[0].ticket, "docket-pr");
        assert_eq!(asked.granted[0].job, JobKind::FixRound);
        let mut history = asked.lines;
        let later = read_at("2026-12-19T10:01:00Z", &history, &slots, &in_review);
        assert!(
            later.lines.is_empty(),
            "a fix round keeps its grant while the pull request is open"
        );
        history.extend(later.lines);
        let held = World {
            built: vec!["docket-pr"],
            ..World::default()
        };
        assert_eq!(
            act_at(
                "2026-12-19T10:00:00Z",
                &[],
                &slots,
                &held,
                Some(ask("docket-pr", JobKind::Resume))
            )
            .unwrap_err(),
            Refusal::NotOpen,
            "a held or Go-less ticket can't wait"
        );
    }

    #[test]
    fn a_design_round_joins_by_itself_and_counts() {
        let slots = settings(4, &[]);
        let world = World {
            design: vec!["docket-pic"],
            ..World::default()
        };
        let first = read_at("2026-12-19T10:00:00Z", &[], &slots, &world);
        let jobs: Vec<(Event, JobKind)> = first.lines.iter().map(|l| (l.event, l.job)).collect();
        assert_eq!(
            jobs,
            [
                (Event::Startable, JobKind::DesignRound),
                (Event::Waiting, JobKind::DesignRound),
                (Event::Granted, JobKind::DesignRound),
            ]
        );
        let mut history = first.lines;
        let working = World {
            working: vec!["docket-pic"],
            ..World::default()
        };
        let started = read_at("2026-12-19T10:01:00Z", &history, &slots, &working);
        assert_eq!(
            started
                .lines
                .iter()
                .map(|l| (l.event, l.job, l.ungranted))
                .collect::<Vec<_>>(),
            [(Event::Started, JobKind::DesignRound, false)]
        );
        history.extend(started.lines);
        // The round reports; the owner's pick is pending, so the round is done.
        let pending = World {
            done: vec!["docket-pic"],
            ..World::default()
        };
        let freed = read_at("2026-12-19T11:00:00Z", &history, &slots, &pending);
        assert_eq!(events(&freed.lines), [("docket-pic", Event::Freed)]);
        history.extend(freed.lines);
        // The owner sends it back: the old round is done and a new one can join.
        let rejected = World {
            done: vec!["docket-pic"],
            ..world
        };
        let again = read_at("2026-12-19T12:00:00Z", &history, &slots, &rejected);
        assert_eq!(
            again
                .lines
                .iter()
                .map(|l| (l.event, l.job))
                .collect::<Vec<_>>(),
            [
                (Event::Startable, JobKind::DesignRound),
                (Event::Waiting, JobKind::DesignRound),
                (Event::Granted, JobKind::DesignRound),
            ]
        );
        history.extend(again.lines);
        // After an approved pick, the build after the pick is asked for.
        let approved = World {
            startable: vec!["docket-pic"],
            ..World::default()
        };
        let after = read_at("2026-12-19T12:01:00Z", &history, &slots, &approved);
        assert!(after.lines.is_empty(), "the granted round keeps its grant");
    }

    #[test]
    fn a_self_build_takes_its_grant_and_holds_the_slot_until_release() {
        let slots = settings(1, &[]);
        let world = World {
            startable: vec!["docket-me", "docket-next"],
            ..World::default()
        };
        assert_eq!(
            act_at(
                "2026-12-19T10:00:00Z",
                &[],
                &slots,
                &World {
                    startable: vec!["docket-next"],
                    ..World::default()
                },
                Some(Action::TakeSelf {
                    ticket: "docket-me"
                })
            )
            .unwrap_err(),
            Refusal::NoGrant
        );
        let mut history = read_at("2026-12-19T10:00:00Z", &[], &slots, &world).lines;
        let taken = act_at(
            "2026-12-19T10:01:00Z",
            &history,
            &slots,
            &world,
            Some(Action::TakeSelf {
                ticket: "docket-me",
            }),
        )
        .unwrap();
        assert_eq!(
            taken
                .lines
                .iter()
                .map(|l| (l.ticket.as_str(), l.event, l.job, l.ungranted))
                .collect::<Vec<_>>(),
            [("docket-me", Event::Started, JobKind::SelfBuild, false)]
        );
        assert_eq!(taken.self_builds.len(), 1);
        history.extend(taken.lines);
        // No terminal works for it, yet it keeps its slot: nothing else is granted.
        let quiet = read_at("2026-12-19T10:30:00Z", &history, &slots, &world);
        assert!(quiet.lines.is_empty(), "{:?}", quiet.lines);
        assert_eq!(quiet.self_builds[0].ticket, "docket-me");
        assert!(quiet.granted.is_empty(), "{:?}", quiet.granted);
        let released = act_at(
            "2026-12-19T11:00:00Z",
            &history,
            &slots,
            &world,
            Some(Action::Release {
                ticket: "docket-me",
            }),
        )
        .unwrap();
        assert_eq!(
            events(&released.lines),
            [("docket-me", Event::Freed), ("docket-next", Event::Granted)]
        );
        assert!(
            released.self_builds.is_empty(),
            "{:?}",
            released.self_builds
        );
        assert_eq!(
            act_at(
                "2026-12-19T11:00:00Z",
                &history,
                &slots,
                &world,
                Some(Action::Release {
                    ticket: "docket-next"
                })
            )
            .unwrap_err(),
            Refusal::NotSelf
        );
        // Review frees a self build by itself.
        let review = World {
            startable: vec!["docket-next"],
            done: vec!["docket-me"],
            ..World::default()
        };
        assert_eq!(
            events(&read_at("2026-12-19T11:00:00Z", &history, &slots, &review).lines),
            [("docket-me", Event::Freed), ("docket-next", Event::Granted)]
        );
    }

    #[test]
    fn a_legacy_self_fix_can_be_released_with_its_original_pull_open() {
        let slots = settings(1, &[]);
        let world = World {
            startable: vec!["skills-next"],
            review: vec!["docket-fix"],
            done: vec!["docket-fix"],
            ..World::default()
        };
        let started = at("2026-12-19T10:00:00Z");
        let line = |event, job| WaitLine::new(started, event, "docket", "docket-fix", job);
        let history = [
            line(Event::Granted, JobKind::FixRound),
            line(Event::Started, JobKind::SelfBuild),
        ];
        let released = act_at(
            "2026-12-19T10:01:00Z",
            &history,
            &slots,
            &world,
            Some(Action::Release {
                ticket: "docket-fix",
            }),
        )
        .unwrap();
        assert_eq!(released.self_builds, Vec::new());
        assert_eq!(released.granted[0].ticket, "skills-next");
    }

    #[test]
    fn an_ungranted_turn_counts_over_the_total_and_warns() {
        let slots = settings(1, &[]);
        let history = read_at(
            "2026-12-19T10:00:00Z",
            &[],
            &slots,
            &World {
                working: vec!["docket-run"],
                ..World::default()
            },
        )
        .lines;
        let over = read_at(
            "2026-12-19T10:01:00Z",
            &history,
            &slots,
            &World {
                working: vec!["docket-run", "skills-x"],
                startable: vec!["dotfiles-1"],
                ..World::default()
            },
        );
        assert!(
            over.lines
                .iter()
                .any(|l| l.ticket == "skills-x" && l.event == Event::Started && l.ungranted)
        );
        let ungranted: Vec<&str> = over.ungranted.iter().map(|o| o.ticket.as_str()).collect();
        assert_eq!(
            ungranted,
            ["docket-run", "skills-x"],
            "both count, two over a total of one less one"
        );
        assert!(over.granted.is_empty(), "nothing is granted over the total");
        assert_eq!(UNGRANTED, "Started without a slot grant");
    }

    #[test]
    fn standings_read_waits_grants_and_self_builds_from_the_history() {
        let mut granted = line("docket-g", Event::Granted);
        granted.slot = Some(Slot::Shared);
        let history = vec![
            line("docket-w", Event::Waiting),
            granted,
            WaitLine::new(
                at("2026-12-19T10:00:00Z"),
                Event::Started,
                "docket",
                "docket-s",
                JobKind::SelfBuild,
            ),
            line("docket-r", Event::Started),
        ];
        let now = standings(&history, at("2026-12-19T10:05:00Z"));
        assert_eq!(
            now.get("docket-w"),
            Some(&Standing::Waiting {
                job: JobKind::New,
                place: None
            })
        );
        assert_eq!(now.get("docket-g"), Some(&Standing::Granted(JobKind::New)));
        assert_eq!(now.get("docket-s"), Some(&Standing::SelfBuild));
        assert_eq!(now.get("docket-r"), None);
        let later = standings(&history, at("2026-12-19T10:10:00Z"));
        assert_eq!(
            later.get("docket-g"),
            Some(&Standing::Waiting {
                job: JobKind::New,
                place: None
            }),
            "a lapsed grant waits"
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
