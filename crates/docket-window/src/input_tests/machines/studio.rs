use super::Session;
use docket_core::{Repository, Role};
use std::{fs, io::Write, path::PathBuf};

const EPICS: [&str; 6] = [
    "Keep route changes visible to dispatchers working across depots during major track repairs",
    "Accessible stations and step-free transfers",
    "Live arrivals at interchange stations",
    "Regional rail fare integration",
    "Holiday service calendars",
    "Passenger notices and station displays",
];
const TITLES: [&str; 25] = [
    "Preserve the dispatcher’s selected stops when a replacement bus changes its route during a diversion and the timetable refreshes before new stops are published.",
    "Show platform changes on the departure board",
    "Keep draft detours after reconnecting",
    "Link a cancelled trip to its replacement bus",
    "List overnight closures in the morning handover",
    "Check lift availability before suggesting a transfer",
    "Use the step-free exit for wheelchair users",
    "Mark closed pedestrian tunnels on station maps",
    "Time the walk between platforms at Union Station",
    "Restore audio announcements after a power cut",
    "Refresh estimated arrivals after a signal delay",
    "Flag duplicate arrivals from the regional feed",
    "Compare scheduled and actual journey times",
    "Show cancelled express trains in search results",
    "Keep ticket prices in sync with the regional fare table",
    "Import the new airport surcharge",
    "Apply the daily cap to split journeys",
    "Round refunds to the nearest cent",
    "Publish the bank holiday timetable",
    "Skip school services during winter break",
    "Show extra trains on New Year’s Eve",
    "Warn about missing dates before publishing",
    "Translate closure notices into French",
    "Test the fallback feed for station displays",
    "Retire old platform announcements",
];

pub(in crate::input_tests) fn seed(s: &Session, page: &str) -> (Repository, Vec<String>) {
    let root = s.dir.path().join("docket");
    fs::create_dir_all(root.join("tickets")).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='docket'\n")
        .unwrap();
    let (epics, tasks) = match page {
        "empty" => (0, 0),
        "0" => (0, 3),
        "1" => (1, 3),
        "2" => (2, 7),
        _ => (EPICS.len(), TITLES.len()),
    };
    let save = |id: &str, title: &str, parent: Option<&str>, status: &str, date: &str| {
        let text = super::super::COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("2026-12-12", date)
            .replace("status: open", &format!("status: {status}"))
            .replace(
                "type: task",
                if epics > 0 && parent.is_none() {
                    "type: epic"
                } else {
                    "type: task"
                },
            )
            .replace(
                "parent: null",
                &format!("parent: {}", parent.unwrap_or("null")),
            )
            .replace(
                "Find archived notes.",
                "Keep dispatchers up to date when a route changes.",
            )
            .replace(
                "Search skips them.",
                "The current board shows yesterday’s stops.",
            )
            .replace("Search index.", "Route feed and departure board.")
            .replace("Sorting.", "Fare calculations.")
            .replace(
                "Search for an archived note and see it.",
                "Publish a diversion and check both boards.",
            )
            .replace("Larger index.", "One more read per refresh.");
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    for (i, title) in EPICS.iter().take(epics).enumerate() {
        save(
            &format!("docket-dnc.{}", 37usize.saturating_add(i)),
            title,
            None,
            "open",
            "2026-11-29",
        );
    }
    let mut approved = vec![];
    for (i, title) in TITLES.iter().take(tasks).enumerate() {
        let parent = format!(
            "docket-dnc.{}",
            37usize.saturating_add(i.saturating_sub(1) / 4)
        );
        let id = format!("{parent}.{}", 17usize.saturating_add(i % 5));
        let status = if i == 24 {
            "in_progress"
        } else if i < 5 && page == "go" {
            "deferred"
        } else {
            "open"
        };
        save(
            &id,
            title,
            (epics > 0).then_some(parent.as_str()),
            status,
            if i == 24 { "2026-10-10" } else { "2026-12-15" },
        );
        if i >= 5 {
            approved.push(id);
        }
    }
    let mut repo = Repository::load(&root).unwrap();
    for id in &approved {
        repo.edit_go(id, true, Some(Role::Owner)).unwrap();
    }
    repo.repo_limit = Some(6);
    approved.truncate(3);
    (repo, approved)
}

pub(in crate::input_tests) fn fixture(s: &mut Session, page: &str) {
    let (repo, approved) = seed(s, page);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.machines.restart_answers(s.dir.path());
        let view = match page {
            "empty" | "0" | "1" | "2" => "board",
            _ => page,
        };
        shell.machines.studio(&repo, &approved, view);
        shell.live = Some(docket_core::herdr::building_ids(&approved));
        shell.builds = Some(approved);
        if matches!(page, "go" | "limits") {
            shell.studio_receipt(cx);
        }
        shell.desk.layout = crate::desk::State::Focused;
    });
}

