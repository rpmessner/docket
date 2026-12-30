mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use std::{fs, io::Write as _, process::Command};

    #[test]
    fn status_reads_only_this_checkout_and_config_wins() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("demo");
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .arg(&root)
                .status()
                .unwrap()
                .success()
        );
        let run = |args: &[&str]| {
            let result = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&root)
                .envs(super::support::sandbox(&dir.path().join("config")))
                .env("XDG_DATA_HOME", dir.path().join("data"))
                .env("XDG_RUNTIME_DIR", dir.path().join("run"))
                .env("HC_TERMINAL_ID", "t99")
                .args(args)
                .arg("--json")
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{:?}",
                String::from_utf8(result.stderr).unwrap()
            );
            String::from_utf8(result.stdout).unwrap().trim().to_owned()
        };
        let status = || run(&["repo", "status"]);
        assert_eq!(status(), r#"{"status":"none"}"#);
        assert!(!dir.path().join("data").exists());
        run(&["init", "--prefix", "demo"]);
        let request = run(&["repo", "request"]);
        assert_eq!(
            request,
            r#"{"status":"Requested","next":"The owner sees 'Review demo' in the docket window's top bar. Check with docket repo status."}"#
        );
        assert_eq!(status(), r#"{"status":"Requested"}"#);
        run(&["repo", "withdraw"]);
        assert_eq!(status(), r#"{"status":"Withdrawn"}"#);
        run(&["repo", "request"]);
        let data = dir.path().join("data/docket");
        let record = data.join("requests.json");
        let config = dir.path().join("config/docket/config.toml");
        let pending =
            docket_core::onboarding::pending(&data, &docket_core::coordinator::Config::default())
                .unwrap();
        docket_core::onboarding::decide(&data, &config, pending.first().unwrap(), false).unwrap();
        let before = fs::read(&record).unwrap();
        assert_eq!(
            status(),
            r#"{"status":"Declined","next":"The owner can still add this repo by hand."}"#
        );
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        writeln!(
            fs::File::create_new(&config).unwrap(),
            "repos=['{}']",
            root.display()
        )
        .unwrap();
        assert_eq!(status(), r#"{"status":"Added"}"#);
        assert_eq!(fs::read(record).unwrap(), before);
    }

    #[test]
    fn legacy_checkout_can_request_but_not_add_itself() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        let run = |args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("XDG_DATA_HOME", root)
                .env("HC_TERMINAL_ID", "t99")
                .args(args)
                .output()
                .unwrap()
        };
        assert!(run(&["init", "--prefix", "old"]).status.success());
        let config = root.join("docket.toml");
        fs::remove_file(&config).unwrap();
        assert!(!run(&["init", "--adopt"]).status.success());
        assert!(!config.exists());
        fs::File::create_new(&config)
            .unwrap()
            .write_all(b"prefix='old'")
            .unwrap();
        let task = ["new", "task", "--body", super::fixtures::proposal()];
        assert!(run(&task).status.success());
        fs::remove_file(&config).unwrap();
        fs::File::create_new(&config)
            .unwrap()
            .write_all(b"prefix='other'")
            .unwrap();
        assert!(run(&task).status.success());
        fs::remove_file(&config).unwrap();
        assert!(!run(&["init", "--adopt"]).status.success());
        assert!(!config.exists());
        for entry in fs::read_dir(root.join("tickets")).unwrap() {
            let path = entry.unwrap().path();
            if path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("other-")
            {
                fs::remove_file(path).unwrap();
            }
        }
        let ticket = fs::read_dir(root.join("tickets"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.extension().is_some_and(|ext| ext == "md"))
            .unwrap();
        let original = fs::read(&ticket).unwrap();
        for args in [&["question", "ls"][..], &["init"], &["repo", "request"]] {
            assert_eq!(run(args).stderr, b"error: run docket init --adopt\n");
        }
        let result = run(&["init", "--adopt"]);
        assert!(result.status.success(), "{:?}", result.stderr);
        assert_eq!(fs::read(&ticket).unwrap(), original);
        assert_eq!(fs::read_to_string(config).unwrap(), "prefix = \"old\"\n");
        assert!(run(&["repo", "request"]).status.success());
        assert!(!run(&["repo", "add"]).status.success());
        assert!(!root.join("docket/config.toml").exists());
        assert!(run(&["repo", "withdraw"]).status.success());
        let id = ticket.file_stem().unwrap().to_str().unwrap();
        for args in [
            &["step", "create", "Check settings", "--then", "Continue"][..],
            &[
                "question", "new", "--ticket", id, "--kind", "text", "--title", "Release", "--ask",
                "When?",
            ],
        ] {
            let out = run(args);
            let err = String::from_utf8(out.stderr).unwrap();
            assert!(out.status.success(), "{err}");
            assert_eq!(err.matches("docket repo request").count(), 1, "{err}");
        }
    }
}
