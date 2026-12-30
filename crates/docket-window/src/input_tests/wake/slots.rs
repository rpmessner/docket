use super::*;
use docket_core::{
    Repository, Role,
    slots::{
        JobKind, Slot,
        history::{Event, History, WaitLine},
    },
};

#[test]
fn another_projects_grant_blocks_the_ready_wake() {
    let name = "another_projects_grant_blocks_the_ready_wake";
    if !isolated_case(name, &format!("input_tests::wake::slots::{name}")) {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    for suffix in ["1", "1.1"] {
        let path = beta.join("tickets").join(format!("test-{suffix}.md"));
        let text = fs::read_to_string(&path).unwrap().replace("test-", "beta-");
        fs::remove_file(path).unwrap();
        fs::File::create_new(beta.join("tickets").join(format!("beta-{suffix}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let config = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).unwrap(),
        "repos = [{alpha:?}, {beta:?}]\ncoordinator = 't99'\n[builds]\nglobal = 1"
    )
    .unwrap();
    install_with_limits(&mut s, Model::read(&config));
    Repository::load(&beta)
        .unwrap()
        .edit_go("beta-1.1", true, Some(Role::Owner))
        .unwrap();
    let mut grant = WaitLine::new(
        jiff::Timestamp::now(),
        Event::Granted,
        "beta",
        "beta-1.1",
        JobKind::New,
    );
    grant.slot = Some(Slot::Shared);
    History::new(&docket_platform::data_dir().unwrap())
        .append(&[grant])
        .unwrap();
    Repository::load(&alpha)
        .unwrap()
        .edit_go("test-1.1", true, Some(Role::Owner))
        .unwrap();
    let repo = Repository::load(&alpha).unwrap();
    let other = Repository::load(&beta).unwrap();
    let reading = observe(
        &[&repo, &other],
        &[("test-1.1", JobKind::New), ("beta-1.1", JobKind::New)],
        &[],
        1,
        jiff::Timestamp::now(),
    );
    s.shell.update(&mut s.app, |shell, _| {
        shell.slots = Some(crate::SlotReading::Ranked(Box::new(reading)));
    });
    for _ in 0..3 {
        install_with_limits(&mut s, Model::read(&config));
    }
    assert!(!messages().contains("[docket] ready:"), "{}", messages());
    assert_eq!(
        s.state().pickup_by_repo[&alpha]["test-1.1"].pickup,
        "waiting_for_slot"
    );
    assert_eq!(
        s.state().pickup_by_repo[&beta]["beta-1.1"].pickup,
        "granted"
    );
}

#[test]
fn slot_details_are_visible_while_rows_are_collapsed() {
    let name = "slot_details_are_visible_while_rows_are_collapsed";
    if !isolated_case(name, &format!("input_tests::wake::slots::{name}")) {
        return;
    }
    let mut s = Session::sized(1600., 900.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let config = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).unwrap(),
        "repos = [{root:?}]\n[builds]\nglobal = 1"
    )
    .unwrap();
    Repository::load(&root)
        .unwrap()
        .edit_go("test-1.1", true, Some(Role::Owner))
        .unwrap();
    let repo = Repository::load(&root).unwrap();
    install_with_limits(&mut s, Model::read(&config));
    s.shell.update(&mut s.app, |shell, _| {
        shell.request(docket_wire::Request::Send(docket_wire::Action::Split(
            Some(53),
        )));
    });
    s.draw();
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    let history = History::new(&docket_platform::data_dir().unwrap());
    let now = jiff::Timestamp::now();
    for (job, state, detail) in [
        (JobKind::New, "Waiting for a slot", "next in line"),
        (
            JobKind::DesignRound,
            "Waiting for a slot",
            "Design round · next in line",
        ),
        (
            JobKind::FixRound,
            "Waiting for a slot",
            "Fix round · next in line",
        ),
    ] {
        if job.finishing() {
            history
                .append(&[WaitLine::new(
                    jiff::Timestamp::now(),
                    Event::Waiting,
                    "test",
                    "test-1.1",
                    job,
                )])
                .unwrap();
        }
        set_reading(
            &mut s,
            crate::SlotReading::Ranked(Box::new(observe(
                &[&repo],
                &[("test-1.1", job)],
                &["other-1"],
                1,
                now,
            ))),
        );
        s.bounds(&format!("{state} test-1.1"));
        let reason = s.bounds(detail);
        assert_eq!(reason.origin.x, s.bounds("summary test-1.1").origin.x);
    }
    check_slot_outcomes(&mut s, &repo, &history, now);
}

fn set_reading(s: &mut Session, slots: crate::SlotReading) {
    s.shell
        .update(&mut s.app, |shell, _| shell.slots = Some(slots));
    s.draw();
}

fn check_slot_outcomes(
    s: &mut Session,
    repo: &Repository,
    history: &History,
    now: jiff::Timestamp,
) {
    let minute = |at: jiff::Timestamp| {
        at.to_zoned(jiff::tz::TimeZone::system())
            .strftime("%H:%M")
            .to_string()
    };
    let duration = docket_core::slots::reading::GRANT_FOR;
    set_reading(
        s,
        crate::SlotReading::Ranked(Box::new(observe(
            &[repo],
            &[("test-1.1", JobKind::New)],
            &[],
            1,
            now,
        ))),
    );
    s.bounds("Slot granted test-1.1");
    s.bounds(&format!(
        "Start by {}",
        minute(now.checked_add(duration).unwrap())
    ));
    let old = now
        .checked_sub(jiff::SignedDuration::from_mins(20))
        .unwrap();
    let mut grant = WaitLine::new(old, Event::Granted, "test", "test-1.1", JobKind::New);
    grant.slot = Some(Slot::Guaranteed);
    history.append(&[grant]).unwrap();
    let lapsed = observe(&[repo], &[("test-1.1", JobKind::New)], &[], 1, now);
    history.append(&lapsed.lines).unwrap();
    // Verify the original deadline survives a subsequent history replay.
    set_reading(
        s,
        crate::SlotReading::Ranked(Box::new(observe(
            &[repo],
            &[("test-1.1", JobKind::New)],
            &[],
            1,
            now,
        ))),
    );
    s.bounds("Waiting for a slot test-1.1");
    s.bounds(&format!(
        "Slot passed on: the coordinator didn't start it by {}",
        minute(old.checked_add(duration).unwrap())
    ));
    set_reading(s, crate::SlotReading::Paused("permission denied".into()));
    s.bounds("Waiting for a slot test-1.1");
    s.bounds("Slots paused: history not saved (permission denied). Try again.");
    history
        .append(&[WaitLine::new(
            now,
            Event::Left,
            "test",
            "test-1.1",
            JobKind::New,
        )])
        .unwrap();
    set_reading(
        s,
        crate::SlotReading::Ranked(Box::new(observe(&[repo], &[], &["test-1.1"], 1, now))),
    );
    s.bounds("Building test-1.1");
    s.bounds("Started without a slot grant");
}

#[test]
fn go_distinguishes_herdr_loading_empty_and_parked() {
    let name = "go_distinguishes_herdr_loading_empty_and_parked";
    if !isolated_case(name, &format!("input_tests::wake::slots::{name}")) {
        return;
    }
    let mut s = Session::sized(1600., 900.);
    let root = s.dir.path().join("alpha");
    for file in ["test-1.md", "test-1.1.md"] {
        fs::remove_file(root.join("tickets").join(file)).unwrap();
    }
    let config = s.dir.path().join("config.toml");
    let install = |s: &mut Session, parked: bool, connected: bool| {
        let parking = if parked {
            format!("parked = [{root:?}]\n")
        } else {
            String::new()
        };
        writeln!(
            fs::File::create(&config).unwrap(),
            "repos = [{root:?}]\n{parking}[builds]\nglobal = 1"
        )
        .unwrap();
        s.shell.update(&mut s.app, |shell, cx| {
            shell.slots = Some(crate::SlotReading::Loading);
            shell.set_builds(if connected {
                Ok(docket_core::herdr::Snapshot::default())
            } else {
                Err(std::io::Error::other("Herdr unavailable"))
            });
            assert!(shell.install(Model::read(&config), Instant::now(), cx));
        });
        s.draw();
    };
    install(&mut s, false, false);
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.bounds("Approved work waits for Herdr");
    assert!(!s.visible("Nothing is waiting for your approval."));
    install(&mut s, false, true);
    s.bounds("Nothing is waiting for your approval.");
    install(&mut s, true, true);
    s.bounds("Project parked");
}

fn observe(
    repos: &[&Repository],
    jobs: &[(&str, JobKind)],
    working: &[&str],
    total: usize,
    now: jiff::Timestamp,
) -> docket_core::slots::reading::Reading {
    use docket_core::slots::{
        Lending, Occupied, ProjectSlots, SlotSettings, inputs,
        reading::{Seen, read},
    };
    use std::collections::{BTreeMap, BTreeSet};
    let zone = jiff::tz::TimeZone::system();
    let jobs: Vec<_> = jobs
        .iter()
        .map(|(id, kind)| {
            repos
                .iter()
                .find_map(|repo| inputs::card_job(repo, repo.get(id)?, *kind, &zone))
                .unwrap()
        })
        .collect();
    let running: Vec<_> = working
        .iter()
        .map(|id| Occupied {
            ticket: (*id).into(),
            project: id.split_once('-').unwrap().0.into(),
        })
        .collect();
    let working: BTreeSet<_> = working.iter().map(|id| (*id).to_owned()).collect();
    let settings = SlotSettings {
        total,
        projects: repos
            .iter()
            .map(|r| ProjectSlots {
                name: r.prefix().unwrap().into(),
                parked: false,
                cap: None,
            })
            .collect(),
        lending: Lending::On,
    };
    let lines = History::new(&docket_platform::data_dir().unwrap())
        .read()
        .unwrap();
    read(
        &lines,
        &Seen {
            scheduling: None,
            now,
            settings: &settings,
            working: &working,
            live_builds: &working.iter().map(|id| (id.clone(), None)).collect(),
            running: &running,
            owner_stopped: &BTreeSet::new(),
            startable: &jobs,
            specified: &BTreeSet::new(),
            staying: &[],
            review: &[],
            done: &BTreeSet::new(),
            built: &BTreeSet::new(),
            reports: &BTreeMap::new(),
            coordinator: None,
        },
    )
}