fn matches_focus(s: &mut Session, key: &str) -> bool {
    s.app
        .update_window(s.handle.into(), |_, w, _| {
            w.context_stack().iter().any(|c| c.contains(key))
        })
        .unwrap()
}
pub(in crate::input_tests) fn row_reflow(width: f32) {
    for (page, row, next, order) in [
        (
            "go",
            "ledger row docket-dnc.37.17",
            "ledger row docket-dnc.37.18",
            &["ProposalTitle", "ProposalToggle", "NewApprove"][..],
        ),
        (
            "limits",
            "Global-+",
            "Repo (docket)-+",
            &[
                "LimitDecrease",
                "LimitIncrease",
                "LimitClear",
                "LimitDecrease",
                "LimitIncrease",
                "LimitClear",
            ][..],
        ),
        (
            "triage",
            "docket-dnc.42.21",
            "docket-dnc.37",
            &[
                "Tooltip Still wanted",
                "Tooltip Move to Backlog",
                "Tooltip Close as stale",
                "Tooltip Copy number",
            ][..],
        ),
    ] {
        let mut s = Session::sized(width, 1150.);
        fixture(&mut s, page);
        s.draw();
        if page == "limits" {
            s.hit("build indicator");
        }
        let measure = |s: &mut Session| [s.bounds(row), s.bounds(next)];
        let rest = measure(&mut s);
        for position in [
            s.bounds(row).center(),
            gpui::point(gpui::px(1.), gpui::px(1.)),
        ] {
            s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                ..Default::default()
            }));
            s.draw();
            assert_eq!(rest, measure(&mut s), "{page} hover {width}");
        }
        let focused = |s: &mut Session, key: &str| {
            if page == "triage" {
                s.visible(key)
            } else {
                matches_focus(s, key)
            }
        };
        for (index, key) in order.iter().enumerate() {
            if index == 0 {
                for _ in 0..60 {
                    s.list_key("tab");
                    s.draw();
                    if focused(&mut s, key) {
                        break;
                    }
                }
            } else {
                s.list_key("tab");
                s.draw();
            }
            assert!(focused(&mut s, key), "{page} Tab {key} {width}");
            assert_eq!(rest, measure(&mut s), "{page} focus {width}");
        }
    }
}

pub(in crate::input_tests) fn capture(s: &mut Session, path: &std::path::Path) {
    s.draw();
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    docket_platform::save_capture(path, &bytes).unwrap();
}

