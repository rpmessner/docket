mod support;

#[cfg(test)]
mod tests {
    use crate::support;
    use docket_core::{
        Repository,
        column::{Actor, Change, Event, Run},
        consumer_contract::Contract,
    };
    use serde::{
        Deserialize,
        de::{DeserializeOwned, IgnoredAny},
    };
    use std::{
        collections::{BTreeMap, BTreeSet},
        io::Write,
        path::Path,
        process::Command,
    };

    fn run(root: &Path, args: &[&str]) -> std::process::Output {
        run_in_zone(root, args, "UTC")
    }

    fn run_in_zone(root: &Path, args: &[&str], zone: &str) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(support::sandbox(root))
            .env("TZ", zone)
            .args(args)
            .output()
            .unwrap()
    }

    fn json<T: DeserializeOwned>(root: &Path, args: &[&str]) -> T {
        let out = run(root, args);
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    #[test]
    fn contract_is_available_without_a_repo() {
        let dir = tempfile::tempdir().unwrap();
        let contract: Contract = json(dir.path(), &["contract", "--json"]);
        assert_eq!(contract.version, 5);
        assert_eq!(contract.consumers.len(), 1);
        assert_eq!(contract.consumers[0].id, "guard-hook");
        assert_eq!(contract.pickup_values, Vec::<String>::new());
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn install_refuses_before_cargo_when_the_guard_declaration_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let contract = dir.path().join("crates/docket-core/src");
        std::fs::create_dir_all(&contract).unwrap();
        std::fs::File::create(contract.join("consumer_contract.json"))
            .unwrap()
            .write_all(docket_core::consumer_contract::JSON.as_bytes())
            .unwrap();
        let out = run(dir.path(), &["install"]);
        assert!(!out.status.success(), "{out:?}");
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains("Docket install refused:"), "{error}");
        assert!(error.contains("guard hook declares no version"), "{error}");
        assert!(error.contains("guard-hook.json"), "{error}");
    }

    #[test]
    fn contract_lists_the_ask_filing_verbs_and_the_reused_field() {
        let dir = tempfile::tempdir().unwrap();
        let contract: Contract = json(dir.path(), &["contract", "--json"]);
        assert!(contract.launcher_fields["question new"].contains(&"reused".into()));
        let step = &contract.launcher_fields["step create"];
        assert!(step.contains(&"id".into()) && step.contains(&"reused".into()));
        for verb in ["question new flags", "step create flags"] {
            assert_eq!(contract.launcher_fields[verb], ["--one-ask"], "{verb}");
        }
    }

    #[test]
    fn guard_paths_keys_match_the_versioned_declaration() {
        let dir = tempfile::tempdir().unwrap();
        let actual: BTreeMap<String, Option<IgnoredAny>> =
            json(dir.path(), &["guard", "paths", "--json"]);
        let contract: Contract = json(dir.path(), &["contract", "--json"]);
        let actual: BTreeSet<_> = actual.into_keys().collect();
        let declared: BTreeSet<_> = contract.guard_paths_keys.into_iter().collect();
        assert_eq!(
            actual, declared,
            "raise the consumer contract version for a changed guard key"
        );
    }

    #[test]
    fn retired_controls_are_not_commands_or_owner_window_sends() {
        #[derive(Deserialize)]
        struct GuardPaths {
            owner_ui_send: Vec<String>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let guard: GuardPaths = json(root, &["guard", "paths", "--json"]);
        assert_eq!(guard.owner_ui_send, ["answer"]);
        for path in [
            "go",
            "hold",
            "release",
            "first",
            "pause",
            "resume",
            "park",
            "unpark",
            "park-unmarked",
            "triage",
            "column switch",
            "column preview",
        ] {
            let mut args: Vec<_> = path.split_whitespace().collect();
            args.push("--json");
            let out = run(root, &args);
            assert!(!out.status.success(), "{path}");
            let reply: BTreeMap<String, String> = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(reply["code"], "unknown_command", "{path}: {reply:?}");
        }
    }

    /// Exercise the wire as well as the version snapshot: a listed field can
    /// remain in the inventory while someone removes it from a serializer.
    #[test]
    fn cli_reads_keep_their_consumer_fields() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        let contract: Contract = json(root, &["contract", "--json"]);
        let check = |path: &str, record: &BTreeMap<String, Option<IgnoredAny>>| {
            for key in &contract.launcher_fields[path] {
                assert!(record.contains_key(key), "{path} lost {key}: {record:?}");
            }
        };
        for args in [
            &["contract", "--json"][..],
            &["check", "--all", "--json"],
            &["doc", "path", "loop", "test-1", "--json"],
            &["repo", "status", "--json"],
            &["repo", "review-routing", "--json"],
            &[
                "pull",
                "checkout",
                "https://github.com/example/repo/pull/1",
                "--json",
            ],
        ] {
            let path = match args {
                ["doc", "path", ..] | ["repo", _, ..] | ["pull", "checkout", ..] => {
                    args[..2].join(" ")
                }
                _ => args[0].into(),
            };
            check(&path, &json(root, args));
        }
        std::fs::File::create_new(root.join("tickets/test-1.md"))
            .unwrap()
            .write_all(include_bytes!(
                "../../docket-core/tests/fixtures/complete.ticket"
            ))
            .unwrap();
        Repository::move_column(
            root,
            "test-1",
            None,
            Change {
                actor: Actor::Owner,
                cause: Event::Schedule,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
        let ready: Vec<_> = json(root, &["ready", "--json"]);
        assert_eq!(ready.len(), 1);
        check("ready", &ready[0]);
    }

    fn init(root: &Path) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        assert!(run(root, &["init", "--prefix", "test"]).status.success());
    }

    #[test]
    fn explicit_json_refusals_keep_the_plain_diagnostic_and_exit_status() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        for (args, code, text) in [
            (
                &["show", "test-missing"][..],
                "not_found",
                "ticket not found",
            ),
            (&["no-such-command"], "unknown_command", "unknown command"),
            (&["show"], "invalid_arguments", "Usage: docket show"),
            (
                &["question", "new", "--design-options", "{"],
                "invalid_arguments",
                "Usage: docket question new",
            ),
            (
                &[
                    "question",
                    "new",
                    "--pull",
                    "https://github.com/sample/repo/pull/1",
                ],
                "not_allowed",
                "Pull requests tab",
            ),
            (
                &["question", "show", "test-q-0000000000000000"],
                "not_found",
                "test-q-0000000000000000",
            ),
            (&["capacity", "order"], "owner_only", "Only the owner"),
        ] {
            let plain = run(root, args);
            assert_eq!(plain.status.code(), Some(2), "{plain:?}");
            assert!(plain.stdout.is_empty(), "{plain:?}");
            let mut explicit = args.to_vec();
            explicit.push("--json");
            let coded = run(root, &explicit);
            assert_eq!(coded.status, plain.status);
            assert_eq!(coded.stderr, plain.stderr);
            let reply: BTreeMap<String, String> = serde_json::from_slice(&coded.stdout)
                .unwrap_or_else(|error| panic!("{args:?}: {error}: {coded:?}"));
            assert_eq!(reply.len(), 2, "{reply:?}");
            assert_eq!(reply["code"], code);
            assert!(reply["message"].contains(text), "{reply:?}");
        }
        let outside = tempfile::tempdir().unwrap();
        let failed = run(outside.path(), &["show", "test-missing", "--json"]);
        assert_eq!(failed.status.code(), Some(2));
        let reply: BTreeMap<String, String> = serde_json::from_slice(&failed.stdout).unwrap();
        assert_eq!(reply["code"], "docket_failed");
    }

    const READY: &[&str] = &["ready", "--json"];
    const GUARD_WARNING: &str = "warning: guard hook declares no version; Docket needs consumer contract version 5. Update it to support the command inventory, JSON refusal codes and guard path keys, then have its installer write {\"version\":5} to ~/.config/docket/consumer-contract/guard-hook.json.";

    fn warns_guard(out: &std::process::Output) {
        assert!(out.status.success(), "{out:?}");
        let warning = std::str::from_utf8(&out.stderr).unwrap();
        assert!(
            warning.lines().any(|line| line == GUARD_WARNING),
            "{warning}"
        );
    }

    #[test]
    fn ready_ignores_launcher_declarations() {
        for launcher in [None, Some(r#"{"version":2,"issue_chat":true}"#)] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            init(root);
            let config = root.join(".config/docket/consumer-contract");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::File::create_new(config.join("guard-hook.json"))
                .unwrap()
                .write_all(br#"{"version":5}"#)
                .unwrap();
            if let Some(body) = launcher {
                std::fs::File::create_new(config.join("launcher.json"))
                    .unwrap()
                    .write_all(body.as_bytes())
                    .unwrap();
            }
            let out = run(root, READY);
            assert!(out.status.success(), "{out:?}");
            let warning = std::str::from_utf8(&out.stderr).unwrap();
            assert!(!warning.contains("consumer contract version"), "{warning}");
        }
    }

    #[test]
    fn ready_warns_again_on_the_next_local_day() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        // These two fixed-offset zones show consecutive dates at the same instant.
        warns_guard(&run_in_zone(root, READY, "Etc/GMT+12"));
        warns_guard(&run_in_zone(root, READY, "Etc/GMT-12"));
    }

    #[test]
    fn ready_still_warns_if_the_stamp_cannot_be_written() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        // A directory at the stamp path blocks a file replacement, even as root.
        std::fs::create_dir_all(
            root.join(".local/share/docket/consumer-contract-warnings/guard-hook-5"),
        )
        .unwrap();
        warns_guard(&run(root, READY));
        warns_guard(&run(root, READY));
    }

    #[test]
    fn ready_warns_once_for_the_guard_without_changing_stdout() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        let legacy = root.join(".local/share/docket/consumer-contract-warnings/guard-hook-1");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::File::create_new(legacy).unwrap();
        let first = run(root, READY);
        warns_guard(&first);
        let second = run(root, READY);
        assert!(second.status.success(), "{second:?}");
        assert_eq!(first.stdout, second.stdout);
        assert!(
            !String::from_utf8(second.stderr)
                .unwrap()
                .contains("guard hook")
        );
    }
}
