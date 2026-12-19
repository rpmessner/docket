//! Jev scoring through the CLI. A recording `curl` stands in for the network;
//! nothing reaches `TypeSafe`.
mod support;
#[cfg(test)]
mod tests {
    use std::{
        fs,
        io::Write,
        os::unix::fs::PermissionsExt,
        path::{Path, PathBuf},
        process::{Command, Output},
        time::{Duration, Instant},
    };

    const TICKET: &str = include_str!("../../docket-core/tests/fixtures/complete.ticket");
    /// A throwaway value made up for these tests, not a `TypeSafe` key.
    const KEY: &str = "fixture-not-a-key-7f3a";
    const REPLY: &str = r#"{"model":"jev-1.16.0","answers":{"model":{"type":"choice","choice":"opus","confidence":0.8,"probabilities":{}},"size":{"type":"choice","choice":"large","confidence":0.7,"probabilities":{}}},"usage":{"input_tokens":1,"output_tokens":0}}"#;

    fn put(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::File::create(path)
            .expect("create")
            .write_all(text.as_bytes())
            .expect("write");
    }

    struct Repo(tempfile::TempDir);

    impl Repo {
        /// A repo with prefix `test`, ticket test-1, and a recording curl that
        /// runs `then` after saving its arguments and configuration.
        fn new(settings: &str, then: &str) -> Self {
            let dir = tempfile::tempdir().expect("temp");
            let root = dir.path();
            assert!(
                Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(root)
                    .status()
                    .expect("git")
                    .success()
            );
            put(&root.join("docket.toml"), "prefix = \"test\"\n");
            put(&root.join("tickets/test-1.md"), TICKET);
            put(&root.join("secret/key"), &format!("{KEY}\n"));
            put(
                &root.join("docket/config.toml"),
                &settings.replace("KEY_FILE", &root.join("secret/key").display().to_string()),
            );
            let curl = root.join("bin/curl");
            put(
                &curl,
                &format!(
                    "#!/bin/sh\nn=$(ls {calls} | wc -l)\nprintf '%s\\n' \"$@\" > {calls}/$n.argv\ncat > {calls}/$n.config\n{then}\n",
                    calls = root.join("calls").display()
                ),
            );
            fs::create_dir(root.join("calls")).expect("calls");
            fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).expect("chmod");
            Self(dir)
        }

        fn root(&self) -> &Path {
            self.0.path()
        }

        fn run(&self, args: &[&str]) -> Output {
            let path = format!("{}:/usr/bin:/bin", self.root().join("bin").display());
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .args(args)
                .current_dir(self.root())
                .envs(super::support::sandbox(self.root()))
                .env("PATH", path)
                .env("HC_TERMINAL_ID", "t9")
                .output()
                .expect("docket")
        }

        fn ok(&self, args: &[&str]) -> String {
            let out = self.run(args);
            assert!(out.status.success(), "{args:?}: {out:?}");
            String::from_utf8(out.stdout).expect("utf8")
        }

        fn calls(&self) -> Vec<PathBuf> {
            let mut calls: Vec<_> = fs::read_dir(self.root().join("calls"))
                .expect("calls")
                .map(|entry| entry.expect("entry").path())
                .filter(|path| path.extension().is_some_and(|e| e == "config"))
                .collect();
            calls.sort();
            calls
        }