#[test]
fn connected_timer_bounds() {
    let folder = std::env::var_os("DOCKET_CONNECTED_SHOTS").map(PathBuf::from);
    let mut running_width = None;
    for width in [1728_u16, 658, 820, 880, 1198, 1440] {
        for page in ["board", "go"] {
            let mut s = Session::sized(f32::from(width), 900.);
            fixture(&mut s, page);
            s.shell.update(&mut s.app, |shell, _| {
                shell.machines.studio_footer(page == "go");
            });
            let mut baseline = None;
            let mut short_width = None;
            for seconds in [1, 9, 10, 59, 60, 600, 3600, 36_000] {
                s.shell.update(&mut s.app, |shell, _| {
                    shell.machines.studio_elapsed(seconds, false);
                });
                s.draw();
                let ticket = format!("Tickets read {} ago", crate::view::elapsed_label(seconds));
                let mut labels = vec![
                    "machine strip",
                    "machine desk",
                    "Refresh",
                    "footer panel",
                    "coordinator group",
                    "build indicator",
                    "Project shortcut docket",
                    "read slot",
                    "running status",
                ];
                let running = s.bounds("running status").size.width;
                assert_eq!(
                    *running_width.get_or_insert(running),
                    running,
                    "{page} {width}"
                );
                let pill = if s.visible("read pill") {
                    s.bounds("read pill")
                } else {
                    labels.push("Ticket scope docket");
                    s.bounds(&ticket)
                };
                assert_eq!(pill.right(), s.bounds("read slot").right());
                let short = *short_width.get_or_insert(pill.size.width);
                if seconds == 3600 {
                    assert!(
                        pill.size.width > short,
                        "{page} {width}: pill should hug the text"
                    );
                }
                labels.extend(if page == "board" {
                    ["Resume coordinator", "Start a new one"]
                } else {
                    ["candidate label", "Use this one"]
                });
                let bounds = labels
                    .iter()
                    .map(|label| s.bounds(label))
                    .collect::<Vec<_>>();
                assert_eq!(
                    baseline.get_or_insert_with(|| bounds.clone()),
                    &bounds,
                    "{page} {width} at {seconds}s: {labels:?}"
                );
                if let Some(folder) = &folder
                    && matches!(seconds, 9 | 3600)
                    && matches!((width, page), (658 | 880, "go") | (820 | 1198, "board"))
                {
                    capture(
                        &mut s,
                        &folder.join(format!("{page}-{width}-{seconds}.png")),
                    );
                }
            }
        }
    }
}

#[test]
fn machine_strip_stays_put_as_timers_tick() {
    for width in [658_u16, 1198] {
        for offline in [false, true] {
            let mut s = Session::sized(f32::from(width), 1100.);
            fixture(&mut s, "board");
            let mut baseline = None;
            for seconds in [0, 9, 10, 59, 60, 600, 3600, 604_800] {
                s.shell.update(&mut s.app, |shell, _| {
                    shell.machines.studio_elapsed(seconds, offline);
                });
                s.draw();
                let elapsed = crate::view::elapsed_label(seconds);
                assert!(s.visible(&format!("Tickets read {elapsed} ago")));
                let bounds = [s.bounds("machine strip"), s.bounds("machine desk")];
                assert_eq!(
                    *baseline.get_or_insert(bounds),
                    bounds,
                    "{width} offline={offline} at {seconds}s"
                );
                if let Some(folder) = std::env::var_os("DOCKET_STRIP_SHOTS")
                    && matches!(seconds, 9 | 3600)
                {
                    capture(
                        &mut s,
                        &PathBuf::from(folder).join(format!("{width}-{offline}-{seconds}.png")),
                    );
                }
            }
        }
    }
}

