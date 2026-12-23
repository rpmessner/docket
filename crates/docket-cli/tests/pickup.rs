mod executable;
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
    fn wayfinder_work_is_map_pickup_not_a_build_slot() {
        #[derive(Deserialize)]
        struct Next {
            next: Vec<String>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let mut ids = Vec::new();
        for labels in [Some("wayfinder:research"), None] {
            let mut args = vec!["new", "Work", "--body", super::fixtures::proposal()];
            if let Some(labels) = labels {
                args.extend(["--labels", labels]);
            }
            let id = serde_json::from_slice::<Created>(&run(root, &args))
                .unwrap()
                .id;
            run(root, &["go", &id, "--owner"]);
            ids.push(id);
        }
        let [map, plain] = [ids[0].as_str(), ids[1].as_str()];
        // A scratch hc with no terminals, so liveness is known and a limit is set.
        crate::executable::install(
            &root.join("hc"),
            "#!/bin/sh\ncase \"$1\" in ls) echo '{\"terminals\":[]}' ;; *) exit 1 ;; esac\n",
            0o700,
        );
        run(root, &["build-limit", "2", "--owner"]);
        let on_path = |args: &[&str]| {
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
                .args(args)
                .arg("--json")
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}");
            out.stdout
        };
        let rows: Vec<Ready> = serde_json::from_slice(&on_path(&["ready", "--go"])).unwrap();
        let pickup = |id: &str| rows.iter().find(|r| r.id == id).unwrap().pickup.as_str();
        assert_eq!(pickup(map), "map");
        assert_eq!(pickup(plain), "unclaimed");
        let free: Vec<Ready> =
            serde_json::from_slice(&on_path(&["ready", "--go", "--unclaimed"])).unwrap();
        assert_eq!(
            free.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            [plain]
        );
        let capacity: Next = serde_json::from_slice(&on_path(&["capacity"])).unwrap();
        assert_eq!(capacity.next, [plain]);
        // With no slots left, map work still never waits for one. The earlier
        // read granted the unlabelled ticket a slot, and a lower total never
        // takes a grant back, so it reads granted (docket-nwi.13).
        run(root, &["build-limit", "0", "--owner"]);
        let rows: Vec<Ready> = serde_json::from_slice(&on_path(&["ready", "--go"])).unwrap();
        let pickup = |id: &str| rows.iter().find(|r| r.id == id).unwrap().pickup.as_str();
        assert_eq!(pickup(map), "map");
        assert_eq!(pickup(plain), "granted");
        let capacity: Next = serde_json::from_slice(&on_path(&["capacity"])).unwrap();
        assert_eq!(capacity.next, [plain]);
        let stalled: StalledReport = serde_json::from_slice(&on_path(&["stalled"])).unwrap();
        let kind = |id: &str| {
            stalled
                .tickets
                .iter()
                .find(|t| t.id == id)
                .map(|t| t.accounted.kind.as_str())
        };
        assert_eq!(kind(plain), Some("waiting_for_slot"));
        assert_ne!(kind(map), Some("waiting_for_slot"));
    }

    #[test]
    fn wayfinder_go_accounts_as_map_naming_its_epic() {
        #[derive(Deserialize)]
        struct Account {
            id: String,
            accounted: MapAccount,
        }
        #[derive(Deserialize)]
        struct MapAccount {
            kind: String,
            map: Option<String>,
        }
        #[derive(Deserialize)]
        struct Stalled {
            tickets: Vec<Account>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let body = super::fixtures::proposal();
        let map = serde_json::from_slice::<Created>(&run(
            root,
            &[
                "new",
                "Map",
                "--body",
                body,
                "--type",
                "epic",
                "--labels",
                "wayfinder:map",
            ],
        ))
        .unwrap()
        .id;
        let go = |args: &[&str]| {
            let id = serde_json::from_slice::<Created>(&run(root, args))
                .unwrap()
                .id;
            run(root, &["go", &id, "--owner"]);
            id
        };
        let child = go(&[
            "new",
            "Research",
            "--body",
            body,
            "--parent",
            map.as_str(),
            "--labels",
            "wayfinder:research",
        ]);
        let loose = go(&[
            "new",
            "Loose",
            "--body",
            body,
            "--labels",
            "wayfinder:research",
        ]);
        let plain = go(&["new", "Plain", "--body", body]);
        crate::executable::install(
            &root.join("hc"),
            "#!/bin/sh\ncase \"$1\" in ls) echo '{\"terminals\":[]}' ;; *) exit 1 ;; esac\n",
            0o700,
        );
        run(root, &["build-limit", "2", "--owner"]);
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .args(["stalled", "--json"])
            .output()
            .unwrap();
        assert!(out.status.success());
        let stalled: Stalled = serde_json::from_slice(&out.stdout).unwrap();
        let row = |id: &str| stalled.tickets.iter().find(|t| t.id == id).unwrap();
        let child_row = row(&child);
        assert_eq!(child_row.accounted.kind, "map");
        assert_eq!(child_row.accounted.map.as_deref(), Some(map.as_str()));
        let loose_row = row(&loose);
        assert_eq!(loose_row.accounted.kind, "map");
        assert_eq!(loose_row.accounted.map, None);
        assert_eq!(row(&plain).accounted.kind, "stalled");
    }

    #[test]
    fn wayfinder_map_ticket_is_map_pickup_naming_itself() {
        #[derive(Deserialize)]
        struct Next {
            next: Vec<String>,
        }
        #[derive(Deserialize)]
        struct MapAccount {
            kind: String,
            map: Option<String>,
        }
        #[derive(Deserialize)]
        struct Account {
            id: String,
            accounted: MapAccount,
        }
        #[derive(Deserialize)]
        struct Stalled {
            tickets: Vec<Account>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let body = super::fixtures::proposal();
        let go = |args: &[&str]| {
            let id = serde_json::from_slice::<Created>(&run(root, args))
                .unwrap()
                .id;
            run(root, &["go", &id, "--owner"]);
            id
        };
        let map = go(&["new", "Map", "--body", body, "--labels", "wayfinder:map"]);
        let child = go(&[
            "new",
            "Research",
            "--body",
            body,
            "--parent",
            map.as_str(),
            "--labels",
            "wayfinder:research",
        ]);
        let plain = go(&["new", "Plain", "--body", body]);
        crate::executable::install(
            &root.join("hc"),
            "#!/bin/sh\ncase \"$1\" in ls) echo '{\"terminals\":[]}' ;; *) exit 1 ;; esac\n",
            0o700,
        );
        // No free slots: only the unlabelled ticket may wait for one.
        run(root, &["build-limit", "0", "--owner"]);
        let on_path = |args: &[&str]| {
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
                .args(args)
                .arg("--json")
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}");
            out.stdout
        };
        let rows: Vec<Ready> = serde_json::from_slice(&on_path(&["ready", "--go"])).unwrap();
        let pickup = |id: &str| rows.iter().find(|r| r.id == id).unwrap().pickup.as_str();
        assert_eq!(pickup(&map), "map");
        assert_eq!(pickup(&child), "map");
        assert_eq!(pickup(&plain), "waiting_for_slot");
        let capacity: Next = serde_json::from_slice(&on_path(&["capacity"])).unwrap();
        assert_eq!(capacity.next, Vec::<String>::new());
        let stalled: Stalled = serde_json::from_slice(&on_path(&["stalled"])).unwrap();
        let row = |id: &str| stalled.tickets.iter().find(|t| t.id == id).unwrap();
        assert_eq!(row(&map).accounted.kind, "map");
        assert_eq!(row(&map).accounted.map.as_deref(), Some(map.as_str()));
        assert_eq!(row(&child).accounted.map.as_deref(), Some(map.as_str()));
        assert_eq!(row(&plain).accounted.kind, "waiting_for_slot");
    }

    #[derive(Deserialize)]
    struct ReadyFull {
        id: String,
        pickup: String,
        #[serde(default)]
        stale_claim: bool,
        hold: Option<docket_core::pickup::Hold>,
    }

    #[derive(Deserialize)]
    struct StaleRow {
        id: String,
        clearable: Option<bool>,
        condition: Option<String>,
        reset_at: Option<String>,
    }

    #[derive(Deserialize)]
    struct TicketAccount {
        id: String,
        accounted: AccountedHeld,
    }

    #[derive(Deserialize)]
    struct AccountedHeld {
        kind: String,
        clearable: Option<bool>,
    }

    #[derive(Deserialize)]
    struct StalledReport {
        board: String,
        stale_holds: Vec<StaleRow>,
        tickets: Vec<TicketAccount>,
    }

    fn init_repo(root: &Path) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        run(root, &["init", "--prefix", "apple"]);
    }

    #[test]
    fn date_hold_is_listed_and_accounts_for_the_ticket_before_its_deadline() {
        use docket_core::pickup::{Hold, HoldOwner};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let id = create(root);
        run(root, &["go", &id, "--owner"]);
        let deadline = "2099-01-01T00:00:00.25Z";
        let target = "until:2099-01-01T00:00:00.25+00:00";
        let reason = "Wait for the measurement week to end";
        let created: Hold = serde_json::from_slice(&run(
            root,
            &["hold", &id, "--reason", reason, "--waits-on", target],
        ))
        .unwrap();
        let listed: std::collections::BTreeMap<String, Hold> =
            serde_json::from_slice(&run(root, &["hold", "--list"])).unwrap();
        for hold in [&created, &listed[&id]] {
            assert_eq!(hold.waits_on, target);
            assert_eq!(
                hold.recheck.as_ref().unwrap().reset_at.as_deref(),
                Some(deadline)
            );
            assert_eq!(hold.owner, Some(HoldOwner::Coordinator));
            assert_eq!(hold.clearable, Some(false));
        }

        run(root, &["update", &id, "--status", "in_progress"]);
        let ready: Vec<ReadyFull> = serde_json::from_slice(&run(root, &["ready", "--go"])).unwrap();
        let row = ready.iter().find(|r| r.id == id).unwrap();
        assert_eq!(row.pickup, "held");
        assert!(!row.stale_claim);
        assert_eq!(row.hold.as_ref().unwrap().clearable, Some(false));
        let stalled: StalledReport = serde_json::from_slice(&run(root, &["stalled"])).unwrap();
        assert!(stalled.stale_holds.is_empty());
        assert!(stalled.tickets.iter().any(|t| {
            t.id == id && t.accounted.kind == "held" && t.accounted.clearable.is_none()
        }));
    }

    #[test]
    fn date_hold_refuses_invalid_or_past_deadlines_without_saving() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let id = create(root);
        run(root, &["go", &id, "--owner"]);
        let format_error = "use a UTC RFC 3339 timestamp for until:";
        for (target, message, extra) in [
            ("until:tomorrow", format_error, &[][..]),
            ("until:2099-02-30T00:00:00Z", format_error, &[]),
            ("until:2099-01-01T00:00Z", format_error, &[]),
            ("until:2099-01-01T00:00:00+01:00", format_error, &[]),
            (
                "until:2000-01-01T00:00:00Z",
                "the until: deadline must be in the future",
                &[],
            ),
            (
                "until:2099-01-01T00:00:00Z",
                "without --recheck or --reset-at",
                &["--reset-at", "2099-02-01T00:00:00Z"],
            ),
        ] {
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("HC_TERMINAL_ID", "t42")
                .args([
                    "hold",
                    &id,
                    "--reason",
                    "Check the date",
                    "--waits-on",
                    target,
                ])
                .args(extra)
                .output()
                .unwrap();
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert_eq!(out.status.code(), Some(2), "{target}: {stderr}");
            assert!(stderr.contains(message), "{target}: {stderr}");
        }
        assert!(!root.join(".git/docket/hold").join(id).exists());
    }

    #[test]
    fn machine_condition_hold_validates_recheck_and_belongs_to_coordinator() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let id_auth = create(root);
        run(root, &["go", &id_auth, "--owner"]);

        for bad_args in [
            vec![
                "hold",
                &id_auth,
                "--reason",
                "GitHub sign-in expired",
                "--waits-on",
                "condition:auth",
            ],
            vec![
                "hold",
                &id_auth,
                "--reason",
                "Split the task",
                "--recheck",
                "gh auth status",
            ],
        ] {
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("HC_TERMINAL_ID", "t42")
                .args(&bad_args)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(2), "{bad_args:?}");
        }

        let created: docket_core::pickup::Hold = serde_json::from_slice(&run(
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
        assert_eq!(created.waits_on, "condition:auth");
        assert_eq!(
            created.owner,
            Some(docket_core::pickup::HoldOwner::Coordinator)
        );
        assert_eq!(created.clearable, Some(false));
        assert_eq!(
            created.recheck.as_ref().and_then(|r| r.command.as_deref()),
            Some("gh auth status")
        );

        run(root, &["update", &id_auth, "--status", "in_progress"]);
        let rows: Vec<ReadyFull> = serde_json::from_slice(&run(root, &["ready", "--go"])).unwrap();
        let auth_row = rows.iter().find(|r| r.id == id_auth).unwrap();
        assert_eq!(auth_row.pickup, "held");
        assert!(!auth_row.stale_claim);
        let hold = auth_row.hold.as_ref().unwrap();
        assert_eq!(
            hold.owner,
            Some(docket_core::pickup::HoldOwner::Coordinator)
        );
        assert_eq!(hold.clearable, Some(false));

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

        let steps: Vec<Created> = serde_json::from_slice(&run(root, &["step", "list"])).unwrap();
        assert!(steps.is_empty());
    }

    #[test]
    fn machine_condition_hold_reports_clearable_after_reset_and_releases() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let id_quota = create(root);
        run(root, &["go", &id_quota, "--owner"]);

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
        let listed_future: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
            serde_json::from_slice(&run(root, &["hold", "--list"])).unwrap();
        assert_eq!(
            listed_future[&id_quota].owner,
            Some(docket_core::pickup::HoldOwner::Coordinator)
        );
        assert_eq!(listed_future[&id_quota].clearable, Some(false));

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
        let listed_past: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
            serde_json::from_slice(&run(root, &["hold", "--list"])).unwrap();
        assert_eq!(listed_past[&id_quota].clearable, Some(true));

        let ready_past: Vec<ReadyFull> =
            serde_json::from_slice(&run(root, &["ready", "--go"])).unwrap();
        let quota_row = ready_past.iter().find(|r| r.id == id_quota).unwrap();
        assert_eq!(quota_row.pickup, "held");
        assert_eq!(quota_row.hold.as_ref().unwrap().clearable, Some(true));

        let stalled: StalledReport = serde_json::from_slice(&run(root, &["stalled"])).unwrap();
        assert_eq!(stalled.board, "work");
        assert!(stalled.stale_holds.iter().any(|h| {
            h.id == id_quota
                && h.clearable == Some(true)
                && h.condition.as_deref() == Some("quota")
                && h.reset_at.as_deref() == Some("2000-01-01T00:00:00Z")
        }));
        assert!(stalled.tickets.iter().any(|t| {
            t.id == id_quota && t.accounted.kind == "held" && t.accounted.clearable == Some(true)
        }));

        run(root, &["release", &id_quota]);
        let after: Vec<ReadyFull> =
            serde_json::from_slice(&run(root, &["ready", "--go", "--unclaimed"])).unwrap();
        assert!(after.iter().any(|r| r.id == id_quota));
    }
}
