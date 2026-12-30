use super::*;
use docket_core::{
    Repository,
    slots::{
        JobKind, Slot,
        history::{Event, History, WaitLine},
    },
};

#[test]
fn another_projects_grant_queues_the_ready_card() {
    let name = "another_projects_grant_queues_the_ready_card";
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
    schedule(&beta, "beta-1.1");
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
    schedule(&alpha, "test-1.1");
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
    s.bounds("Column Ready (1)");
    s.bounds("Board card test-1.1");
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
fn slot_details_follow_the_saved_ready_card() {
    let name = "slot_details_follow_the_saved_ready_card";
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
    schedule(&root, "test-1.1");
    let repo = Repository::load(&root).unwrap();
    install_with_limits(&mut s, Model::read(&config));
    s.bounds("Board card test-1.1");
    let history = History::new(&docket_platform::data_dir().unwrap());
    let now = jiff::Timestamp::now();
    for (job, detail) in [
        (JobKind::New, "next in line"),
        (JobKind::DesignRound, "Design round · next in line"),
        (JobKind::FixRound, "Fix round · next in line"),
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
        assert_slot_detail(&mut s, &repo, "waiting_for_slot", Some(detail), None);
    }
    check_slot_outcomes(&mut s, &repo, &history, now);
}

fn assert_slot_detail(
    s: &mut Session,
    repo: &Repository,
    pickup: &str,
    reason: Option<&str>,
    warning: Option<&str>,
) {
    let state = s.state();
    let row = &state.pickup_by_repo[&repo.root]["test-1.1"];
    assert_eq!(row.pickup, pickup);
    assert_eq!(row.reason.as_deref(), reason);
    assert_eq!(row.warning.as_deref(), warning);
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
    assert_slot_detail(
        s,
        repo,
        "granted",
        Some(&format!(
            "Start by {}",
            minute(now.checked_add(duration).unwrap())
        )),
        None,
    );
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
    assert_slot_detail(
        s,
        repo,
        "waiting_for_slot",
        Some(&format!(
            "Slot passed on: the coordinator didn't start it by {}",
            minute(old.checked_add(duration).unwrap())
        )),
        None,
    );
    set_reading(s, crate::SlotReading::Paused("permission denied".into()));
    assert_slot_detail(
        s,
        repo,
        "waiting_for_slot",
        None,
        Some("Slots paused: history not saved (permission denied). Try again."),
    );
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
    assert_slot_detail(
        s,
        repo,
        "building",
        None,
        Some("Started without a slot grant"),
    );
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
