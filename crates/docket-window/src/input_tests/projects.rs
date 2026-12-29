use super::*;
use crate::pulls::tests::{SAMPLE, stub};

mod order;
mod project_type;
mod settings;

fn projects(width: f32, total: usize) -> Session {
    let mut s = Session::sized(width, 689.);
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().expect("model");
        for n in 2..total {
            let path = s.dir.path().join(format!("project-{n:02}"));
            fs::create_dir_all(path.join("tickets")).expect("tickets");
            model.add_repo(docket_core::Repository::load(&path).expect("project"));
        }
    });
    s.draw();
    s
}

pub(super) fn capture(s: &mut Session, name: &str) {
    let Some(dir) = std::env::var_os("DOCKET_PICKER_SHOTS") else {
        return;
    };
    s.save_offscreen_fixture(dir, name);
}

#[test]
fn control_keeps_the_ticket_project_until_repo_selection() {
    use docket_wire::{Action, Request};
    let mut s = projects(658., 5);
    s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(Action::AllProjects));
    });
    s.draw();
    let state = s.state();
    assert!(state.all_projects);
    assert_eq!(state.repo.as_deref(), Some("alpha"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(Action::Repo("beta".into())));
    });
    s.draw();
    assert!(!s.state().all_projects);
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
}

fn three_projects(width: f32) -> Session {
    let dir = tempfile::tempdir().expect("scratch");
    let mut shell = Shell::empty(Some(Journal(dir.path().to_owned())));
    let mut model = Model::default();
    for name in ["gamma", "alpha", "beta"] {
        let root = dir.path().join(name);
        let tickets = root.join("tickets");
        fs::create_dir_all(&tickets).expect("tickets");
        {
            assert!(
                std::process::Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(&root)
                    .status()
                    .expect("git")
                    .success()
            );
        }
        let template = COMPLETE;
        for (file, text) in [
            (
                "test-1",
                template
                    .replace("type: task", "type: epic")
                    .replace("Read me", "Prepare release"),
            ),
            (
                "test-1.1",
                template
                    .replace("test-1", "test-1.1")
                    .replace("parent: null", "parent: test-1")
                    .replace("Read me", "Check release notes"),
            ),
            (
                "test-2",
                template
                    .replace("test-1", "test-2")
                    .replace("status: open", "status: deferred")
                    .replace("Read me", "Archive old builds")
                    + "\n## Notes\n- 2026-12-13 owner: Backlog\n",
            ),
        ] {
            let file = file.replace("test", name);
            fs::File::create_new(tickets.join(format!("{file}.md")))
                .expect("new ticket")
                .write_all(text.replace("test-", &format!("{name}-")).as_bytes())
                .expect("write");
        }
        model.add_repo(docket_core::Repository::load(&root).expect("load"));
    }
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, width, 689.);
    s.hit("Project picker");
    s.draw();
    s.list_key("enter");
    s.draw();
    if width < 800. {
        s.hit("Tickets");
        s.draw();
    }
    s
}

#[test]
fn ticket_filter_clicks() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 689.);
        for label in ["Blocked only", "Show Done"] {
            let check = format!("{label} check");
            s.hit(label);
            assert!(s.visible(&check));
            s.hit(label);
            assert!(!s.visible(&check));
        }
        let root = s.dir.path().join("alpha");
        let mut repo = docket_core::Repository::load(&root).unwrap();
        repo.edit_go("test-1", true, Some(docket_core::Role::Owner))
            .unwrap();
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().repos[0] = repo.into();
            shell.graph.invalidate();
            cx.notify();
        });
        s.draw();
        s.hit("Blocked only");
        s.hit("Clear filters");
        assert!(s.visible("Blocked only"));
        assert!(!s.visible("Blocked only check"));
        let mut s = three_projects(width);
        s.hit("List");
        s.draw();
        for label in [
            "Blocked",
            "Building",
            "Stuck",
            "Finishing up",
            "On deck",
            "Needs your approval",
        ] {
            s.hit(&format!("List status {label}"));
            s.draw();
        }
        assert!(!s.visible("Section alpha"));
        s.hit("List status Done");
        s.draw();
        s.hit("Status");
        s.draw();
        assert!(s.visible("Section alpha"));
        s.hit("Clear filters");
        s.draw();
        assert!(s.visible("Section alpha"));
        for label in ["Age", "Last change", "Priority"] {
            s.hit(label);
            s.draw();
        }
        s.hit("Graph");
        s.draw();
        for label in ["Active", "Cross-blocked", "Idle", "Finished", "All"] {
            s.hit(label);
            s.draw();
            assert_eq!(s.state().graph_filter, Some(label.to_ascii_lowercase()));
        }
    }
}

