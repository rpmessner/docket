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
        serde_json::from_slice::<Created>(&run(root, &["new", "Work"]))
            .unwrap()
            .id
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
}
