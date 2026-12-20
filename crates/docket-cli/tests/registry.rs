mod support;

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn command(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
    command
        .envs(support::sandbox(root))
        .env("DOCKET_CONFIG_DIR", root.join("docket"))
        .env("FOREMAN_CONFIG_DIR", root.join("foreman"))
        .current_dir(root);
    command
}

fn run(command: &mut Command) -> Output {
    let out = command.output().expect("docket");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn adopt(root: &Path) -> serde_json::Value {
    let out = run(command(root).args(["registry", "adopt", "--json"]));
    serde_json::from_slice(&out.stdout).expect("report")
}

#[test]
fn adopt_explains_when_no_foreman_registry_exists() {
    let temp = tempfile::tempdir().expect("sandbox");
    assert_eq!(
        adopt(temp.path()),
        serde_json::json!({
            "copied": [], "skipped": [],
            "message": "No Foreman registry files found (foreman.toml or foreman.local.toml)."
        })
    );
    assert!(!temp.path().join("docket").exists());
}

#[test]
fn adopt_copies_foremans_registry_for_docket_to_read() {
    let temp = tempfile::tempdir().expect("sandbox");
    let root = temp.path().canonicalize().expect("physical path");
    let foreman = root.join("foreman");
    let config = root.join("docket");
    fs::create_dir(&foreman).expect("foreman dir");
    let shared = format!(
        "[[repos]]\nkey='fixture'\npath='{}'\nprefix='old'\n",
        root.display()
    );
    let local = "[[repos]]\nkey='fixture'\nprefix='local'\n";
    fs::write(foreman.join("foreman.toml"), &shared).expect("shared");
    fs::write(foreman.join("foreman.local.toml"), local).expect("local");

    assert_eq!(
        adopt(&root),
        serde_json::json!({"copied": [
            {"source": "foreman.toml", "destination": "projects.toml"},
            {"source": "foreman.local.toml", "destination": "projects.local.toml"}
        ], "skipped": []})
    );
    assert_eq!(
        fs::read_to_string(config.join("projects.toml")).expect("copied shared"),
        shared
    );
    assert_eq!(
        fs::read_to_string(config.join("projects.local.toml")).expect("copied local"),
        local
    );
    assert_eq!(
        fs::read_to_string(foreman.join("foreman.toml")).expect("original shared"),
        shared
    );
    assert_eq!(
        fs::read_to_string(foreman.join("foreman.local.toml")).expect("original local"),
        local
    );

    let out = run(command(&root).args(["doc", "path", "review", "local-a", "--json"]));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("foreman"));

    assert_eq!(
        adopt(&root),
        serde_json::json!({"copied": [], "skipped": [
            {"source": "foreman.toml", "destination": "projects.toml"},
            {"source": "foreman.local.toml", "destination": "projects.local.toml"}
        ]})
    );
}

#[test]
fn adopt_copies_only_the_shared_file_if_there_is_no_overlay() {
    let temp = tempfile::tempdir().expect("sandbox");
    let root = temp.path();
    let foreman = root.join(".config/foreman");
    fs::create_dir_all(&foreman).expect("default foreman dir");
    fs::write(foreman.join("foreman.toml"), "# shared\r\n").expect("source");

    let out = run(command(root)
        .env_remove("FOREMAN_CONFIG_DIR")
        .args(["registry", "adopt"]));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out.stdout).expect("implicit piped JSON"),
        serde_json::json!({"copied": [
            {"source": "foreman.toml", "destination": "projects.toml"}
        ], "skipped": []})
    );
    assert_eq!(
        fs::read(root.join("docket/projects.toml")).expect("copied shared"),
        b"# shared\r\n"
    );
    assert!(!root.join("docket/projects.local.toml").exists());
}

#[test]
fn adopt_leaves_an_existing_docket_file_alone() {
    let temp = tempfile::tempdir().expect("sandbox");
    let root = temp.path();
    fs::create_dir(root.join("foreman")).expect("foreman dir");
    fs::write(root.join("foreman/foreman.toml"), "# from Foreman").expect("shared");
    fs::write(root.join("foreman/foreman.local.toml"), "# overlay").expect("local");
    fs::create_dir(root.join("docket")).expect("docket dir");
    let existing = root.join("docket/projects.toml");
    fs::write(&existing, "# already in Docket").expect("existing");

    assert_eq!(
        adopt(root),
        serde_json::json!({
            "copied": [{"source": "foreman.local.toml", "destination": "projects.local.toml"}],
            "skipped": [{"source": "foreman.toml", "destination": "projects.toml"}]
        })
    );
    assert_eq!(
        fs::read_to_string(existing).expect("still there"),
        "# already in Docket"
    );
    assert_eq!(
        fs::read_to_string(root.join("docket/projects.local.toml")).expect("copied overlay"),
        "# overlay"
    );
}
