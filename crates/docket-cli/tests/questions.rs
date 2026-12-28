#[cfg(unix)]
mod executable;
mod support;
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
                .env("HOME", &self.cwd)
                .env_remove("HC_TERMINAL_ID")
                .envs(super::support::sandbox(&self.cwd))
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
            self.ask_titled("Merge?")
        }
        fn ask_titled(&self, title: &str) -> String {
            let output = self
                .cmd(&[
                    "new",
                    "--ticket",
                    "test-1",
                    "--title",
                    title,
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
    fn ask_text<'a>(ticket: &'a str, title: &'a str, ask: &'a str) -> [&'a str; 9] {
        [
            "new", "--ticket", ticket, "--title", title, "--kind", "text", "--ask", ask,
        ]
    }
    #[test]
    fn a_connection_replays_the_question_even_if_it_was_answered_before_the_message_ack() {
        use docket_core::{
            Role,
            ask::{Outcome, Scope},
            question::{Draft, Kind, Questions},
        };
        let repo = Repo::new();
        let draft = || Draft {
            ticket: Some("test-1".into()),
            pull: None,
            title: "Export format".into(),
            kind: Kind::Text,
            options: vec![],
            recommendation: None,
            asked_by: None,
            ask: "Which format?".into(),
            evidence: vec![],
        };
        let store = Questions::open(&repo.cwd).expect("question store");
        let created = store
            .file_for_connection(draft(), None, Scope::Many, ("run-1", "format"))
            .expect("file question");
        let Outcome::Filed(created) = created else {
            panic!("{created:?}")
        };
        let answer = Action::Write("Use CSV".into());
        store
            .change(&created.header.id, answer.clone(), Some(Role::Owner))
            .expect("owner answer");
        let reopened = Questions::open(&repo.cwd).expect("reopened question store");
        let recovered = reopened
            .file_for_connection(draft(), None, Scope::Many, ("run-1", "format"))
            .expect("replay question");
        let Outcome::Reused(recovered) = recovered else {
            panic!("{recovered:?}")
        };
        assert_eq!(recovered.header.id, created.header.id);
        assert_eq!(recovered.header.answer, Some(answer));
        assert_eq!(reopened.list().expect("questions").len(), 1);
    }

    #[test]
    fn an_exact_repeat_returns_the_earlier_answer_without_filing() {
        let repo = Repo::new();
        let original = repo.ok(&ask_text("test-1", "Export format", "Which format?"));
        let id = &original.header.id;
        repo.ok(&["answer", id, "--owner", "Use CSV"]);

        let out = repo
            .cmd(&ask_text("test-1", " Export format ", "Which format?\n"))
            .output()
            .expect("repeat");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        let refusal = String::from_utf8(out.stderr).expect("refusal");
        assert!(
            refusal.contains(id) && refusal.contains("Use CSV"),
            "{refusal}"
        );
        let out = repo.cmd(&["ls", "--json"]).output().expect("list");
        assert!(out.status.success(), "{out:?}");
        let questions: Vec<Question> = serde_json::from_slice(&out.stdout).expect("list JSON");
        assert_eq!(questions.len(), 1);
        assert_eq!(questions[0].header.status, State::Answered);
    }
    fn add_second_ticket(repo: &Repo) {
        seed(
            &repo.cwd.join("tickets/test-2.md"),
            &include_str!("../../docket-core/tests/fixtures/canonical.ticket")
                .replace("test-1", "test-2"),
        );
    }
    #[test]
    fn a_standing_answer_is_reused_across_tickets_until_reopened() {
        let repo = Repo::new();
        add_second_ticket(&repo);
        let earlier = repo.ok(&ask_text("test-1", "Export format", "Which format?"));
        let id = &earlier.header.id;
        repo.refused(&["answer", id, "--always", "Use CSV"]);
        repo.ok(&["answer", id, "--owner", "--always", "Use CSV"]);

        let args = ask_text("test-2", "Export format", "Which format?");
        let out = repo.cmd(&args).output().expect("repeat");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let refusal = String::from_utf8(out.stderr).expect("refusal");
        assert!(
            refusal.contains("Standing answer")
                && refusal.contains(id)
                && refusal.contains("Use CSV"),
            "{refusal}"
        );
        let out = repo.cmd(&["ls", "--json"]).output().expect("list");
        let questions: Vec<Question> = serde_json::from_slice(&out.stdout).expect("list JSON");
        assert_eq!(questions.len(), 1);
        assert_eq!(questions[0].header.status, State::Answered);

        repo.ok(&["reopen", id, "--owner"]);
        repo.ok(&["answer", id, "--owner", "Use TSV"]);
        assert_eq!(repo.ok(&args).header.status, State::Open);
    }
    #[test]
    fn a_standing_answer_wins_and_names_the_earlier_local_answer() {
        let repo = Repo::new();
        add_second_ticket(&repo);
        let args = ask_text("test-1", "Export format", "Which format?");
        let local = repo.ok(&args).header.id;
        repo.ok(&["answer", &local, "--owner", "Use TSV"]);
        let standing = repo
            .ok(&ask_text("test-2", "Export format", "Which format?"))
            .header
            .id;
        repo.ok(&["answer", &standing, "--owner", "--always", "Use CSV"]);

        let out = repo.cmd(&args).output().expect("repeat");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let refusal = String::from_utf8(out.stderr).expect("refusal");
        assert!(
            refusal.contains(&format!("Standing answer ({standing}): Use CSV")),
            "{refusal}"
        );
        assert!(
            refusal.contains(&format!("Earlier answer on this ticket: {local}")),
            "{refusal}"
        );
    }
    #[test]
    fn near_matches_other_tickets_and_withdrawals_can_still_be_filed() {
        let repo = Repo::new();
        add_second_ticket(&repo);
        let original = ask_text("test-1", "Export format", "Which format?");
        let first = repo.ok(&original);
        repo.ok(&["answer", &first.header.id, "--owner", "Use XLSX"]);
        repo.ok(&["reopen", &first.header.id, "--owner"]);
        repo.ok(&["withdraw", &first.header.id]);
        let second = repo.ok(&original);
        repo.ok(&["answer", &second.header.id, "--owner", "Use CSV"]);
        for args in [
            ask_text("test-1", "Export format", "Which  format?"),
            ask_text("test-1", "Export Format", "Which format?"),
            ask_text("test-2", "Export format", "Which format?"),
        ] {
            assert_eq!(repo.ok(&args).header.status, State::Open);
        }
    }
    #[test]
    fn always_cannot_refuse_or_be_saved_on_a_confirmation() {
        let repo = Repo::new();
        add_second_ticket(&repo);
        let title = "Publish the timetable?";
        let ask = "Ready to send it to stations?";
        let text = repo.ok(&ask_text("test-1", title, ask));
        repo.ok(&["answer", &text.header.id, "--owner", "--always", "yes"]);
        for ticket in ["test-1", "test-2"] {
            let mut args = ask_text(ticket, title, ask);
            args[6] = "confirm";
            let confirm = repo.ok(&args);
            let id = &confirm.header.id;
            repo.refused(&["answer", id, "--owner", "--always", "--accept"]);
            repo.refused(&["answer", id, "--owner", "--always", "yes"]);
            assert_eq!(repo.ok(&["show", id]).header.status, State::Open);
            repo.ok(&["answer", id, "--owner", "--accept"]);
            let out = repo.cmd(&args).output().expect("repeat confirm");
            assert_eq!(out.status.code(), Some(2), "{out:?}");
            let refusal = String::from_utf8(out.stderr).expect("refusal");
            assert!(
                refusal.contains(id) && refusal.contains("accepted"),
                "{refusal}"
            );
        }
    }
    mod design;
    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const URL: &str = "https://github.com/demo/alpha/pull/7";
    #[test]
    fn pull_approval_requests_belong_on_the_pull_requests_tab() {
        let repo = Repo::new();
        for args in [
            vec![
                "new",
                "--ticket",
                "test-1",
                "--kind",
                "confirm",
                "--title",
                "Merge GW2 pull request 1?",
                "--ask",
                "Ready?",
                "--evidence",
                "test-1",
                "--evidence",
                "https://github.com/rpmessner/GW2AccountInfo/pull/1",
            ],
            vec![
                "new",
                "--ticket",
                "test-1",
                "--kind",
                "text",
                "--title",
                "See (https://github.com/demo/app/pull/7).",
                "--ask",
                "APPROVE?",
            ],
            vec![
                "new",
                "--ticket",
                "test-1",
                "--kind",
                "confirm",
                "--title",
                "Land?",
                "--ask",
                "Ready for [this](https://github.com/demo/app/pull/7/files)?",
            ],
            vec![
                "new",
                "--ticket",
                "test-1",
                "--kind",
                "confirm",
                "--title",
                "Release",
                "--ask",
                "Ship it?",
                "--evidence",
                URL,
            ],
            vec![
                "new", "--pull", URL, "--kind", "confirm", "--title", "Ready?", "--ask", "Proceed?",
            ],
            vec!["new", "--pull"],
            vec!["new", "--pull=https://github.com/demo/app/pull/7"],
            vec![
                "new",
                "--kind",
                "confirm",
                "--title",
                "Merge?",
                "--evidence",
                "https://github.com/demo/pull/pull/7",
            ],
            vec![
                "new",
                "--kind",
                "confirm",
                "--title",
                "Merge GW2 pull request 1?",
                "--evidence",
                "https://github.com/rpmessner/GW2AccountInfo/pull/1",
            ],
        ] {
            let out = repo.cmd(&args).output().expect("new");
            assert_eq!(out.status.code(), Some(2), "{out:?}");
            let error = std::str::from_utf8(&out.stderr).expect("stderr");
            for phrase in [
                "Pull requests tab",
                "owner in chat",
                "repo to be added",
                "do not file a question",
            ] {
                assert!(error.contains(phrase), "{args:?}: {error}");
            }
            assert_eq!(out.stdout, b"");
        }
        assert!(!repo.cwd.join("questions").exists());
    }
    #[test]
    fn ticket_questions_can_cite_pulls_or_discuss_branch_merges() {
        let repo = Repo::new();
        for (title, ask, evidence) in [
            ("Publish the fix", "How should we publish it?", URL),
            ("Merged changes", "Which shipment for the island?", URL),
            ("Merge branches?", "Merge main into staging?", "test-1"),
            ("Approve?", "Ship?", "https://example.org/demo/app/pull/7"),
        ] {
            let q = repo.ok(&[
                "new",
                "--ticket",
                "test-1",
                "--kind",
                "choice",
                "--title",
                title,
                "--ask",
                ask,
                "--option",
                "Now",
                "--option",
                "Later",
                "--evidence",
                evidence,
            ]);
            assert_eq!(q.evidence, [evidence]);
        }
    }
    fn window_approval(repo: &Repo) -> String {
        let q = docket_core::question::Questions::open(&repo.cwd)
            .expect("store")
            .approve_pull(URL.into(), HEAD)
            .expect("Approve");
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
        let id = window_approval(&repo);
        let out = repo.cmd(&["show", &id, "--json"]).output().expect("show");
        let q = success(&out);
        assert_eq!(q.header.pull.as_deref(), Some(URL));
        assert!(q.approves(URL, HEAD, false));
        assert!(
            std::str::from_utf8(&out.stdout)
                .expect("json")
                .contains("\"ticket\":null")
        );
        let text = fs::read_to_string(repo.cwd.join(format!(".git/docket/questions/{id}.md")))
            .expect("file");
        assert!(!text.contains("\"ticket\":"));
        assert!(
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&repo.cwd)
                .envs(super::support::sandbox(&repo.cwd))
                .arg("check")
                .output()
                .expect("check")
                .status
                .success()
        );
    }
    #[test]
    fn merge_hook_input_matches_only_the_accepted_url() {
        let repo = Repo::new();
        let id = window_approval(&repo);
        let bin = Path::new(env!("CARGO_BIN_EXE_docket"))
            .parent()
            .expect("bin");
        assert!(
            !bin.join("hc")
                .try_exists()
                .expect("no real client beside docket")
        );
        let path = std::env::join_paths([bin, Path::new("/usr/bin")]).expect("path");
        let check = |url: &str, accepted: bool| {
            let out = repo.cmd(&["ls", "--json"]).output().expect("list");
            let questions: Vec<Question> = serde_json::from_slice(&out.stdout).expect("questions");
            assert_eq!(questions.len(), 1);
            assert_eq!(
                questions.iter().any(|q| q.approves(url, HEAD, false)),
                accepted
            );
            // Also run the external policy when supplied. Only Python receives the command text.
            let Some(script) = std::env::var_os("DOCKET_MERGE_HOOK") else {
                return;
            };
            let mut hook = Command::new("python3")
                .arg(script)
                .envs(super::support::sandbox(&repo.cwd))
                .env("PATH", &path)
                .current_dir(&repo.cwd)
                .stdin(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("hook");
            let payload = std::collections::BTreeMap::from([(
                "tool_input",
                std::collections::BTreeMap::from([("command", format!("gh pr merge {url}"))]),
            )]);
            serde_json::to_writer(hook.stdin.take().expect("stdin"), &payload).expect("payload");
            let out = hook.wait_with_output().expect("exit");
            if !out.status.success() {
                assert!(
                    std::str::from_utf8(&out.stderr)
                        .expect("hook message")
                        .contains("No accepted confirm"),
                    "{out:?}"
                );
            }
            assert_eq!(out.status.code(), Some(i32::from(!accepted)));
        };
        check(URL, true);
        repo.ok(&["reopen", &id, "--owner"]);
        check(URL, false);
        repo.ok(&["answer", &id, "--owner", "--accept"]);
        check(URL, false);
        check("https://github.com/demo/alpha/pull/8", false);
        repo.ok(&["reopen", &id, "--owner"]);
        check(URL, false);
    }
    #[test]
    fn copied_question_survives_checkout_changes_and_check_reports_missing_ticket() {
        let repo = Repo::new();
        let id = repo.ask();
        let local = repo.cwd.join(format!(".git/docket/questions/{id}.md"));
        let legacy = repo.cwd.join(format!("questions/{id}.md"));
        fs::create_dir(repo.cwd.join("questions")).unwrap();
        fs::rename(&local, &legacy).unwrap();
        let copied = docket_core::Repository::copy_records(&repo.cwd).unwrap();
        assert_eq!(copied, [format!("questions/{id}.md")]);
        assert_eq!(fs::read(&local).unwrap(), fs::read(&legacy).unwrap());
        fs::File::create(legacy).unwrap();
        assert_eq!(repo.ok(&["show", &id]).header.id, id);
        fs::rename(repo.cwd.join("tickets/test-1.md"), repo.cwd.join("old")).unwrap();
        let report = docket_core::check::check(&repo.cwd);
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.file.ends_with(&format!("questions/{id}.md"))
                    && e.reason.contains("missing ticket test-1"))
        );
    }
    #[test]
    fn local_reopen_shadows_legacy_approval_and_copy_never_restores_it() {
        let repo = Repo::new();
        let id = window_approval(&repo);
        let local = repo.cwd.join(format!(".git/docket/questions/{id}.md"));
        let legacy = repo.cwd.join(format!("questions/{id}.md"));
        fs::create_dir(repo.cwd.join("questions")).unwrap();
        fs::rename(&local, &legacy).unwrap();
        let before = fs::read(&legacy).unwrap();
        assert!(repo.ok(&["show", &id]).approves(URL, HEAD, false));
        repo.ok(&["reopen", &id, "--owner"]);
        let copied = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(&repo.cwd)
            .envs(super::support::sandbox(&repo.cwd))
            .arg("copy-records")
            .output()
            .unwrap();
        assert!(copied.status.success(), "{copied:?}");
        assert_eq!(fs::read(legacy).unwrap(), before);
        assert!(!repo.ok(&["show", &id]).approves(URL, HEAD, false));
        let list: Vec<Question> =
            serde_json::from_slice(&repo.cmd(&["ls"]).output().unwrap().stdout).unwrap();
        assert_eq!(list.len(), 1);
        assert!(!list[0].approves(URL, HEAD, false));
        fs::File::create(local)
            .unwrap()
            .write_all(b"broken")
            .unwrap();
        repo.refused(&["show", &id]);
        repo.refused(&["ls"]);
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
        assert!(
            repo.dir
                .path()
                .join(format!(".git/docket/questions/{id}.md"))
                .is_file()
        );
        assert!(!repo.dir.path().join("questions").exists());
        assert!(!repo.cwd.join("questions").exists());
        let q = repo.ok(&["show", &id]);
        assert_eq!(q.ask, "ship?\n\n## Evidence\n- old");
        let list: Vec<Question> =
            serde_json::from_slice(&repo.cmd(&["ls"]).output().expect("ls").stdout).expect("list");
        assert_eq!(list, [q]);
    }
    #[cfg(unix)]
    #[test]
    fn answer_delivery_requires_a_configured_common_directory() {
        use std::os::unix::fs::symlink;
        let repo = Repo::new();
        let other = Repo::new();
        let hc = repo.cwd.join("hc");
        crate::executable::install(
            &hc,
            r#"#!/bin/sh
case "$1" in
 ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
 get) echo '{"address":"'"$2"'","labels":{},"foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}' ;;
 send) echo "$*" >> "$HOME/messages"; echo '{}' ;;
