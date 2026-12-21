use super::*;
use docket_core::{Repository, Role, question::Action, steps::Steps};

fn fixture(width: f32, populated: bool) -> Session {
    let mut s = Session::sized(width, 820.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let (store, id) = s.ask(None);
    let answer = store
        .respond(&store.show(&id).unwrap(), Action::Accept)
        .unwrap()
        .question;
    let mut model = Model::default();
    for (name, ready, approved, steps, answers) in [
        ("alpha", 2usize, 9, 5, 3),
        ("beta", 1, 1, 1, 1),
        ("gamma", 0, 0, 0, 0),
    ] {
        let root = s.dir.path().join(name);
        let tickets = root.join("tickets");
        fs::create_dir_all(&tickets).unwrap();
        if name != "gamma" {
            for id in ["test-1", "test-1.1"] {
                fs::remove_file(tickets.join(format!("{id}.md"))).unwrap();
            }
        }
        if populated && ready > 0 {
            fs::File::create(root.join("docket.toml"))
                .unwrap()
                .write_all(b"prefix='test'\n")
                .unwrap();
            for n in (2..).take(ready.saturating_add(approved)) {
                fs::File::create_new(tickets.join(format!("test-{n}.md")))
                    .unwrap()
                    .write_all(COMPLETE.replace("test-1", &format!("test-{n}")).as_bytes())
                    .unwrap();
            }
            let mut repo = Repository::load(&root).unwrap();
            for n in (2..).take(approved) {
                repo.edit_go(&format!("test-{n}"), true, Some(Role::Owner))
                    .unwrap();
            }
            let store = Steps::open(&root).unwrap();
            for n in 0..steps {
                store
                    .create(
                        None,
                        &format!("Check preview {n}"),
                        "Publish it",
                        None,
                        "t99",
                    )
                    .unwrap();
            }
            model.questions.insert(
                root.clone(),
                (0..answers)
                    .map(|n| {
                        let mut q = answer.clone();
                        q.header.id = format!("test-q-{n}");
                        q
                    })
                    .collect(),
            );
        }
        model.add_repo(Repository::load(&root).unwrap());
    }
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.request(Request::Send(docket_wire::Action::Split(Some(48))));
    });
    s.draw();
    s.hit("Project picker");
    s.hit("All projects");
    if width > 1000. {
        s.hit("Backlog");
    }
    s
}

#[test]
fn hidden_decisions_share_the_narrow_tab_total() {
    for populated in [false, true] {
        let mut s = fixture(1198., populated);
        s.hit("Hide decisions");
        assert!(!s.visible("decision total 0"));
        assert_eq!(s.visible("decision total 9"), populated);
        if populated {
            let badge = s.bounds("decision total 9");
            let tool = s.bounds("Show decisions");
            assert!(badge.left() >= tool.left() && badge.right() <= tool.right() - px(36.));
            assert!(badge.top() >= tool.top() && badge.bottom() <= tool.bottom());
        }
        s.hit("Show decisions");
        assert!(!s.visible("decision total 9"));
    }
}

