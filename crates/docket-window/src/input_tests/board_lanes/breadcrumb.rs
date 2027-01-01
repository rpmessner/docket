use super::*;
use crate::input_tests::kit::key;
use std::path::PathBuf;

fn graph(width: f32) -> Session {
    let mut data = DATA;
    for (epic, states) in data
        .iter_mut()
        .zip(["bwbrd", "brbdb", "brbdd", "rrrdd", "drrrb", "rdddd"])
    {
        epic.2 = states;
    }
    let mut s = sample(width, false, &data, 760.);
    s.graph();
    assert_eq!(s.state().epic, None);
    s
}

fn reload_graph(s: &mut Session) {
    let mut model = Model::default();
    model.add_repo(Repository::load(&s.dir.path().join("docket")).unwrap());
    s.shell.update(&mut s.app, |shell, cx| {
        assert!(shell.install(model, std::time::Instant::now(), cx));
    });
    s.draw();
}

#[test]
fn epic_menu_counts_only_schedulable_backlog_cards() {
    let mut s = sample_seeded(
        972.,
        false,
        &[("q4a", "Start here", "-----", ["Ticket"; 5])],
        720.,
        |id, text| match id {
            "docket-q4a.20" => text.replace("type: task", "type: decision"),
            "docket-q4a.21" => text.replace("labels: []", "labels: [wayfinder:map]"),
            _ => text,
        },
        init_repo,
    );
    let root = s.dir.path().join("docket");
    schedule_card(&root, "docket-q4a.19");
    reload_graph(&mut s);
    s.hit("Epic filter");
    assert!(s.visible("Move all to Ready (2)"));
}

fn init_repo(tickets: &std::path::Path) {
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(tickets.parent().unwrap())
            .status()
            .unwrap()
            .success()
    );
}

fn wait_for_feedback(s: &mut Session, text: &str) {
    for _ in 0..100 {
        s.draw();
        if s.visible(text) {
            return;
        }
        s.wait(10);
        std::thread::yield_now();
    }
    s.app.update(|cx| {
        panic!(
            "Missing epic menu feedback: {text}; targets: {:?}",
            cx.global::<Targets>().0.keys()
        )
    });
}

#[test]
fn epic_menu_schedules_each_backlog_card_once_without_picking_the_filter() {
    use docket_core::column::{Column, Event};
    let mut s = sample_seeded(
        972.,
        false,
        &[("q4a", "Make offline search work", "-----", ["Ticket"; 5])],
        720.,
        |id, text| match id {
            "docket-q4a.19" | "docket-q4a.20" | "docket-q4a.21" => {
                text.replace("blocked_by: []", "blocked_by: [docket-q4a.17]")
            }
            _ => text,
        },
        |tickets| {
            init_repo(tickets);
            for i in 22..25 {
                let id = format!("docket-q4a.{i}");
                let parent = if i == 24 {
                    "docket-q4a.25"
                } else {
                    "docket-q4a"
                };
                let text = COMPLETE
                    .replace("test-1", &id)
                    .replace("parent: null", &format!("parent: {parent}"))
                    .replace("blocked_by: []", "blocked_by: [docket-q4a.17]");
                fs::File::create_new(tickets.join(format!("{id}.md")))
                    .unwrap()
                    .write_all(text.as_bytes())
                    .unwrap();
            }
            let map = COMPLETE
                .replace("test-1", "docket-q4a.25")
                .replace("parent: null", "parent: docket-q4a")
                .replace("labels: []", "labels: [wayfinder:map]");
            fs::File::create_new(tickets.join("docket-q4a.25.md"))
                .unwrap()
                .write_all(map.as_bytes())
                .unwrap();
        },
    );
    let root = s.dir.path().join("docket");
    s.hit("Epic filter");
    let out = std::env::var_os("DOCKET_EPIC_START_SHOTS").map(PathBuf::from);
    if let Some(out) = &out {
        s.save_offscreen_fixture(out, "epic-start-menu");
    }
    let p = s.bounds("Move all to Ready (8)").center();
    for _ in 0..2 {
        s.click(p.x.into(), p.y.into());
    }
    wait_for_feedback(&mut s, "2 moved to Ready, 6 waiting on other tickets");
    s.click(p.x.into(), p.y.into());
    assert!(s.visible("Epic filter: All epics"));
    assert!(s.visible("2 moved to Ready, 6 waiting on other tickets"));
    assert!(!s.visible("Move all to Ready (8)"));
    let repo = Repository::load(&root).unwrap();
    for i in 17..25 {
        let ticket = repo.get(&format!("docket-q4a.{i}")).unwrap();
        let mv = ticket.column_move().unwrap();
        if i < 19 {
            assert_eq!((mv.column(), mv.cause()), (Column::Ready, Event::Schedule));
        } else {
            assert_eq!(
                (mv.column(), mv.cause()),
                (Column::Blocked, Event::ScheduleBlocked)
            );
            assert_eq!(mv.public_reason(), Some("Waiting for docket-q4a.17"));
        }
    }
    reload_graph(&mut s);
    assert!(!s.visible("Move all to Ready (8)"));
    assert!(!s.visible("Move all to Ready (1)"));
    assert!(s.visible("Column Ready (2)") && s.visible("Column Blocked (6)"));
    if let Some(out) = &out {
        s.save_offscreen_fixture(out, "epic-start-result");
    }
}

