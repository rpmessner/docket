use super::{Repo, create, proposal, setup};
use std::process::{Command, Output};

fn docket(repo: &Repo, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_docket"))
        .current_dir(&repo.cwd)
        .env("HOME", &repo.cwd)
        .envs(crate::support::sandbox(&repo.cwd))
        .env("HC_TERMINAL_ID", "t42")
        .args(args)
        .arg("--json")
        .output()
        .expect("docket")
}

#[test]
fn hold_accepts_an_open_design_question_in_a_configured_repo() {
    let repo = setup();
    for args in [
        &["update", "test-1", "--labels", "design"][..],
        &["go", "test-1", "--owner"],
    ] {
        let out = docket(&repo, args);
        assert!(out.status.success(), "{out:?}");
    }
    let id = create(&repo, &proposal());
    let hold = [
        "hold",
        "test-1",
        "--reason",
        "Pick a badge",
        "--waits-on",
        &id,
    ];
    let unconfigured = docket(&repo, &hold);
    assert!(
        String::from_utf8_lossy(&unconfigured.stderr)
            .contains("expected an open question or step in a configured repo")
    );
    std::fs::create_dir(repo.cwd.join("docket")).expect("config directory");
    super::super::seed(
        &repo.cwd.join("docket/config.toml"),
        &format!("repos = [{:?}]\n", repo.cwd),
    );
    let configured = docket(&repo, &hold);
    assert!(configured.status.success(), "{configured:?}");
    let holds = || {
        let out = docket(&repo, &["hold", "--list"]);
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice::<std::collections::BTreeMap<String, docket_core::pickup::Hold>>(
            &out.stdout,
        )
        .expect("holds")
    };
    assert_eq!(holds()["test-1"].waits_on, id);
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    assert!(holds().is_empty());
}
