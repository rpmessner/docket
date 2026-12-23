use super::{COMPLETE, Session};
use crate::{Shell, model::Model};
use docket_core::{
    Repository, Role,
    coordinator::global::Global,
    herdr::{Build, Snapshot, Turn},
};
use docket_platform::Appearance;
use gpui::{MouseMoveEvent, PlatformInput};
use std::{fs, io::Write, path::Path};

const EPIC: &str = "docket-map";
const RUNNING: &str = "7 running in all projects";
const LIMIT: &str = "Limit for all projects: 10";

fn repo(root: &Path, prefix: &str, stalled: bool) -> Repository {
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    writeln!(
        fs::File::create_new(root.join("docket.toml")).unwrap(),
        "prefix = '{prefix}'"
    )
    .unwrap();
    for (suffix, title, kind, status) in [
        ("map", "Harbour desk rollout", "epic", "open"),
        ("map.1", "Restore chart bookmarks", "task", "in_progress"),
        (
            "map.2",
            "Keep tide forecasts visible",
            "task",
            "in_progress",
        ),
        ("map.3", "Verify cached charts", "task", "in_progress"),
        ("map.4", "Add pier labels", "task", "in_progress"),
        ("map.5", "Export the weekly tide log", "task", "open"),
    ] {
        let id = format!("{prefix}-{suffix}");
        let status = if !stalled && matches!(suffix, "map.1" | "map.2") {
            "open"
        } else {
            status
        };
        let mut text = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", title)
            .replace("type: task", &format!("type: {kind}"))
            .replace("status: open", &format!("status: {status}"));
        if kind != "epic" {
            text = text.replace("parent: null", &format!("parent: {prefix}-map"));
        }
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    Repository::load(root).unwrap()
}

fn fixture(width: f32) -> Session {
    fixture_with_stalled(width, true)
}

fn fixture_with_stalled(width: f32, stalled: bool) -> Session {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("docket");
    let mut repo = repo(&root, "docket", stalled);
    if stalled {
        for id in ["docket-map.1", "docket-map.2"] {
            repo.edit_go(id, true, Some(Role::Owner)).unwrap();
        }
    }
    repo.repo_limit = Some(3);
    let mut model = Model::default();
    model.add_repo(repo);
    model.routing.repos = vec![root.clone()];
    model.routing.coordinator_start = Some("fixture-no-launch".into());
    let snapshot = Ok(Snapshot::default());
    model.routes = model.routing.links(&snapshot);
    model.initiatives.insert(
        root.clone(),
        model
            .routing
            .initiative_links(&root, vec![EPIC.into()], &snapshot),
    );
    model.global.route = Global::Global {
        address: "t1dx".into(),
    };
    model.limits.global = Some(10);
    let mut shell = Shell::empty(None);
    shell.model = Some(model);
    let mut snapshot = Snapshot::default();
    snapshot.builds = [
        "docket-map.3",
        "docket-map.4",
        "atlas-1",
        "atlas-2",
        "buoy-1",
        "buoy-2",
        "beacon-1",
    ]
    .map(String::from)
    .into();
    shell.set_builds(Ok(snapshot));
    shell.live = Some(["docket-map.3".into(), "docket-map.4".into()].into());
    if stalled {
        for (id, terminal) in [("docket-map.1", "t12"), ("docket-map.2", "t13")] {
            shell.terminals.insert(
                id.into(),
                Build {
                    terminal: terminal.into(),
                    turn: Turn::Ended,
                    gate: None,
                    usage_limit: None,
                },
            );
        }
    }
    Session::with_shell(shell, dir, width, 684.)
}

fn hover(s: &mut Session, label: &str, tip: &str) {
    let position = s.bounds(label).center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
    s.wait(1000);
    s.draw();
    s.bounds(&format!("Tooltip {tip}"));
}

fn footer_text(s: &mut Session, text: &str) {
    let panel = s.bounds("footer panel");
    s.app.update(|cx| {
        let layout = &cx.global::<super::TextTargets>().0[text];
        assert!(
            panel.contains(&layout.bounds().center()),
            "{text}: not in the footer"
        );
    });
}

fn one_row(s: &mut Session, labels: &[&str]) {
    let panel = s.bounds("footer panel");
    let mut left = panel.left();
    for label in labels {
        let bounds = s.bounds(label);
        assert!(
            bounds.left() >= left && bounds.right() <= panel.right(),
            "{label}: {bounds:?} outside {panel:?}"
        );
        assert!(
            u32::from(bounds.center().y.round()).abs_diff(u32::from(panel.center().y.round())) <= 1,
            "{label}: off the footer row"
        );
        left = bounds.right();
    }
}

#[test]
fn stalled_button_opens_only_the_counted_repos_stalled_filter() {
    for all in [false, true] {
        let mut s = fixture(1198.);
        let other = repo(&s.dir.path().join("atlas"), "atlas", true);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().add_repo(other);
            shell.view_all(None, docket_core::graph::State::Ready, cx);
            if all {
                shell.show_all().unwrap();
            }
            shell.navigate(crate::Event::ShowTimeline, cx);
        });
        s.draw();
        assert_ne!(s.state().screen, "List");
        assert_eq!(s.state().all_projects, all);
        hover(
            &mut s,
            "2 stalled",
            if all {
                "Show stalled tickets in docket"
            } else {
                "Show stalled tickets"
            },
        );
        s.hit("2 stalled");
        assert_eq!(s.state().screen, "List");
        assert_eq!(s.state().repo.as_deref(), Some("docket"));
        assert!(!s.state().all_projects);
        s.bounds("Status");
        s.bounds("List docket-map.1 Stalled");
        s.bounds("List docket-map.2 Stalled");
        assert!(!s.visible("List docket-map.3 Building"));
        assert!(!s.visible("List docket-map.5 Ready"));
        assert!(!s.visible("List atlas-map.1 Stalled"));
    }
}

