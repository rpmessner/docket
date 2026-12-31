use super::*;
use docket_core::{Repository, question::Action, steps::Steps};

fn fixture(width: f32, populated: bool) -> Session {
    let mut s = Session::sized(width, 820.).on_list();
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let (store, id) = s.ask(None);
    let answer = store
        .respond(&store.show(&id).unwrap(), Action::Accept)
        .unwrap()
        .question;
    let mut model = Model::default();
    for (name, steps, answers) in [("alpha", 5, 3), ("beta", 1, 1), ("gamma", 0, 0)] {
        let root = s.dir.path().join(name);
        let tickets = root.join("tickets");
        fs::create_dir_all(&tickets).unwrap();
        if name != "gamma" {
            for id in ["test-1", "test-1.1"] {
                fs::remove_file(tickets.join(format!("{id}.md"))).unwrap();
            }
        }
        if populated && steps > 0 {
            fs::File::create(root.join("docket.toml"))
                .unwrap()
                .write_all(b"prefix='test'\n")
                .unwrap();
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
            model.steps.insert(root.clone(), store.list().unwrap());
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
    if width < 860. {
        s.click_target("Decisions");
    }
    s
}

#[test]
fn hidden_decisions_share_the_narrow_tab_total() {
    for populated in [false, true] {
        let mut s = fixture(1198., populated);
        s.hit("Hide decisions");
        assert!(!s.visible("decision total 0"));
        assert_eq!(s.visible("decision total 6"), populated);
        if populated {
            let badge = s.bounds("decision total 6");
            let tool = s.bounds("Show decisions");
            assert!(badge.left() >= tool.left() && badge.right() <= tool.right() - px(36.));
            assert!(badge.top() >= tool.top() && badge.bottom() <= tool.bottom());
        }
        s.hit("Show decisions");
        assert!(!s.visible("decision total 6"));
    }
}

#[test]
fn choose_project_tabs() {
    for width in [658., 1198.] {
        let mut s = fixture(width, true);
        if width < 1000. {
            s.bounds("decision total 6");
        }
        s.bounds("repo 0 needs you 5");
        s.bounds("repo 1 needs you 1");
        s.hit("Project picker");
        s.bounds("All projects badge 6");
        s.hit("All projects");
        s.assert_desk_count(6);
        s.bounds("Your steps 6");
        assert!(!s.visible("Questions 0"));
        s.hit("Done");
        assert!(!s.visible("Questions 4"));
        for (label, tab, first, second) in [
            ("Your steps", "steps", "5 steps", "1 step"),
            ("Answered", "answered", "3 answers", "1 answer"),
        ] {
            s.hit(label);
            assert!(s.state().all_projects);
            s.bounds(match label {
                "Your steps" => "Choose a project to see your steps.",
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
            s.side_over(gpui::NavigationDirection::Back, "Review desk");
            assert!(s.state().all_projects);
            s.bounds("choose beta");
        }
    }
}

#[test]
fn chooser_keyboard() {
    for label in ["Your steps", "Answered"] {
        for (width, project, key) in [
            (658., "alpha", "enter"),
            (658., "beta", "space"),
            (1198., "beta", "space"),
        ] {
            let mut s = fixture(width, true);
            s.hit(label);
            let tab = s.state().decisions;
            let tabs = if width >= 860. {
                // The split adds ticket and chrome controls before the chooser.
                s.list_key("f6");
                if label == "Answered" { 24 } else { 19 }
            } else if project == "beta" {
                2
            } else {
                1
            };
            for _ in 0..tabs {
                s.list_key("tab");
            }
            s.list_key(key);
            assert!(!s.state().all_projects, "{label} {width} {key}");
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
fn chooser_empty() {
    let mut s = fixture(658., false);
    for (label, message) in [
        ("Your steps", "No open steps in any project."),
        ("Answered", "No answered questions in any project."),
    ] {
        assert!(!s.visible("desk queue tab"));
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
            .decision_transition(Event::ShowSteps, Some("missing-step".into()))
            .unwrap();
    });
    s.draw();
    assert!(s.state().all_projects);
    s.bounds("choose alpha");
    s.hit("choose beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert_eq!(s.state().decisions, "Steps");
}
