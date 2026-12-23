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
    repo_with_title(root, prefix, "Atlas release")
}

fn repo_with_title(root: &Path, prefix: &str, title: &str) -> Repository {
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
        ("map", title, "epic", "open"),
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
        if kind != "epic" && suffix != "map.5" {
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
    fixture_with_title(width, "Atlas release")
}

fn fixture_with_title(width: f32, title: &str) -> Session {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("docket");
    let mut repo = repo_with_title(&root, "docket", title);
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
fn live_coordinators_are_named_side_by_side() {
    if !isolated("live_coordinators_are_named_side_by_side") {
        return;
    }
    let mut s = coordinator_fixture(1198., true, true, "docket-map.1");
    one_row(
        &mut s,
        &[
            "Focus repo coordinator + chat",
            "Focus Atlas release coordinator",
            "1 stalled",
        ],
    );
}

fn isolated(case: &str) -> bool {
    super::wake::isolated_case(case, &format!("input_tests::footer_scope::{case}"))
}

fn coordinator_fixture(width: f32, repo_live: bool, scope_live: bool, ticket: &str) -> Session {
    configured(fixture(width), repo_live, scope_live, ticket)
}

fn configured(mut s: Session, repo_live: bool, scope_live: bool, ticket: &str) -> Session {
    let root = s.dir.path().join("docket");
    let bin = std::env::temp_dir();
    let repo_row = if repo_live {
        r#",{"address":"t42","state":"live"},{"address":"t44","state":"live"}"#
    } else {
        ""
    };
    let scope_row = if scope_live {
        r#",{"address":"t43","state":"live"}"#
    } else {
        ""
    };
    crate::pulls::tests::stub(
        &bin,
        &format!(
            r#"
case "$1 $2" in
    'ls --json') echo '{{"terminals":[{{"address":"t99","state":"live"}}{repo_row}{scope_row}]}}' ;;
    'get t42'|'get t43'|'get t44')
        labels='"role":"coordinator"'
        case "$2" in
            t43) labels="$labels,"'"scope":"docket-map"' ;;
            t44) labels='"role":"owner-chat"' ;;
        esac
        echo '{{"address":"'"$2"'","state":"live","cwd":"{repo}","labels":{{'"$labels"'}},"foreground":{{"name":"pi","cwd":"{repo}"}},"status":{{"app":"pi","state":"idle"}}}}' ;;
    'get t99') echo '{{"address":"t99","state":"live","labels":{{}}}}' ;;
    *) exit 1 ;;
esac"#,
            repo = root.display()
        ),
    );
    fs::rename(bin.join("gh"), bin.join("hc")).unwrap();
    crate::pulls::tests::stub(
        &bin,
        "echo \"$*\" > \"$TMPDIR/launch\"; echo 'Fixture launch stopped.' >&2; exit 1",
    );
    let launcher = bin.join("fixture-launcher");
    fs::rename(bin.join("gh"), &launcher).unwrap();
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        model.routing.coordinator_start = Some(launcher);
        let snapshot = Ok(docket_core::herdr::window_snapshot().expect("fixture snapshot"));
        model.routes = model.routing.links(&snapshot);
        model.initiatives.insert(
            root.clone(),
            model
                .routing
                .initiative_links(&root, vec![EPIC.into()], &snapshot),
        );
        assert_eq!(
            model.routes[&root].route.own_address(),
            repo_live.then_some("t42")
        );
        assert_eq!(
            model.initiatives[&root][EPIC].route.own_address(),
            scope_live.then_some("t43")
        );
        // Atlas fixture has only the all-projects limit.
        let mut repo = Repository::load(&root).unwrap();
        repo.repo_limit = None;
        model.repos.clear();
        model.add_repo(repo);
        model.limits.global = Some(1);
        shell.builds = Some(vec!["docket-map.3".into()]);
        shell.live.as_mut().unwrap().insert("docket-map.2".into());
        shell.navigate(crate::Event::ShowList, cx);
        shell.selected = Some(ticket.into());
        cx.notify();
    });
    s.draw();
    s
}

