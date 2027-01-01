use super::*;
use docket_core::{
    capacity::{BuildSettings, Limits},
    coordinator::Config,
    slots::{Job, JobKind, Size, rank},
};
use std::collections::{BTreeMap, BTreeSet};

fn open(width: f32, active: &[&str], ordered: &[&str]) -> Session {
    open_with_watch(width, active, ordered, &[])
}

fn open_with_watch(width: f32, active: &[&str], ordered: &[&str], watched: &[&str]) -> Session {
    let dir = tempfile::tempdir().expect("project settings");
    let roots = |names: &[&str]| {
        names
            .iter()
            .map(|name| dir.path().join(name))
            .collect::<Vec<_>>()
    };
    for root in roots(active).into_iter().chain(roots(watched)) {
        fs::create_dir_all(root.join("tickets")).expect("project");
        assert!(
            std::process::Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
    }
    let config = dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).unwrap(),
        "repos = {:?}\nwatch = {:?}\n[builds]\nglobal = 3\norder = {:?}",
        roots(active),
        roots(watched),
        roots(ordered),
    )
    .unwrap();
    let mut shell = Shell::empty(Some(Journal(dir.path().to_owned())));
    shell.model = Some(Model::read(&config));
    let mut s = Session::with_shell(shell, dir, width, 760.);
    s.hit("Project picker");
    s.draw();
    s
}

fn assert_rows(s: &mut Session, names: &[&str]) {
    let mut bottom = s.bounds("Choose All projects").bottom();
    for name in names {
        let bounds = s.bounds(&format!("Choose {name}"));
        assert!(bounds.top() >= bottom, "{name} is out of order");
        bottom = bounds.bottom();
    }
}

fn saved_order(s: &Session) -> Vec<std::path::PathBuf> {
    Limits::read(&s.dir.path().join("config.toml"))
        .unwrap()
        .order
}

fn paths(s: &Session, names: &[&str]) -> Vec<std::path::PathBuf> {
    names.iter().map(|name| s.dir.path().join(name)).collect()
}

/// Hold a row by its grip and let go over another row, as a hand does.
fn drag(s: &mut Session, from: &str, onto: &str) {
    s.hover_row(from);
    let grip = s.bounds(&format!("Reorder {from}")).center();
    s.press(grip.x.into(), grip.y.into());
    let target = s.bounds(&format!("Choose {onto}")).center();
    for _ in 0..2 {
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: target,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }));
        s.draw();
    }
    s.release(target.x.into(), target.y.into());
}

#[test]
fn alt_arrows_move_the_active_row_and_save_before_the_menu_closes() {
    let mut s = open(
        1198.,
        &["cedar", "birch", "atlas"],
        &["atlas", "birch", "cedar"],
    );
    assert_eq!(next_go_projects(&s), ["atlas", "birch", "cedar"]);
    assert_rows(&mut s, &["atlas", "birch", "cedar"]);
    let path = s.dir.path().join("config.toml");
    Limits::set_global(&path, Some(4)).unwrap();
    s.list_key("down");
    s.list_key("down");
    s.list_key("alt-up");
    assert_rows(&mut s, &["birch", "atlas", "cedar"]);
    assert_eq!(saved_order(&s), paths(&s, &["birch", "atlas", "cedar"]));
    assert_eq!(Limits::read(&path).unwrap().global, Some(4));
    assert_eq!(next_go_projects(&s), ["birch", "atlas", "cedar"]);
    s.list_key("alt-down");
    assert_rows(&mut s, &["atlas", "birch", "cedar"]);
}

#[test]
fn first_and_last_rows_stay_in_place_on_the_keys_that_cannot_move_them() {
    let mut s = open(1198., &["atlas", "birch"], &["atlas", "birch"]);
    let before = saved_order(&s);
    s.list_key("down");
    s.list_key("alt-up");
    assert_rows(&mut s, &["atlas", "birch"]);
    s.list_key("down");
    s.list_key("alt-down");
    assert_rows(&mut s, &["atlas", "birch"]);
    assert_eq!(saved_order(&s), before);
}

#[test]
fn a_dragged_row_writes_the_order_the_keys_wrote() {
    let names = ["atlas", "birch", "cedar"];
    let mut keyed = open(1198., &names, &names);
    keyed.list_key("down");
    keyed.list_key("down");
    keyed.list_key("down");
    keyed.list_key("alt-up");
    let mut dragged = open(1198., &names, &names);
    drag(&mut dragged, "cedar", "birch");
    assert_rows(&mut dragged, &["atlas", "cedar", "birch"]);
    assert_eq!(
        saved_order(&dragged),
        paths(&dragged, &["atlas", "cedar", "birch"])
    );
    assert_eq!(
        saved_order(&keyed),
        paths(&keyed, &["atlas", "cedar", "birch"])
    );
}

#[test]
fn dropping_a_row_on_itself_writes_nothing() {
    let names = ["atlas", "birch", "cedar"];
    let mut s = open(1198., &names, &names);
    let before = saved_order(&s);
    drag(&mut s, "birch", "birch");
    assert_rows(&mut s, &names);
    assert_eq!(saved_order(&s), before);
}

