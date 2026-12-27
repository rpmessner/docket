mod support;

#[cfg(test)]
mod tests {
    use crate::support;
    use docket_core::consumer_contract::Contract;
    use serde::de::{DeserializeOwned, IgnoredAny};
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
        assert_eq!(contract.version, 1);
        assert!(contract.pickup_values.contains(&"granted".into()));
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

    const READY: &[&str] = &["ready", "--go", "--json"];
    const LAUNCHER_WARNING: &str = "warning: dispatch launcher declares no version; Docket needs consumer contract version 1. Update it to support the pickup values and JSON fields used by dispatch, then have its installer write {\"version\":1} to ~/.config/docket/consumer-contract/launcher.json.";

    fn warns_launcher(out: std::process::Output) {
        assert!(out.status.success(), "{out:?}");
        let warning = String::from_utf8(out.stderr).unwrap();
        assert!(
            warning.lines().any(|line| line == LAUNCHER_WARNING),
            "{warning}"
        );
    }

    #[test]
    fn ready_go_accepts_only_the_named_launcher_additions() {
        for (body, warns) in [
            (
                r#"{"version":1,"executable":"/opt/skills/coordinator-start","issue_chat":true}"#,
                false,
            ),
            (r#"{"version":1,"issue_chat":true,"unknown":false}"#, true),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            init(root);
            let config = root.join(".config/docket/consumer-contract");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::File::create_new(config.join("launcher.json"))
                .unwrap()
                .write_all(body.as_bytes())
                .unwrap();
            let first = run(root, READY);
            assert!(first.status.success(), "{first:?}");
            let warning = String::from_utf8(first.stderr).unwrap();
            assert_eq!(warning.contains("dispatch launcher"), warns, "{warning}");
            let second = run(root, READY);
            assert!(second.status.success(), "{second:?}");
            let warning = String::from_utf8(second.stderr).unwrap();
            assert!(!warning.contains("dispatch launcher"), "{warning}");
        }
    }

    #[test]
    fn ready_go_warns_again_on_the_next_local_day() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        // These two fixed-offset zones show consecutive dates at the same instant.
        warns_launcher(run_in_zone(root, READY, "Etc/GMT+12"));
        warns_launcher(run_in_zone(root, READY, "Etc/GMT-12"));
    }

    #[test]
    fn ready_go_still_warns_if_the_stamp_cannot_be_written() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        // A directory at the stamp path blocks a file replacement, even as root.
        std::fs::create_dir_all(
            root.join(".local/share/docket/consumer-contract-warnings/launcher-1"),
        )
        .unwrap();
        warns_launcher(run(root, READY));
        warns_launcher(run(root, READY));
    }

    #[test]
    fn ready_go_warns_each_behind_consumer_once_without_changing_stdout() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root);
        let config = root.join(".config/docket/consumer-contract");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::File::create_new(config.join("launcher.json"))
            .unwrap()
            .write_all(b"{\"version\":1}")
            .unwrap();
        let legacy = root.join(".local/share/docket/consumer-contract-warnings/guard-hook-1");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::File::create_new(legacy).unwrap();
        let first = run(root, READY);
        assert!(first.status.success(), "{first:?}");
        let warning = String::from_utf8(first.stderr).unwrap();
        assert!(
            warning.contains("guard hook") && warning.contains("contract version 1"),
            "{warning}"
        );
        assert!(!warning.contains("dispatch launcher"), "{warning}");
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