#[test]
fn grouped_finders() {
    for (width, label) in [(658., "658"), (1198., "1198")] {
        let mut s = three_projects(width);
        for tab in ["Board", "List", "Timeline", "Backlog tab", "Graph"] {
            s.hit(tab);
            s.draw();
            assert!(s.state().all_projects, "{label} {tab}");
            capture(&mut s, &format!("{label}-{tab}"));
            assert!(s.visible("Section alpha"), "{label} {tab}");
            let first = s.bounds("Section alpha");
            assert_eq!(first.left(), px(23.), "{label} {tab}");
            assert!(
                first.top() < s.bounds("Section beta").top(),
                "{label} {tab}"
            );
            if tab == "List" {
                s.shell.update(&mut s.app, |shell, cx| {
                    shell
                        .list_scroll
                        .scroll_to_item(8, gpui::ScrollStrategy::Top);
                    cx.notify();
                });
                s.draw();
            }
            assert!(s.visible("Section gamma"), "{label} {tab}");
        }
        assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
        s.hit("tile-alpha-1");
        s.draw();
        assert_eq!(s.state().epic.as_deref(), Some("alpha-1"));
        s.side(gpui::NavigationDirection::Back);
        assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
        s.side(gpui::NavigationDirection::Forward);
        assert_eq!(s.state().epic.as_deref(), Some("alpha-1"));
        s.hit("gamma");
        s.draw();
        assert!(!s.state().all_projects);
        assert_eq!(s.state().tickets, "Dashboard");
    }
}

#[test]
fn grouped_board_mixes_lanes_and_epic_tiles() {
    let mut s = three_projects(1198.);
    docket_core::Repository::write(&s.dir.path().join("beta"), |repo| {
        let mut done = proposed_task(repo, "Published".into(), Some("beta-1".into()))?;
        done.blocked_by.push("beta-1.1".into());
        done.transition(docket_core::status::Event::Close, "2026-12-14");
        done.close_reason = Some("Done".into());
        Ok(done)
    })
    .unwrap();
    let root = s.dir.path().join("alpha");
    for n in [3, 4] {
        for suffix in ["", ".1"] {
            let source = root.join(format!("tickets/alpha-1{suffix}.md"));
            let text = fs::read_to_string(source)
                .expect("template")
                .replace("alpha-1", &format!("alpha-{n}"));
            fs::File::create_new(root.join(format!("tickets/alpha-{n}{suffix}.md")))
                .expect("new")
                .write_all(text.as_bytes())
                .expect("ticket");
        }
    }
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        for name in ["gamma", "alpha", "beta"] {
            model.add_repo(docket_core::Repository::load(&s.dir.path().join(name)).expect("load"));
        }
        shell.model = Some(model);
        shell.graph.invalidate();
        cx.notify();
    });
    s.draw();
    assert!(s.visible("beta-1.1"));
    assert!(s.visible("board beta-1.1 · Needs your approval"));
    assert!(!s.visible("alpha-1.1"));
    s.hit("tile-alpha-1");
    s.draw();
    assert!(s.visible("alpha-1.1"));
    s.hit("Epic map");
    s.draw();
    assert!(s.visible("Section beta"));
}

#[test]
fn grouped_board_reader_keeps_its_checkout_through_history() {
    let mut s = three_projects(1198.);
    s.hit("alpha-1.1");
    s.draw();
    assert_eq!(s.state().ticket_selection.as_deref(), Some("alpha-1.1"));
    s.side(gpui::NavigationDirection::Back);
    s.side(gpui::NavigationDirection::Forward);
    s.reader_action("Approve");
    assert!(s.dir.path().join("alpha/.git/docket/go/alpha-1.1").exists());
    assert!(!s.dir.path().join("gamma/.git/docket/go/alpha-1.1").exists());
    s.hit("Undo Go");
    assert!(!s.dir.path().join("alpha/.git/docket/go/alpha-1.1").exists());
}