esac
"#,
            0o700,
        );
        let run = |cwd: &Path, args: &[&str]| {
            repo.cmd(args)
                .current_dir(cwd)
                .env("HOME", &repo.cwd)
                .env(
                    "PATH",
                    std::env::join_paths([repo.cwd.as_path(), Path::new("/usr/bin")])
                        .expect("path"),
                )
                .env("HC_TERMINAL_ID", "t7")
                .output()
                .expect("run")
        };
        let answer = |cwd: &Path, id: &str, expected: bool| {
            #[derive(serde::Deserialize)]
            struct Outcome {
                delivered: bool,
            }
            let out = run(cwd, &["answer", id, "--owner", "--accept"]);
            assert!(out.status.success(), "{out:?}");
            assert_eq!(
                serde_json::from_slice::<Outcome>(&out.stdout)
                    .expect("receipt")
                    .delivered,
                expected
            );
            let log = repo.cwd.join("messages");
            if expected {
                assert!(fs::read_to_string(log).expect("notice").contains(id));
            } else {
                assert_eq!(out.stderr, b"this repo is not in the owner's docket config; the window will not show this; run docket repo request\n");
                assert!(!log.exists());
            }
        };
        let direct = success(&run(
            &repo.cwd,
            &[
                "new", "--ticket", "test-1", "--kind", "confirm", "--title", "Test", "--ask",
                "ship?",
            ],
        ));
        answer(&repo.cwd, &direct.header.id, false);
        fs::create_dir(repo.cwd.join("docket")).expect("config");
        let config = repo.cwd.join("docket/config.toml");
        seed(
            &config,
            &format!("repos = ['{}']\ncoordinator = 't1'", other.cwd.display()),
        );
        answer(&repo.cwd, &repo.ask(), false);
        fs::remove_file(&config).expect("replace config");
        symlink(&repo.cwd, repo.cwd.join("alias")).expect("alias");
        seed(&config, "repos = ['~/alias']\ncoordinator = 't1'");
        answer(
            &repo.cwd,
            &repo.ask_titled("Delivery through an alias"),
            true,
        );
        repo.git(&["worktree", "add", "-q", "--orphan", "-b", "topic", "linked"]);
        answer(
            &repo.cwd.join("linked"),
            &repo.ask_titled("Delivery from a linked checkout"),
            true,
        );
    }

    #[cfg(unix)]
    #[test]
    fn answer_prefers_same_asker_then_falls_back_without_private_text() {
        #[derive(serde::Deserialize)]
        struct Outcome {
            delivered: bool,
        }
        let repo = Repo::new();
        let hc = repo.cwd.join("hc");
        crate::executable::install(
            &hc,
            r#"#!/bin/sh
case "$1" in
 ls) echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
 get) echo '{"address":"'"$2"'","labels":{},"name":"'"$NAME"'","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}' ;;
 send) echo "$*" > message; echo '{}' ;;
