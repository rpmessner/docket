use super::{COMPLETE, Model, Session};
use docket_core::{
    graph::State,
    herdr::{Build, Turn},
    question::{Draft, Kind, Questions},
    stalled::{GateActivity, GateHolder, GateStallKind, UsageLimit},
};
use std::{fs, io::Write as _, path::Path};

fn write(path: &Path, value: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(value.as_bytes())
        .unwrap();
}

fn id(n: u8) -> String {
    format!("harbor-{n:02}")
}

fn fixture(width: f32, question: bool) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    write(&root.join("docket.toml"), "prefix = 'harbor'\n");
    let now = jiff::Timestamp::now();
    let earlier = now
        .checked_sub(jiff::SignedDuration::from_mins(46))
        .unwrap();
    for n in 1..=13 {
        let id = id(n);
        write(
            &root.join(format!("tickets/{id}.md")),
            &COMPLETE
                .replace("test-1", &id)
                .replace("Read me", &format!("Harbor work {n}"))
                .replace(
                    "status: open",
                    "status: in_progress\ngo: { by: owner, at: '2026-12-01T00:00:00Z' }",
                ),
        );
        if n == 2 || (5..=10).contains(&n) {
            let folder = root.join("builds").join(&id);
            fs::create_dir_all(&folder).unwrap();
            let stage = match n {
                2 => "select",
                5 | 6 => "build",
                7 | 8 => "review",
                _ => "publish",
            };
            let detail = if stage == "build" {
                let report = folder.join("report.md");
                write(&report, "A current report.");
                format!(
                    "- Report: {}\n- Terminal: t{n}\n- Branch: feat/{id}\n",
                    report.display()
                )
            } else {
                String::new()
            };
            let at = if n == 2 { earlier } else { now };
            write(
                &folder.join("loop.md"),
                &format!(
                    "# Loop: {id} (factory blueprint pilot)\n\n- 2026-12-19 Fixture\n{detail}- Stage log: {{\"at\":\"{at}\",\"kind\":\"stage\",\"to\":\"{stage}\",\"graph\":\"allowed\"}}\n"
                ),
            );
        }
        let turn = match n {
            1 => Turn::Blocked,
            3 => Turn::Error,
            5..=10 => Turn::Ended,
            4 | 11 | 12 => Turn::Building,
            _ => continue,
        };
        shell.terminals.insert(
            id,
            Build {
                terminal: format!("t{n}"),
                turn,
                gate: (n == 4).then(|| GateActivity {
                    kind: GateStallKind::RunningGate,
                    started_at_secs: earlier.as_second(),
                    holder: GateHolder {
                        pid: 42,
                        command: "gate".into(),
                        worktree: None,
                    },
                }),
                usage_limit: (n == 3).then(|| UsageLimit {
                    harness: Some("pi".into()),
                    detail: "Usage limit reached".into(),
                    reset_at: None,
                }),
            },
        );
    }
    shell.live = Some([id(4), id(11), id(12)].into());
    shell.remember_status_builds();
    break_record(&root, question);
    let config = dir.path().join("config.toml");
    write(
        &config,
        &format!("repos = [{root:?}]\nnotifications = false\n"),
    );
    shell.model = Some(Model::read(&config));
    let mut s = Session::with_shell(shell, dir, width, 850.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.request(docket_wire::Request::Send(docket_wire::Action::FocusEpic(
            "@none".into(),
        )));
    });
    s.draw();
    s
}

fn break_record(root: &Path, question: bool) {
    if question {
        let store = Questions::open(root).unwrap();
        let q = store
            .create(Draft {
                ticket: Some(id(13)),
                pull: None,
                title: "Fixture question".into(),
                kind: Kind::Confirm,
                options: Vec::new(),
                recommendation: Some("yes".into()),
                asked_by: None,
                ask: "Check the fixture.".into(),
                evidence: Vec::new(),
            })
            .unwrap();
        let path = root.join(format!(".git/docket/questions/{}.md", q.header.id));
        let text = fs::read_to_string(&path).unwrap();
        write(
            &path,
            &text.replacen("\"id\":", "\"future_field\": true, \"id\":", 1),
        );
    } else {
        let path = root.join(".git/docket/hold/harbor-13");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        write(&path, "unreadable hold");
    }
}

