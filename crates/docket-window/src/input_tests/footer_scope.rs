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
const LONG_TITLE: &str = "Keep keyboard focus on the last active project when switching workspaces";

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
    let (shell, dir) = footer_fixture(title);
    Session::with_shell(shell, dir, width, 684.)
}

fn footer_fixture(title: &str) -> (Shell, tempfile::TempDir) {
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
    (shell, dir)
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
    let configure =
        configure_coordinators(s.dir.path().join("docket"), repo_live, scope_live, ticket);
    s.shell.update(&mut s.app, configure);
    s.draw();
    s
}

fn configure_coordinators(
    root: std::path::PathBuf,
    repo_live: bool,
    scope_live: bool,
    ticket: &str,
) -> impl FnOnce(&mut Shell, &mut gpui::Context<Shell>) {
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
    let ticket = ticket.to_owned();
    move |shell, cx| {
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
        shell.selected = Some(ticket);
        cx.notify();
    }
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
    let mut s = configured(fixture_with_title(658., LONG_TITLE), true, false, EPIC);
    let label = format!("Start {LONG_TITLE} coordinator");
    one_row(
        &mut s,
        &["Focus repo coordinator + chat", &label, "1 stalled"],
    );
    let root = s.dir.path().join("docket");
    s.hit(&label);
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
fn long_initiative_title_shortens_at_658_without_moving_repo_action() {
    if !isolated("long_initiative_title_shortens_at_658_without_moving_repo_action") {
        return;
    }
    let label = format!("Focus {LONG_TITLE} coordinator");
    let mut s = configured(fixture_with_title(658., LONG_TITLE), true, true, EPIC);
    one_row(
        &mut s,
        &[
            "Focus repo coordinator + chat",
            &label,
            "1 stalled",
            "checkins trigger",
            "running status",
            "build indicator",
        ],
    );
    assert!(s.visible("1 running"));
    assert!(s.bounds(&label).size.width < gpui::px(510.));
    hover(&mut s, &label, &format!("{label} · Own coordinator · Live"));
    let panel = s.bounds("footer panel");
    assert!(s.bounds("Focus repo coordinator + chat").left() < panel.left() + gpui::px(12.));
}

#[test]
fn condensed_footer_keeps_full_accessible_button_names() {
    use gpui::{TestAppContext, TestDispatcher, VisualTestContext, px, size};

    #[derive(serde::Deserialize)]
    struct Tree {
        nodes: std::collections::BTreeMap<String, Node>,
    }
    #[derive(serde::Deserialize)]
    struct Node {
        aria: Aria,
    }
    #[derive(serde::Deserialize)]
    struct Aria {
        role: String,
        label: Option<String>,
    }

    if !isolated("condensed_footer_keeps_full_accessible_button_names") {
        return;
    }
    let mut app = TestAppContext::build_with_text_system(
        TestDispatcher::new(0),
        None,
        docket_platform::headless_text_system(),
    );
    app.update(crate::theme::pin_input_font);
    let (shell, dir) = footer_fixture(LONG_TITLE);
    let window = app.open_window(size(px(658.), px(684.)), |_, _| shell);
    let configure = configure_coordinators(dir.path().join("docket"), true, true, EPIC);
    window
        .update(&mut app, |shell, _, cx| configure(shell, cx))
        .unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), &app);
    visual.simulate_accessibility_activation();
    let tree = visual.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window
            .debug_a11y_tree_json()
            .expect("rendered accessibility tree")
    });
    let tree: Tree = serde_json::from_str(&tree).unwrap();
    for label in [&format!("Focus {LONG_TITLE} coordinator"), "Check-ins"] {
        assert!(
            tree.nodes.values().any(|node| node.aria.role == "Button" && node.aria.label.as_deref() == Some(label)),
            "missing accessible button: {label}"
        );
    }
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

fn hide_stalled(s: &mut Session) {
    s.shell.update(&mut s.app, |shell, cx| {
        shell.live.as_mut().unwrap().insert("docket-map.1".into());
        cx.notify();
    });
    s.draw();
    assert!(!s.visible("stalled chip"));
}

fn checkins_text(s: &mut Session) -> bool {
    s.visible("0 enrolled") || s.visible("Check-ins: 0 enrolled")
}

#[test]
fn capacity_condenses_only_when_the_row_runs_out_of_room() {
    if !isolated("capacity_condenses_only_when_the_row_runs_out_of_room") {
        return;
    }
    let mut s = coordinator_fixture(859., false, false, "docket-map.5");
    assert!(checkins_text(&mut s));
    let boundary = (658..859)
        .rev()
        .find(|&width| {
            resize(&mut s, width);
            !checkins_text(&mut s)
        })
        .expect("the coordinator action and the stalled chip leave too little room by 658 px");
    assert!(s.visible("1 running"));
    hover(
        &mut s,
        "running status",
        "1 running in all projects · Approved work waits: limit reached",
    );
    hover(&mut s, "checkins trigger", "Check-ins: 0 enrolled");
    s.hit("build indicator");
    super::kit::key(&mut s, "escape");
    super::kit::key(&mut s, "shift-tab");
    super::kit::key(&mut s, "enter");
    assert!(s.visible("checkins popover"));
    super::kit::key(&mut s, "escape");
    resize(&mut s, boundary.saturating_add(1));
    assert!(checkins_text(&mut s));
    assert!(!s.visible("1 running"));
    resize(&mut s, boundary);
    hide_stalled(&mut s);
    assert!(
        checkins_text(&mut s),
        "without the stalled chip at {boundary}px"
    );
}

