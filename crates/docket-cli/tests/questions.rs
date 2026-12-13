#[cfg(test)]
mod tests {
    use docket_core::question::{Action, Question, State};
    use std::{
        fs,
        io::Write,
        path::{Path, PathBuf},
        process::{Command, Output, Stdio},
        time::Duration,
    };
    use tempfile::TempDir;

    struct Repo {
        dir: TempDir,
        cwd: PathBuf,
    }
    fn seed(path: &Path, text: &str) {
        fs::File::create_new(path)
            .expect("file")
            .write_all(text.as_bytes())
            .expect("seed");
    }
    impl Repo {
        fn new() -> Self {
            let dir = tempfile::tempdir().expect("scratch");
            let cwd = dir.path().to_owned();
            let repo = Self { dir, cwd };
            repo.git(&["init", "-q"]);
            fs::create_dir(repo.cwd.join("tickets")).expect("tickets");
            seed(
                &repo.cwd.join("tickets/test-1.md"),
                include_str!("../../docket-core/tests/fixtures/canonical.ticket"),
            );
            seed(&repo.cwd.join("docket.toml"), "prefix = 'test'\n");
            repo
        }
        fn git(&self, args: &[&str]) {
            assert!(
                Command::new("git")
                    .current_dir(&self.cwd)
                    .args(args)
                    .status()
                    .expect("git")
                    .success()
            );
        }
        fn cmd(&self, args: &[&str]) -> Command {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_docket"));
            cmd.current_dir(&self.cwd)
                .env_remove("HC_TERMINAL_ID")
                .arg("question")
                .args(args);
            cmd
        }
        fn ok(&self, args: &[&str]) -> Question {
            success(&self.cmd(args).output().expect("CLI"))
        }
        fn refused(&self, args: &[&str]) {
            let out = self.cmd(args).output().expect("CLI");
            assert_eq!(out.status.code(), Some(2), "{out:?}");
        }
        fn ask(&self) -> String {
            let output = self
                .cmd(&[
                    "new",
                    "--ticket",
                    "test-1",
                    "--title",
                    "Merge?",
                    "--kind",
                    "confirm",
                    "--ask",
                    "ship?\n\n## Evidence\n- old",
                ])
                .output()
                .expect("new");
            let warnings = std::str::from_utf8(&output.stderr).expect("warnings");
            let q = success(&output);
            assert!(warnings.contains("evidence") && warnings.contains("recommendation"));
            q.header.id
        }
    }
    fn success(output: &Output) -> Question {
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).expect("JSON")
    }
    const URL: &str = "https://github.com/demo/alpha/pull/7";
    fn ask_pull(repo: &Repo) -> String {
        let out = repo
            .cmd(&[
                "new",
                "--pull",
                URL,
                "--kind",
                "confirm",
                "--title",
                "Merge?",
                "--ask",
                "Ship?",
                "--recommend",
                "yes",
            ])
            .output()
            .expect("new");
        let q = success(&out);
        assert!(out.stderr.is_empty());
        assert_eq!(q.evidence, [URL]);
        q.header.id
    }
    #[test]
    fn refuse_missing_conflicting_or_invalid_subjects() {
        let repo = Repo::new();
        for flags in [
            vec![],
            vec!["--ticket", "test-1", "--pull", URL],
            vec!["--pull", URL, "--pull", URL],
            vec!["--pull", "https://github.com/demo/alpha/pull/0"],
            vec!["--pull", "https://github.com/demo/alpha/pull/7/files"],
            vec!["--pull", "https://github.com/demo/../pull/7"],
            vec!["--pull", "https://example.org/demo/alpha/pull/7"],
        ] {
            let mut args = vec![
                "new", "--kind", "confirm", "--title", "Merge?", "--ask", "Ship?",
            ];
            args.extend(flags);
            repo.refused(&args);
        }
        repo.refused(&[
            "new", "--pull", URL, "--kind", "text", "--title", "Merge?", "--ask", "Ship?",
        ]);
        assert!(!repo.cwd.join("questions").exists());
    }
    #[test]
    fn pull_json_and_check_need_no_ticket() {
        let repo = Repo::new();
        let id = ask_pull(&repo);
        let out = repo.cmd(&["show", &id, "--json"]).output().expect("show");
        let q: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
        assert_eq!(q.get("ticket"), Some(&serde_json::Value::Null));
        assert_eq!(q.get("pull"), Some(&serde_json::json!(URL)));
        let text = fs::read_to_string(repo.cwd.join(format!("questions/{id}.md"))).expect("file");
        assert!(!text.contains("\"ticket\":"));
        assert!(
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&repo.cwd)
                .arg("check")
                .output()
                .expect("check")
                .status
                .success()
        );
    }
    #[test]
    #[ignore = "set DOCKET_MERGE_HOOK to the installed merge-approval.py"]
    fn real_merge_hook_checks_only_the_accepted_url() {
        let repo = Repo::new();
        let id = ask_pull(&repo);
        let bin = Path::new(env!("CARGO_BIN_EXE_docket"))
            .parent()
            .expect("bin");
        let path = std::env::join_paths(std::iter::once(bin.to_owned()).chain(
            std::env::split_paths(&std::env::var_os("PATH").expect("PATH")),
        ))
        .expect("path");
        let check = |url: &str| {
            let mut hook = Command::new("python3")
                .arg(std::env::var_os("DOCKET_MERGE_HOOK").expect("hook"))
                .env("PATH", &path)
                .current_dir(&repo.cwd)
                .stdin(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("hook");
            let payload = serde_json::json!({"cwd":repo.cwd, "tool_input":{"command":format!("gh pr merge {url}")}});
            serde_json::to_writer(hook.stdin.take().expect("stdin"), &payload).expect("payload");
            let out = hook.wait_with_output().expect("exit");
            if !out.status.success() {
                assert!(
                    String::from_utf8_lossy(&out.stderr).contains("No accepted confirm"),
                    "{out:?}"
                );
            }
            out.status.code()
        };
        assert_eq!(check(URL), Some(1));
        repo.ok(&["answer", &id, "--ryan", "--accept"]);
        assert_eq!(check(URL), Some(0));
        assert_eq!(check("https://github.com/demo/alpha/pull/8"), Some(1));
        repo.ok(&["reopen", &id, "--ryan"]);
        assert_eq!(check(URL), Some(1));
    }
    #[test]
    fn worktree_uses_main_and_warns_on_missing_context() {
        let mut repo = Repo::new();
        repo.git(&["add", "."]);
        repo.git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "commit",
            "-qm",
            "seed",
        ]);
        repo.git(&["worktree", "add", "-q", "--detach", "build"]);
        repo.cwd.push("build");
        let id = repo.ask();
        assert!(id.starts_with("test-q-"));
        assert!(repo.dir.path().join(format!("questions/{id}.md")).is_file());
        assert!(!repo.cwd.join("questions").exists());
        let q = repo.ok(&["show", &id]);
        assert_eq!(q.ask, "ship?\n\n## Evidence\n- old");
        let list: Vec<Question> =
            serde_json::from_slice(&repo.cmd(&["ls"]).output().expect("ls").stdout).expect("list");
        assert_eq!(list, [q]);
    }
    #[cfg(unix)]
    #[test]
    fn sends_only_after_publication_and_notifies_on_reopen() {
        use std::os::unix::fs::PermissionsExt;
        let repo = Repo::new();
        let hc = repo.cwd.join("hc");
        seed(
            &hc,
            r#"#!/bin/sh
case "$1" in
  get) printf '{"address":"t99","name":"builder","status":{"app":"claude-code","state":"%s"},"foreground":{"name":"claude"},"state":"live"}' "${TEST_STATE:-working}" ;;
  send) cp questions/*.md delivered; echo "$*" > message; exit 1 ;;
esac
"#,
        );
        fs::set_permissions(hc, fs::Permissions::from_mode(0o755)).expect("mode");
        let path = std::env::join_paths(std::iter::once(repo.cwd.clone()).chain(
            std::env::split_paths(&std::env::var_os("PATH").expect("path")),
        ))
        .expect("paths");
        let run = |args: &[&str]| {
            repo.cmd(args)
                .env("PATH", &path)
                .env("HC_TERMINAL_ID", "t99")
                .output()
                .expect("CLI")
        };
        let q = success(&run(&[
            "new", "--ticket", "test-1", "--kind", "text", "--title", "Test", "--ask", "what?",
        ]));
        let id = q.header.id;
        assert_eq!(
            q.header.asked_by.expect("asker").name.as_deref(),
            Some("builder")
        );
        for args in [
            vec!["answer", &id, "--ryan", "yes"],
            vec!["reopen", &id, "--ryan"],
        ] {
            let out = run(&args);
            assert!(
                std::str::from_utf8(&out.stderr)
                    .expect("warning")
                    .contains("not delivered")
            );
            let changed = success(&out);
            assert_eq!(repo.ok(&["show", &id]), changed);
            assert_eq!(
                fs::read(repo.cwd.join("delivered")).expect("snapshot"),
                fs::read(repo.cwd.join(format!("questions/{id}.md"))).expect("record")
            );
            let message = fs::read_to_string(repo.cwd.join("message")).expect("message");
            assert!(
                message.contains("t99")
                    && message.contains("--if working")
                    && message.contains(&id)
                    && message.contains(if changed.header.status == State::Answered {
                        "yes"
                    } else {
                        "reopened"
                    })
            );
        }
        let hostile = "private; `command` $(command)\nsecond line";
        let out = repo
            .cmd(&["answer", &id, "--ryan", hostile])
            .env("PATH", &path)
            .env("TEST_STATE", "done")
            .output()
            .expect("CLI");
        assert_eq!(
            success(&out).header.answer,
            Some(Action::Write(hostile.into()))
        );
        assert_eq!(
            fs::read_to_string(repo.cwd.join("message")).expect("done notice"),
            format!(
                "send --json t99 [docket question {id}] answered. Run: docket question show {id}\n"
            )
        );
    }
    #[test]
    fn validates_picks_and_preserves_markdown() {
        let repo = Repo::new();
        for kind in ["choice", "multi"] {
            let ask = "---\nchoose\n---\n\n## History\n";
            let q = repo.ok(&[
                "new",
                "--ticket",
                "test-1",
                "--title",
                "Pick",
                "--ask",
                ask,
                "--kind",
                kind,
                "--option",
                "A",
                "--option",
                "B",
                "--evidence",
                "test-1",
                "--recommendation",
                "B",
            ]);
            assert_eq!(q.ask, ask);
            let id = q.header.id;
            repo.refused(&["answer", &id, "--ryan", "--accept"]);
            repo.refused(&["answer", &id, "--ryan", "--pick", "C"]);
            let mut args = vec!["answer", &id, "--ryan", "--pick", "A", "B"];
            if kind == "choice" {
                repo.refused(&args);
                args.pop();
            }
            let answered = repo.ok(&args);
            assert_eq!(
                answered.header.answer,
                Some(Action::Pick(if kind == "choice" {
                    vec!["A".into()]
                } else {
                    vec!["A".into(), "B".into()]
                }))
            );
        }
    }
    #[test]
    fn competing_answers_publish_once() {
        let repo = Repo::new();
        let id = repo.ask();
        let writers = ["first", "second"].map(|value| {
            repo.cmd(&["answer", &id, "--ryan", value])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("answer")
        });
        let results = writers.map(|child| child.wait_with_output().expect("result"));
        assert_eq!(results.iter().filter(|o| o.status.success()).count(), 1);
        let q = repo.ok(&["show", &id]);
        assert_eq!(q.history.len(), 1);
        assert_eq!(
            q,
            success(results.iter().find(|o| o.status.success()).expect("winner"))
        );
    }
    #[test]
    fn inconsistent_approval_fails_closed() {
        let repo = Repo::new();
        let id = repo.ask();
        repo.ok(&["answer", &id, "--ryan", "--accept"]);
        let path = repo.cwd.join(format!("questions/{id}.md"));
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .expect("record");
        writeln!(
            file,
            "- {{\"at\":\"2026-12-12T12:00:00Z\",\"action\":\"reopen\"}}"
        )
        .expect("partial edit");
        repo.refused(&["show", &id]);
        repo.refused(&["wait", &id, "--timeout", "0"]);
        repo.refused(&["reopen", &id, "--ryan"]);
    }
    #[cfg(unix)]
    #[test]
    fn unavailable_herdr_does_not_hold_creation() {
        use std::os::unix::fs::PermissionsExt;
        let repo = Repo::new();
        let hc = repo.cwd.join("hc");
        seed(&hc, "#!/bin/sh\nexec sleep 3\n");
        fs::set_permissions(hc, fs::Permissions::from_mode(0o755)).expect("mode");
        let path = std::env::join_paths(std::iter::once(repo.cwd.clone()).chain(
            std::env::split_paths(&std::env::var_os("PATH").expect("path")),
        ))
        .expect("paths");
        let start = std::time::Instant::now();
        let out = repo
            .cmd(&[
                "new", "--ticket", "test-1", "--kind", "text", "--title", "Test", "--ask", "what?",
            ])
            .env("PATH", path)
            .env("HC_TERMINAL_ID", "t99")
            .output()
            .expect("new");
        assert_eq!(
            success(&out).header.asked_by.expect("fallback").address,
            "t99"
        );
        assert!(start.elapsed() < Duration::from_secs(2));
    }
    #[test]
    fn only_ryan_answers() {
        let repo = Repo::new();
        let id = repo.ask();
        repo.refused(&["answer", &id, "--accept"]);
        assert_eq!(repo.ok(&["show", &id]).header.status, State::Open);
        assert_eq!(
            repo.ok(&["answer", &id, "--ryan", "--accept"])
                .header
                .status,
            State::Answered
        );
    }
    #[test]
    fn withdrawn_is_final_and_wait_returns() {
        let repo = Repo::new();
        let id = repo.ask();
        repo.ok(&["withdraw", &id]);
        repo.refused(&["answer", &id, "--ryan", "--accept"]);
        assert_eq!(
            repo.ok(&["wait", &id, "--timeout", "0"]).header.status,
            State::Withdrawn
        );
    }
    #[test]
    fn reopening_preserves_every_answer() {
        let repo = Repo::new();
        let id = repo.ask();
        let text = "one\n\n## History\n- two";
        repo.ok(&["answer", &id, "--ryan", text]);
        repo.refused(&["answer", &id, "--ryan", "replacement"]);
        repo.refused(&["reopen", &id]);
        let opened = repo.ok(&["reopen", &id, "--ryan"]);
        assert_eq!(opened.header.status, State::Open);
        assert_eq!(opened.header.answer, None);
        repo.ok(&["answer", &id, "--ryan", "another"]);
        let q = repo.ok(&["show", &id]);
        assert_eq!(
            q.history.into_iter().map(|e| e.action).collect::<Vec<_>>(),
            [
                Action::Write(text.into()),
                Action::Reopen,
                Action::Write("another".into())
            ]
        );
    }
    #[test]
    fn acceptance_is_explicit_and_bound_to_pr_until_reopened() {
        let repo = Repo::new();
        let id = repo.ask();
        let pr = "https://github.com/example/repo/pull/1";
        repo.ok(&["answer", &id, "--ryan", "--needs-evidence"]);
        assert_eq!(
            repo.ok(&["wait", &id, "--timeout", "0"]).header.status,
            State::NeedsEvidence
        );
        assert_eq!(repo.ok(&["evidence", &id, pr]).header.status, State::Open);
        assert!(!repo.ok(&["answer", &id, "--ryan", "accept"]).approves(pr));
        repo.ok(&["reopen", &id, "--ryan"]);
        repo.ok(&["answer", &id, "--ryan", "--accept"]);
        let q = repo.ok(&["show", &id]);
        assert!(q.approves(pr));
        assert!(!q.approves("https://github.com/example/repo/pull/2"));
        assert!(!repo.ok(&["reopen", &id, "--ryan"]).approves(pr));
    }
    #[test]
    fn waits_through_open_and_set_aside_then_prints_other_process_answer() {
        let repo = Repo::new();
        let id = repo.ask();
        for state in [State::Open, State::SetAside] {
            if state == State::SetAside {
                repo.ok(&["answer", &id, "--ryan", "--not-now"]);
            }
            assert_eq!(
                repo.cmd(&["wait", &id, "--timeout", "0"])
                    .status()
                    .expect("timeout")
                    .code(),
                Some(124)
            );
        }
        let mut waiter = repo
            .cmd(&["wait", &id, "--timeout", "5"])
            .stdout(Stdio::piped())
            .spawn()
            .expect("wait");
        std::thread::sleep(Duration::from_millis(100));
        assert!(waiter.try_wait().expect("status").is_none());
        repo.ok(&["answer", &id, "--ryan", "ship it"]);
        let q = success(&waiter.wait_with_output().expect("return"));
        assert_eq!(q.header.answer, Some(Action::Write("ship it".into())));
    }
}
