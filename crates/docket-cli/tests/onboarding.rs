#[cfg(test)]
mod tests {
    use std::{fs, io::Write as _, process::Command};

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
                .env("XDG_DATA_HOME", root)
                .env("XDG_CONFIG_HOME", root)
                .env("PATH", "/usr/bin")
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
        assert!(run(&["new", "task"]).status.success());
        fs::remove_file(&config).unwrap();
        fs::File::create_new(&config)
            .unwrap()
            .write_all(b"prefix='other'")
            .unwrap();
        assert!(run(&["new", "task"]).status.success());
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
            .next()
            .unwrap()
            .unwrap()
            .path();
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