#[test]
fn grouped_backlog_writes_to_the_row_checkout() {
    let mut s = three_projects(1198.);
    s.hit("Backlog tab");
    s.draw();
    s.hit("backlog Approve alpha-2");
    s.draw();
    for name in ["alpha", "beta", "gamma"] {
        let repo = docket_core::Repository::load(&s.dir.path().join(name)).expect("load");
        let ticket = repo.get(&format!("{name}-2")).expect("ticket");
        assert_eq!(ticket.own_go().is_some(), name == "alpha");
    }
}

const REST: [&str; 7] = [
    "atlas",
    "beacon",
    "relay",
    "studio",
    "form-engine-playground",
    "docs",
    "orbit",
];

fn overflow_names(width: f32) -> [&'static str; 7] {
    [
        if width < 860. {
            "atlas"
        } else {
            "observatory-infrastructure-dashboard"
        },
        "analytics-console",
        "build-automation",
        "form-engine-playground",
        "customer-account-service",
        "notification-delivery-api",
        "docs",
    ]
}

fn seven_projects(width: f32, names: [&str; 7], first_waiting: usize) -> Session {
    let mut s = Session::sized(width, 689.);
    s.ask(None);
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        let sample = model.questions.remove(&s.dir.path().join("alpha")).unwrap();
        model.repos.clear();
        for name in names {
            let root = s.dir.path().join(name);
            fs::create_dir_all(root.join("tickets")).unwrap();
            model.add_repo(docket_core::Repository::load(&root).unwrap());
        }
        for (name, n) in names.iter().skip(first_waiting).zip([3, 2, 1]) {
            model.questions.insert(
                s.dir.path().join(name),
                sample.iter().cycle().take(n).cloned().collect(),
            );
        }
        cx.notify();
    });
    s.draw();
    s.hit("Project picker");
    s.draw();
    for name in &names[1..3] {
        s.hit(&format!("Pin {name}"));
        s.draw();
    }
    s.list_key("escape");
    s.draw();
    s
}

fn assert_project_mark(s: &mut Session, frame: &str, name: &str) {
    let monogram = crate::theme::Theme::monogram(name);
    let mark = s.bounds(&format!("project mark {name} {monogram}"));
    // Hit targets measure inside the 1px border of the 22x18 badge.
    assert_eq!(mark.size.width, px(20.));
    assert!(s.bounds(frame).contains(&mark.center()), "{frame}: {name}");
}

#[test]
fn project_marks_in_shortcuts_picker_and_menu() {
    for width in [658., 1198.] {
        let mut s = seven_projects(width, REST, 1);
        capture(&mut s, &format!("rest-{width}"));
        for name in &REST[1..4] {
            assert_project_mark(&mut s, name, name);
        }
        for name in &REST[4..] {
            assert!(!s.visible(name));
        }
        assert_project_mark(&mut s, "atlas", "atlas");
        s.hit("Project picker");
        s.assert_menu_stays_open("Choose atlas");
        capture(&mut s, &format!("menu-{width}"));
        for name in REST {
            assert_project_mark(&mut s, &format!("Choose {name}"), name);
        }
        assert!(!s.visible("project mark All projects AP"));
        s.hit("All projects");
        s.draw();
        assert!(!s.visible("project mark All projects AP"));
    }
}

#[test]
fn small_project_picker_marks_only_a_named_project() {
    for width in [658., 1198.] {
        let mut s = projects(width, 2);
        assert_project_mark(&mut s, "repo frame alpha", "alpha");
        for name in ["alpha", "beta"] {
            let button = s.bounds(&format!("repo frame {name}"));
            assert!(button.contains(&s.bounds(name).center()));
            assert!(button.right() <= s.bounds("Project picker").left());
        }
        s.shell.update(&mut s.app, |shell, cx| {
            shell
                .model
                .as_mut()
                .unwrap()
                .parked
                .insert(s.dir.path().join("alpha"));
            cx.notify();
        });
        s.draw();
        assert!(s.visible("Project picker"));
        assert!(!s.visible("project mark alpha AL") && !s.visible("project mark Projects PR"));
    }
}