esac
"#,
            0o700,
        );
        fs::create_dir(repo.cwd.join("docket")).expect("config");
        seed(
            &repo.cwd.join("docket/config.toml"),
            &format!("repos = ['{}']\ncoordinator = 't8'", repo.cwd.display()),
        );
        let run = |args: &[&str], name: &str| {
            repo.cmd(args)
                .env(
                    "PATH",
                    std::env::join_paths([repo.cwd.as_path(), Path::new("/usr/bin")])
                        .expect("path"),
                )
                .env("NAME", name)
                .env("HC_TERMINAL_ID", "t7")
                .output()
                .expect("run")
        };
        for name in ["builder", "renamed"] {
            let q = success(&run(
                &[
                    "new", "--ticket", "test-1", "--kind", "text", "--title", name, "--ask",
                    "what?",
                ],
                "builder",
            ));
            let id = q.header.id;
            let out = run(&["answer", &id, "--owner", "private"], name);
            assert!(out.status.success());
            assert!(
                serde_json::from_slice::<Outcome>(&out.stdout)
                    .expect("receipt")
                    .delivered
            );
            let line = fs::read_to_string(repo.cwd.join("message")).expect("line");
            if name == "builder" {
                assert!(line.contains("idle t7 ") && line.contains("private"));
            } else {
                assert!(line.contains("idle t8 ") && !line.contains("private"));
            }
        }
        let id = repo.ask();
        let out = repo
            .cmd(&["answer", &id, "--owner", "--accept"])
            .output()
            .expect("answer");
        assert!(out.status.success(), "{out:?}");
        assert!(
            !serde_json::from_slice::<Outcome>(&out.stdout)
                .expect("receipt")
                .delivered
        );
        assert!(
            std::str::from_utf8(&out.stderr)
                .expect("warning")
                .contains("not delivered")
        );
    }

    #[cfg(unix)]
    #[test]
    fn sends_only_after_publication_and_notifies_on_reopen() {
        let repo = Repo::new();
        fs::create_dir(repo.cwd.join("docket")).expect("config");
        seed(
            &repo.cwd.join("docket/config.toml"),
            &format!("repos = ['{}']", repo.cwd.display()),
        );
        let hc = repo.cwd.join("hc");
        crate::executable::install(
            &hc,
            r#"#!/bin/sh
case "$1" in
  get) printf '{"address":"t99","name":"builder","status":{"app":"claude-code","state":"%s"},"foreground":{"name":"claude"},"state":"live"}' "${TEST_STATE:-working}" ;;
  send) /bin/cp .git/docket/questions/*.md delivered; echo "$*" > message; exit 1 ;;
esac
"#,
            0o755,
        );
        let path =
            std::env::join_paths([repo.cwd.as_path(), Path::new("/usr/bin")]).expect("paths");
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
            vec!["answer", &id, "--owner", "yes"],
            vec!["reopen", &id, "--owner"],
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
                fs::read(repo.cwd.join(format!(".git/docket/questions/{id}.md"))).expect("record")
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
            .cmd(&["answer", &id, "--owner", hostile])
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
            repo.refused(&["answer", &id, "--owner", "--accept"]);
            repo.refused(&["answer", &id, "--owner", "--pick", "C"]);
            let mut args = vec!["answer", &id, "--owner", "--pick", "A", "B"];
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
            repo.cmd(&["answer", &id, "--owner", value])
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
        repo.ok(&["answer", &id, "--owner", "--accept"]);
        let path = repo.cwd.join(format!(".git/docket/questions/{id}.md"));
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
        repo.refused(&["reopen", &id, "--owner"]);
    }
    #[cfg(unix)]
    #[test]
    fn unavailable_herdr_does_not_hold_creation() {
        let repo = Repo::new();
        crate::executable::install(
            &repo.cwd.join("hc"),
            "#!/bin/sh\nexec /bin/sleep 3\n",
            0o755,
        );
        let path =
            std::env::join_paths([repo.cwd.as_path(), Path::new("/usr/bin")]).expect("paths");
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
    fn only_owner_answers() {
        let repo = Repo::new();
        let id = repo.ask();
        let plain = repo.cmd(&["answer", &id, "--accept"]).output().unwrap();
        let out = repo
            .cmd(&["answer", &id, "--accept", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(out.status, plain.status);
        assert_eq!(out.stderr, plain.stderr);
        let refusal: std::collections::BTreeMap<String, String> =
            serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(refusal["code"], "owner_only");
        assert_eq!(repo.ok(&["show", &id]).header.status, State::Open);
        assert_eq!(
            repo.ok(&["answer", &id, "--owner", "--accept"])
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
        repo.refused(&["answer", &id, "--owner", "--accept"]);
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
        repo.ok(&["answer", &id, "--owner", text]);
        repo.refused(&["answer", &id, "--owner", "replacement"]);
        repo.refused(&["reopen", &id]);
        let opened = repo.ok(&["reopen", &id, "--owner"]);
        assert_eq!(opened.header.status, State::Open);
        assert_eq!(opened.header.answer, None);
        repo.ok(&["answer", &id, "--owner", "another"]);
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
        repo.ok(&["answer", &id, "--owner", "--needs-evidence"]);
        assert_eq!(
            repo.ok(&["wait", &id, "--timeout", "0"]).header.status,
            State::NeedsEvidence
        );
        assert_eq!(repo.ok(&["evidence", &id, pr]).header.status, State::Open);
        assert!(
            !repo
                .ok(&["answer", &id, "--owner", "accept"])
                .approves(pr, HEAD, true)
        );
        repo.ok(&["reopen", &id, "--owner"]);
        repo.ok(&["answer", &id, "--owner", "--accept"]);
        let q = repo.ok(&["show", &id]);
        assert!(q.approves(pr, HEAD, true));
        assert!(!q.approves(pr, HEAD, false));
        assert!(!q.approves("https://github.com/example/repo/pull/2", HEAD, true));
        assert!(
            !repo
                .ok(&["reopen", &id, "--owner"])
                .approves(pr, HEAD, true)
        );
    }
    #[test]
    fn waits_through_open_and_set_aside_then_prints_other_process_answer() {
        let repo = Repo::new();
        let id = repo.ask();
        for state in [State::Open, State::SetAside] {
            if state == State::SetAside {
                repo.ok(&["answer", &id, "--owner", "--not-now"]);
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
        repo.ok(&["answer", &id, "--owner", "ship it"]);
        let q = success(&waiter.wait_with_output().expect("return"));
        assert_eq!(q.header.answer, Some(Action::Write("ship it".into())));
    }
}