        fn score(&self) -> Shown {
            serde_json::from_str(&self.ok(&["score", "test-1", "--json"])).expect("json")
        }
    }

    #[derive(serde::Deserialize)]
    struct Shown {
        size: String,
        model: Option<String>,
        score: Option<Scored>,
        r#override: Option<Overridden>,
    }

    #[derive(serde::Deserialize)]
    struct Scored {
        jev_model: String,
        size_pick: String,
    }

    #[derive(serde::Deserialize)]
    struct Overridden {
        reason: String,
        by: String,
    }

    #[derive(serde::Deserialize)]
    struct Capacity {
        #[serde(default)]
        scores: std::collections::BTreeMap<String, Shown>,
    }

    #[derive(serde::Deserialize)]
    struct Ticket {
        go: Option<serde::de::IgnoredAny>,
    }

    const OPTED_IN: &str = "[jev]\nprojects = [\"test\"]\nkey_file = \"KEY_FILE\"\n";

    fn replying() -> String {
        format!("printf '%s' '{REPLY}'")
    }

    #[test]
    fn go_scores_once_and_a_body_edit_before_start_scores_again() {
        let repo = Repo::new(OPTED_IN, &replying());
        repo.ok(&["go", "test-1", "--owner"]);
        assert_eq!(repo.calls().len(), 1);
        let score = repo.score();
        assert_eq!(score.size, "large");
        assert_eq!(score.model.as_deref(), Some("opus"));
        assert_eq!(score.score.expect("score").jev_model, "jev-1.16.0");

        repo.ok(&["check"]);
        let capacity: Capacity =
            serde_json::from_str(&repo.ok(&["capacity", "--json"])).expect("json");
        assert_eq!(capacity.scores["test-1"].size, "large");
        assert_eq!(repo.calls().len(), 1, "check and capacity send nothing new");

        let body = TICKET
            .split_once("\n---\n")
            .expect("frontmatter")
            .1
            .replace("Hello.", "Hello again.");
        repo.ok(&["update", "test-1", "--body", &body]);
        assert_eq!(repo.calls().len(), 2, "a body edit rescores once");
        repo.ok(&["update", "test-1", "--status", "in_progress"]);
        repo.ok(&[
            "update",
            "test-1",
            "--body",
            &body.replace("again", "later"),
        ]);
        assert_eq!(repo.calls().len(), 2, "after start, nothing is sent");
    }

    #[test]
    fn the_key_travels_on_stdin_and_is_never_stored() {
        let repo = Repo::new(OPTED_IN, &replying());
        repo.ok(&["go", "test-1", "--owner"]);
        let [config] = repo.calls().try_into().expect("one call");
        let argv = fs::read_to_string(config.with_extension("argv")).expect("argv");
        assert!(!argv.contains(KEY), "{argv}");
        let sent = fs::read_to_string(&config).expect("config");
        assert!(sent.contains(&format!("Authorization: Bearer {KEY}")));
        assert!(sent.contains("url = \"https://api.typesafe.ai/v1/systemone\""));
        assert!(sent.contains("Read me"), "the ticket text is the state");
        let record =
            fs::read_to_string(repo.root().join(".git/docket/jev/test-1")).expect("record");
        assert!(!record.contains(KEY));
        assert!(!repo.ok(&["score", "test-1"]).contains(KEY));
    }

    #[test]
    fn nothing_is_sent_without_the_opt_in_or_the_key() {
        for settings in [
            "",
            "[jev]\nprojects = [\"other\"]\nkey_file = \"KEY_FILE\"\n",
            "[jev]\nprojects = [\"test\"]\n",
            "[jev]\nprojects = [\"test\"]\nkey_file = \"/nonexistent/key\"\n",
        ] {
            let repo = Repo::new(settings, &replying());
            repo.ok(&["go", "test-1", "--owner"]);
            assert!(repo.calls().is_empty(), "{settings}");
            let score = repo.score();
            assert_eq!(score.size, "medium");
            assert_eq!(score.model, None);
            assert!(score.score.is_none());
        }
    }

    #[test]
    fn a_slow_jev_cannot_hold_go_past_the_deadline() {
        let repo = Repo::new(OPTED_IN, "exec sleep 30");
        let started = Instant::now();
        repo.ok(&["go", "test-1", "--owner"]);
        assert!(started.elapsed() < Duration::from_secs(10));
        let shown: Ticket =
            serde_json::from_str(&repo.ok(&["show", "test-1", "--json"])).expect("json");
        assert!(shown.go.is_some(), "Go still succeeds");
        let score = repo.score();
        assert!(score.score.is_none());
        assert_eq!(score.size, "medium");
    }

    #[test]
    fn an_override_with_a_reason_wins() {
        let repo = Repo::new(OPTED_IN, &replying());
        repo.ok(&["go", "test-1", "--owner"]);
        let refused = repo.run(&["score", "test-1", "--size", "small"]);
        assert!(!refused.status.success(), "a reason is required");
        repo.ok(&[
            "score",
            "test-1",
            "--size",
            "small",
            "--reason",
            "Only the docs change",
        ]);
        let score = repo.score();
        assert_eq!(score.size, "small");
        assert_eq!(score.model.as_deref(), Some("opus"));
        let set = score.r#override.expect("override");
        assert_eq!(set.reason, "Only the docs change");
        assert_eq!(set.by, "t9");
        assert_eq!(score.score.expect("kept").size_pick, "large");
        repo.ok(&["score", "test-1", "--clear"]);
        assert_eq!(repo.score().size, "large");
    }
}