#[test]
fn project_marks_leave_room_for_overflow_and_shorten_long_names() {
    for (width, shown, more) in [
        (658., 2, "+3 more need you"),
        // The Pairing icon takes build-automation's room; it opens from "+3 more"
        // (`pinned_project_opens_from_more`).
        (1198., 1, "+3 more need you"),
    ] {
        let names = overflow_names(width);
        let mut s = seven_projects(width, names, 3);
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .machines
                .strip_fixture(&["laptop", "workbench", "long-machine-name"]);
        });
        s.draw();
        capture(&mut s, &format!("overflow-{width}"));
        let mut right = s.bounds("Project scroller").left();
        for name in &names[1..=shown] {
            assert_project_mark(&mut s, name, name);
            let button = s.bounds(name);
            assert!(right <= button.left());
            let text = s.bounds(&format!("project text {name}"));
            assert!(text.right() <= button.right());
            right = button.right();
        }
        assert!(s.bounds("project text analytics-console").size.width < px(100.));
        for name in names.iter().skip(shown.saturating_add(1)) {
            assert!(!s.visible(name), "{width} {name}");
        }
        assert_project_mark(&mut s, names[0], names[0]);
        assert!(right <= s.bounds(more).left());
        assert!(s.bounds(more).right() <= s.bounds("Project picker").left());
        assert!(s.bounds("Project picker").right() <= px(width));
    }
}

/// The pinned project the Pairing button leaves off the 1198 bar (docket-6wr) still opens
/// from "+3 more"; it waits on nobody, so it follows the waiting ones.
#[test]
fn pinned_project_opens_from_more() {
    let mut s = seven_projects(1198., overflow_names(1198.), 3);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .machines
            .strip_fixture(&["laptop", "workbench", "long-machine-name"]);
    });
    s.draw();
    s.opens_from_more("+3 more need you", "build-automation", false);
}

fn waiting_projects(width: f32) -> Session {
    let mut s = projects(width, 8);
    s.ask(None);
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().expect("model");
        let sample = model
            .questions
            .remove(&s.dir.path().join("alpha"))
            .expect("question");
        model.repos.drain(..2);
        for (name, count) in [("project-03", 1), ("project-05", 3), ("project-06", 2)] {
            model.questions.insert(
                s.dir.path().join(name),
                sample.iter().cycle().take(count).cloned().collect(),
            );
        }
        cx.notify();
    });
    s.draw();
    s
}

#[test]
fn parked_project_keeps_pulls_but_leaves_badges_and_questions() {
    for (width, label) in [(658., "658"), (1198., "1198")] {
        let mut s = Session::sized(width, 689.);
        let (store, id) = s.ask(None);
        let path = s.dir.path().join("config.toml");
        writeln!(
            fs::File::create_new(&path).unwrap(),
            "repos=['{0}/alpha','{0}/beta']",
            s.dir.path().display()
        )
        .unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.model.as_mut().unwrap().config_path = path;
        });
        stub(
            s.dir.path(),
            &format!("case \"$PWD\" in */alpha) echo '{SAMPLE}';; *) echo '[]';; esac"),
        );
        s.shell.update(&mut s.app, Shell::start_pulls);
        s.draw();
        s.draw();
        assert!(s.visible("repo 0 needs you 3"));
        capture(&mut s, &format!("{label}-before"));
        s.hit("Project picker");
        s.draw();
        s.hit("Park alpha");
        s.draw();
        s.hover_row("alpha");
        assert!(s.visible("Parked") && s.visible("Bring back alpha"));
        assert!(
            !s.visible("alpha")
                && !s.visible("alpha badge 3")
                && !s.visible("All projects badge 2")
        );
        capture(&mut s, &format!("{label}-parked"));
        s.hit("Choose alpha");
        s.draw();
        assert_eq!(s.state().repo.as_deref(), Some("alpha"));
        assert!(!s.visible("alpha"));
        s.hit("Project picker");
        s.draw();
        s.hit("All projects");
        s.draw();
        assert!(!s.visible("Question alpha"));
        s.shell.update(&mut s.app, |shell, _| {
            assert_eq!(shell.ticket_repos().len(), 1);
            assert!(shell.repo().is_some_and(|repo| repo.root.ends_with("beta")));
        });
        s.hit("Pull requests");
        s.draw();
        assert!(s.visible("Pull alpha #7"));
        capture(&mut s, &format!("{label}-pulls"));
        s.hit("Project picker");
        s.draw();
        s.hit("Bring back alpha");
        s.draw();
        assert!(s.visible("needs you alpha") && !s.visible("Parked"));
        assert!(store.show(&id).unwrap().header.answer.is_none());
    }
}

