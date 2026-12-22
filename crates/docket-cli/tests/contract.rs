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
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(support::sandbox(root))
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
            assert!(
                Command::new("git")
                    .current_dir(root)
                    .args(["init", "-q"])
                    .status()
                    .unwrap()
                    .success()
            );
            assert!(run(root, &["init", "--prefix", "test"]).status.success());
            let config = root.join(".config/docket/consumer-contract");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::File::create_new(config.join("launcher.json"))
                .unwrap()
                .write_all(body.as_bytes())
                .unwrap();
            let out = run(root, &["ready", "--go", "--json"]);
            assert!(out.status.success(), "{out:?}");
            let warning = String::from_utf8(out.stderr).unwrap();
            assert_eq!(warning.contains("dispatch launcher"), warns, "{warning}");
        }
    }

    #[test]
    fn ready_go_warns_each_behind_consumer_once_without_changing_stdout() {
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
        assert!(run(root, &["init", "--prefix", "test"]).status.success());
        let config = root.join(".config/docket/consumer-contract");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::File::create_new(config.join("launcher.json"))
            .unwrap()
            .write_all(b"{\"version\":1}")
            .unwrap();
        let args = ["ready", "--go", "--json"];
        let first = run(root, &args);
        assert!(first.status.success(), "{first:?}");
        let warning = String::from_utf8(first.stderr).unwrap();
        assert!(
            warning.contains("guard hook") && warning.contains("contract version 1"),
            "{warning}"
        );
        assert!(!warning.contains("dispatch launcher"), "{warning}");
        let second = run(root, &args);
        assert!(second.status.success(), "{second:?}");
        assert_eq!(first.stdout, second.stdout);
        assert!(
            !String::from_utf8(second.stderr)
                .unwrap()
                .contains("guard hook")
        );
    }
}
