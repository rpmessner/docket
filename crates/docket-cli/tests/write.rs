mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use std::{
        fs,
        io::Write,
        process::{Child, Command, Output, Stdio},
    };
    use tempfile::TempDir;

    const ORIGINAL: &str = include_str!("../../docket-core/tests/fixtures/complete.ticket");
    use super::fixtures::proposal;
    struct Repo(TempDir);
    impl Repo {
        fn new() -> Self {
            let dir = tempfile::tempdir().expect("scratch repo");
            let root = dir.path();
            assert!(
                Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(root)
                    .status()
                    .expect("git")
                    .success()
            );
            fs::create_dir(root.join("tickets")).expect("tickets");
            fs::File::create_new(root.join("tickets/test-1.md"))
                .expect("file")
                .write_all(ORIGINAL.as_bytes())
                .expect("seed");
            // The same registry under both names, so a foreman comparison run reads it too.
            for name in ["projects.toml", "foreman.toml"] {
                write!(
                    fs::File::create_new(root.join(name)).expect("config"),
                    "[[repos]]\nkey = 'test'\npath = '{}'\nprefix = 'test'\ntickets = 'files'\n",
                    root.display()
                )
                .expect("config");
            }
            Self(dir)
        }
        fn run(&self, bin: &str, args: &[&str]) -> Output {
            self.run_in_zone(bin, args, "UTC")
        }
        fn run_in_zone(&self, bin: &str, args: &[&str], zone: &str) -> Output {
            self.command(bin, args, zone).output().expect("CLI")
        }
        fn command(&self, bin: &str, args: &[&str], zone: &str) -> Command {
            let mut command = Command::new(bin);
            if bin == env!("CARGO_BIN_EXE_docket") {
                command.envs(super::support::sandbox(self.0.path()));
            }
            command
                .args(args)
                .current_dir(self.0.path())
                .env("TZ", zone)
                .env("DOCKET_CONFIG_DIR", self.0.path())
                .env("FOREMAN_CONFIG_DIR", self.0.path())
                .env("XDG_CONFIG_HOME", self.0.path())
                .env_remove("DOCKET_ACTOR")
                .env_remove("FOREMAN_ACTOR");
            command
        }
        fn ok(&self, args: &[&str]) -> String {
            let output = self.run(env!("CARGO_BIN_EXE_docket"), args);
            assert!(output.status.success(), "{args:?}: {output:?}");
            String::from_utf8(output.stdout).expect("json")
        }
        fn file(&self, id: &str) -> String {
            fs::read_to_string(self.0.path().join(format!("tickets/{id}.md"))).expect("ticket")
        }
    }

    #[derive(serde::Deserialize)]
    struct FiledTicket {
        id: String,
    }

    #[test]
    fn filing_pictures_preserves_viewer_order() {
        let repo = Repo::new();
        assert!(
            repo.run(
                "git",
                &["remote", "add", "origin", "https://github.com/demo/alpha"]
            )
            .status
            .success()
        );
        let first = "https://github.com/demo/alpha/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/defects/export/b.png?raw=true";
        let second = "https://github.com/demo/alpha/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/defects/export/a.png?raw=true";
        let created = repo.ok(&[
            "new",
            "Clipped export",
            "--body",
            proposal(),
            "--picture",
            first,
            "--picture",
            second,
        ]);
        let ticket: FiledTicket = serde_json::from_str(&created).expect("ticket JSON");
        assert!(
            repo.file(&ticket.id)
                .contains(&format!("## Pictures\n- {first}\n- {second}"))
        );
    }

    #[test]
    fn filing_pictures_refuses_unpinned_or_foreign_references_without_filing() {
        let repo = Repo::new();
        fs::File::create_new(repo.0.path().join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = 'test'\n")
            .unwrap();
        assert!(
            repo.run(
                "git",
                &["remote", "add", "origin", "https://github.com/demo/alpha"]
            )
            .status
            .success()
        );
        for reference in [
            "https://github.com/demo/alpha/blob/pr-assets/defects/export/a.png?raw=true",
            "https://github.com/demo/other/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/defects/export/a.png?raw=true",
            "builds/report/evidence/a.png",
        ] {
            let output = repo.run(
                env!("CARGO_BIN_EXE_docket"),
                &[
                    "new",
                    "Not filed",
                    "--body",
                    proposal(),
                    "--picture",
                    reference,
                ],
            );
            let error = std::str::from_utf8(&output.stderr).unwrap();
            assert!(
                !output.status.success() && error.contains("Invalid --picture"),
                "{output:?}"
            );
        }
        assert_eq!(
            fs::read_dir(repo.0.path().join("tickets")).unwrap().count(),
            1
        );
    }

    #[test]
    fn filing_pictures_warns_when_a_visual_bug_only_names_a_path_in_prose() {
        let repo = Repo::new();
        let body = "## For you\nExport clips. Picture: builds/test-1/evidence/clip.png\n\n## How to check\nOpen Export.\n\n## Visual change\nYes\n";
        let output = repo.run(
            env!("CARGO_BIN_EXE_docket"),
            &[
                "new",
                "Clipped export",
                "--type",
                "bug",
                "--labels",
                "design",
                "--body",
                body,
            ],
        );
        assert!(output.status.success(), "{output:?}");
        let FiledTicket { id } = serde_json::from_slice(&output.stdout).expect("ticket JSON");
        let warning = std::str::from_utf8(&output.stderr).unwrap();
        assert!(
            warning.contains(&format!("docket attach {id} --picture REF")),
            "{warning}"
        );
        let saved = repo.file(&id);
        assert!(saved.contains("Picture: builds/test-1/evidence/clip.png"));
        assert!(!saved.contains("## Pictures"));
    }

    #[test]
    fn filing_pictures_attaches_local_pngs_before_notes_without_publishing() {
        let repo = Repo::new();
        let run = |args: &[&str]| assert!(repo.run("git", args).status.success(), "{args:?}");
        let put = |path, bytes: &[u8]| {
            fs::File::create_new(repo.0.path().join(path))
                .unwrap()
                .write_all(bytes)
                .unwrap();
        };
        put(
            "docket.toml",
            b"prefix = 'test'\ncode_repo = '.'\nwork_branch = 'main'\n",
        );
        put(".gitignore", b"builds/*/evidence/\n");
        run(&["add", "docket.toml", ".gitignore"]);
        run(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.test",
            "commit",
            "-qm",
            "Setup",
        ]);
        let first = "builds/test-1/evidence/wide.png";
        let second = "builds/test-1/evidence/narrow.png";
        let root = repo.0.path();
        fs::create_dir_all(root.join("builds/test-1/evidence")).unwrap();
        for path in [first, second, "tracked.png"] {
            put(
                path,
                include_bytes!("../../docket-platform/icons/docket-16.png"),
            );
        }
        run(&["add", "tracked.png"]);
        repo.ok(&["note", "test-1", "Original note stays."]);
        repo.ok(&["attach", "test-1", "--picture", first]);
        repo.ok(&["attach", "test-1", "--picture", first, "--picture", second]);
        let saved = repo.file("test-1");
        assert!(saved.contains(&format!("## Pictures\n- {first}\n- {second}\n\n## Notes")));
        assert!(saved.contains("Original note stays."));
        let invalid = repo.run(
            env!("CARGO_BIN_EXE_docket"),
            &["attach", "test-1", "--picture", "tracked.png"],
        );
        assert!(!invalid.status.success(), "{invalid:?}");
        assert!(
            std::str::from_utf8(&invalid.stderr)
                .unwrap()
                .contains("must be ignored by Git")
        );
        assert_eq!(repo.file("test-1"), saved);
    }

    #[test]
    fn note_author_ignores_foreman_actor() {
        let repo = Repo::new();
        let bin = env!("CARGO_BIN_EXE_docket");
        for (envs, text, author) in [
            (&[][..], "plain", "user"),
            (&[("FOREMAN_ACTOR", "old")][..], "legacy", "user"),
            (
                &[("DOCKET_ACTOR", "new"), ("FOREMAN_ACTOR", "old")][..],
                "both",
                "new",
            ),
        ] {
            let output = repo
                .command(bin, &["note", "test-1", text], "UTC")
                .envs(envs.iter().copied())
                .output()
                .expect("CLI");
            assert!(output.status.success(), "{output:?}");
            assert!(
                repo.file("test-1")
                    .lines()
                    .any(|line| line.ends_with(&format!(" {author}: {text}"))),
                "{text}: {}",
                repo.file("test-1")
            );
        }
    }

    #[test]
    fn note_dates_match_local_date() {
        let repo = Repo::new();
        // UTC-10 then UTC+14: different calendar days even if we cross midnight.
        let [west, east] = ["Pacific/Honolulu", "Pacific/Kiritimati"].map(|zone| {
            let local_date = || {
                let output = repo.run_in_zone("/bin/date", &["+%F"], zone);
                assert!(output.status.success(), "{output:?}");
                String::from_utf8(output.stdout).expect("date")
            };
            let before = local_date();
            let output = repo.run_in_zone(
                env!("CARGO_BIN_EXE_docket"),
                &["note", "test-1", zone],
                zone,
            );
            assert!(output.status.success(), "{output:?}");
            let after = local_date();
            let ticket = repo.file("test-1");
            let suffix = format!(" user: {zone}");
            let day = ticket
                .lines()
                .find_map(|line| line.strip_prefix("- ")?.strip_suffix(&suffix))
                .expect("saved note");
            assert!(
                [before.trim(), after.trim()].contains(&day),
                "{zone}: {day}"
            );
            day.to_owned()
        });
        assert_ne!(west, east);
    }

    #[test]
    fn check_and_repair_legacy_rows_and_warn_on_closed_dependants() {
        let repo = Repo::new();
        let check = || repo.ok(&["check", "--json"]);
        assert!(check().contains("test-1 has no Go; run docket park-unmarked"));
        assert_eq!(repo.ok(&["park-unmarked"]).trim(), r#"["test-1"]"#);
        assert!(repo.file("test-1").contains("docket: Backlog:"));
        assert_eq!(repo.ok(&["park-unmarked"]).trim(), "[]");
        assert_eq!(repo.ok(&["ready", "--unmarked"]).trim(), "[]");
        assert!(!check().contains("park-unmarked"));
        let new = repo.ok(&["new", "Child", "--body", proposal(), "--parent", "test-1"]);
        assert!(new.contains(r#""status":"deferred""#));
        for status in ["open", "in_progress"] {
            assert!(
                repo.ok(&["update", "test-1.1", "--status", status])
                    .contains("deferred")
            );
        }
        repo.ok(&["dep", "add", "test-1.1", "test-1"]);
        repo.ok(&["close", "test-1.1", "--reason", "done"]);
        assert!(check().contains("closed ticket test-1.1 has open blocker test-1"));
        assert!(repo.ok(&["reopen", "test-1.1"]).contains("deferred"));
    }

    #[test]
    fn closing_a_directly_approved_task_does_not_grant_its_child_go() {
        let repo = Repo::new();
        fs::File::create_new(repo.0.path().join("tickets/test-1.1.md"))
            .unwrap()
            .write_all(
                ORIGINAL
                    .replace("id: test-1", "id: test-1.1")
                    .replace("parent: null", "parent: test-1")
                    .as_bytes(),
            )
            .unwrap();
        repo.ok(&["go", "test-1", "--owner"]);
        assert!(!repo.ok(&["ready", "--go", "--json"]).contains("test-1.1"));
        repo.ok(&["close", "test-1", "--reason", "Parent work finished"]);
        assert_eq!(repo.ok(&["ready", "--go", "--json"]).trim(), "[]");
    }

    #[test]
    fn check_warns_about_open_children_of_closed_tasks() {
        #[derive(serde::Deserialize)]
        struct Check {
            valid: bool,
            #[serde(default)]
            warnings: Vec<String>,
        }
        let repo = Repo::new();
        for (id, kind, status, parent) in [
            ("test-1", "task", "closed", "null"),
            ("test-1.1", "task", "open", "test-1"),
            ("test-1.2", "task", "in_progress", "test-1"),
            ("test-1.3", "task", "closed", "test-1"),
            ("test-1.4", "task", "deferred", "test-1"),
            ("test-1.5", "task", "open", "test-1.1"),
            ("test-2", "epic", "closed", "null"),
            ("test-2.1", "task", "open", "test-2"),
        ] {
            let text = ORIGINAL
                .replace("id: test-1", &format!("id: {id}"))
                .replace("type: task", &format!("type: {kind}"))
                .replace("status: open", &format!("status: {status}"))
                .replace("parent: null", &format!("parent: {parent}"));
            fs::File::create(repo.0.path().join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let check: Check = serde_json::from_str(&repo.ok(&["check", "--json"])).unwrap();
        assert!(check.valid);
        assert_eq!(
            check
                .warnings
                .iter()
                .filter(|line| line.contains("closed parent"))
                .map(String::as_str)
                .collect::<Vec<_>>(),
            [
                "open ticket test-1.1 has closed parent test-1",
                "open ticket test-1.2 has closed parent test-1",
            ]
        );
    }

    #[test]
    fn finished_epic_notice_only_on_last_close_and_check() {
        #[derive(serde::Deserialize)]
        struct Closed {
            id: String,
        }
        let repo = Repo::new();
        repo.ok(&["update", "test-1", "--type", "epic"]);
        repo.ok(&["go", "test-1", "--owner"]);
        let check = || repo.ok(&["check", "--json"]);
        assert!(!check().contains("epic test-1:"));
        for title in ["Build", "Verify"] {
            repo.ok(&["new", title, "--body", proposal(), "--parent", "test-1"]);
        }
        let close = |id| {
            let output = repo.run(
                env!("CARGO_BIN_EXE_docket"),
                &["close", id, "--reason", "done"],
            );
            assert!(output.status.success(), "{output:?}");
            let ticket: Closed = serde_json::from_slice(&output.stdout).expect("ticket JSON");
            assert_eq!(ticket.id, id);
            String::from_utf8(output.stderr).expect("notice")
        };
        assert!(!close("test-1.1").contains("epic test-1:"));
        assert!(!check().contains("epic test-1:"));
        let notice = "epic test-1: all 2 tickets are closed; close it or add work";
        assert!(close("test-1.2").contains(notice));
        assert!(check().contains(notice));
        assert!(!close("test-1.2").contains(notice));
    }

    #[test]
    fn linked_close_keeps_main_approved() {
        let repo = Repo::new();
        let branch = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let result = repo.run("git", args);
            assert!(result.status.success(), "{result:?}");
        };
        git(&["add", "tickets"]);
        git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "commit",
            "-qm",
            "fixture",
        ]);
        git(&[
            "worktree",
            "add",
            "--detach",
            branch.path().to_str().unwrap(),
        ]);
        repo.ok(&["go", "test-1", "--owner"]);
        let linked = Repo(branch);
        let revocation = linked.run(
            env!("CARGO_BIN_EXE_docket"),
            &["go", "test-1", "--clear", "--owner"],
        );
        assert_eq!(revocation.status.code(), Some(2));
        assert_eq!(linked.file("test-1"), ORIGINAL);
        assert_eq!(repo.file("test-1"), ORIGINAL);
        assert!(!repo.ok(&["check"]).contains("has no Go"));
        linked.ok(&["close", "test-1", "--reason", "done"]);
        assert!(linked.ok(&["check"]).contains("stale go mark"));
        assert!(repo.ok(&["ready", "--go"]).contains("test-1"));
        assert!(
            !linked
                .run(
                    env!("CARGO_BIN_EXE_docket"),
                    &["check", "--clean-go", "--owner"]
                )
                .status
                .success()
        );
        let clean = ["check", "--clean-closed", "test-1"];
        let mark = repo.0.path().join(".git/docket/go/test-1");
        let denied = |checkout: &Repo, args: &[&str]| {
            let result = checkout.run(env!("CARGO_BIN_EXE_docket"), args);
            assert!(!result.status.success(), "{args:?}: {result:?}");
            assert!(mark.is_file());
        };
        denied(&repo, &clean);
        denied(&linked, &clean);
        assert!(repo.ok(&["ready", "--go"]).contains("test-1"));
        fs::copy(
            linked.0.path().join("tickets/test-1.md"),
            repo.0.path().join("tickets/test-1.md"),
        )
        .unwrap();
        let warning = repo.ok(&["check"]);
        assert!(warning.contains("docket check --clean-closed test-1"));
        assert!(warning.contains("Coordinators only"));
        assert!(warning.contains("closed in the main checkout"));
        denied(&linked, &clean);
        denied(&repo, &["check", "--clean-closed", "test-missing"]);
        denied(
            &repo,
            &["check", "--clean-closed", "test-1", "--clean-go", "--owner"],
        );
        for _ in 0..2 {
            let report = repo.ok(&clean);
            assert!(!report.contains("stale go mark"));
            assert!(!mark.exists());
            assert_eq!(repo.file("test-1"), linked.file("test-1"));
        }
        repo.ok(&["build-limit", "1", "--owner"]);
        assert!(!repo.ok(&["check"]).contains("warnings"));
    }

    #[test]
    fn triage_undo_preserves_noncanonical_bytes_and_refuses_later_edits() {
        use docket_core::{Repository, Role, Triage};
        let repo = Repo::new();
        let root = repo.0.path();
        let path = root.join("tickets/test-1.md");
        fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .expect("open")
            .write_all(b"\n\n")
            .expect("seed");
        repo.ok(&["go", "test-1", "--owner"]);
        let before = repo.file("test-1");
        let (_, receipt) =
            Repository::triage(root, "test-1", Triage::StillWanted, Role::Owner).expect("triage");
        receipt.undo(root, Role::Owner).expect("restore");
        assert_eq!(repo.file("test-1"), before);
        let (_, receipt) =
            Repository::triage(root, "test-1", Triage::StillWanted, Role::Owner).expect("triage");
        repo.ok(&["note", "test-1", "later"]);
        assert!(receipt.undo(root, Role::Owner).is_err());
        assert!(repo.file("test-1").contains("later"));
    }

    #[test]
    fn triage_list_keeps_deferred_last_even_after_an_owner_note() {
        #[derive(serde::Deserialize)]
        struct Entry {
            id: String,
        }
        let repo = Repo::new();
        fs::File::create_new(repo.0.path().join("tickets/test-2.md"))
            .expect("second ticket")
            .write_all(ORIGINAL.replace("test-1", "test-2").as_bytes())
            .expect("seed");
        repo.ok(&["go", "test-1", "--owner"]);
        repo.ok(&["triage", "test-1", "still-wanted", "--owner"]);
        let first = || {
            let json = repo.ok(&["triage", "--list"]);
            let rows: Vec<Entry> = serde_json::from_str(&json).expect("array");
            rows.into_iter().next().expect("first entry").id
        };
        assert_eq!(first(), "test-1");
        repo.ok(&[
            "triage",
            "test-1",
            "park",
            "--reason",
            "Wait for feedback",
            "--owner",
        ]);
        let backlog = || repo.ok(&["triage", "--backlog", "--json"]);
        assert!(backlog().contains(r#""reason":"Wait for feedback""#));
        assert_eq!(first(), "test-2");
        assert!(
            repo.ok(&["triage", "test-1", "bring-back", "--owner"])
                .contains("Still in Backlog")
        );
        assert!(backlog().contains("test-1"));
        repo.ok(&["go", "test-1", "--owner"]);
        assert_eq!(backlog().trim(), "[]");
    }

    #[test]
    fn triage_is_owner_only_and_updates_the_idle_list() {
        let repo = Repo::new();
        for action in [
            "still-wanted",
            "park",
            "bring-back",
            "bring-back-epic",
            "close-stale",
        ] {
            let denied = repo.run(env!("CARGO_BIN_EXE_docket"), &["triage", "test-1", action]);
            assert!(!denied.status.success());
            assert!(
                String::from_utf8(denied.stderr)
                    .expect("message")
                    .contains("owner")
            );
        }
        assert_eq!(repo.file("test-1"), ORIGINAL);
        repo.ok(&["go", "test-1", "--owner"]);
        let act = |name| repo.ok(&["triage", "test-1", name, "--owner"]);
        assert!(act("still-wanted").contains("owner: still wanted"));
        assert!(
            repo.ok(&["triage", "--list"])
                .contains(r#""effective_idle_days":0"#)
        );
        assert!(act("park").contains(r#""status":"deferred""#));
        assert!(repo.file("test-1").contains("owner: Backlog"));
        assert!(act("close-stale").contains(r#""close_reason":"stale""#));
        assert_eq!(repo.ok(&["triage", "--list"]).trim(), "[]");
    }

    #[test]
    fn cli_shows_one_decision_and_never_parks_over_an_owner_mark() {
        let repo = Repo::new();
        repo.ok(&["update", "test-1", "--type", "epic"]);
        repo.ok(&["go", "test-1", "--owner"]);
        assert!(
            repo.ok(&["new", "Child", "--body", proposal(), "--parent", "test-1"])
                .contains(r#""go_from":"test-1""#)
        );
        let child = || repo.ok(&["show", "test-1.1", "--json"]);
        assert!(child().contains(r#""go_from":"test-1""#));
        repo.ok(&["go", "test-1.1", "--owner"]);
        let update = repo.run(
            env!("CARGO_BIN_EXE_docket"),
            &["update", "test-1.1", "--status", "deferred"],
        );
        assert!(!update.status.success());
        assert!(child().contains(r#""go":{"by":"owner""#));
        repo.ok(&["triage", "test-1.1", "park", "--owner"]);
        let parked = child();
        assert!(parked.contains(r#""status":"deferred""#));
        assert!(!parked.contains(r#""go""#));
        assert!(!parked.contains("go_from"));
        repo.ok(&["triage", "test-1.1", "bring-back", "--owner"]);
        assert!(child().contains(r#""go_from":"test-1""#));
    }

    #[test]
    fn bring_back_epic_names_changed_members_and_leaves_independent_parks_alone() {
        #[derive(serde::Deserialize)]
        struct Restored {
            restored: Vec<String>,
            skipped: Vec<String>,
        }
        let repo = Repo::new();
        repo.ok(&["update", "test-1", "--type", "epic"]);
        repo.ok(&["go", "test-1", "--owner"]);
        for title in [
            "Restore this",
            "Edited meanwhile",
            "Closed meanwhile",
            "Parked separately",
        ] {
            repo.ok(&["new", title, "--body", proposal(), "--parent", "test-1"]);
        }
        repo.ok(&["triage", "test-1.4", "park", "--owner"]);
        repo.ok(&["triage", "test-1", "park", "--owner"]);
        repo.ok(&["note", "test-1.2", "Keep this decision"]);
        repo.ok(&["triage", "test-1.3", "close-stale", "--owner"]);
        let result = repo.ok(&["triage", "test-1", "bring-back-epic", "--owner"]);
        let result: Restored = serde_json::from_str(&result).unwrap();
        assert_eq!(result.restored, ["test-1.1"]);
        assert_eq!(result.skipped, ["Edited meanwhile", "Closed meanwhile"]);
        assert!(
            repo.ok(&["show", "test-1.1"])
                .contains(r#""go_from":"test-1""#)
        );
        assert!(repo.file("test-1.2").contains("Keep this decision"));
        assert!(repo.file("test-1.2").contains("status: deferred"));
        assert!(repo.file("test-1.3").contains("status: closed"));
        assert!(repo.file("test-1.4").contains("status: deferred"));
    }

    #[test]
    fn go_requires_owner_and_close_revokes_it() {
        let repo = Repo::new();
        for action in [vec!["go", "test-1"], vec!["go", "test-1", "--clear"]] {
            let denied = repo.run(env!("CARGO_BIN_EXE_docket"), &action);
            assert!(!denied.status.success());
            assert!(
                String::from_utf8(denied.stderr)
                    .expect("message")
                    .contains("owner")
            );
            let mark = repo.ok(&["go", "test-1", "--owner"]);
            assert!(mark.contains(r#""by":"owner""#));
            assert!(!mark.contains("proposal_complete"));
            assert_eq!(
                repo.ok(&["show", "test-1"]),
                mark.replace(
                    "}\n",
                    ",\"proposal_complete\":true,\"visual\":\"no\",\"visual_quote\":null}\n"
                )
            );
            assert_eq!(
                repo.ok(&["ready", "--go", "--json"]),
                repo.ok(&["ls", "--json"])
                    .replace("}]", r#","pickup":"unclaimed","pulls_checked":false}]"#)
            );
        }
        repo.ok(&["go", "test-1", "--clear", "--owner"]);
        assert!(repo.file("test-1").contains("status: deferred"));
        repo.ok(&["go", "test-1", "--owner"]);
        repo.ok(&["close", "test-1", "--reason", "done"]);
        assert!(!repo.file("test-1").contains("go:"));
        repo.ok(&["reopen", "test-1"]);
        assert_eq!(repo.ok(&["ready", "--go"]).trim(), "[]");
    }

    // Set DOCKET_COMPARE_FOREMAN=1 for a second, independent scratch checkout.
    struct Pair {
        docket: Repo,
        foreman: Option<Repo>,
    }
    impl Pair {
        fn new() -> Self {
            Self {
                docket: Repo::new(),
                foreman: std::env::var_os("DOCKET_COMPARE_FOREMAN").map(|_| Repo::new()),
            }
        }
        fn compare(&self, args: &[&str], id: &str) -> String {
            let reference = self.foreman.as_ref().map(|repo| {
                let output = repo.run("foreman", args);
                assert!(
                    output.status.success()
                        && !String::from_utf8(output.stdout.clone())
                            .expect("json")
                            .contains("\"warning\":"),
                    "{args:?}: {output:?}"
                );
                repo.file(id)
            });
            self.docket.ok(args);
            let actual = self.docket.file(id);
            if let Some(expected) = reference {
                assert_eq!(actual, expected, "{args:?}");
            }
            actual
        }
    }

    #[test]
    fn close_replaces_reason_and_reopen_clears_both_fields() {
        let pair = Pair::new();
        let id = "test-1";
        for args in [&["close", id][..], &["close", id, "--reason", "  "]] {
            assert!(
                !pair
                    .docket
                    .run(env!("CARGO_BIN_EXE_docket"), args)
                    .status
                    .success()
            );
            assert_eq!(pair.docket.file(id), ORIGINAL);
        }
        let closed = pair.compare(&["close", id, "--reason", "done"], id);
        let again = pair.compare(&["close", id, "--reason", "verified"], id);
        assert_eq!(again, closed.replace("done", "verified"));
        for _ in 0..2 {
            pair.docket.ok(&["reopen", id]);
            let file = pair.docket.file(id);
            assert!(
                file.contains("status: deferred")
                    && file.contains("closed: null\nclose_reason: null")
            );
        }
    }

    #[test]
    fn note_appends_inside_first_notes_section() {
        let pair = Pair::new();
        let id = "test-1";
        pair.docket.ok(&["go", id, "--owner"]);
        let first = pair.compare(&["note", id, "first"], id);
        assert!(first.contains("No\n\n## Notes\n- "));
        assert!(first.ends_with(" user: first\n"));
        pair.compare(
            &["update", id, "--body", "## Notes \t\nold\n\n## Next\ntext"],
            id,
        );
        let second = pair.compare(&["note", id, "line\nmore", "--actor", "bot"], id);
        assert!(second.ends_with(" bot: line\nmore\n\n## Next\ntext\n"));
    }

    #[test]
    fn dep_add_rm_and_cycle_rejection() {
        let pair = Pair::new();
        let id = "test-1";
        let child = "test-1.1";
        pair.docket.ok(&["go", id, "--owner"]);
        pair.compare(
            &["new", "child", "--body", proposal(), "--parent", id],
            child,
        );
        let added = pair.compare(&["dep", "add", id, child], id);
        assert!(added.contains(r#"blocked_by: ["test-1.1"]"#));
        let before = pair.docket.file(child);
        for blocker in [id, "test-missing", child] {
            assert!(
                !pair
                    .docket
                    .run(
                        env!("CARGO_BIN_EXE_docket"),
                        &["dep", "add", child, blocker]
                    )
                    .status
                    .success()
            );
            assert_eq!(pair.docket.file(child), before);
        }
        assert_eq!(pair.compare(&["dep", "rm", id, child], id), ORIGINAL);
    }

    #[test]
    fn child_ids_fill_gaps_and_allow_nesting() {
        let pair = Pair::new();
        for repo in std::iter::once(&pair.docket).chain(pair.foreman.iter()) {
            for n in [1, 3] {
                let id = format!("test-1.{n}");
                fs::File::create_new(repo.0.path().join(format!("tickets/{id}.md")))
                    .expect("child")
                    .write_all(ORIGINAL.replace("test-1", &id).as_bytes())
                    .expect("seed");
            }
        }
        let child = pair.compare(
            &[
                "new",
                "Write",
                "--body",
                proposal(),
                "--parent",
                "test-1",
                "--status",
                "in_progress",
                "--blocked-by",
                "test-1.3",
            ],
            "test-1.2",
        );
        assert!(child.contains("parent: test-1\n"));
        pair.compare(
            &[
                "new",
                "--title",
                "Nested",
                "--body",
                proposal(),
                "--parent",
                "test-1.2",
            ],
            "test-1.2.1",
        );
    }

    #[test]
    fn top_level_id_is_three_base36_digits() {
        #[derive(serde::Deserialize)]
        struct Created {
            id: String,
        }
        let pair = Pair::new();
        let args = ["new", "Root", "--body", proposal(), "--json"];
        let create = |repo: &Repo, bin: &str| {
            let output = repo.run(bin, &args);
            assert!(output.status.success(), "{output:?}");
            let created: Created = serde_json::from_slice(&output.stdout).expect("new id");
            let code = created.id.strip_prefix("test-").expect("prefix");
            assert_eq!(code.len(), 3);
            assert!(
                code.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            );
            repo.file(&created.id).replace(&created.id, "test-xxx")
        };
        let actual = create(&pair.docket, env!("CARGO_BIN_EXE_docket"));
        if let Some(repo) = &pair.foreman {
            assert_eq!(actual, create(repo, "foreman"));
        }
    }

    #[test]
    fn new_stores_provenance_and_refuses_a_malformed_value() {
        #[derive(serde::Deserialize)]
        struct Created {
            id: String,
        }
        let repo = Repo::new();
        // Without docket.toml every failure reads "run docket init --adopt".
        fs::File::create_new(repo.0.path().join("docket.toml"))
            .expect("config")
            .write_all(b"prefix='test'\n")
            .expect("config");
        let bin = env!("CARGO_BIN_EXE_docket");
        let good = r#"{"raised_by":"Nora","source_kind":"build_report","source_ref":"builds/relay-1.2/report.md","raised_at":"2026-12-16T15:20:00Z"}"#;
        let output = repo.run(
            bin,
            &[
                "new",
                "Root",
                "--body",
                proposal(),
                "--provenance",
                good,
                "--json",
            ],
        );
        assert!(output.status.success(), "{output:?}");
        let created: Created = serde_json::from_slice(&output.stdout).expect("new id");
        let file = repo.file(&created.id);
        assert!(file.contains(&format!("provenance: {good}\n")), "{file}");
        let shown = repo.ok(&["show", &created.id, "--json"]);
        assert!(shown.contains("\"raised_by\":\"Nora\""), "{shown}");

        let before = fs::read_dir(repo.0.path().join("tickets"))
            .expect("dir")
            .count();
        for (bad, field) in [
            ("not json", "--provenance"),
            (
                r#"{"raised_by":"Sam","source_kind":"owner_chat"}"#,
                "raised_at",
            ),
            (
                r#"{"raised_by":"Sam","source_kind":"pigeon","raised_at":"2026-12-16T15:20:00Z"}"#,
                "source_kind",
            ),
        ] {
            let output = repo.run(
                bin,
                &["new", "Other", "--body", proposal(), "--provenance", bad],
            );
            assert!(!output.status.success(), "{bad}");
            let message = String::from_utf8(output.stderr).expect("stderr");
            assert!(message.contains(field), "{bad}: {message}");
            assert!(!message.contains("panicked"), "{message}");
        }
        let after = fs::read_dir(repo.0.path().join("tickets"))
            .expect("dir")
            .count();
        assert_eq!(before, after, "a refused filing writes no ticket");
        let output = repo.run(bin, &["update", "test-1", "--provenance", good]);
        assert!(
            !output.status.success(),
            "update must not take --provenance"
        );
    }

    #[test]
    fn update_replaces_fields_and_normalizes_lists() {
        let pair = Pair::new();
        let file = pair.compare(
            &[
                "update",
                "test-1",
                "--title",
                "New",
                "--type",
                "bug",
                "--kind",
                "internal",
                "--status",
                "deferred",
                "--priority",
                "0",
                "--labels",
                "z, a,z",
                "--related",
                "test-2,test-3",
                "--supersedes",
                "test-x",
                "--discovered-from",
                "test-x",
                "--body",
                &format!("Replacement\n{}", proposal()),
            ],
            "test-1",
        );
        assert!(file.contains("status: deferred\npriority: 0"));
        assert!(file.contains(r#"labels: ["a","z"]"#));
        assert!(file.contains("kind: internal\n---\n\nReplacement\n"));
        assert!(file.ends_with("docket: Backlog: Deferred by request\n"));
        let closed = pair.compare(
            &[
                "update",
                "test-1",
                "--status=closed",
                "--discovered-from",
                "null",
            ],
            "test-1",
        );
        assert!(closed.contains("close_reason: null"));
        assert!(!closed.contains("closed: null"));
    }

    #[test]
    fn unwritable_directory_leaves_no_partial_file() {
        let repo = Repo::new();
        let dir = repo.0.path().join("tickets");
        let original = dir.metadata().expect("dir").permissions();
        let mut restricted = original.clone();
        restricted.set_readonly(true);
        fs::set_permissions(&dir, restricted).expect("restrict");
        let result = repo.run(
            env!("CARGO_BIN_EXE_docket"),
            &["stage", "test-1", "blocked"],
        );
        fs::set_permissions(&dir, original).expect("restore");
        assert!(!result.status.success());
        assert_eq!(repo.file("test-1"), ORIGINAL);
        assert_eq!(fs::read_dir(dir).expect("tickets").count(), 1);
        repo.ok(&["stage", "test-1", "retry"]);
    }

    #[test]
    fn literal_values_survive_option_parsing() {
        let repo = Repo::new();
        for value in ["--clear", "--status=closed"] {
            repo.ok(&["stage", "test-1", "--", value]);
            assert!(repo.file("test-1").contains(&format!("stage: \"{value}\"")));
        }
        repo.ok(&["go", "test-1", "--owner"]);
        repo.ok(&["update", "test-1", "--body", "---\nTitle\n---"]);
        assert!(repo.file("test-1").ends_with("\n\n---\nTitle\n---\n"));
    }

    struct Writer(Child);

    impl Writer {
        fn start(repo: &Repo) -> Self {
            use std::io::{BufRead as _, BufReader};
            let mut child = Self(
                Command::new(std::env::current_exe().expect("test executable"))
                    .args(["--exact", "tests::writer_subprocess", "--nocapture"])
                    .env("DOCKET_TEST_LOCK_WRITER", "1")
                    .current_dir(repo.0.path())
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .expect("start writer"),
            );
            let output = BufReader::new(child.0.stdout.as_mut().expect("writer stdout"));
            assert!(
                output
                    .lines()
                    .any(|line| line.expect("writer output") == "lock held")
            );
            child
        }
    }

    impl Drop for Writer {
        fn drop(&mut self) {
            drop(self.0.kill());
            drop(self.0.wait());
        }
    }

    #[test]
    fn writer_subprocess() {
        if std::env::var_os("DOCKET_TEST_LOCK_WRITER").is_none() {
            return;
        }
        let root = std::env::current_dir().expect("repo root");
        docket_core::Repository::write(&root, |_| {
            use std::io::Read as _;
            writeln!(std::io::stdout().lock(), "lock held")?;
            std::io::stdin().read_exact(&mut [0])?;
            Err(std::io::Error::other("test writer released"))
        })
        .expect_err("test writer does not publish");
    }

    #[test]
    fn next_cli_write_recovers_after_killed_writer() {
        let repo = Repo::new();
        let mut writer = Writer::start(&repo);
        writer.0.kill().expect("kill writer");
        assert!(!writer.0.wait().expect("reap writer").success());
        repo.ok(&["stage", "test-1", "recovered"]);
        assert!(repo.file("test-1").contains("stage: \"recovered\""));
    }

    #[test]
    fn next_cli_write_succeeds_after_writer_unwinds() {
        let repo = Repo::new();
        let result = std::panic::catch_unwind(|| {
            docket_core::Repository::write(repo.0.path(), |_| {
                std::panic::resume_unwind(Box::new("test writer unwinds"));
            })
        });
        assert!(result.is_err());
        repo.ok(&["stage", "test-1", "recovered"]);
    }

    #[test]
    fn live_writer_keeps_the_checkout_lock() {
        let repo = Repo::new();
        let writer = Writer::start(&repo);
        let lock = repo.0.path().join(".git/.docket-write-lock");
        let output = repo.run(
            env!("CARGO_BIN_EXE_docket"),
            &["stage", "test-1", "blocked"],
        );
        assert!(!output.status.success());
        assert_eq!(repo.file("test-1"), ORIGINAL);
        assert!(lock.is_dir());
        let error = String::from_utf8(output.stderr).expect("stderr");
        assert!(error.contains(".docket-write-lock"), "{error}");
        assert!(error.contains(&format!("PID {}", writer.0.id())), "{error}");
        assert!(error.contains("held for"), "{error}");
    }

    #[test]
    fn write_holds_only_the_docket_lock() {
        let repo = Repo::new();
        let root = repo.0.path();
        fs::File::create_new(root.join("docket.toml"))
            .expect("config")
            .write_all(b"prefix = 'test'\n")
            .expect("write config");
        let git = root.join(".git");
        let docket_lock = git.join(".docket-write-lock");
        let old_lock = git.join(".foreman-write-lock");
        docket_core::Repository::write(root, |snapshot| {
            assert!(docket_lock.is_dir());
            assert!(!old_lock.exists(), "write took the retired lock");
            let mut ticket = snapshot.get("test-1").expect("seed").clone();
            ticket.stage = Some("fresh".into());
            Ok(ticket)
        })
        .expect("write");
        assert!(repo.file("test-1").contains("stage: \"fresh\""));
        assert!(!docket_lock.exists());
    }

    #[test]
    fn busy_lock_and_invalid_options_do_not_change_files() {
        let repo = Repo::new();
        let bin = env!("CARGO_BIN_EXE_docket");
        let git = repo.0.path().join(".git");
        let lock = git.join(".docket-write-lock");
        fs::create_dir(&lock).expect("lock");
        let output = repo.run(bin, &["stage", "test-1", "stale"]);
        assert!(!output.status.success(), "{output:?}");
        assert!(
            String::from_utf8(output.stderr)
                .expect("stderr")
                .contains(".docket-write-lock")
        );
        fs::remove_dir(&lock).expect("lock still present");
        for (key, value) in [
            ("--status", "parked"),
            ("--priority", "5"),
            ("--kind", "internal\nstage: hidden"),
            ("--parent", "test-1"),
        ] {
            assert!(
                !repo
                    .run(bin, &["update", "test-1", key, value])
                    .status
                    .success()
            );
        }
        assert_eq!(repo.file("test-1"), ORIGINAL);
        let old_lock = git.join(".foreman-write-lock");
        fs::create_dir(&old_lock).expect("retired lock");
        repo.ok(&["stage", "test-1", "fresh"]);
        assert!(!lock.exists());
        assert!(old_lock.is_dir());
    }

    #[test]
    fn bare_references_cannot_silently_turn_into_yaml_nulls() {
        let repo = Repo::new();
        let root = repo.0.path();
        for parent in [true, false] {
            let result = docket_core::Repository::write(root, |snapshot| {
                let mut ticket = snapshot.get("test-1").expect("seed").clone();
                if parent {
                    ticket.parent = Some("null".into());
                } else {
                    ticket.discovered_from = Some("null".into());
                }
                Ok(ticket)
            });
            assert!(result.is_err());
            assert_eq!(
                fs::read_to_string(root.join("tickets/test-1.md")).expect("unchanged"),
                ORIGINAL
            );
        }
    }

    #[test]
    fn changed_snapshot_prevents_publish_and_cleans_temp_file() {
        let repo = Repo::new();
        let root = repo.0.path();
        let edited = ORIGINAL.replace("Hello.", "Concurrent edit");
        let result = docket_core::Repository::write(root, |snapshot| {
            let mut ticket = snapshot.get("test-1").expect("seed").clone();
            ticket.stage = Some("lost update".into());
            fs::File::create(root.join("tickets/test-1.md"))?.write_all(edited.as_bytes())?;
            Ok(ticket)
        });
        assert!(
            result
                .expect_err("snapshot conflict")
                .to_string()
                .contains("changed since read")
        );
        assert_eq!(repo.file("test-1"), edited);
        assert_eq!(fs::read_dir(root.join("tickets")).expect("dir").count(), 1);
    }

    #[test]
    fn no_op_preserves_hand_written_header() {
        let repo = Repo::new();
        repo.ok(&["go", "test-1", "--owner"]);
        let text = ORIGINAL.replace("priority: 2", "priority: 2 # keep");
        fs::File::create(repo.0.path().join("tickets/test-1.md"))
            .expect("ticket")
            .write_all(text.as_bytes())
            .expect("header");
        repo.ok(&["update", "test-1", "--priority", "2"]);
        assert_eq!(repo.file("test-1"), text);
        repo.ok(&["update", "test-1", "--priority", "1"]);
        assert_eq!(
            repo.file("test-1"),
            ORIGINAL.replace("priority: 2", "priority: 1")
        );
    }

    #[test]
    fn stage_is_optional_free_text() {
        let repo = Repo::new();
        repo.ok(&["go", "test-1", "--owner"]);
        repo.ok(&["stage", "test-1", "Review: \"now\""]);
        assert!(
            repo.ok(&["show", "test-1"])
                .contains(r#""stage":"Review: \"now\"""#)
        );
        repo.ok(&["stage", "test-1", "--clear"]);
        assert_eq!(repo.file("test-1"), ORIGINAL);
        assert!(!repo.ok(&["show", "test-1"]).contains("stage"));
    }
}