#[test]
fn one_needs_you_count_opens_the_breakdown() {
    for width in [658., 1198.] {
        for mode in ["dark", "light"] {
            let mut s = Session::sized(width, 689.);
            s.ask(None);
            let root = s.dir.path().join("alpha");
            let steps = docket_core::steps::Steps::open(&root).unwrap();
            steps
                .create(None, "Check the preview", "Publish it", None, "t99")
                .unwrap();
            stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
            s.shell.update(&mut s.app, |shell, cx| {
                let model = shell.model.as_mut().unwrap();
                model.steps.insert(root, steps.list().unwrap());
                if mode == "light" {
                    model.theme = crate::theme::Theme::parse(
                        "background='#ffffff'\nforeground='#202030'\nlighter_background='#eeeeff'\nselection='#ddddee'\nlight_foreground='#454555'\naccent='#2154aa'\nyellow='#865000'\nred='#ad2350'\ngreen='#006644'\nblue='#334488'",
                    )
                    .pinned();
                }
                shell.start_pulls(cx);
            });
            s.draw();
            s.draw();
            capture(&mut s, &format!("{width}-{mode}"));
            assert!(
                !s.visible("alpha badge 4"),
                "picker repeats the direct count"
            );
            s.hit("repo 0 needs you 4");
            s.draw();
            capture(&mut s, &format!("{width}-{mode}-details"));
            assert!(s.visible("Approve"));
            s.hit("Needs you");
            s.assert_desk_count(4);
            for group in [
                "Questions 1",
                "Your steps 1",
                "Pull requests 1",
                "Go approvals 1",
            ] {
                s.bounds(group);
            }
            s.hit("beta");
            s.hit("Project picker");
            s.draw();
            assert!(!s.visible("alpha badge 1"));
            s.hit("alpha badge 4");
            s.draw();
            assert_eq!(s.state().repo.as_deref(), Some("alpha"));
            assert!(s.visible("Approve") && !s.visible("Choose alpha"));
        }
    }
}

#[test]
fn mergeable_pull_uses_the_ready_colour() {
    let mut s = Session::sized(658., 689.);
    s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, Shell::start_pulls);
    s.draw();
    s.draw();
    s.hit("needs you alpha");
    s.draw();
    assert!(s.visible("Approve"));
    let colors = s.window_theme().colors;
    let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    let [_, ready, _] = colors;
    let [_, r, g, b] = ready.to_be_bytes();
    // Count the vertical card stripe, not a connection dot in the header.
    assert!(
        frame
            .rows()
            .filter(|row| row.clone().any(|p| p.0 == [r, g, b]))
            .count()
            > 80
    );
}

#[test]
fn wide_project_badges() {
    let mut s = waiting_projects(1198.);
    capture(&mut s, "1198-badges");
    let mut left = px(0.);
    for (name, index, count) in [
        ("project-05", 3, 3),
        ("project-06", 4, 2),
        ("project-03", 1, 1),
    ] {
        let button = s.bounds(name);
        assert!(button.origin.x >= left);
        assert!(
            button.contains(
                &s.bounds(&format!("repo {index} needs you {count}"))
                    .center()
            )
        );
        left = button.right();
    }
    assert!(left <= s.bounds("Project picker").origin.x);
    for name in ["project-05", "project-06", "project-03"] {
        s.hit(name);
        s.draw();
        assert_eq!(s.state().repo.as_deref(), Some(name));
        assert!(s.visible(name));
    }
}

#[test]
fn parked_pin_does_not_take_a_shortcut_or_overflow_slot() {
    for width in [658., 1198.] {
        let mut s = waiting_projects(width);
        s.hit("Project picker");
        s.draw();
        s.hit("Pin project-05");
        s.list_key("escape");
        s.shell.update(&mut s.app, |shell, cx| {
            let model = shell.model.as_mut().unwrap();
            model.parked.insert(s.dir.path().join("project-05"));
            cx.notify();
        });
        s.draw();
        assert!(!s.visible("project-05"));
        assert!(s.visible("project-06"));
        assert!(!s.visible("+2 more need you"));
    }
}

