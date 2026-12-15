mod support;
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{fs, process::Command};
    #[derive(Deserialize)]
    struct Item {
        id: String,
        body: String,
        state: String,
        evidence: Vec<String>,
    }
    #[test]
    fn messages_across_checkouts() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .current_dir(root)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q"]);
        let run = |cwd: &std::path::Path, args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(cwd)
                .envs(super::support::sandbox(root))
                .args(args)
                .output()
                .unwrap()
        };
        assert!(run(root, &["init", "--prefix", "app"]).status.success());
        git(&["add", "."]);
        git(&[
            "-c",
            "user.name=A",
            "-c",
            "user.email=a@example.org",
            "commit",
            "--allow-empty",
            "-qm",
            "init",
        ]);
        git(&["worktree", "add", "-q", "--detach", "other"]);
        let body = "## Answer\n\n---\n\n```\nX\n```\n";
        let result = run(
            root,
            &[
                "message",
                "new",
                "--from",
                "Atlas",
                "--asked",
                "Why?",
                "--title",
                "Because",
                "--body",
                body,
                "--evidence",
                "a",
                "--evidence",
                "b",
                "--json",
            ],
        );
        assert!(result.status.success(), "{:?}", result.stderr);
        let item: Item = serde_json::from_slice(&result.stdout).unwrap();
        let rows: Vec<Item> =
            serde_json::from_slice(&run(&root.join("other"), &["message", "ls", "--json"]).stdout)
                .unwrap();
        assert_eq!(rows.first().unwrap().id, item.id);
        let shown: Item =
            serde_json::from_slice(&run(root, &["message", "show", &item.id, "--json"]).stdout)
                .unwrap();
        assert_eq!(shown.body, body);
        assert_eq!(shown.state, "unread");
        assert_eq!(shown.evidence, ["a", "b"]);
        fs::File::create_new(root.join(".git/docket/messages/broken.md")).unwrap();
        let result = run(root, &["message", "ls"]);
        assert!(!result.status.success());
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("broken.md")
        );
    }
}
