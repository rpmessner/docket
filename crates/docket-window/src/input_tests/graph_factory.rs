use super::*;
use docket_wire::{Action, Reply};
use std::path::Path;

const FACTORY: &str = r"
blueprint:
  start: {to: select}
  stages:
    select:
      gates: {go: {x-approval: go}}
      to: build
    build:
      to:
        - stage: review
        - stage: select
    review:
      to: end
";

fn write(path: &Path, text: &str) {
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn fixture() -> (Session, std::path::PathBuf, std::path::PathBuf) {
    let (mut shell, dir) = Session::fixture_shell();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    let skills = dir.path().join("skills");
    fs::create_dir_all(skills.join("factory")).unwrap();
    for args in [
        ["init", "-q"].as_slice(),
        [
            "remote",
            "add",
            "origin",
            "https://github.com/rpmessner/skills.git",
        ]
        .as_slice(),
    ] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(&skills)
                .status()
                .unwrap()
                .success()
        );
    }
    write(&skills.join("factory/factory.yaml"), FACTORY);
    write(&alpha.join("docket.toml"), "prefix = 'test'\n");
    write(&beta.join("docket.toml"), "prefix = 'beta'\n");
    for (name, suffix) in [("test-1.md", ""), ("test-1.1.md", ".1")] {
        let old = beta.join("tickets").join(name);
        let text = fs::read_to_string(&old)
            .unwrap()
            .replace("test-1", "beta-1");
        fs::remove_file(old).unwrap();
        write(&beta.join(format!("tickets/beta-1{suffix}.md")), &text);
    }
    let config = dir.path().join("config.toml");
    write(
        &config,
        &format!("repos = [{alpha:?}, {beta:?}]\nwatch = [{skills:?}]\n"),
    );
    let log = alpha.join("builds/test-1.1/loop.md");
    write(
        &log,
        concat!(
            "# Loop: test-1.1 (factory blueprint pilot)\n\n",
            "- Stage log: {\"at\":\"2026-12-19T10:00:00Z\",\"kind\":\"stage\",\"from\":\"select\",\"to\":\"build\",\"graph\":\"allowed\"}\n",
        ),
    );
    shell.model = Some(Model::read(&config));
    shell.factory_builds = Some(["test-1.1".into(), "beta-1.1".into()].into());
    let mut s = Session::with_shell(shell, dir, 658., 900.);
    for action in [Action::AllProjects, Action::Graph(None)] {
        let reply = s.shell.update(&mut s.app, |shell, _| {
            shell.request(Request::Send(action)).0
        });
        assert!(matches!(reply, Reply::State(_)), "{reply:?}");
    }
    s.draw();
    (s, config, log)
}

#[test]
fn factory_flow_places_live_builds_in_their_logged_stage_across_projects() {
    let (mut s, _, _) = fixture();
    assert!(
        s.visible("Factory flow"),
        "All projects Graph has no Factory flow mode"
    );
    s.hit("Factory flow");
    s.draw();
    assert!(s.visible("Build test-1.1"));
    assert!(s.visible("Unstaged beta-1.1"));
    assert!(s.visible("◆ Go"));
    assert!(s.visible("Build → Select"));
    assert!(!s.visible("Build beta-1.1"));
    s.hit("Epic map");
    s.draw();
    assert!(s.visible("Factory flow"));
    assert!(!s.visible("Build test-1.1"));
}

#[test]
fn factory_flow_moves_the_ticket_to_its_latest_stage_in_the_same_window() {
    let (mut s, config, log) = fixture();
    s.hit("Factory flow");
    s.draw();
    assert!(s.visible("Build test-1.1"));
    let mut file = fs::OpenOptions::new().append(true).open(log).unwrap();
    writeln!(file, r#"- Stage log: {{"at":"2026-12-19T10:20:00Z","kind":"stage","from":"select","to":"review","graph":"off-graph"}}"#).unwrap();
    writeln!(file, r#"- Stage log: {{"at":"2026-12-19T10:21:00Z","kind":"event","event":"note","stage":"build"}}"#).unwrap();
    drop(file);
    let watch = s.shell.update(&mut s.app, |shell, _| {
        shell
            .model
            .as_ref()
            .unwrap()
            .stage_feed
            .watch
            .clone()
            .unwrap()
    });
    s.app.allow_parking();
    let wake = s
        .app
        .foreground_executor()
        .block_with_timeout(Duration::from_secs(3), watch.changed());
    assert!(
        matches!(wake, Ok(Ok(()))),
        "the loop append must wake the stage feed"
    );
    s.app.forbid_parking();
    s.shell.update(&mut s.app, |shell, cx| {
        assert!(shell.install(Model::read(&config), std::time::Instant::now(), cx));
    });
    s.draw();
    assert!(s.visible("Review test-1.1"));
    assert!(s.visible("test-1.1 Off graph from Select"));
    assert!(!s.visible("Build test-1.1"));
    assert!(!s.visible("Unstaged test-1.1"));
}