#[test]
fn narrow_project_badges() {
    let mut s = waiting_projects(658.);
    capture(&mut s, "658-badges");
    assert!(s.bounds("project-02").right() <= s.bounds("Project picker").left());
    assert!(s.bounds("Project picker").right() <= px(658.));
    assert!(!s.visible("Global coordinator: Herdr offline"));
    let top = s.bounds("project-05");
    assert!(top.contains(&s.bounds("repo 3 needs you 3").center()));
    assert!(top.origin.x >= px(0.) && top.right() <= s.bounds("project-06").origin.x);
    assert!(s.bounds("project-06").right() <= s.bounds("project-03").left());
    let mut s = waiting_projects(520.);
    let more = "+3 more need you";
    assert!(s.visible("All projects tab"));
    assert!(!s.visible("project-05"));
    assert!(s.bounds("Project picker").right() <= px(520.));
    assert!(s.bounds(more).right() <= s.bounds("Project picker").origin.x);
    s.hit(more);
    s.draw();
    capture(&mut s, "520-overflow");
    assert!(s.bounds("Choose project-05").bottom() <= s.bounds("Choose project-06").origin.y);
    assert!(s.bounds("Choose project-06").bottom() <= s.bounds("Choose project-03").origin.y);
    assert!(s.bounds("Choose project-03").bottom() <= s.bounds("All projects").origin.y);
    s.list_key("enter");
    assert_eq!(s.state().repo.as_deref(), Some("project-05"));
}

#[test]
fn quiet_pin_precedes_waiting_projects() {
    let mut s = waiting_projects(1198.);
    s.hit("Project picker");
    s.draw();
    s.hit("Pin project-04");
    s.list_key("escape");
    assert!(s.bounds("project-04").right() <= s.bounds("project-05").origin.x);
    s.hit("project-04");
    assert_eq!(s.state().repo.as_deref(), Some("project-04"));
}

#[test]
fn twenty_projects() {
    for (width, label) in [(658., "658"), (1198., "1198")] {
        let mut s = projects(width, 20);
        capture(&mut s, &format!("{label}-closed"));
        s.hit("Project picker");
        s.draw();
        capture(&mut s, &format!("{label}-open"));
        s.list_key("1");
        s.list_key("9");
        assert!(!s.visible("Pin project-18"));
        capture(&mut s, &format!("{label}-filtered"));
        s.hit("Pin project-19");
        s.draw();
        s.list_key("escape");
        s.shell.update(&mut s.app, |shell, _| {
            shell.picker = crate::view::Picker::load(shell.journal.as_ref());
        });
        s.draw();
        capture(&mut s, &format!("{label}-pinned"));
        s.hit("project-19");
        assert_eq!(s.state().repo.as_deref(), Some("project-19"));
        s.hit("Project picker");
        s.draw();
        s.list_key("1");
        s.list_key("9");
        s.hit("Unpin project-19");
        s.list_key("backspace");
        s.list_key("backspace");
        s.list_key("down");
        s.list_key("enter");
        assert_eq!(s.state().repo.as_deref(), Some("alpha"));
        assert!(!s.visible("project-19"));
        s.hit("Project picker");
        s.draw();
        for _ in 0..20 {
            s.list_key("down");
        }
        let last = s.bounds("Choose project-19");
        assert!(last.bottom() < px(620.));
        s.list_key("enter");
        assert_eq!(s.state().repo.as_deref(), Some("project-19"));
    }
}