#[test]
fn long_repo_warning_leaves_room_for_both_actions() {
    if !isolated("long_repo_warning_leaves_room_for_both_actions") {
        return;
    }
    let mut s = configured(fixture_with_title(658., LONG_TITLE), true, true, EPIC);
    let root = s.dir.path().join("docket");
    s.shell.update(&mut s.app, |shell, cx| {
        let link = shell.model.as_mut().unwrap().routes.get_mut(&root).unwrap();
        link.stale.extend((1..=30).map(|n| format!("t{n:05}")));
        cx.notify();
    });
    s.draw();
    let label = format!("Focus {LONG_TITLE} coordinator");
    one_row(
        &mut s,
        &[
            "Focus repo coordinator + chat",
            &label,
            "1 stalled",
            "checkins trigger",
            "running status",
            "build indicator",
        ],
    );
    assert!(s.bounds(&label).size.width > gpui::px(108.));
}

#[test]
fn stalled_chip_leaves_epic_focus_clear_at_900() {
    if !isolated("stalled_chip_leaves_epic_focus_clear_at_900") {
        return;
    }
    let mut s = configured(fixture_with_title(900., LONG_TITLE), false, true, EPIC);
    one_row(
        &mut s,
        &[
            "Start repo coordinator + chat",
            &format!("Focus {LONG_TITLE} coordinator"),
            "1 stalled",
            "checkins trigger",
            "running status",
            "build indicator",
        ],
    );
}

#[test]
fn footer_controls_fit_throughout_the_supported_widths() {
    if !isolated("footer_controls_fit_throughout_the_supported_widths") {
        return;
    }
    for appearance in [Dark, Light] {
        for stalled in [false, true] {
            for (repo, epic) in [(false, false), (true, false), (true, true)] {
                let mut s = configured(
                    fixture_with_title(1198., LONG_TITLE),
                    false,
                    epic,
                    if epic { EPIC } else { "docket-map.5" },
                );
                s.shell.update(&mut s.app, |shell, cx| {
                    let model = shell.model.as_mut().unwrap();
                    model.theme = crate::theme::Theme::default()
                        .resolve(Some(appearance))
                        .pinned();
                    if !repo {
                        model.routes.clear();
                    }
                    cx.notify();
                });
                if !stalled {
                    hide_stalled(&mut s);
                }
                let epic_label = format!("Focus {LONG_TITLE} coordinator");
                let order = repo
                    .then_some("Start repo coordinator + chat")
                    .into_iter()
                    .chain(epic.then_some(epic_label.as_str()))
                    .chain(stalled.then_some("1 stalled"))
                    .chain(["checkins trigger", "running status", "build indicator"])
                    .collect::<Vec<_>>();
                for width in (658..=1198).rev() {
                    resize(&mut s, width);
                    one_row(&mut s, &order);
                    assert_eq!(s.visible("stalled chip"), stalled);
                }
            }
        }
    }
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

fn all_projects_session(width: u16) -> Session {
    let mut s = fixture(f32::from(width));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.show_all().unwrap();
        cx.notify();
    });
    s.draw();
    s
}

#[test]
fn all_projects_footer_controls_stay_inside_the_footer_from_600_to_1198() {
    for width in (600..=1198u16).filter(|w| w % 20 == 0 || (840..=1040).contains(w)) {
        let mut s = all_projects_session(width);
        let panel = s.bounds("footer panel");
        for label in ["running status", "build indicator", "docket: 2 of 3"] {
            let bounds = s.bounds(label);
            assert!(
                bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                "{width}px: {label} {bounds:?} outside the footer {panel:?}"
            );
        }
        let (running, limit, share) = (
            s.bounds("running status"),
            s.bounds("build indicator"),
            s.bounds("docket: 2 of 3"),
        );
        assert!(
            running.right() <= limit.left() && limit.right() <= share.left(),
            "{width}px: capacity controls overlap"
        );
    }
}

#[test]
fn all_projects_footer_uses_short_limit_wording_from_860_until_the_full_row_fits() {
    for (width, running, limit, gap) in [
        (858u16, "7 running", "Limit: 10", 3.),
        (860, "7 running", "Limit: 10", 8.),
        (900, "7 running", "Limit: 10", 8.),
        (914, "7 running", "Limit: 10", 8.),
        (1027, "7 running", "Limit: 10", 8.),
        (960, "7 running", "Limit: 10", 8.),
        (1028, RUNNING, LIMIT, 10.),
        (1198, RUNNING, LIMIT, 10.),
    ] {
        let mut s = all_projects_session(width);
        one_row(
            &mut s,
            &["2 stalled", running, limit, "docket: 2 of 3"],
        );
        // The tooltip always carries the full wording.
        hover(&mut s, "build indicator", LIMIT);
        if width < 1028 {
            let between = s.bounds("build indicator").left() - s.bounds(running).right();
            assert!(
                (f32::from(between) - gap).abs() <= 4.,
                "{width}px: gap {between:?}"
            );
        }
    }
}
