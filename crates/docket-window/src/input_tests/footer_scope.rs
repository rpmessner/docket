use super::{COMPLETE, Session};
use crate::{Shell, model::Model};
use docket_core::{
    Repository, Role,
    coordinator::global::Global,
    herdr::{Build, Snapshot, Turn},
};
use docket_platform::Appearance::{Dark, Light};
use gpui::{MouseMoveEvent, PlatformInput};
use std::{fs, io::Write, path::Path};

const EPIC: &str = "docket-map";
const RUNNING: &str = "7 running in all projects";
const LIMIT: &str = "Limit for all projects: 10";

fn repo(root: &Path, prefix: &str) -> Repository {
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
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("docket");
    let mut repo = repo(&root, "docket");
    for id in ["docket-map.1", "docket-map.2"] {
        repo.edit_go(id, true, Some(Role::Owner)).unwrap();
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
        let other = repo(&s.dir.path().join("atlas"), "atlas");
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

#[test]
fn full_stalled_label_fits_inside_button_at_both_footer_widths() {
    for (width, appearance) in [(1198., Dark), (658., Light)] {
        let mut s = fixture(width);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
            cx.notify();
        });
        s.draw();
        let button = s.bounds("stalled chip");
        s.app.update(|cx| {
            let label = &cx.global::<super::TextTargets>().0["stalled label"];
            assert_eq!(label.text(), "2 stalled");
            let text = label.bounds();
            assert!(
                text.left() >= button.left()
                    && text.right() <= button.right()
                    && text.top() >= button.top()
                    && text.bottom() <= button.bottom(),
                "{width}px {appearance:?}: label {text:?} outside button {button:?}"
            );
        });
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