#[test]
fn home_stuck_and_footer_use_the_same_four_tickets() {
    let mut s = fixture(1600., false);
    assert!(s.visible("4 stuck"));
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, _| {
        shell.home.fixture(vec![root], crate::home::Page::default());
        let (reply, _) = shell.request(docket_wire::Request::Send(docket_wire::Action::Home));
        assert!(matches!(reply, docket_wire::Reply::State(_)));
    });
    s.draw();
    assert!(s.visible("4 stuck"));
    assert!(
        s.visible("Home Stuck 4"),
        "Home must show the footer's four stuck tickets"
    );
    for n in 1..=4 {
        assert!(s.visible(&format!("Home number {}", id(n))));
    }
    assert!(s.visible("Home Building 2"));
    assert!(s.visible("Home Finishing up 6"));
    assert!(s.visible("Home Blocked 1"));
}

#[test]
fn stalled_lane_filter_and_chip_use_the_same_four_tickets() {
    let mut s = fixture(1198., false);
    for (n, reason) in [
        (1, "Build stopped at a prompt"),
        (2, "Claimed, nothing running"),
        (3, "Usage limit reached"),
        (4, "Check running for over 45 minutes"),
    ] {
        assert!(s.visible(&format!("board {} · {reason}", id(n))));
    }
    s.bounds("Stalled (4)");
    s.hit("4 stuck");
    assert_eq!(s.state().screen, "List");
    for n in 1..=13 {
        let found = s
            .shell
            .update(&mut s.app, |shell, _| shell.list_contains(&id(n)));
        assert_eq!(found, n <= 4, "{} in the Stuck List", id(n));
        if n <= 4 {
            s.bounds(&format!("List {} Stuck", id(n)));
        }
    }
}

#[test]
fn a_herdr_outage_keeps_the_last_successful_stuck_count() {
    for width in [1198., 658.] {
        let mut s = fixture(width, false);
        s.bounds("4 stuck");
        s.shell.update(&mut s.app, |shell, cx| {
            shell.set_builds(Err(std::io::Error::other("Herdr unavailable")));
            cx.notify();
        });
        s.draw();
        s.bounds("footer panel");
        assert!(s.visible("4 stuck"), "{width}px: last count disappeared");
    }
}

#[test]
fn handoff_shelf_names_each_ticket_next_action() {
    let mut s = fixture(658., false);
    s.bounds("Coordinator handoff (6)");
    s.bounds("Building (2)");
    for n in 5..=10 {
        let label = match n {
            5 | 6 => "Finished, waiting for review",
            7 | 8 => "In review",
            _ => "Publishing",
        };
        s.bounds(&format!("board {} · {label}", id(n)));
    }
}

#[test]
fn unreadable_hold_and_question_are_blocked_on_board_and_list() {
    for (question, warning) in [
        (false, "Its hold can't be read"),
        (true, "Its question can't be read"),
    ] {
        let mut s = fixture(658., question);
        s.bounds("Blocked (1)");
        s.bounds(&format!("board harbor-13 · {warning}"));
        s.shell.update(&mut s.app, |shell, cx| {
            shell.view_all(None, State::Blocked, cx);
        });
        s.draw();
        s.bounds("List harbor-13 Blocked");
        s.bounds(&format!("List harbor-13 · {warning}"));
        s.hit("harbor-13");
        s.bounds("Reader status Blocked");
        s.bounds("reader status reason");
    }
}

#[test]
fn unreadable_question_does_not_increase_stalled_count() {
    let mut s = fixture(658., true);
    s.bounds("board harbor-13 · Its question can't be read");
    s.bounds("4 stuck");
}