#[test]
fn offline_triage_names_the_paused_blocker_without_repeating_the_footer_heading() {
    use docket_core::ticket_state::{
        self, Cause, Facts, Wait,
        blocked::{Target, TicketRef},
    };
    let mut s = Session::sized(1600., 1000.);
    let (repo, _) = seed(&s, "0");
    let pauses = repo.root.join(".git/docket/pause");
    fs::create_dir_all(&pauses).unwrap();
    let blocker_id = "docket-dnc.37.18";
    fs::File::create_new(pauses.join(blocker_id)).unwrap().write_all(
        br#"{"ticket":"docket-dnc.37.18","by":"owner","at":"2026-12-27T12:30:00Z","until":null}"#,
    ).unwrap();
    let repo = Repository::load(&repo.root).unwrap();
    let blocker = TicketRef {
        project: Some(&repo.root),
        id: blocker_id,
    };
    let now = jiff::Timestamp::now();
    let mut page = docket_core::triage::Page::read(&[&repo], None, now, |_, ticket| {
        let waits = ticket.id == "docket-dnc.37.17";
        let facts = Facts {
            approved: true,
            blocker: waits.then_some(Wait {
                cause: Cause::Ticket { id: blocker_id },
                explanation: "Waiting for another ticket",
                since: None,
            }),
            ..Facts::default()
        };
        (
            ticket_state::decide(&facts, now),
            None,
            waits
                .then_some(Target::Ticket { ticket: blocker })
                .into_iter()
                .collect(),
        )
    });
    let first = page.in_turn.remove(0);
    page.first.push(first);
    let snapshot =
        docket_core::remote::TriagePage::read(&page, jiff::civil::Date::ZERO, vec![], |_| None);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.triage_reader_fixture(snapshot);
    });
    s.draw();
    assert!(s.visible(
        "Triage card note Waits for Show platform changes on the departure board · Paused"
    ));
    assert!(s.visible("Triage footer row Show platform changes on the departure board · Paused"));
    assert!(!s.visible(
        "Triage footer row Waits for Show platform changes on the departure board · Paused"
    ));
}

#[test]
fn studio_board_uses_the_local_map_and_footer() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 1100.);
        fixture(&mut s, "board");
        s.draw();
        assert!(s.visible("map group Active"));
        assert!(!s.visible("Search tickets"));
        assert!(
            s.bounds("Actions apply to studio_mac only.").center().y >= s.bounds("Refresh").top()
        );
        assert!(
            s.bounds("footer panel")
                .contains(&s.bounds("Coordinator: docket").center())
        );
        assert!(
            s.bounds("footer panel")
                .contains(&s.bounds("Focus").center())
        );
        assert!(!s.visible("Coordinator: studio_mac/t42"));
        s.hit("Finished");
        assert!(!s.visible("tile-docket-dnc.37"));
        s.hit("All");
        s.hit("tile-docket-dnc.37");
        assert!(s.visible("Open project-a docket-dnc.37.17"));
        assert!(!s.visible("Open project-a docket-dnc.38.17"));
        s.hit("Epic map");
        assert!(s.visible("tile-docket-dnc.38"));
        s.shell
            .update(&mut s.app, |shell, _| shell.machines.studio_groups());
        s.draw();
        let mut bottom = s.bounds("map group Active").bottom();
        for (group, id) in [("Cross-blocked", 40), ("Idle", 41), ("Finished", 42)] {
            let heading = s.bounds(&format!("map group {group}"));
            assert!(heading.top() >= bottom);
            let tile = s.bounds(&format!("tile-docket-dnc.{id}"));
            assert!(tile.top() >= heading.bottom());
            bottom = tile.bottom();
        }
        s.hit("Cross-blocked");
        assert!(s.visible("tile-docket-dnc.40") && !s.visible("tile-docket-dnc.41"));
    }
}

#[test]
fn small_boards_use_local_layout() {
    for width in [658., 1198.] {
        for page in ["empty", "0", "1", "2"] {
            let mut s = Session::sized(width, 1200.);
            fixture(&mut s, page);
            s.draw();
            assert!(!s.visible("Search tickets"), "{page} at {width}");
            if page == "empty" {
                assert!(s.visible("No open work."));
                s.hit("Blocked only");
                s.hit("Clear filters");
                assert!(s.visible("No open work."));
                continue;
            }
            let tile = if page == "0" {
                "tile-@none"
            } else {
                "tile-docket-dnc.37"
            };
            assert_eq!(s.visible("tile-docket-dnc.38"), page == "2");
            s.hit(tile);
            assert!(s.visible("Open project-a docket-dnc.37.17"));
            s.hit("Epic map");
            assert!(s.visible(tile));
        }
    }
}

