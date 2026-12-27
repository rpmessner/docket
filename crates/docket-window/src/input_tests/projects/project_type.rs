use super::*;
use std::path::{Path, PathBuf};

fn put(path: impl AsRef<Path>, text: impl AsRef<[u8]>) -> std::io::Result<()> {
    // Each fixture file is written once, to a scratch folder.
    Write::write_all(&mut fs::File::create_new(path)?, text.as_ref())
}

const FACTORY: &str = "\
x-house:
  merge-types:
    types:
      production: {owner_approve: true, review: true, gate: full}
      personal: {owner_approve: false, review: true, gate: full}
      prototyping: {owner_approve: false, review: false, gate: builds-and-tests}
      staging: {owner_approve: true, review: true, gate: full}
";

fn git(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.test"])
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git");
    assert!(status.success(), "{args:?}");
}

/// A skills checkout whose cached default branch holds the factory table.
fn skills(dir: &Path) -> PathBuf {
    let skills = dir.join("skills");
    fs::create_dir_all(skills.join("factory")).expect("skills");
    put(skills.join("factory/factory.yaml"), FACTORY).expect("table");
    git(&skills, &["init", "-q", "-b", "main"]);
    git(
        &skills,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/rpmessner/skills.git",
        ],
    );
    git(&skills, &["add", "."]);
    git(&skills, &["commit", "-q", "-m", "x"]);
    git(&skills, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(
        &skills,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );
    skills
}

/// alpha has no type, beta an unknown one; `gamma` is not in the settings.
pub(super) fn session(width: f32, beta: &str, local: Option<&str>) -> (Session, PathBuf) {
    session_sized(width, 689., beta, local)
}

pub(super) fn session_sized(
    width: f32,
    height: f32,
    beta: &str,
    local: Option<&str>,
) -> (Session, PathBuf) {
    let mut s = Session::sized(width, height);
    let root = s.dir.path().to_owned();
    let config = root.join("settings");
    fs::create_dir_all(&config).expect("settings");
    put(
        config.join("projects.toml"),
        format!(
            "[[repos]]\nkey = 'alpha'\npath = '{0}/alpha'\n\n[[repos]]\nkey = 'beta'\npath = '{0}/beta'\n{beta}\n",
            root.display()
        ),
    )
    .expect("projects");
    if let Some(local) = local {
        put(config.join("projects.local.toml"), local).expect("local");
    }
    let skills = skills(&root);
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().expect("model");
        model.registry_dir = Some(config.clone());
        model.data_dir = Some(root.join("data"));
        model.routing.repos = vec![skills];
    });
    s.draw();
    (s, config)
}

/// Open a project's settings screen from the gear in the Projects menu.
pub(super) fn open_settings(s: &mut Session, name: &str) {
    s.hit("Project picker");
    s.draw();
    s.hit(&format!("Settings {name}"));
    s.draw();
}

pub(super) fn click(s: &mut Session, label: &str) {
    s.hit(label);
    s.draw();
}

fn local(config: &Path) -> String {
    fs::read_to_string(config.join("projects.local.toml")).unwrap_or_else(|_| String::new())
}

#[test]
fn each_project_shows_the_type_it_starts_from_and_no_type_shows_production() {
    let (mut s, _) = session(
        1198.,
        "type = 'staging'",
        Some("[[repos]]\nkey = 'alpha'\ntype = 'prototyping'\n"),
    );
    // The local file's type is the one in force.
    open_settings(&mut s, "alpha");
    assert!(s.visible("Starts from Prototyping"));
    s.list_key("escape");
    open_settings(&mut s, "beta");
    assert!(s.visible("Starts from Staging"));

    let (mut s, _) = session(1198., "", None);
    open_settings(&mut s, "alpha");
    assert!(s.visible("Starts from Production"));
}

#[test]
fn the_projects_menu_no_longer_carries_a_type_control() {
    let (mut s, _) = session(1198., "type = 'staging'", None);
    s.hit("Project picker");
    s.draw();
    assert!(s.visible("Choose beta"));
    assert!(!s.visible("Type beta: Staging"));
    assert!(!s.visible("Place 2 beta"));
}

#[test]
fn an_unknown_type_is_a_warning_and_never_a_choice() {
    let (mut s, _) = session(1198., "type = 'someday'", None);
    open_settings(&mut s, "beta");
    assert!(s.visible("Starts from Unknown type"));
    click(&mut s, "Change type for beta");
    // The factory's own types are offered, the unknown one is not.
    for kind in ["Production", "Personal", "Prototyping", "Staging"] {
        assert!(s.visible(&format!("Choose type {kind} for beta")), "{kind}");
    }
    assert!(!s.visible("Choose type Someday for beta"));
    assert!(!s.visible("Choose type Unknown type for beta"));
}