#[test]
fn absent_coordinators_have_distinct_start_actions() {
    if !isolated("absent_coordinators_have_distinct_start_actions") {
        return;
    }
    let mut s = coordinator_fixture(1198., false, false, EPIC);
    one_row(
        &mut s,
        &[
            "Start repo coordinator + chat",
            "Start Atlas release coordinator",
            "1 stalled",
        ],
    );
}

#[test]
fn repo_absent_condenses_to_one_row_at_658() {
    if !isolated("repo_absent_condenses_to_one_row_at_658") {
        return;
    }
    let mut s = coordinator_fixture(658., false, true, EPIC);
    one_row(
        &mut s,
        &[
            "Start repo coordinator + chat",
            "Focus Atlas release coordinator",
            "1 stalled",
            "checkins trigger",
            "build indicator",
        ],
    );
    let root = s.dir.path().join("docket");
    s.hit("Start repo coordinator + chat");
    assert_eq!(
        fs::read_to_string(std::env::temp_dir().join("launch")).unwrap(),
        format!("--pair --focus {}\n", root.display())
    );
    s.bounds("Focus Atlas release coordinator");
}

#[test]
fn initiative_start_does_not_overlap_stalled() {
    if !isolated("initiative_start_does_not_overlap_stalled") {
        return;
    }
    let mut s = coordinator_fixture(658., true, false, EPIC);
    one_row(
        &mut s,
        &[
            "Focus repo coordinator + chat",
            "Start Atlas release coordinator",
            "1 stalled",
        ],
    );
    let root = s.dir.path().join("docket");
    s.hit("Start Atlas release coordinator");
    assert_eq!(
        fs::read_to_string(std::env::temp_dir().join("launch")).unwrap(),
        format!("{} --scope docket-map --focus\n", root.display())
    );
    s.bounds("Focus repo coordinator + chat");
}

#[test]
fn standalone_ticket_omits_initiative_action_without_moving_repo_action() {
    if !isolated("standalone_ticket_omits_initiative_action_without_moving_repo_action") {
        return;
    }
    let mut s = coordinator_fixture(658., true, false, EPIC);
    let label = "Focus repo coordinator + chat";
    let scoped = s.bounds(label);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.selected = Some("docket-map.5".into());
        cx.notify();
    });
    s.draw();
    assert_eq!(s.bounds(label).left(), scoped.left());
    assert!(!s.visible("scope action"));
    one_row(&mut s, &[label, "1 stalled", "build indicator"]);
}

#[test]
fn long_initiative_title_wraps_at_658_without_moving_repo_action() {
    if !isolated("long_initiative_title_wraps_at_658_without_moving_repo_action") {
        return;
    }
    let title = "Keep keyboard focus on the last active project when switching workspaces";
    let mut s = configured(fixture_with_title(658., title), true, true, EPIC);
    let panel = s.bounds("footer panel");
    let repo = s.bounds("Focus repo coordinator + chat");
    let initiative = s.bounds(&format!("Focus {title} coordinator"));
    let capacity = s.bounds("build indicator");
    for bounds in [
        repo,
        initiative,
        capacity,
        s.bounds("1 stalled"),
        s.bounds("checkins trigger"),
    ] {
        assert!(
            bounds.left() >= panel.left() && bounds.right() <= panel.right(),
            "{bounds:?} outside {panel:?}"
        );
        assert!(
            bounds.top() >= panel.top() && bounds.bottom() <= panel.bottom(),
            "{bounds:?} outside {panel:?}"
        );
    }
    assert!(repo.right() <= initiative.left() || repo.bottom() <= initiative.top());
    assert!(initiative.bottom() <= capacity.top());
    assert!(repo.left() < panel.left() + gpui::px(12.));
}

#[test]
fn highlighted_epic_keeps_capacity_available() {
    for width in [1198., 658.] {
        let mut s = fixture(width);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.navigate(crate::Event::ShowList, cx);
            shell.selected = Some(EPIC.into());
            cx.notify();
        });
        s.draw();
        let action = s.bounds("Start Atlas release coordinator");
        let stalled = s.bounds("2 stalled");
        assert!(action.right() <= stalled.left() || action.bottom() <= stalled.top());
        hover(&mut s, "running status", RUNNING);
        hover(&mut s, "build indicator", LIMIT);
        s.bounds("docket: 2 of 3");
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
                "Start repo coordinator + chat",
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