#[test]
fn studio_layout() {
    use crate::navigation::Event;
    let Some(dir) = std::env::var_os("DOCKET_LAYOUT_SHOTS").map(PathBuf::from) else {
        return;
    };
    if !crate::input_tests::wake::isolated_case(
        "studio_layout",
        "input_tests::machines::studio::studio_layout",
    ) {
        return;
    }
    for width in [658_u16, 1198] {
        for (page, event) in [
            ("empty", Event::Home),
            ("0", Event::Home),
            ("1", Event::Home),
            ("2", Event::Home),
            ("board", Event::Home),
            ("list", Event::ShowList),
            ("graph", Event::ShowGraph),
            ("triage", Event::ShowTimeline),
            ("backlog", Event::ShowBacklog),
            ("questions", Event::ShowQuestions),
            ("steps", Event::ShowSteps),
            ("pulls", Event::ShowPulls),
            ("go", Event::ShowGo),
            ("limits", Event::ShowGo),
            ("reader", Event::ShowList),
        ] {
            let mut s = Session::sized(f32::from(width), 1200.);
            fixture(&mut s, page);
            let root = s.dir.path().join("timetable");
            fs::create_dir_all(root.join("tickets")).unwrap();
            fs::File::create_new(root.join("docket.toml"))
                .unwrap()
                .write_all(b"prefix='timetable'\n")
                .unwrap();
            assert!(
                std::process::Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(&root)
                    .status()
                    .unwrap()
                    .success()
            );
            let mut model = crate::model::Model::default();
            let docket = s.dir.path().join("docket");
            let mut repo = Repository::load(&docket).unwrap();
            repo.repo_limit = Some(6);
            model.add_repo(repo);
            model.add_repo(Repository::load(&root).unwrap());
            model.limits.global = Some(10);
            model.routing.repos = vec![docket.clone(), root];
            model.routing.coordinator_start = Some("launcher".into());
            let file = std::env::temp_dir().join("root");
            writeln!(fs::File::create_new(&file).unwrap(), "{}", docket.display()).unwrap();
            model.routes = model.routing.links(&docket_core::herdr::snapshot());
            fs::remove_file(file).unwrap();
            model.routes.get_mut(&docket).unwrap().name = Some("docket".into());
            s.shell.update(&mut s.app, |shell, _| {
                shell.model = Some(model);
            });
            s.draw();
            if page == "reader" {
                s.hit("Open project-a docket-dnc.37");
            }
            if page == "limits" {
                s.hit("build indicator");
            }
            capture(&mut s, &dir.join(format!("far-{page}-{width}.png")));
            s.shell.update(&mut s.app, |shell, cx| {
                shell.machines.selected = None;
                shell.desk.layout = crate::desk::State::SplitTickets;
                shell.resize_desk();
                shell.navigate(Event::Home, cx);
            });
            s.draw();
            s.shell.update(&mut s.app, |shell, cx| {
                shell.navigate(Event::ShowGo, cx);
                shell.navigate(event, cx);
            });
            s.draw();
            if page == "reader" {
                s.hit("docket-dnc.37");
            }
            if page == "limits" {
                s.hit("build indicator");
            }
            assert!(s.visible("Focus repo coordinator + chat"));
            if width == 1198
                && matches!(
                    page,
                    "questions" | "steps" | "pulls" | "go" | "limits" | "board"
                )
            {
                assert!(s.visible("map group Active"), "{page}");
            }
            capture(&mut s, &dir.join(format!("local-{page}-{width}.png")));
        }
    }
}