#[test]
fn all_projects_restores_the_project_card_and_draft() {
    use gpui::EntityInputHandler;
    let mut s = projects(1198., 5);
    let (_, id) = s.ask(None);
    s.hit("question badge");
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                input.replace_text_in_range(None, "unfinished", w, cx);
            });
        })
        .expect("draft");
    s.hit("beta");
    let listing = SAMPLE.replace("alpha", "beta").replace(
        r#""body":"""#,
        &format!(r#""body":"{}""#, "Read me.\\n\\n".repeat(50)),
    );
    stub(s.dir.path(), &format!("printf '%s' '{listing}'"));
    s.hit("Pull requests");
    s.draw();
    s.hit("pull title slot");
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.pull_card.set_offset(point(px(0.), px(-60.)));
    });
    s.draw();
    s.hit("Project picker");
    s.draw();
    s.hit("All projects");
    s.draw();
    s.hit("Questions");
    s.draw();
    s.hit("Question alpha");
    s.draw();
    s.shell.update(&mut s.app, |shell, cx| {
        assert_eq!(shell.inbox.editors[&id].read(cx).text, "unfinished");
    });
    s.hit("beta");
    s.draw();
    assert!(!s.state().all_projects);
    assert_eq!(s.state().decisions, "PullReading");
    s.shell.update(&mut s.app, |shell, _| {
        assert_eq!(shell.scroll.pull_card.offset().y, px(-60.));
    });
    s.hit("alpha");
    s.draw();
    assert_eq!(s.state().question.as_ref(), Some(&id));
    s.shell.update(&mut s.app, |shell, cx| {
        assert_eq!(shell.inbox.editors[&id].read(cx).text, "unfinished");
    });
}

#[test]
fn all_projects_question_opens_its_own_ticket_for_approval() {
    for (width, link) in [(658., "evidence"), (1198., "question ticket test-1.1")] {
        let mut s = projects(width, 5);
        let (_, id) = s.ask(None);
        s.hit("beta");
        s.hit("Project picker");
        s.hit("All projects");
        s.hit(&format!("decision alpha {id}"));
        s.hit(link);
        assert!(s.state().all_projects);
        s.bounds("reader Not decided");
        s.reader_action("Approve");
        s.bounds("reader Approved");
        for project in ["alpha", "beta"] {
            let repo = docket_core::Repository::load(&s.dir.path().join(project)).unwrap();
            assert_eq!(
                repo.get("test-1.1").unwrap().own_go().is_some(),
                project == "alpha"
            );
        }
        s.hit("Undo Go");
        s.hit("Close");
        s.bounds(if width < 860. {
            "Back to list"
        } else {
            "desk queue tab"
        });
    }
}

#[test]
fn all_projects_keeps_ticket_project_and_routes_decisions() {
    let mut s = projects(1198., 5);
    let (store, id) = s.ask(None);
    s.hit("beta");
    s.draw();
    s.hit("Project picker");
    s.draw();
    s.hit("All projects");
    s.draw();
    assert!(s.state().all_projects);
    s.hit("Questions");
    capture(&mut s, "all-questions");
    s.copy_number("test-1.1");
    s.hit("Question alpha");
    s.draw();
    s.hit("Accept");
    assert!(store.show(&id).expect("answer").header.answer.is_some());
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    s.hit("alpha");
    s.draw();
    fs::File::create_new(s.dir.path().join("beta/docket.toml"))
        .expect("config")
        .write_all(b"prefix='test'\n")
        .expect("write");
    let beta = SAMPLE.replace("alpha", "beta");
    stub(
        s.dir.path(),
        &format!("case \"$PWD\" in */beta) echo '{beta}';; *) echo '{SAMPLE}';; esac"),
    );
    s.hit("Project picker");
    s.draw();
    s.hit("All projects");
    s.draw();
    s.hit("Pull requests");
    s.draw();
    assert!(s.visible("Pull alpha #7"));
    capture(&mut s, "all-pulls");
    s.copy_number("test-1.1");
    s.hit("Pull beta #7");
    s.draw();
    capture(&mut s, "beta-pull");
    s.hit("Close");
    s.draw();
    let approve = s.bounds("Approve").center();
    assert!(s.bounds("Pull beta #7").contains(&approve));
    s.hit("Approve");
    s.draw();
    assert_eq!(s.state().decisions, "Pulls");
    let other = docket_core::question::Questions::open(&s.dir.path().join("beta")).expect("beta");
    assert_approved(&other, "https://github.com/demo/beta/pull/7", HEAD);
    let alpha = docket_core::pull::receipt::Store::local(ALPHA_PULL, store.root(), false).unwrap();
    assert_ne!(
        alpha.check(HEAD),
        docket_core::pull::receipt::Verdict::OwnerApproved
    );
    assert_eq!(store.list().expect("alpha").len(), 1);
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
}