#[test]
fn epic_footer_names_its_start_action() {
    for (width, running, limit) in [(1198., RUNNING, LIMIT), (658., "7 running", "Limit: 10")] {
        let mut s = fixture(width);
        let root = s.dir.path().join("docket");
        s.shell.update(&mut s.app, |shell, cx| {
            shell
                .model
                .as_mut()
                .unwrap()
                .routes
                .get_mut(&root)
                .unwrap()
                .route = docket_core::coordinator::Route::Label {
                address: "t42".into(),
            };
            shell.navigate(crate::Event::ShowList, cx);
            shell.selected = Some(EPIC.into());
            cx.notify();
        });
        s.draw();
        footer_text(&mut s, "Harbour desk rollout");
        s.bounds(if width < 700. {
            "shown Covered"
        } else {
            "shown Covered by the repo coordinator"
        });
        one_row(
            &mut s,
            &[
                "Start epic coordinator",
                "2 stalled",
                running,
                limit,
                "docket: 2 of 3",
            ],
        );
    }
}

fn focus_epic(s: &mut Session, snapshot: &std::io::Result<Snapshot>) {
    let root = s.dir.path().join("docket");
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        model.initiatives.insert(
            root.clone(),
            model
                .routing
                .initiative_links(&root, vec![EPIC.into()], snapshot),
        );
        shell.navigate(crate::Event::ShowList, cx);
        shell.selected = Some(EPIC.into());
        cx.notify();
    });
    s.draw();
}

fn live_epic_snapshot(s: &Session) -> std::io::Result<Snapshot> {
    let dir = std::env::temp_dir();
    writeln!(
        fs::File::create(dir.join("scoped"))?,
        "{}",
        s.dir.path().join("docket").display()
    )?;
    writeln!(fs::File::create(dir.join("scope-id"))?, "{EPIC}")?;
    docket_core::herdr::snapshot()
}

#[test]
fn stalled_chip_leaves_epic_focus_clear_at_900() {
    if !super::wake::isolated_case(
        "footer-epic-focus",
        "input_tests::footer_scope::stalled_chip_leaves_epic_focus_clear_at_900",
    ) {
        return;
    }
    let mut s = fixture(900.);
    let snapshot = live_epic_snapshot(&s);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().limits.global = Some(1);
        shell.builds = Some(vec!["docket-map.3".into()]);
    });
    focus_epic(&mut s, &snapshot);
    one_row(
        &mut s,
        &["Focus", "2 stalled", "checkins trigger", "build indicator"],
    );
}

fn full_capacity(s: &mut Session, appearance: Appearance) {
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        model.theme = crate::theme::Theme::default()
            .resolve(Some(appearance))
            .pinned();
        model.limits.global = Some(1);
        let crate::model::Health::Readable(repo) = &mut model.repos[0].health else {
            panic!("expected a readable fixture");
        };
        repo.repo_limit = None;
        shell.builds = Some(vec!["docket-map.3".into()]);
        cx.notify();
    });
    s.draw();
}

fn resize(s: &mut Session, width: u16) {
    s.app
        .update_window(s.handle.into(), |_, w, _| {
            w.resize(gpui::size(gpui::px(f32::from(width)), gpui::px(684.)));
        })
        .unwrap();
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    s.draw();
    assert_eq!(
        s.app
            .update_window(s.handle.into(), |_, w, _| w.viewport_size().width)
            .unwrap(),
        gpui::px(f32::from(width))
    );
}

