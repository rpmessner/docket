mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{io::Write, path::Path, process::Command};

    #[derive(Deserialize)]
    struct Created {
        id: String,
    }
    #[derive(Deserialize)]
    struct Ready {
        id: String,
        pickup: String,
        pulls_checked: bool,
    }
    fn run(root: &Path, args: &[&str]) -> Vec<u8> {
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HC_TERMINAL_ID", "t42")
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8(out.stderr).unwrap()
        );
        out.stdout
    }
    fn create(root: &Path) -> String {
        serde_json::from_slice::<Created>(&run(
            root,
            &["new", "Work", "--body", super::fixtures::proposal()],
        ))
        .unwrap()
        .id
    }

    #[test]
    fn only_a_configured_open_ask_can_hold_another_repo() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let root = a.path();
        for (path, prefix) in [(root, "apple"), (b.path(), "pear")] {
            assert!(
                Command::new("git")
                    .current_dir(path)
                    .args(["init", "-q"])
                    .status()
                    .unwrap()
                    .success()
            );
            run(path, &["init", "--prefix", prefix]);
        }
        let id = create(root);
        run(root, &["go", &id, "--owner"]);
        let ask = serde_json::from_slice::<Created>(&run(
            b.path(),
            &[
                "step",
                "create",
                "Connect display",
                "--then",
                "Check layout",
            ],
        ))
        .unwrap()
        .id;
        let args = [
            "hold",
            &id,
            "--waits-on",
            &ask,
            "--reason",
            "Waiting for hardware",
        ];
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HC_TERMINAL_ID", "t42")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        std::fs::create_dir(root.join("docket")).unwrap();
        writeln!(
            std::fs::File::create_new(root.join("docket/config.toml")).unwrap(),
            "repos = [{:?}]",
            b.path()
        )
        .unwrap();
        run(root, &args);
        let stored = std::fs::read_to_string(root.join(".git/docket/hold").join(&id)).unwrap();
        assert!(!stored.contains("ask_text") && !stored.contains("Connect display"));
        let config = root.join("docket/config.toml");
        let backup = root.join("docket/offline");
        std::fs::rename(&config, &backup).unwrap();
        let holds: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
            serde_json::from_slice(&run(root, &["hold", "--list"])).unwrap();
        assert_eq!(holds[&id].instruction(), ask);
        std::fs::rename(&backup, &config).unwrap();
        run(root, &["update", &id, "--status", "in_progress"]);
        let rows: Vec<Ready> = serde_json::from_slice(&run(root, &["ready", "--go"])).unwrap();
        assert_eq!(rows[0].pickup, "waiting_on_you");
        run(b.path(), &["step", "withdraw", &ask]);
        assert_eq!(
            String::from_utf8(run(root, &["hold", "--list"]))
                .unwrap()
                .trim(),
            "{}"
        );
    }
    #[test]
    fn cross_repo_hold_expires_without_revoking_go() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let root = a.path();
        for (path, prefix) in [(root, "apple"), (b.path(), "pear")] {
            assert!(
                Command::new("git")
                    .current_dir(path)
                    .args(["init", "-q"])
                    .status()
                    .unwrap()
                    .success()
            );
            run(path, &["init", "--prefix", prefix]);
        }
        std::fs::create_dir(root.join("docket")).unwrap();
        writeln!(
            std::fs::File::create_new(root.join("docket/config.toml")).unwrap(),
            "repos = [{:?}]",
            b.path()
        )
        .unwrap();
        let id = create(root);
        let other = create(b.path());
        run(root, &["go", &id, "--owner"]);
        let ready = |args: &[&str]| serde_json::from_slice::<Vec<Ready>>(&run(root, args)).unwrap();
        let free = ["ready", "--go", "--unclaimed"];
        run(
            root,
            &[
                "hold",
                &id,
                "--reason",
                "Check layout",
                "--waits-on",
                "owner",
            ],
        );
        assert_eq!(ready(&["ready", "--go"])[0].pickup, "waiting_on_you");
        run(root, &["release", &id]);
        assert_eq!(ready(&free)[0].id, id);
        run(
            root,
            &[
                "hold",
                &id,
                "--reason",
                "Wait for pear",
                "--waits-on",
                &other,
            ],
        );
        let list: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
            serde_json::from_slice(&run(root, &["hold", "--list"])).unwrap();
        assert_eq!(list[&id].by, "t42");
        assert_eq!(ready(&["ready", "--go"])[0].pickup, "held");
        assert!(ready(&free).is_empty());
        run(b.path(), &["close", &other, "--reason", "Shipped"]);
        let rows = ready(&free);
        assert_eq!(rows[0].pickup, "unclaimed");
        assert!(!rows[0].pulls_checked);
        assert!(!root.join(".git/docket/hold").join(id).exists());
    }

    #[test]
    fn machine_condition_hold_belongs_to_coordinator_and_reports_clearable_after_reset() {
        #[derive(Deserialize)]
        struct ReadyFull {
            id: String,
            pickup: String,
            stale_claim: Option<bool>,
            hold: Option<serde_json::Value>,
        }
        #[derive(Deserialize)]
        struct StalledReport {
            board: String,
            stale_holds: Vec<serde_json::Value>,
            tickets: Vec<serde_json::Value>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        run(root, &["init", "--prefix", "apple"]);
        let id_auth = create(root);
        let id_quota = create(root);
        run(root, &["go", &id_auth, "--owner"]);
        run(root, &["go", &id_quota, "--owner"]);

        // Condition hold without --recheck or --reset-at is refused.
        let missing_recheck = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HC_TERMINAL_ID", "t42")
            .args([
                "hold",
                &id_auth,
                "--reason",
                "GitHub sign-in expired",
                "--waits-on",
                "condition:auth",
            ])
            .output()
            .unwrap();
        assert_eq!(missing_recheck.status.code(), Some(2));

        // Non-condition hold with --recheck is refused.
        let wrong_target = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HC_TERMINAL_ID", "t42")
            .args([
                "hold",
                &id_auth,
                "--reason",
                "Split the task",
                "--recheck",
                "gh auth status",
            ])
            .output()
            .unwrap();
        assert_eq!(wrong_target.status.code(), Some(2));

        // Sign-in condition hold with a recheck command.
        let created_auth: serde_json::Value = serde_json::from_slice(&run(
            root,
            &[
                "hold",
                &id_auth,
                "--reason",
                "GitHub sign-in expired",
                "--waits-on",
                "condition:auth",
                "--recheck",
                "gh auth status",
            ],
        ))
        .unwrap();
        assert_eq!(created_auth["waits_on"], "condition:auth");
        assert_eq!(created_auth["owner"], "coordinator");
        assert_eq!(created_auth["clearable"], false);
        assert_eq!(created_auth["recheck"]["command"], "gh auth status");

        // Even when ticket is in_progress with no live build, it stays held (not building, not waiting_on_you).
        run(root, &["update", &id_auth, "--status", "in_progress"]);
        let rows: Vec<ReadyFull> =
            serde_json::from_slice(&run(root, &["ready", "--go"])).unwrap();
        let auth_row = rows.iter().find(|r| r.id == id_auth).unwrap();
        assert_eq!(auth_row.pickup, "held");
        assert_ne!(auth_row.stale_claim, Some(true));
        let hold = auth_row.hold.as_ref().unwrap();
        assert_eq!(hold["owner"], "coordinator");
        assert_eq!(hold["clearable"], false);
        assert_eq!(hold["recheck"]["command"], "gh auth status");

        // Human ready --go on a terminal lists it as coordinator's, never waiting on you.
        #[cfg(target_os = "linux")]
        {
            let human = Command::new("script")
                .current_dir(root)
                .env("DOCKET_BIN", env!("CARGO_BIN_EXE_docket"))
                .envs(super::support::sandbox(root))
                .env("SHELL", "/bin/sh")
                .args(["-qec", "\"$DOCKET_BIN\" ready --go", "/dev/null"])
                .output()
                .unwrap();
            assert!(human.status.success());
            let text = String::from_utf8(human.stdout).unwrap();
            assert!(!text.contains("waiting on you"), "{text}");
            assert!(text.contains("held by coordinator (auth)"), "{text}");
        }

        // Creates no owner step.
        let steps: Vec<serde_json::Value> =
            serde_json::from_slice(&run(root, &["step", "list"])).unwrap();
        assert!(steps.is_empty(), "{steps:?}");

        // Quota condition hold with a future reset_at is not clearable; past reset_at reports clearable.
        run(
            root,
            &[
                "hold",
                &id_quota,
                "--reason",
                "Neon usage limit reached",
                "--waits-on",
                "condition:quota",
                "--reset-at",
                "2099-01-01T00:00:00Z",
            ],
        );
        let listed_future: serde_json::Value =
            serde_json::from_slice(&run(root, &["hold", "--list"])).unwrap();
        assert_eq!(listed_future[&id_quota]["owner"], "coordinator");
        assert_eq!(listed_future[&id_quota]["clearable"], false);

        run(
            root,
            &[
                "hold",
                &id_quota,
                "--reason",
                "Neon usage limit reached",
                "--waits-on",
                "condition:quota",
                "--reset-at",
                "2000-01-01T00:00:00Z",
            ],
        );
        let listed_past: serde_json::Value =
            serde_json::from_slice(&run(root, &["hold", "--list"])).unwrap();
        assert_eq!(listed_past[&id_quota]["clearable"], true);
        let ready_past: Vec<ReadyFull> =
            serde_json::from_slice(&run(root, &["ready", "--go"])).unwrap();
        let quota_row = ready_past.iter().find(|r| r.id == id_quota).unwrap();
        assert_eq!(quota_row.pickup, "held");
        assert_eq!(quota_row.hold.as_ref().unwrap()["clearable"], true);

        // Stalled JSON reports clearable hold in stale_holds and board == "work".
        let stalled: StalledReport =
            serde_json::from_slice(&run(root, &["stalled"])).unwrap();
        assert_eq!(stalled.board, "work");
        assert!(stalled.stale_holds.iter().any(|h| {
            h["id"] == id_quota
                && h["clearable"] == true
                && h["condition"] == "quota"
                && h["reset_at"] == "2000-01-01T00:00:00Z"
        }));
        assert!(stalled.tickets.iter().any(|t| {
            t["id"] == id_quota && t["accounted"]["kind"] == "held" && t["accounted"]["clearable"] == true
        }));

        // Releasing clears the hold and restores unclaimed.
        run(root, &["release", &id_quota]);
        let after: Vec<ReadyFull> =
            serde_json::from_slice(&run(root, &["ready", "--go", "--unclaimed"])).unwrap();
        assert!(after.iter().any(|r| r.id == id_quota));
    }
}