#[test]
fn studio_views() {
    for (page, width, height, target) in [
        ("go", 658_u16, 1221., "More actions for docket-dnc.38.20"),
        ("go", 1198, 1084., "More actions for docket-dnc.38.20"),
        ("limits", 658, 993., "Repo (docket)-+"),
        ("limits", 1198, 930., "Repo (docket)-+"),
        ("triage", 658, 1041., "docket-dnc.42.21 Still wanted"),
        ("triage", 1198, 997., "docket-dnc.42.21 Still wanted"),
    ] {
        let mut s = Session::sized(f32::from(width), height);
        fixture(&mut s, page);
        s.draw();
        if page == "go" {
            s.reveal_work_target("expand docket-dnc.38.20");
            s.hit("expand docket-dnc.38.20");
            s.reveal_work_target(target);
        }
        if page == "limits" {
            s.hit("build indicator");
        }
        if page == "triage" {
            let position = s.bounds("docket-dnc.42.21").center();
            s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                ..Default::default()
            }));
        }
        s.draw();
        if let Some(dir) = std::env::var_os("DOCKET_STUDIO_SHOTS") {
            capture(
                &mut s,
                &PathBuf::from(dir).join(format!("far-{page}-{width}-after.png")),
            );
        }
        assert!(s.visible("Actions apply to studio_mac only."));
        let bounds = s.bounds(target);
        assert!(
            bounds.right() <= gpui::px(f32::from(width)) && bounds.bottom() <= gpui::px(height),
            "{page} {width} {bounds:?}"
        );
    }
}

#[test]
fn signed_far_approval_destination_shots() {
    let dir = std::env::var_os("DOCKET_SIGNED_SHOTS").map(PathBuf::from);
    if let Some(root) = &dir {
        fs::create_dir_all(root).unwrap();
    }
    let shot = |s: &mut Session, name: &str, width: u16| {
        if let Some(root) = &dir {
            capture(s, &root.join(format!("after-{name}-{width}.png")));
        }
    };
    for width in [1198_u16, 658] {
        let mut s = Session::sized(f32::from(width), 1000.);
        fixture(&mut s, "pulls");
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.rename_selected_machine("desktop");
            shell.machines.populate_pull(false);
            cx.notify();
        });
        s.draw();
        assert!(s.visible("Pair both windows to approve here. You can still approve on desktop."));
        shot(&mut s, "setup", width);

        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.attach_signed_review("desktop", "my_mac");
            cx.notify();
        });
        s.draw();
        assert!(s.visible("Approve on desktop") && s.visible("Paired with desktop"));
        shot(&mut s, "ready", width);

        s.hit("Approve on desktop");
        assert!(s.visible("Approving…") && s.visible("Checking a41bc27…"));
        shot(&mut s, "busy", width);

        if width == 1198 {
            s.shell.update(&mut s.app, |shell, cx| {
                shell.machines.signed_pull_disconnect();
                cx.notify();
            });
            s.draw();
            assert!(s.visible("Checking whether desktop saved your approval…"));
            shot(&mut s, "unknown", width);
        }

        s.shell.update(&mut s.app, |shell, cx| {
            shell
                .machines
                .signed_pull_outcome(docket_core::remote::Outcome::Confirmed {
                    address: None,
                    at: "2026-12-17T14:32:00Z".into(),
                    version: "rev-1".into(),
                    notice: docket_core::remote::Notice::None,
                });
            cx.notify();
        });
        s.draw();
        assert!(s.visible("Approved from my_mac · a41bc27 · 14:32 UTC"));
        shot(&mut s, "receipt", width);

        if width == 1198 {
            capture_signed_refusals(&mut s, width, dir.as_deref());
        }
    }
}

fn capture_signed_refusals(s: &mut Session, width: u16, dir: Option<&std::path::Path>) {
    for (name, outcome) in [
        (
            "stale",
            docket_core::remote::Outcome::Changed {
                reason: "Version changed".into(),
            },
        ),
        (
            "expired",
            docket_core::remote::Outcome::Refused {
                reason: "Request expired. Refresh and approve again.".into(),
            },
        ),
        (
            "unpaired",
            docket_core::remote::Outcome::Refused {
                reason: "Pairing ended.".into(),
            },
        ),
    ] {
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.signed_pull_reset();
            shell.machines.attach_signed_review("desktop", "my_mac");
            cx.notify();
        });
        s.draw();
        s.hit("Approve on desktop");
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.signed_pull_outcome(outcome);
            cx.notify();
        });
        s.draw();
        if let Some(root) = dir {
            capture(s, &root.join(format!("after-{name}-{width}.png")));
        }
    }
}