#[test]
fn types_follow_the_factory_table() {
    let (mut s, _) = session(658., "", None);
    open_settings(&mut s, "alpha");
    click(&mut s, "Change type for alpha");
    assert!(s.visible("Choose type Staging for alpha"));
    assert!(!s.visible("Types of beta"));
}

#[test]
fn loosening_asks_first_and_nothing_is_written_until_confirmed() {
    let (mut s, config) = session(1198., "", None);
    open_settings(&mut s, "alpha");
    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Personal for alpha");
    assert!(s.visible("Confirm type change for alpha"));
    assert!(s.visible("Change alpha to Personal"));
    assert_eq!(local(&config), "");

    click(&mut s, "Cancel type change for alpha");
    assert!(s.visible("Types of alpha") && !s.visible("Confirm type change for alpha"));
    assert_eq!(local(&config), "");

    click(&mut s, "Choose type Personal for alpha");
    click(&mut s, "Change alpha to Personal");
    assert_eq!(
        local(&config),
        "[[repos]]\nkey = \"alpha\"\ntype = \"personal\"\n"
    );
    assert!(s.visible("Starts from Personal"));
    assert!(!s.visible("Types of alpha") && !s.visible("Confirm type change for alpha"));
}

#[test]
fn a_stricter_or_sideways_move_needs_no_confirmation() {
    let (mut s, config) = session(
        1198.,
        "",
        Some("[[repos]]\nkey = 'alpha'\ntype = 'personal'\n"),
    );
    open_settings(&mut s, "alpha");
    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Prototyping for alpha");
    assert!(!s.visible("Confirm type change for alpha"));
    assert!(s.visible("Starts from Prototyping"));
    assert!(local(&config).contains("type = \"prototyping\""));

    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Production for alpha");
    assert!(!s.visible("Confirm type change for alpha"));
    assert!(s.visible("Starts from Production"));

    // A type that still needs Approve loosens nothing.
    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Staging for alpha");
    assert!(!s.visible("Confirm type change for alpha"));
    assert!(s.visible("Starts from Staging"));
}

#[test]
fn leaving_an_unknown_type_for_a_looser_one_asks_but_production_does_not() {
    let (mut s, config) = session(1198., "type = 'someday'", None);
    open_settings(&mut s, "beta");
    click(&mut s, "Change type for beta");
    click(&mut s, "Choose type Prototyping for beta");
    assert!(s.visible("Confirm type change for beta"));
    assert_eq!(local(&config), "");
    click(&mut s, "Cancel type change for beta");
    click(&mut s, "Choose type Production for beta");
    assert!(!s.visible("Confirm type change for beta"));
    assert!(s.visible("Starts from Production"));
    assert!(local(&config).contains("type = \"production\""));
}

#[test]
fn choosing_the_type_in_force_writes_nothing_and_closes_the_panel() {
    let (mut s, config) = session(1198., "", None);
    open_settings(&mut s, "alpha");
    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Production for alpha");
    assert!(!s.visible("Types of alpha"));
    assert!(!config.join("projects.local.toml").exists());
}

#[test]
fn a_failed_write_says_so_and_changes_nothing() {
    let (mut s, config) = session(1198., "", Some("repos = [{ key = 'x' }]\n"));
    open_settings(&mut s, "alpha");
    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Production for alpha");
    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Prototyping for alpha");
    click(&mut s, "Change alpha to Prototyping");
    assert!(
        s.visible("Types of alpha"),
        "the panel stays for another try"
    );
    assert!(s.visible("Starts from Production"));
    assert_eq!(local(&config), "repos = [{ key = 'x' }]\n");
}

#[test]
fn an_unlisted_project_has_no_change_type_control() {
    let (mut s, _) = session(1198., "", None);
    let gamma = s.dir.path().join("gamma");
    fs::create_dir_all(gamma.join("tickets")).expect("gamma");
    git(&gamma, &["init", "-q"]);
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().expect("model");
        model.add_repo(docket_core::Repository::load(&gamma).expect("gamma"));
    });
    s.draw();
    open_settings(&mut s, "alpha");
    assert!(s.visible("Change type for alpha"));
    s.list_key("escape");
    open_settings(&mut s, "gamma");
    assert!(!s.visible("Change type for gamma"));
}

#[test]
fn escape_closes_the_panel_first_and_then_the_screen() {
    let (mut s, config) = session(1198., "", None);
    open_settings(&mut s, "alpha");
    click(&mut s, "Change type for alpha");
    click(&mut s, "Choose type Personal for alpha");
    assert!(s.visible("Confirm type change for alpha"));
    s.list_key("escape");
    assert!(!s.visible("Confirm type change for alpha") && s.visible("Back from settings"));
    s.list_key("escape");
    assert!(!s.visible("Back from settings"));
    assert!(!config.join("projects.local.toml").exists());
}
