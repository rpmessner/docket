use super::{COMPLETE, Session};
use crate::home::Page;
use docket_core::{
    Repository, Role,
    herdr::{Build, Turn},
};
use docket_wire::{Action, Reply, Request};
use gpui::{KeyDownEvent, Keystroke, Modifiers, PlatformInput};
use std::{collections::BTreeSet, fs::File, io::Write as _, path::Path};

fn write_ticket(root: &Path, id: &str, title: &str) {
    let ticket = COMPLETE.replace("test-1", id).replace("Read me", title);
    File::create(root.join(format!("tickets/{id}.md")))
        .unwrap()
        .write_all(ticket.as_bytes())
        .unwrap();
}

fn send(s: &mut Session, action: Action) {
    let reply = s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(action)).0
    });
    assert!(matches!(reply, Reply::State(_)), "{reply:?}");
    s.draw();
}

fn paints_selection(s: &mut Session, tab: &str) -> bool {
    let bounds = s.bounds(tab);
    let background = gpui::solid_background(gpui::rgb(s.window_theme().background));
    s.app
        .update_window(s.handle.into(), |_, window, _| {
            let bounds = bounds.scale(window.scale_factor());
            window
                .painted_quads()
                .iter()
                .any(|quad| quad.bounds == bounds && quad.background == background)
        })
        .unwrap()
}

#[test]
fn home_opens_separately_and_keyboard_expands_the_full_lane() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    for place in 1..=6 {
        let id = format!("test-{place}");
        write_ticket(&root, &id, &format!("Queue card {place}"));
    }
    let mut repo = Repository::load(&root).unwrap();
    for place in 1..=6 {
        repo.edit_go(&format!("test-{place}"), true, Some(Role::Owner))
            .unwrap();
    }
    let mut model = crate::model::Model::default();
    model.add_repo(repo);
    shell.model = Some(model);
    shell.home.fixture(vec![root], Page::default());
    let mut s = Session::with_shell(shell, dir, 1600., 900.);
    assert_eq!(s.state().tickets, "Dashboard");
    assert!(paints_selection(&mut s, "Board"));
    send(&mut s, Action::Home);
    s.draw();
    assert_eq!(s.state().tickets, "Home");
    for tab in ["Board", "List", "Graph", "Timeline", "Backlog"] {
        assert!(!paints_selection(&mut s, tab), "Home highlights {tab}");
    }
    assert!(s.visible("Home On deck 6"));
    assert!(s.visible("Queue card 5"));
    assert!(!s.visible("Queue card 6"));
    s.hit("Show 1 more");
    s.draw();
    assert!(s.visible("Queue card 6"));
    s.dispatch(PlatformInput::KeyDown(KeyDownEvent {
        keystroke: Keystroke {
            key: "enter".into(),
            key_char: None,
            modifiers: Modifiers::default(),
        },
        is_held: false,
        prefer_character_input: false,
    }));
    s.draw();
    assert!(!s.visible("Queue card 6"));
    send(&mut s, Action::Board);
    s.draw();
    assert_eq!(s.state().tickets, "Dashboard");
    assert!(paints_selection(&mut s, "Board"));
    assert!(!s.visible("Queue card 5"));
}

#[test]
fn all_projects_home_stuck_chip_opens_the_same_tickets_in_list() {
    let (mut shell, dir) = Session::fixture_shell();
    let mut model = crate::model::Model::default();
    let roots: Vec<_> = ["alpha", "beta"]
        .into_iter()
        .map(|name| dir.path().join(name))
        .collect();
    for (root, name) in roots.iter().zip(["alpha", "beta"]) {
        let id = format!("{name}-2");
        write_ticket(root, &id, &format!("{name} failed build"));
        model.add_repo(Repository::load(root).unwrap());
        shell.terminals.insert(
            id,
            Build {
                terminal: format!("t{name}"),
                turn: Turn::Error,
                gate: None,
                usage_limit: None,
            },
        );
    }
    shell.live = Some(BTreeSet::new());
    shell.model = Some(model);
    shell.home.fixture(roots, Page::default());
    let mut s = Session::with_shell(shell, dir, 1600., 900.);
    assert!(s.visible("1 stuck"));
    send(&mut s, Action::AllProjects);
    send(&mut s, Action::Home);
    assert!(s.visible("Home Stuck 2"));
    assert!(s.visible("Home number alpha-2"));
    assert!(s.visible("Home number beta-2"));
    s.hit("2 stuck");
    assert!(s.state().all_projects);
    assert_eq!(s.state().screen, "List");
    assert!(s.visible("2 stuck"));
    assert!(s.visible("List alpha-2 Stuck"));
    assert!(s.visible("List beta-2 Stuck"));
}