#[test]
fn choose_project_tabs() {
    for width in [658., 1198.] {
        let mut s = fixture(width, true);
        if width < 1000. {
            s.bounds("decision total 9");
        }
        s.bounds("repo 0 needs you 7");
        s.bounds("repo 1 needs you 2");
        s.hit("Project picker");
        s.bounds("All projects badge 9");
        s.hit("All projects");
        s.bounds("Needs you badge 9");
        s.bounds("Your steps 6");
        s.bounds("Go approvals 3");
        assert!(!s.visible("Questions 0"));
        s.hit("Done");
        assert!(!s.visible("Questions 4"));
        for (label, tab, first, second) in [
            ("Your steps", "steps", "5 steps", "1 step"),
            (
                "Work approvals",
                "approvals",
                "2 ready · 9 approved",
                "1 ready · 1 approved",
            ),
            ("Answered", "answered", "3 answers", "1 answer"),
        ] {
            s.hit(label);
            assert!(s.state().all_projects);
            s.bounds(match label {
                "Your steps" => "Choose a project to see your steps.",
                "Work approvals" => "Choose a project to review work approvals.",
                _ => "Choose a project to see answered questions.",
            });
            s.bounds("choice mark alpha");
            s.bounds("choice mark beta");
            s.bounds(&format!("choose alpha {first}"));
            s.bounds(&format!("choose beta {second}"));
            assert!(!s.visible("choose gamma"));
            if let Some(dir) = std::env::var_os("DOCKET_CHOOSE_AFTER") {
                s.save_offscreen_fixture(dir, &format!("{tab}-{width}"));
            }
            let before = s.state();
            s.hit("choose beta");
            assert_eq!(s.state().repo.as_deref(), Some("beta"));
            assert!(!s.state().all_projects);
            assert_eq!(s.state().decisions, before.decisions);
            assert_eq!(s.state().split_basis_points, before.split_basis_points);
            s.side_over(gpui::NavigationDirection::Back, "Needs you");
            assert!(s.state().all_projects);
            s.bounds("choose beta");
        }
    }
}

#[test]
fn chooser_keyboard() {
    for label in ["Your steps", "Work approvals", "Answered"] {
        for (width, project, key) in [
            (658., "alpha", "enter"),
            (658., "beta", "space"),
            (1198., "beta", "space"),
        ] {
            let mut s = fixture(width, true);
            s.hit(label);
            let tab = s.state().decisions;
            s.list_key("tab");
            if project == "beta" {
                s.list_key("tab");
            }
            s.list_key(key);
            assert!(!s.state().all_projects, "{label} {key}");
            assert_eq!(s.state().repo.as_deref(), Some(project));
            assert_eq!(s.state().decisions, tab);
            s.hit("Project picker");
            s.hit("All projects");
            assert_eq!(s.state().decisions, tab);
            s.bounds("choose beta");
        }
    }
}

#[test]
fn approved_only_is_reachable_without_a_pending_badge() {
    let mut s = fixture(658., true);
    let mut repo = Repository::load(&s.dir.path().join("beta")).unwrap();
    repo.edit_go("test-3", true, Some(Role::Owner)).unwrap();
    let mut model = Model::default();
    model.add_repo(repo);
    s.shell
        .update(&mut s.app, |shell, _| shell.model = Some(model));
    s.draw();
    assert!(!s.visible("Needs you badge 0"));
    s.hit("Done");
    s.bounds("Go approvals 2");
    s.hit("Work approvals");
    s.hit("choose beta 0 ready · 2 approved");
    s.bounds("Approved 2");
}

#[test]
fn chooser_empty() {
    let mut s = fixture(658., false);
    for (label, message) in [
        ("Your steps", "No open steps in any project."),
        (
            "Work approvals",
            "No work awaiting approval or approved in any project.",
        ),
        ("Answered", "No answered questions in any project."),
    ] {
        assert!(!s.visible("Needs you badge 0"));
        s.hit(label);
        s.bounds(message);
        assert!(!s.visible("choose alpha"));
    }
}

#[test]
fn chooser_targeted_routes() {
    use crate::Event;
    let mut s = fixture(658., true);
    s.shell.update(&mut s.app, |shell, _| {
        let step = shell.owner_rows(1).first().unwrap().id.clone();
        shell
            .decision_transition(Event::ShowSteps, Some(step))
            .unwrap();
    });
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert_eq!(s.state().decisions, "Steps");
    s.shell.update(&mut s.app, |shell, _| {
        shell.show_all().unwrap();
        shell
            .decision_transition(Event::ShowGo, Some("test-12".into()))
            .unwrap();
    });
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    assert_eq!(s.state().decisions, "Go");
    s.shell.update(&mut s.app, |shell, _| {
        shell.show_all().unwrap();
        shell
            .decision_transition(Event::ShowGo, Some("test-2".into()))
            .unwrap();
    });
    s.draw();
    assert!(s.state().all_projects);
    s.bounds("choose alpha");
    s.hit("needs you beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert_eq!(s.state().decisions, "Steps");
}