#[test]
fn epic_menu_keyboard_start_reports_a_refusal_and_saves_the_other_cards() {
    let mut s = sample_seeded(
        972.,
        false,
        &[("q4a", "Make offline search work", "-----", ["Ticket"; 5])],
        720.,
        |_, text| text,
        init_repo,
    );
    let root = s.dir.path().join("docket");
    s.hit("Epic filter");
    assert!(s.visible("Move all to Ready (5)"));
    let previous = schedule_card(&root, "docket-q4a.19");
    key(&mut s, "tab");
    key(&mut s, "enter");
    wait_for_feedback(&mut s, "4 moved to Ready, 0 waiting on other tickets");
    assert!(s.visible("Epic filter: All epics"));
    assert!(s.visible("docket-q4a.19 did not move: The card changed. Check its current column."));
    if let Some(out) = std::env::var_os("DOCKET_EPIC_START_SHOTS") {
        reload_graph(&mut s);
        s.save_offscreen_fixture(PathBuf::from(out), "epic-start-partial");
    }
    let repo = Repository::load(&root).unwrap();
    assert_eq!(
        repo.get("docket-q4a.19").unwrap().column_move(),
        Some(&previous)
    );
    for i in 17..22 {
        assert_eq!(
            repo.get(&format!("docket-q4a.{i}")).unwrap().column(),
            docket_core::column::Column::Ready
        );
    }
}

#[test]
fn epic_menu_stays_open_through_graph_frames_and_reload() {
    let mut s = graph(1198.);
    let root = s.dir.path().join("docket");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    for id in [
        "docket-q4a.18",
        "docket-dnc.37.18",
        "docket-k6f.18",
        "docket-v2z.17",
        "docket-m8p.18",
        "docket-h3j.17",
    ] {
        start_card(&root, id);
    }
    reload_graph(&mut s);
    s.shell.update(&mut s.app, |shell, _| {
        shell.desk.layout = crate::desk::State::SplitTickets;
        shell.live = Some([String::from("docket-q4a.18")].into());
        shell.graph.invalidate();
    });
    s.draw();
    let p = s.bounds("Epic filter").center();
    s.press(p.x.into(), p.y.into());
    s.wait(80);
    s.draw();
    s.release(p.x.into(), p.y.into());
    assert!(s.visible("All epics"));
    for frame in 1..=24 {
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: p,
            ..Default::default()
        }));
        if frame == 12 {
            reload_graph(&mut s);
        }
        s.wait(70);
        s.draw();
        assert!(s.visible("All epics"), "menu gone at frame {frame}");
    }
    key(&mut s, "down");
    key(&mut s, "enter");
    assert!(s.visible("Clear epic filter"));
    assert!(!s.visible("All epics"));
    key(&mut s, "enter");
    assert!(s.visible("All epics"));
    key(&mut s, "escape");
}

