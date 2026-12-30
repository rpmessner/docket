//! Jev scoring through the CLI. A recording `curl` stands in for the network;
//! nothing reaches `TypeSafe`.
mod executable;
mod support;
#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        column::{Actor, Change, Column, Event, Run},
    };
    use std::{
        fs,
        io::Write,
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
            executable(
                &root.join("bin/curl"),
                &format!(
                    "n=$(ls {calls} | wc -l)\nprintf '%s\\n' \"$@\" > {calls}/$n.argv\ncat > {calls}/$n.config\n{then}",
                    calls = root.join("calls").display()
                ),
            );
            fs::create_dir(root.join("calls")).expect("calls");
            // Existing fixture tests must neither read nor write the real keyring.
            executable(&root.join("bin/keyctl"), "exit 1");
            let fixture = Self(dir);
            fixture.move_card(Actor::Owner, Event::Schedule, Run::Idle);
            fixture
        }

        fn root(&self) -> &Path {
            self.0.path()
        }

        fn move_card(&self, actor: Actor, cause: Event, run: Run) {
            let repo = Repository::load(self.root()).expect("repo");
            let card = repo.get("test-1").expect("ticket");
            Repository::move_column(
                self.root(),
                &card.id,
                card.column_move(),
                Change {
                    actor,
                    cause,
                    run,
                    public_reason: None,
                    at: jiff::Timestamp::now(),
                },
            )
            .expect("save card move");
        }

        fn column(&self) -> Column {
            Repository::load(self.root())
                .unwrap()
                .get("test-1")
                .unwrap()
                .column()
        }

        fn command(&self, args: &[&str]) -> Command {
            let docket = env!("CARGO_BIN_EXE_docket");
            let mut cmd =
                if cfg!(target_os = "linux") && std::env::var_os("DOCKET_TEST_KEYRING").is_some() {
                    let mut command = Command::new("keyctl");
                    // Do not possess the shared fixture ring: exercise its UID permissions.
                    command.args(["session", "-", docket]);
                    command
                } else {
                    Command::new(docket)
                };
            let path = format!("{}:/usr/bin:/bin", self.root().join("bin").display());
            cmd.args(args)
                .current_dir(self.root())
                .envs(super::support::sandbox(self.root()))
                .env("PATH", path)
                .env("HC_TERMINAL_ID", "t9");
            cmd
        }

        fn run(&self, args: &[&str]) -> Output {
            self.command(args).output().expect("docket")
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

    const OPTED_IN: &str = "[jev]\nprojects = [\"test\"]\nkey_file = \"KEY_FILE\"\n";

    fn replying() -> String {
        format!("printf '%s' '{REPLY}'")
    }

    #[test]
    fn ready_scores_once_and_a_body_edit_before_start_scores_again() {
        let repo = Repo::new(OPTED_IN, &replying());
        repo.ok(&["check"]);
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
        repo.move_card(Actor::Coordinator, Event::PickUp, Run::Running);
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
        repo.ok(&["check"]);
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
            repo.ok(&["check"]);
            assert!(repo.calls().is_empty(), "{settings}");
            let score = repo.score();
            assert_eq!(score.size, "medium");
            assert_eq!(score.model, None);
            assert!(score.score.is_none());
        }
    }

    #[test]
    fn a_slow_jev_check_is_bounded_and_leaves_the_card_ready() {
        let repo = Repo::new(OPTED_IN, "exec sleep 30");
        let started = Instant::now();
        repo.ok(&["check"]);
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(repo.column(), Column::Ready);
        let score = repo.score();
        assert!(score.score.is_none());
        assert_eq!(score.size, "medium");
    }

    #[test]
    fn an_override_with_a_reason_wins() {
        let repo = Repo::new(OPTED_IN, &replying());
        repo.ok(&["check"]);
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

    const OP_KEY: &str = "fixture-op-not-a-key-2c9d";
    const OP_REF: &str = "op://Private/TypeSafe/key";
    #[cfg(target_os = "linux")]
    const CACHE_NAME: &str =
        "docket:jev:73505142f139df99071dd78b89e8293129a20398f117fe1de8e740598265db59";

    fn executable(path: &Path, body: &str) {
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        crate::executable::install(path, &format!("#!/bin/sh\n{body}\n"), 0o700);
    }

    #[cfg(target_os = "linux")]
    fn in_scratch_keyring(test: &str) -> Option<String> {
        const RING: &str = "DOCKET_TEST_KEYRING";
        if let Ok(ring) = std::env::var(RING) {
            assert!(ring.parse::<i32>().is_ok_and(|id| id > 0));
            return Some(ring);
        }
        let probe = Command::new("/usr/bin/keyctl")
            .args(["session", "-", "keyctl", "id", "@s"])
            .output();
        if !probe.is_ok_and(|output| output.status.success()) {
            return None; // keyutils or kernel session keyrings aren't available here
        }
        let out = Command::new("/usr/bin/keyctl")
            .args([
                "session",
                "-",
                "sh",
                "-c",
                "DOCKET_TEST_KEYRING=$(keyctl id @s) && export DOCKET_TEST_KEYRING && \
                 keyctl setperm \"$DOCKET_TEST_KEYRING\" 0x3f3f0000 && exec \"$@\"",
                "sh",
            ])
            .arg(std::env::current_exe().expect("test binary"))
            .args(["--exact", test])
            .output()
            .expect("run in isolated keyring");
        assert!(out.status.success(), "{out:?}");
        assert!(
            String::from_utf8(out.stdout)
                .expect("test output")
                .contains("1 passed")
        );
        None
    }

    #[cfg(target_os = "linux")]
    fn use_scratch_keyring(repo: &Repo, ring: &str) {
        executable(
            &repo.root().join("bin/keyctl"),
            &format!(
                "if env | grep -Fq '{OP_KEY}'; then exit 1; fi\n\
                 if [ \"$1\" = timeout ]; then printf '%s\\n' \"$3\" >> '{timeouts}'; fi\n\
                 for arg do\n  shift\n  case \"$arg\" in *'{OP_KEY}'*) exit 1;; @us) arg={ring};; esac\n  set -- \"$@\" \"$arg\"\ndone\nexec /usr/bin/keyctl \"$@\"",
                timeouts = repo.root().join("timeouts").display(),
            ),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn separate_docket_commands_share_one_successful_op_read() {
        let Some(ring) =
            in_scratch_keyring("tests::separate_docket_commands_share_one_successful_op_read")
        else {
            return;
        };
        let repo = Repo::new(&op_settings("test"), "exit 7");
        use_scratch_keyring(&repo, &ring);
        let curl = repo.root().join("bin/curl");
        executable(&curl, "cat >/dev/null; exit 7");
        fake_op(&repo, &format!("printf '%s' '{OP_KEY}'"));
        let out = repo.run(&["check"]);
        assert!(out.status.success());
        assert!(op_called(&repo));
        assert!(!leaks(&out.stdout) && !leaks(&out.stderr));
        fs::remove_file(repo.root().join("opcalls/argv")).expect("reset call marker");
        executable(
            &curl,
            &format!(
                "grep -Fxq 'header = \"Authorization: Bearer {OP_KEY}\"' || exit 22\n{}",
                replying()
            ),
        );
        fake_op(&repo, "exit 1");
        let out = repo.run(&["check"]);
        assert!(out.status.success());
        assert!(!leaks(&out.stdout) && !leaks(&out.stderr));
        assert!(
            !op_called(&repo),
            "check should reuse the key without calling op"
        );
        assert_eq!(repo.score().size, "large", "the same key reaches Jev");
        let described = Command::new("/usr/bin/keyctl")
            .args(["list", &ring])
            .output()
            .expect("list fixture keyring");
        assert!(described.status.success());
        let list = String::from_utf8(described.stdout).expect("keyring listing");
        assert!(list.contains(CACHE_NAME) && !list.contains(OP_REF) && !list.contains(OP_KEY));
        assert_eq!(
            fs::read_to_string(repo.root().join("timeouts")).expect("recorded TTL"),
            "28800\n",
            "read does not extend the lifetime"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_expired_key_is_not_reused_and_locked_op_is_not_cached() {
        let Some(ring) =
            in_scratch_keyring("tests::an_expired_key_is_not_reused_and_locked_op_is_not_cached")
        else {
            return;
        };
        let repo = Repo::new(&op_settings("test"), "exit 7");
        use_scratch_keyring(&repo, &ring);
        executable(&repo.root().join("bin/curl"), "cat >/dev/null; exit 7");
        fake_op(&repo, &format!("printf '%s' '{OP_KEY}'"));
        repo.ok(&["check"]);
        assert!(op_called(&repo));

        // Compress eight hours to one second using the same real kernel timer.
        let expired = Command::new("timeout")
            .args([
                "5",
                "sh",
                "-c",
                "id=$(/usr/bin/keyctl rlist \"$1\") && \
                /usr/bin/keyctl timeout \"$id\" 1 && \
                while /usr/bin/keyctl pipe \"$id\" >/dev/null 2>&1; do sleep .05; done",
                "sh",
                &ring,
            ])
            .output()
            .expect("expire throwaway key");
        assert!(expired.status.success(), "{expired:?}");

        fake_op(&repo, &format!("printf '%s' '{OP_KEY}' >&2; exit 1"));
        for _ in 0..2 {
            fs::remove_file(repo.root().join("opcalls/argv")).expect("reset call marker");
            let out = repo.run(&["check"]);
            assert!(out.status.success());
            assert!(!leaks(&out.stdout) && !leaks(&out.stderr));
            assert!(op_called(&repo), "each action asks op again when locked");
        }
        assert_eq!(
            fs::read_to_string(repo.root().join("timeouts")).expect("recorded TTL"),
            "28800\n",
            "locked op does not publish a key"
        );
        assert!(repo.score().score.is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn simultaneous_commands_in_distinct_repos_ask_op_only_once() {
        let Some(ring) =
            in_scratch_keyring("tests::simultaneous_commands_in_distinct_repos_ask_op_only_once")
        else {
            return;
        };
        let left = Repo::new(&op_settings("test"), &replying());
        let right = Repo::new(&op_settings("test"), &replying());
        for repo in [&left, &right] {
            use_scratch_keyring(repo, &ring);
            fake_op(repo, &format!("sleep .4; printf '%s' '{OP_KEY}'"));
            executable(
                &repo.root().join("bin/curl"),
                &format!("cat >/dev/null; {}", replying()),
            );
        }
        let args = ["check"];
        let first = left.command(&args).spawn().expect("start first");
        let second = right.command(&args).spawn().expect("start second");
        for child in [first, second] {
            assert!(child.wait_with_output().expect("docket").status.success());
        }
        assert_ne!(
            op_called(&left),
            op_called(&right),
            "exactly one op call across repos"
        );
        assert_eq!(left.score().size, "large");
        assert_eq!(right.score().size, "large");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn jev_rejecting_a_cached_key_makes_the_next_command_ask_op() {
        let Some(ring) =
            in_scratch_keyring("tests::jev_rejecting_a_cached_key_makes_the_next_command_ask_op")
        else {
            return;
        };
        let repo = Repo::new(&op_settings("test"), "exit 7");
        use_scratch_keyring(&repo, &ring);
        let curl = repo.root().join("bin/curl");
        executable(&curl, "cat >/dev/null; exit 7");
        fake_op(&repo, &format!("printf '%s' '{OP_KEY}'"));
        repo.ok(&["check"]);
        fs::remove_file(repo.root().join("opcalls/argv")).expect("reset call marker");

        executable(&curl, "cat >/dev/null; printf 401 >&2; exit 22");
        let out = repo.run(&["check"]);
        assert!(out.status.success());
        assert!(!leaks(&out.stdout) && !leaks(&out.stderr));
        assert!(!op_called(&repo), "the rejected key came from the cache");
        assert!(repo.score().score.is_none());

        fake_op(&repo, "printf fixture-replacement-key");
        executable(
            &curl,
            &format!(
                "grep -Fxq 'header = \"Authorization: Bearer fixture-replacement-key\"' || exit 22\n{}",
                replying()
            ),
        );
        repo.ok(&["check"]);
        assert!(
            op_called(&repo),
            "the next action should ask op for a fresh key"
        );
        assert_eq!(repo.score().size, "large");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_late_rejection_does_not_remove_a_replacement_key() {
        let Some(ring) =
            in_scratch_keyring("tests::a_late_rejection_does_not_remove_a_replacement_key")
        else {
            return;
        };
        let repo = Repo::new(&op_settings("test"), "exit 7");
        use_scratch_keyring(&repo, &ring);
        let curl = repo.root().join("bin/curl");
        executable(&curl, "cat >/dev/null; exit 7");
        fake_op(&repo, &format!("printf '%s' '{OP_KEY}'"));
        repo.ok(&["check"]);
        fs::remove_file(repo.root().join("opcalls/argv")).expect("reset call marker");
        fake_op(&repo, "exit 1");
        let pinned = Command::new("sh")
            .args([
                "-c",
                "\
             old=$(keyctl search @s user \"$1\") && hold=$(keyctl newring docket:test-held @s) && \
             keyctl link \"$old\" \"$hold\" && keyctl setperm \"$hold\" 0x37010000",
                "sh",
                CACHE_NAME,
            ])
            .output()
            .expect("pin old serial in a non-searchable keyring");
        assert!(pinned.status.success(), "{pinned:?}");

        // Replace the entry after this process handed the old key to curl,
        // but before the rejection comes back. All changes are in the scratch ring.
        executable(
            &curl,
            &format!(
                "grep -Fxq 'header = \"Authorization: Bearer {OP_KEY}\"' && \
             id=$(printf fixture-replacement-key | keyctl padd user '{CACHE_NAME}' @s) && \
             keyctl setperm \"$id\" 0x3f0b0000 && keyctl timeout \"$id\" 28800 && \
             keyctl link \"$id\" '{ring}' || exit 7\nprintf 401 >&2; exit 22"
            ),
        );
        repo.ok(&["check"]);
        assert!(repo.score().score.is_none());
        executable(
            &curl,
            &format!(
                "grep -Fxq 'header = \"Authorization: Bearer fixture-replacement-key\"' || exit 22\n{}",
                replying()
            ),
        );
        repo.ok(&["check"]);
        assert!(!op_called(&repo), "the replacement is still cached");
        assert_eq!(repo.score().size, "large");
    }

    /// A fake `op` on the scratch PATH. It records its arguments in `opcalls/`
    /// and then runs `then`.
    fn fake_op(repo: &Repo, then: &str) {
        executable(
            &repo.root().join("bin/op"),
            &format!(
                "mkdir -p {calls}\nprintf '%s\\n' \"$@\" > {calls}/argv\n{then}",
                calls = repo.root().join("opcalls").display()
            ),
        );
    }

    /// Whether the key appears anywhere in `bytes`, byte for byte.
    fn leaks(bytes: &[u8]) -> bool {
        bytes.windows(OP_KEY.len()).any(|w| w == OP_KEY.as_bytes())
    }

    fn op_called(repo: &Repo) -> bool {
        repo.root().join("opcalls/argv").exists()
    }

    fn op_settings(projects: &str) -> String {
        format!("[jev]\nprojects = [\"{projects}\"]\nkey_ref = \"{OP_REF}\"\n")
    }

    #[test]
    fn a_1password_reference_supplies_the_key_without_a_key_file() {
        let repo = Repo::new(&op_settings("test"), &replying());
        fake_op(&repo, &format!("printf '%s' '{OP_KEY}'"));
        let out = repo.run(&["check"]);
        assert!(out.status.success());
        assert!(!leaks(&out.stderr));
        let argv = fs::read_to_string(repo.root().join("opcalls/argv")).expect("argv");
        assert_eq!(argv, format!("read\n--no-newline\n{OP_REF}\n"));
        let [config] = repo.calls().try_into().expect("one request");
        let sent = fs::read_to_string(config).expect("config");
        assert!(sent.contains(&format!("Authorization: Bearer {OP_KEY}")));
        assert_eq!(repo.score().size, "large");
        let record =
            fs::read_to_string(repo.root().join(".git/docket/jev/test-1")).expect("record");
        assert!(!record.contains(OP_KEY));
        assert!(!repo.ok(&["score", "test-1"]).contains(OP_KEY));
    }

    #[test]
    fn a_failing_1password_read_sends_nothing_and_leaves_the_card_ready() {
        let repo = Repo::new(&op_settings("test"), &replying());
        fake_op(&repo, &format!("printf '{OP_KEY}' >&2\nexit 1"));
        let out = repo.run(&["check"]);
        assert!(out.status.success(), "{out:?}");
        assert!(!leaks(&out.stdout));
        assert!(!leaks(&out.stderr));
        assert_eq!(repo.calls().len(), 0);
        assert_eq!(repo.column(), Column::Ready);
        let score = repo.score();
        assert!(score.score.is_none());
        assert_eq!(score.size, "medium");
    }

    #[test]
    fn a_slow_1password_read_is_bounded() {
        let repo = Repo::new(&op_settings("test"), &replying());
        fake_op(&repo, "exec sleep 30");
        let started = Instant::now();
        repo.ok(&["check"]);
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(repo.calls().len(), 0);
        assert_eq!(repo.score().size, "medium");
    }

    #[test]
    fn key_ref_and_key_file_together_are_refused_before_anything_runs() {
        let settings = format!("{}key_file = \"KEY_FILE\"\n", op_settings("test"));
        let repo = Repo::new(&settings, &replying());
        fake_op(&repo, &format!("printf '{OP_KEY}'"));
        repo.ok(&["check"]);
        assert!(!op_called(&repo), "op must not run");
        assert_eq!(repo.calls().len(), 0);
        assert_eq!(repo.score().size, "medium");
    }

    #[test]
    fn op_is_not_run_without_the_opt_in() {
        let repo = Repo::new(&op_settings("other"), &replying());
        fake_op(&repo, &format!("printf '{OP_KEY}'"));
        repo.ok(&["check"]);
        assert!(!op_called(&repo));
        assert_eq!(repo.calls().len(), 0);
    }

    #[test]
    fn a_failed_read_is_asked_again_by_a_later_action_and_scores_once() {
        let repo = Repo::new(&op_settings("test"), &replying());
        // Locked: check asks once, gets nothing, and sends nothing.
        fake_op(&repo, "exit 1");
        let out = repo.run(&["check"]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(repo.calls().len(), 0);
        // Unlocked: a later action reads the key and scores the ticket once.
        fake_op(&repo, &format!("printf '{OP_KEY}'"));
        repo.ok(&["check"]);
        assert_eq!(repo.calls().len(), 1, "scores once after unlock");
        assert_eq!(repo.score().size, "large");
    }
}