const ALL_RUNNING_FULL: &str = "1 running in all projects · Approved work waits: limit reached";
const RUNNING_FULL: &str = "1 running · Approved work waits: limit reached";

fn has_checkins_text(s: &mut Session) -> bool {
    s.visible("Check-ins: 0 enrolled") || s.visible("0 enrolled")
}

#[test]
fn footer_condenses_both_labels_when_the_full_row_stops_fitting() {
    let mut s = fixture(1198.);
    full_capacity(&mut s, Appearance::Dark);
    assert!(has_checkins_text(&mut s) && s.visible(ALL_RUNNING_FULL));
    let first_condensed = (658..1198)
        .rev()
        .find(|&width| {
            resize(&mut s, width);
            !has_checkins_text(&mut s)
        })
        .expect("a full coordinator row must condense by 658 px");
    assert!(s.visible("1 running"));
    assert!(!s.visible(ALL_RUNNING_FULL) && !s.visible(RUNNING_FULL));
    hover(&mut s, "running status", ALL_RUNNING_FULL);
    hover(&mut s, "checkins trigger", "Check-ins: 0 enrolled");
    s.hit("build indicator");
    super::kit::key(&mut s, "escape");
    super::kit::key(&mut s, "shift-tab");
    super::kit::key(&mut s, "enter");
    assert!(s.visible("checkins popover"));
    super::kit::key(&mut s, "escape");
    resize(&mut s, first_condensed.saturating_add(1));
    assert!(has_checkins_text(&mut s));
    assert!(s.visible(ALL_RUNNING_FULL) || s.visible(RUNNING_FULL));
    let mut s = fixture_with_stalled(f32::from(first_condensed), false);
    full_capacity(&mut s, Appearance::Dark);
    assert!(!s.visible("stalled chip"));
    assert!(
        has_checkins_text(&mut s),
        "without the chip there is room at {first_condensed}px"
    );
    assert!(s.visible(ALL_RUNNING_FULL) || s.visible(RUNNING_FULL));
}

#[test]
fn local_footer_controls_fit_at_every_supported_width() {
    if !super::wake::isolated_case(
        "footer-width-sweep",
        "input_tests::footer_scope::local_footer_controls_fit_at_every_supported_width",
    ) {
        return;
    }
    for appearance in [Appearance::Dark, Appearance::Light] {
        for stalled in [false, true] {
            for coordinator in [None, Some("Start coordinator"), Some("Focus")] {
                let mut s = fixture_with_stalled(1198., stalled);
                full_capacity(&mut s, appearance);
                if coordinator == Some("Focus") {
                    let snapshot = live_epic_snapshot(&s);
                    focus_epic(&mut s, &snapshot);
                } else if coordinator.is_none() {
                    s.shell.update(&mut s.app, |shell, cx| {
                        shell.model.as_mut().unwrap().routes.clear();
                        cx.notify();
                    });
                }
                for width in (658..=1198).rev() {
                    resize(&mut s, width);
                    let order = coordinator
                        .into_iter()
                        .chain(stalled.then_some("2 stalled"))
                        .chain(["checkins trigger", "running status", "build indicator"])
                        .collect::<Vec<_>>();
                    one_row(&mut s, &order);
                    assert_eq!(s.visible("stalled chip"), stalled);
                    if coordinator == Some("Focus") {
                        footer_text(&mut s, "Harbour desk rollout");
                        s.bounds("shown Own coordinator · Live");
                    } else if coordinator.is_some() {
                        assert!(s.bounds("No coordinator").size.width >= gpui::px(81.));
                    }
                }
            }
        }
    }
}

#[test]
fn capacity_has_scope_at_both_footer_widths() {
    for (width, running, limit) in [(1198., RUNNING, LIMIT), (658., "7 running", "Limit: 10")] {
        let mut s = fixture(width);
        one_row(
            &mut s,
            &[
                "Start coordinator",
                "2 stalled",
                running,
                limit,
                "docket: 2 of 3",
            ],
        );
        if width < 700. {
            hover(&mut s, running, RUNNING);
            hover(&mut s, limit, LIMIT);
        }
        s.shell.update(&mut s.app, |shell, cx| {
            shell.show_all().unwrap();
            cx.notify();
        });
        s.draw();
        one_row(
            &mut s,
            &[
                "Global coordinator · Live",
                "Focus",
                "2 stalled",
                running,
                limit,
                "docket: 2 of 3",
            ],
        );
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().global.route = Global::Missing;
            cx.notify();
        });
        s.draw();
        footer_text(&mut s, "No global coordinator");
        one_row(
            &mut s,
            &[
                "Start global coordinator",
                "2 stalled",
                running,
                limit,
                "docket: 2 of 3",
            ],
        );
    }
}
