use super::*;
use docket_core::{
    capacity::{BuildSettings, Limits},
    coordinator::Config,
    slots::{Job, JobKind, Size, rank},
};
use std::collections::{BTreeMap, BTreeSet};

fn open(width: f32, active: &[&str], ordered: &[&str], parked: &[&str]) -> Session {
    open_with_watch(width, active, ordered, parked, &[])
}

fn open_with_watch(
    width: f32,
    active: &[&str],
    ordered: &[&str],
    parked: &[&str],
    watched: &[&str],
) -> Session {
    let dir = tempfile::tempdir().expect("project settings");
    let roots = |names: &[&str]| {
        names
            .iter()
            .map(|name| dir.path().join(name))
            .collect::<Vec<_>>()
    };
    let repos = active.iter().chain(parked).copied().collect::<Vec<_>>();
    for root in roots(&repos).into_iter().chain(roots(watched)) {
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
        "repos = {:?}\nparked = {:?}\nwatch = {:?}\n[builds]\nglobal = 3\norder = {:?}",
        roots(&repos),
        roots(parked),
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
    let mut bottom = s.bounds("All projects").bottom();
    for name in names {
        let bounds = s.bounds(&format!("Choose {name}"));
        assert!(bounds.top() >= bottom, "{name} is out of order");
        bottom = bounds.bottom();
    }
}

fn assert_places(s: &mut Session, names: &[&str]) {
    for (index, name) in names.iter().enumerate() {
        let place = s.bounds(&format!("Place {} {name}", index + 1));
        let text = s.bounds(&format!("project text {name}"));
        assert!(place.right() <= text.left());
        assert!(text.contains(&point(text.center().x, place.center().y)));
    }
}

#[test]
fn numbered_rows_move_and_save_before_the_menu_closes() {
    let mut s = open(
        1198.,
        &["cedar", "birch", "atlas"],
        &["atlas", "lagoon", "birch", "cedar"],
        &["lagoon"],
    );
    assert_eq!(next_go_projects(&s), ["atlas", "birch", "cedar"]);
    assert_rows(&mut s, &["atlas", "birch", "cedar"]);
    assert_places(&mut s, &["atlas", "birch", "cedar"]);
    let up = s.bounds("Move up birch");
    let down = s.bounds("Move down birch");
    assert!(up.right() < down.left() && down.right() < s.bounds("Park birch").left());
    capture(&mut s, "order-numbered");
    let path = s.dir.path().join("config.toml");
    Limits::set_global(&path, Some(4)).unwrap();
    s.hit("Move up birch");
    s.draw();
    assert_rows(&mut s, &["birch", "atlas", "cedar"]);
    assert_places(&mut s, &["birch", "atlas", "cedar"]);
    let limits = Limits::read(&path).unwrap();
    assert_eq!(
        limits.order,
        ["birch", "lagoon", "atlas", "cedar"].map(|name| s.dir.path().join(name))
    );
    assert_eq!(limits.global, Some(4));
    assert_eq!(next_go_projects(&s), ["birch", "atlas", "cedar"]);
    s.hit("Move down birch");
    s.draw();
    assert_rows(&mut s, &["atlas", "birch", "cedar"]);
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
fn first_and_last_arrows_stay_in_place_but_do_not_move() {
    let mut s = open(1198., &["atlas", "birch"], &["atlas", "birch"], &["lagoon"]);
    for (enabled, disabled) in [
        ("Move down atlas", "Move up atlas"),
        ("Move up birch", "Move down birch"),
    ] {
        assert!(s.visible(enabled));
        assert!(!s.visible(disabled));
        s.hit(&format!("Disabled {disabled}"));
        s.draw();
        assert_rows(&mut s, &["atlas", "birch"]);
    }
    capture(&mut s, "order-first-last");
}

#[test]
fn unlisted_rows_follow_places_without_numbers_until_moved() {
    let mut s = open(
        1198.,
        &["aurora", "atlas", "birch", "cedar"],
        &["atlas", "birch", "cedar"],
        &["lagoon"],
    );
    assert_rows(&mut s, &["atlas", "birch", "cedar", "aurora"]);
    assert_places(&mut s, &["atlas", "birch", "cedar"]);
    assert!(!s.visible("Place 4 aurora"));
    assert!(s.visible("Move up aurora"));
    capture(&mut s, "order-unlisted");
    s.hit("Move up aurora");
    s.draw();
    assert_rows(&mut s, &["atlas", "birch", "aurora", "cedar"]);
    assert_places(&mut s, &["atlas", "birch", "aurora", "cedar"]);
}

#[test]
fn failed_save_stays_under_the_attempted_row_and_can_be_retried() {
    let mut s = open(
        1198.,
        &["atlas", "birch", "cedar"],
        &["atlas", "birch", "cedar"],
        &["lagoon"],
    );
    let config = s.dir.path().join("config.toml");
    let original = s.dir.path().join("original.toml");
    fs::rename(&config, &original).unwrap();
    fs::create_dir(&config).unwrap();
    s.hit("Move up birch");
    s.draw();
    assert_rows(&mut s, &["atlas", "birch", "cedar"]);
    let message = "Project order not saved: the config path is a folder. Try again.";
    let error = s.bounds(message);
    assert!(error.top() >= s.bounds("Choose birch").bottom());
    assert!(error.bottom() <= s.bounds("Choose cedar").top());
    capture(&mut s, "order-error");
    fs::remove_dir(&config).unwrap();
    fs::rename(original, config).unwrap();
    s.hit("Move up birch");
    s.draw();
    assert!(!s.visible(message));
    assert_places(&mut s, &["birch", "atlas", "cedar"]);
}

#[test]
fn a_filtered_unlisted_move_keeps_its_unmoved_neighbor_unlisted() {
    let mut s = open(520., &["atlas", "birch", "cedar"], &["atlas"], &[]);
    for key in ["c", "e", "d"] {
        s.list_key(key);
        s.draw();
    }
    assert!(!s.visible("Choose birch"));
    s.hit("Move up cedar");
    s.draw();
    assert!(s.visible("Place 2 cedar"));
    s.list_key("escape");
    s.draw();
    s.hit("Project picker");
    s.draw();
    assert_rows(&mut s, &["atlas", "cedar", "birch"]);
    assert!(!s.visible("Place 3 birch"));
}

#[test]
fn a_stale_move_does_not_replace_a_newer_order() {
    let mut s = open(
        1198.,
        &["atlas", "birch", "cedar"],
        &["atlas", "birch", "lagoon", "cedar"],
        &["lagoon"],
    );
    let path = s.dir.path().join("config.toml");
    let newer = ["atlas", "cedar", "lagoon", "birch"].map(|name| s.dir.path().join(name));
    Limits::set_order(&path, &newer).unwrap();
    s.hit("Move up birch");
    s.draw();
    assert!(
        s.visible("Project order not saved: the order changed since it was loaded. Try again.")
    );
    assert_eq!(Limits::read(&path).unwrap().order, newer);
}

#[test]
fn long_project_name_stays_clear_of_all_controls_at_minimum_width() {
    let name = "a-very-long-project-name-that-will-not-fit-on-one-line-at-minimum-width";
    let mut s = open(520., &["atlas", name], &[name, "atlas"], &[]);
    assert_places(&mut s, &[name, "atlas"]);
    for (left, right) in [
        (
            format!("project text {name}"),
            format!("Disabled Move up {name}"),
        ),
        (
            format!("Disabled Move up {name}"),
            format!("Move down {name}"),
        ),
        (format!("Move down {name}"), format!("Park {name}")),
        (format!("Park {name}"), format!("Pin {name}")),
    ] {
        assert!(
            s.bounds(&left).right() <= s.bounds(&right).left(),
            "{left} overlaps {right}"
        );
    }
    assert!(s.bounds(&format!("Pin {name}")).right() < px(520.));
    capture(&mut s, "order-long-name-520");
}

#[test]
fn watch_only_projects_follow_build_projects_without_move_controls() {
    let mut s = open_with_watch(
        1198.,
        &["birch", "cedar"],
        &["birch"],
        &["lagoon"],
        &["atlas"],
    );
    assert_rows(&mut s, &["birch", "cedar", "atlas", "lagoon"]);
    assert!(s.visible("Disabled Move down cedar"));
    assert!(!s.visible("Place 3 atlas"));
    assert!(!s.visible("Move up atlas") && !s.visible("Disabled Move up atlas"));
    assert!(!s.visible("Move down atlas") && !s.visible("Disabled Move down atlas"));
    assert!(s.visible("Park atlas") && s.visible("Pin atlas"));
}

#[test]
fn single_project_has_a_place_but_parked_group_only_has_bring_back() {
    let mut s = open(520., &["atlas"], &[], &["birch"]);
    assert_places(&mut s, &["atlas"]);
    for name in ["atlas", "birch"] {
        for direction in ["up", "down"] {
            assert!(!s.visible(&format!("Move {direction} {name}")));
            assert!(!s.visible(&format!("Disabled Move {direction} {name}")));
        }
    }
    assert!(s.visible("Park atlas") && s.visible("Pin atlas"));
    assert!(s.visible("Parked") && s.visible("Bring back birch"));
    assert!(!s.visible("Place 2 birch") && !s.visible("Pin birch"));
    capture(&mut s, "order-single-parked-520");
}