#[test]
fn unlisted_rows_follow_the_listed_ones_until_moved() {
    let mut s = open(
        1198.,
        &["aurora", "atlas", "birch", "cedar"],
        &["atlas", "birch", "cedar"],
    );
    assert_rows(&mut s, &["atlas", "birch", "cedar", "aurora"]);
    drag(&mut s, "aurora", "cedar");
    assert_rows(&mut s, &["atlas", "birch", "aurora", "cedar"]);
}

fn next_go_projects(s: &Session) -> Vec<String> {
    let path = s.dir.path().join("config.toml");
    let limits = Limits::read(&path).unwrap();
    let config = toml::from_str::<Config>(&fs::read_to_string(path).unwrap()).unwrap();
    let builds = BuildSettings::new(&limits, &config, BTreeMap::new());
    let names = builds
        .repos
        .iter()
        .map(|root| (root.clone(), crate::model::name(root)))
        .collect();
    let jobs = ["atlas", "birch", "cedar"].map(|name| Job {
        ticket: format!("{name}-1"),
        project: name.into(),
        kind: JobKind::New,
        priority: 2,
        size: Size::Medium,
        go_at: jiff::Timestamp::UNIX_EPOCH,
        unblocks: 0,
        first: None,
    });
    rank(
        &jobs,
        &[],
        &builds.slot_settings(&names).unwrap(),
        &BTreeSet::new(),
        &BTreeMap::new(),
    )
    .into_iter()
    .map(|grant| grant.project)
    .collect()
}

#[test]
fn failed_save_stays_under_the_attempted_row_and_can_be_retried() {
    let mut s = open(
        1198.,
        &["atlas", "birch", "cedar"],
        &["atlas", "birch", "cedar"],
    );
    let config = s.dir.path().join("config.toml");
    let original = s.dir.path().join("original.toml");
    fs::rename(&config, &original).unwrap();
    fs::create_dir(&config).unwrap();
    s.list_key("down");
    s.list_key("down");
    s.list_key("alt-up");
    assert_rows(&mut s, &["atlas", "birch", "cedar"]);
    let message = "Project order not saved: the config path is a folder. Try again.";
    let error = s.bounds(message);
    assert!(error.top() >= s.bounds("Choose birch").bottom());
    assert!(error.bottom() <= s.bounds("Choose cedar").top());
    capture(&mut s, "order-error");
    fs::remove_dir(&config).unwrap();
    fs::rename(original, config).unwrap();
    s.list_key("alt-up");
    assert!(!s.visible(message));
    assert_rows(&mut s, &["birch", "atlas", "cedar"]);
}

#[test]
fn project_chat_error_is_visible_with_a_reorder_error() {
    let mut s = open(1198., &["atlas", "birch"], &["atlas", "birch"]);
    let config = s.dir.path().join("config.toml");
    fs::rename(&config, s.dir.path().join("original.toml")).unwrap();
    fs::create_dir(&config).unwrap();
    s.list_key("down");
    s.list_key("down");
    s.list_key("alt-up");
    let reorder = "Project order not saved: the config path is a folder. Try again.";
    s.bounds(reorder);
    s.hit("Chat birch");
    s.bounds(reorder);
    let chat = s
        .app
        .update(|cx| {
            cx.global::<Targets>().0.iter().find_map(|(label, bounds)| {
                label
                    .starts_with("Cannot reach Herdr to open Chat:")
                    .then_some(*bounds)
            })
        })
        .expect("Chat error remains visible even though the reorder failed");
    assert!(chat.top() >= s.bounds("Choose birch").bottom());
    if let Some(dir) = std::env::var_os("DOCKET_PROJECT_CHAT_SHOTS") {
        s.save_offscreen_fixture(dir, "project-chat-and-reorder-errors");
    }
}

#[test]
fn a_filtered_unlisted_move_keeps_its_unmoved_neighbor_unlisted() {
    let mut s = open(520., &["atlas", "birch", "cedar"], &["atlas"]);
    for key in ["c", "e", "d"] {
        s.list_key(key);
        s.draw();
    }
    assert!(!s.visible("Choose birch"));
    // A filtered list has no place to drop on or arrow through, so it does not reorder.
    assert!(!s.visible("Reorder cedar"));
    s.list_key("escape");
    s.draw();
    s.hit("Project picker");
    s.draw();
    assert_rows(&mut s, &["atlas", "birch", "cedar"]);
}

#[test]
fn a_stale_move_does_not_replace_a_newer_order() {
    let mut s = open(
        1198.,
        &["atlas", "birch", "cedar"],
        &["atlas", "birch", "cedar"],
    );
    let path = s.dir.path().join("config.toml");
    let newer = ["atlas", "cedar", "birch"].map(|name| s.dir.path().join(name));
    Limits::set_order(&path, &newer).unwrap();
    s.list_key("down");
    s.list_key("down");
    s.list_key("alt-up");
    assert!(
        s.visible("Project order not saved: the order changed since it was loaded. Try again.")
    );
    assert_eq!(Limits::read(&path).unwrap().order, newer);
}

#[test]
fn watch_only_projects_have_no_grip() {
    let mut s = open_with_watch(1198., &["birch", "cedar"], &["birch"], &["atlas"]);
    assert_rows(&mut s, &["birch", "cedar", "atlas"]);
    s.hover_row("cedar");
    assert!(s.visible("Reorder cedar"));
    s.hover_row("atlas");
    assert!(!s.visible("Reorder atlas"));
    assert!(s.visible("Pin atlas"));
}