fn rank_claim(s: &mut Session, stopped: bool) {
    use docket_core::slots::{
        Job, JobKind, Occupied, ProjectSlots, Size, SlotSettings,
        history::{Event, WaitLine},
        reading::{Seen, read},
    };
    use std::collections::{BTreeMap, BTreeSet};
    let now = jiff::Timestamp::now();
    let history: Vec<_> = [
        Event::Startable,
        Event::Waiting,
        Event::Granted,
        Event::Started,
        Event::Freed,
    ]
    .into_iter()
    .filter(|_| stopped)
    .map(|event| WaitLine::new(now, event, "harbor", "harbor-02", JobKind::New))
    .collect();
    let running = [Occupied {
        ticket: "harbor-11".into(),
        project: "harbor".into(),
    }];
    let reading = read(
        &history,
        &Seen {
            now,
            settings: &SlotSettings {
                total: 1,
                projects: vec![ProjectSlots {
                    name: "harbor".into(),
                    parked: false,
                    cap: None,
                }],
                ..Default::default()
            },
            working: &[String::from("harbor-11")].into(),
            live_builds: &[(String::from("harbor-11"), None)].into(),
            running: &running,
            owner_stopped: &BTreeSet::new(),
            startable: &[Job {
                ticket: "harbor-02".into(),
                project: "harbor".into(),
                kind: JobKind::New,
                priority: 2,
                size: Size::default(),
                go_at: now,
                unblocks: 0,
                first: None,
            }],
            specified: &BTreeSet::new(),
            staying: &[],
            review: &[],
            done: &BTreeSet::new(),
            built: &BTreeSet::new(),
            reports: &BTreeMap::new(),
            coordinator: None,
        },
    );
    assert_eq!(
        reading.waiting.iter().any(|job| job.ticket == "harbor-02"),
        !stopped
    );
    assert_eq!(reading.granted.len(), 0);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model.as_mut().unwrap().limits.global = Some(1);
        shell.slots = Some(crate::SlotReading::Ranked(Box::new(reading)));
        cx.notify();
    });
    s.draw();
}

#[test]
fn prepared_claim_in_the_slot_line_is_not_stalled() {
    let mut s = fixture(1198., false);
    rank_claim(&mut s, false);
    s.bounds("Stalled (3)");
    s.hit("3 stuck");
    assert!(!s.visible("List harbor-02 Stuck"));
}

#[test]
fn grant_lapses_share_the_board_list_and_footer_stall() {
    use docket_core::slots::{
        JobKind,
        history::{Event, GrantLapses, WaitLine},
    };
    let mut s = fixture(1198., false);
    rank_claim(&mut s, false);
    let line = |event| {
        WaitLine::new(
            jiff::Timestamp::UNIX_EPOCH,
            event,
            "harbor",
            "harbor-02",
            JobKind::New,
        )
    };
    let mut history = [
        line(Event::Lapsed),
        line(Event::Lapsed),
        line(Event::Lapsed),
        line(Event::LaunchFailed),
    ];
    history.last_mut().unwrap().launch_failure_reason =
        Some("expected an unclaimed ticket.".into());
    s.shell.update(&mut s.app, |shell, cx| {
        let Some(crate::SlotReading::Ranked(reading)) = &mut shell.slots else {
            panic!("ranked fixture");
        };
        reading.grant_lapses = Some(Box::new(GrantLapses::read(&history)));
        reading
            .lapsed
            .insert("harbor-02".into(), jiff::Timestamp::UNIX_EPOCH);
        cx.notify();
    });
    s.draw();
    s.bounds("board harbor-02 · Got a slot but didn't start");
    s.bounds("alpha · 3 grants ran out unused");
    s.bounds("Launcher refused: expected an unclaimed ticket.");
    s.bounds("project stalled alpha");
    s.hit("4 stuck");
    s.bounds("List harbor-02 · Got a slot but didn't start");
}

#[test]
fn grant_started_in_time_leaves_project_mark_and_capacity_unchanged() {
    use docket_core::slots::{
        JobKind,
        history::{Event, GrantLapses, WaitLine},
    };
    let mut s = fixture(658., false);
    rank_claim(&mut s, false);
    let history = [Event::Granted, Event::Started].map(|event| {
        WaitLine::new(
            jiff::Timestamp::UNIX_EPOCH,
            event,
            "harbor",
            "harbor-11",
            JobKind::New,
        )
    });
    s.shell.update(&mut s.app, |shell, cx| {
        let Some(crate::SlotReading::Ranked(reading)) = &mut shell.slots else {
            panic!("ranked fixture");
        };
        let lapses = GrantLapses::read(&history);
        reading.grant_lapses = (!lapses.is_empty()).then(|| Box::new(lapses));
        cx.notify();
    });
    s.draw();
    assert!(!s.visible("project stalled alpha"));
    assert!(!s.visible("alpha · 1 grant ran out unused"));
    s.bounds("Building (2)");
}

#[test]
fn vanished_claim_after_started_then_freed_is_stalled() {
    let mut s = fixture(1198., false);
    rank_claim(&mut s, true);
    s.bounds("board harbor-02 · Claimed, nothing running");
    s.hit("4 stuck");
    s.bounds("List harbor-02 Stuck");
}