#[test]
fn epic_menu_ends_on_outside_press_and_tab_change() {
    let mut s = Session::open();
    s.graph();
    s.hit("Epic filter");
    assert!(s.visible("Epic menu rows"));
    let p = s.bounds("List").center();
    s.press(p.x.into(), p.y.into());
    s.draw();
    assert!(!s.visible("Epic menu rows"));
    s.release(p.x.into(), p.y.into());
    s.graph();
    assert!(!s.visible("Epic menu rows"));
}

#[test]
fn long_menu_scrolls_to_keyboard_choice() {
    let ids: Vec<_> = (1..=18).map(|i| format!("a{i:02}")).collect();
    let data: Vec<_> = ids
        .iter()
        .map(|id| (id.as_str(), id.as_str(), "bwbrd", ["Ticket"; 5]))
        .collect();
    let mut s = sample(658., false, &data, 760.);
    s.graph();
    s.hit("Epic filter");
    for _ in 0..18 {
        key(&mut s, "down");
    }
    let last = s.bounds("a18");
    let panel = s.bounds("Epic menu rows");
    key(&mut s, "enter");
    assert!(s.visible("Epic filter: a18"));
    assert!(
        last.bottom() <= panel.bottom() && last.top() >= panel.top(),
        "{last:?} outside {panel:?}"
    );
    assert_eq!(s.state().epic.as_deref(), Some("docket-a18"));
}

#[test]
fn epic_menu_evidence() {
    use docket_core::column::{Actor, Change, Event, Run};
    let Some(out) = std::env::var_os("DOCKET_EPIC_SHOTS").map(PathBuf::from) else {
        return;
    };
    let data = [0, 1, 2, 3, 5].map(|i| DATA.get(i).copied().unwrap());
    let data = data
        .into_iter()
        .zip([
            ("Keep decision history in sync", "rwdrd"),
            ("Make offline search work", "rrddd"),
            ("Recover interrupted imports", "wwwdd"),
            ("Review notifications and quiet hours", "brrdd"),
            ("Keyboard navigation", "ddddd"),
        ])
        .map(|((key, _, _, names), (title, states))| (key, title, states, names))
        .collect::<Vec<_>>();
    for width in [658_u16, 1400] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("docket");
        let seed: Vec<_> = data
            .iter()
            .map(|(key, title, _, names)| (*key, *title, "rrrrr", *names))
            .collect();
        seed_board(&root, &seed, |_, text| text, |_| {});
        assert!(
            std::process::Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        for (key, _, states, _) in &data {
            for (i, lane) in (17..).zip(states.chars()) {
                let id = format!("docket-{key}.{i}");
                match lane {
                    'w' => start_card(&root, &id),
                    'b' => block_card(
                        &root,
                        &id,
                        "Waiting for the notification review",
                        &format!("docket-{key}.18"),
                    ),
                    'd' => {
                        let ready = schedule_card(&root, &id);
                        Repository::move_column(
                            &root,
                            &id,
                            Some(&ready),
                            Change {
                                actor: Actor::Owner,
                                cause: Event::CloseWithoutDelivery,
                                run: Run::Idle,
                                public_reason: Some("Verified"),
                                at: jiff::Timestamp::now(),
                            },
                        )
                        .unwrap();
                    }
                    _ => {
                        schedule_card(&root, &id);
                    }
                }
            }
        }
        let mut s = session(dir, f32::from(width), 720.);
        s.shell.update(&mut s.app, |shell, _| shell.scale = 1.);
        for (tab, name) in [
            ("Board", "board-epic-menu"),
            ("List", "list-epic-picked"),
            ("Graph", "graph-epic-picked"),
        ] {
            s.hit(tab);
            if tab == "Board" {
                s.hit("Epic filter");
            }
            s.save_offscreen_fixture(&out, &format!("{name}-{width}"));
            if tab == "Board" {
                s.hit("Make offline search work");
            }
        }
    }
}
