mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use std::io::{self, Write};
    #[derive(serde::Deserialize)]
    struct Issue {
        file: String,
        reason: String,
        command: Option<String>,
    }
    #[derive(serde::Deserialize)]
    struct Reply {
        path: Option<String>,
        valid: Option<bool>,
        legacy_skipped: Option<usize>,
        #[serde(default)]
        errors: Vec<Issue>,
        #[serde(default)]
        warnings: Vec<String>,
    }
    fn put(path: impl AsRef<Path>, text: impl AsRef<[u8]>) -> io::Result<()> {
        fs::File::create(path)?.write_all(text.as_ref())
    }
    use std::{
        fs,
        path::Path,
        process::{Command, Output},
    };
    use tempfile::TempDir;

    fn git(root: &Path, args: &[&str]) {
        let result = Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .expect("git");
        assert!(result.status.success(), "{result:?}");
    }
    // Git reports the physical checkout even when TMPDIR goes through /var.
    fn checkout_dir() -> TempDir {
        tempfile::tempdir_in(std::env::temp_dir().canonicalize().expect("temp root"))
            .expect("checkout")
    }
    fn fixture() -> TempDir {
        let dir = checkout_dir();
        git(dir.path(), &["init", "-q"]);
        fs::create_dir(dir.path().join("tickets")).expect("tickets");
        put(dir.path().join("docket.toml"), "prefix='ex'\n").expect("config");
        result(&docket(dir.path(), &["build-limit", "1", "--owner"]), 0);
        dir
    }
    fn docket(root: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .envs(super::support::sandbox(root))
            .current_dir(root)
            .env("DOCKET_CONFIG_DIR", root)
            .env("FOREMAN_CONFIG_DIR", root)
            .args(args)
            .output()
            .expect("docket")
    }
    #[test]
    fn show_loop_reads_json_and_reports_bad_files() {
        #[derive(serde::Deserialize)]
        struct Build {
            ticket: String,
            terminal: String,
            state: String,
            round: u64,
            report: String,
        }
        let dir = fixture();
        let path = dir.path().join("builds/ex-42/loop.md");
        let show = || docket(dir.path(), &["doc", "show", "loop", "ex-42", "--json"]);
        let missing = show();
        assert_eq!(missing.status.code(), Some(2));
        assert!(
            String::from_utf8(missing.stderr)
                .unwrap()
                .contains("loop.md")
        );
        assert!(!path.exists());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        put(&path, "# Loop: ex-42\n- Worktree: /work\n").unwrap();
        let bad = show();
        assert_eq!(bad.status.code(), Some(2));
        assert!(String::from_utf8(bad.stderr).unwrap().contains("missing"));
        let text = include_str!("../../docket-core/src/doc/fixtures/round.txt");
        put(&path, text).unwrap();
        let out = show();
        assert!(out.status.success(), "{out:?}");
        let build: Build = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(build.ticket, "ex-42");
        assert_eq!(build.terminal, "t3");
        assert_eq!(build.state, "round launched");
        assert_eq!(build.round, 2);
        assert_eq!(build.report, "/work/builds/ex-42/report-r2.md");
        assert_eq!(fs::read_to_string(path).unwrap(), text);
    }
    #[test]
    fn show_loop_types_stage_log_lines_and_names_a_bad_one() {
        #[derive(serde::Deserialize)]
        struct Stage {
            kind: String,
            to: Option<String>,
            graph: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Bad {
            line: usize,
            text: String,
        }
        #[derive(serde::Deserialize)]
        struct Loop {
            stage_log: Vec<Stage>,
            unknown: Vec<Bad>,
        }
        let dir = fixture();
        let path = dir.path().join("builds/ex-42/loop.md");
        let show = || docket(dir.path(), &["doc", "show", "loop", "ex-42", "--json"]);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = include_str!("../../docket-core/src/doc/fixtures/round.txt");
        let stage = r#"- Stage log: {"at":"2026-12-18T10:00:00Z","kind":"stage","from":"start","to":"select","graph":"allowed","reason":"go","evidence":"e1","foreman":"t1"}"#;
        let event = r#"- Stage log: {"at":"2026-12-18T10:05:00Z","kind":"event","event":"approved","stage":"select"}"#;
        let good = format!("{text}{stage}\n{event}\n");
        put(&path, &good).unwrap();
        let out = show();
        assert!(out.status.success(), "{out:?}");
        let build: Loop = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(build.stage_log[0].to.as_deref(), Some("select"));
        assert_eq!(build.stage_log[0].graph.as_deref(), Some("allowed"));
        assert_eq!(build.stage_log[1].kind, "event");
        assert!(build.unknown.is_empty());
        let line = text.lines().count() + 3;
        put(&path, format!("{good}- Stage log: {{broken\n")).unwrap();
        let bad = show();
        assert!(bad.status.success(), "{bad:?}");
        let build: Loop = serde_json::from_slice(&bad.stdout).unwrap();
        assert_eq!(build.stage_log.len(), 2);
        assert_eq!(build.unknown[0].line, line);
        assert_eq!(build.unknown[0].text, "- Stage log: {broken");
    }

    fn result(out: &Output, status: i32) -> Reply {
        assert_eq!(out.status.code(), Some(status), "{out:?}");
        serde_json::from_slice(&out.stdout).expect("JSON")
    }
    fn stage(root: &Path, paths: &[&str]) {
        for path in paths {
            let file = root.join(path);
            fs::create_dir_all(file.parent().expect("dir")).expect("directories");
            put(file, "").expect("document");
            git(root, &["add", "--", path]);
        }
    }
    #[test]
    fn init_creates_a_usable_checkout_without_overwriting_either_path() {
        for args in [&["init"][..], &["init", "--prefix", "ex_2"]] {
            let dir = tempfile::tempdir().expect("checkout");
            let root = dir.path();
            git(root, &["init", "-q"]);
            let tickets = root.join("tickets");
            let config = root.join("docket.toml");
            for invalid in ["Bad", "a-b", ""] {
                assert_eq!(
                    docket(root, &["init", "--prefix", invalid]).status.code(),
                    Some(2)
                );
                assert!(!tickets.exists() && !config.exists());
            }
            let out = docket(root, args);
            assert!(out.status.success(), "{out:?}");
            let prefix = args.get(2).copied().unwrap_or("app");
            let text = String::from_utf8(out.stdout).expect("output");
            for part in ["tickets/", "docket.toml", prefix] {
                assert!(text.contains(part), "{text}");
            }
            assert!(
                docket(
                    root,
                    &["new", "First", "--body", super::fixtures::proposal()]
                )
                .status
                .success()
            );
            let original = fs::read(&config).expect("config");
            fs::rename(&tickets, root.join("saved")).expect("move tickets");
            assert_eq!(
                docket(root, &["init", "--prefix", "other"]).status.code(),
                Some(2)
            );
            assert!(!tickets.exists());
            assert_eq!(fs::read(&config).expect("preserved"), original);
            fs::rename(&config, root.join("saved.toml")).expect("move config");
            fs::rename(root.join("saved"), &tickets).expect("restore tickets");
            assert_eq!(docket(root, args).status.code(), Some(2));
            assert!(!config.exists());
            assert_eq!(fs::read_dir(tickets).expect("tickets").count(), 1);
        }
    }
    #[test]
    fn setup_errors_show_the_missing_step() {
        let dir = tempfile::tempdir().expect("checkout");
        let root = dir.path();
        git(root, &["init", "-q"]);
        let error = |args: &[&str], example: &str| {
            let out = docket(root, args);
            assert_eq!(out.status.code(), Some(2));
            let text = String::from_utf8(out.stderr).expect("error");
            assert!(text.contains(example), "{text}");
        };
        error(&["ready"], "docket init");
        fs::create_dir(root.join("tickets")).expect("tickets");
        let example = "run docket init --adopt";
        error(&["new", "First"], example);
        error(&["question", "ls"], example);
        error(&["doc", "path", "brief", "app-1"], example);
        put(
            root.join("projects.toml"),
            "[[repos]]\nkey='one'\nprefix='app'\n[[repos]]\nkey='two'\nprefix='app'\n",
        )
        .expect("ambiguous registry");
        error(&["doc", "path", "brief", "app-1"], example);
        let example = "prefix = \"app\"";
        put(root.join("docket.toml"), "prefix='other'").expect("different prefix");
        error(&["doc", "path", "brief", "app-1"], example);
        put(root.join("docket.toml"), "").expect("empty config");
        error(&["new", "First"], example);
    }
    // APFS rejects the invalid byte before docket can inspect the file.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn all_reports_non_utf8_paths_instead_of_treating_them_as_deleted() {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        let repo = fixture();
        let root = repo.path();
        put(root.join(OsStr::from_bytes(b"bad\xff.md")), "").expect("document");
        let report = result(&docket(root, &["check", "--all"]), 2);
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.file.contains("invalid UTF-8"))
        );
    }
    #[test]
    fn all_checks_current_paths_even_before_staging() {
        let repo = fixture();
        let root = repo.path();
        stage(root, &["builds/ex-a/report.md", "gone.md", "tracked.html"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "base",
            ],
        );
        fs::remove_file(root.join("gone.md")).expect("unstaged deletion");
        put(root.join(".gitignore"), "ignored.md\n").expect("ignore");
        fs::create_dir(root.join("builds/ex-999")).expect("other build");
        for path in [
            "ignored.md",
            "builds/ex-a/report-r1.md",
            "builds/ex-999/report-r2.md",
        ] {
            put(root.join(path), "").expect("untracked");
        }
        result(&docket(root, &["check"]), 0);
        let errors = result(&docket(root, &["check", "--all"]), 2).errors;
        assert_eq!(errors.len(), 2);
        for path in ["tracked.html", "builds/ex-a/report-r1.md"] {
            assert!(errors.iter().any(|issue| issue.file == path && issue.reason == "not a document layout path"));
        }
    }
    #[test]
    fn legacy_documents_are_counted_without_hiding_layout_errors() {
        let repo = fixture();
        let root = repo.path();
        put(
            root.join("docket.toml"),
            "prefix='ex'\n[docs]\nlegacy=['old']",
        )
        .expect("rules");
        stage(root, &["old/archive/page.md", "docs/source.md"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "archive",
            ],
        );
        put(root.join("old/archive/page.md"), "edited").expect("edit");
        let modes = [&["check", "--all"][..], &["check"][..]];
        for args in modes {
            let existing = result(&docket(root, args), 0);
            assert_eq!(existing.valid, Some(true));
            assert_eq!(existing.legacy_skipped, Some(1));
            assert_eq!(existing.warnings, Vec::<String>::new());
        }
        stage(root, &["older/outside.md"]);
        let mixed = result(&docket(root, &["check", "--all"]), 2);
        assert_eq!(mixed.legacy_skipped, Some(1));
        assert_eq!(mixed.errors.len(), 1);
        assert!(mixed.errors.iter().any(|e| e.file == "older/outside.md"));
        stage(root, &["old/new.html"]);
        put(root.join("old/untracked.md"), "").expect("untracked");
        git(root, &["mv", "old/archive/page.md", "old/moved.md"]);
        git(root, &["mv", "docs/source.md", "old/incoming.md"]);
        for args in modes {
            let rejected = result(&docket(root, args), 2);
            assert_eq!(rejected.legacy_skipped, None);
            assert_eq!(rejected.errors.len(), 5);
            for file in [
                "old/new.html",
                "old/untracked.md",
                "old/moved.md",
                "old/incoming.md",
            ] {
                assert!(
                    rejected.errors.iter().any(|e| e.file == file
                        && e.reason.contains("new files are refused")
                        && e.command
                            .as_deref()
                            .is_some_and(|cmd| cmd.starts_with("docket doc path "))),
                    "{file} {args:?}"
                );
            }
        }
    }
    #[test]
    fn checks_only_added_documents() {
        let repo = fixture();
        let root = repo.path();
        put(
            root.join("docket.toml"),
            "prefix='ex'\n[docs]\nallow=['.agents/skills/**','src/**/a?.*']\nlegacy=['old']",
        )
        .expect("rules");
        put(root.join("untracked.md"), "").expect("untracked");
        stage(
            root,
            &[
                "docs/file.md",
                "docs/specs/good.design.md",
                "docs/specs/a-2/files/view.html",
                "docs/adr/0001-test.md",
                "docs/machines/box.md",
                "handoffs/coordinator.md",
                "notes/2024-02-29-audit-repo.md",
                "builds/ex-a/evidence/a/index.html",
                "builds/ex-a/report-r2.md",
                "nested/README.md",
                "nested/CHANGELOG.md",
                "AGENTS.md",
                "CLAUDE.md",
                ".agents/skills/sub/name.md",
                "src/ab.md",
                "src/sub/ac.html",
                "file.rs",
                "md",
                "html",
            ],
        );
        let clean = result(&docket(root, &["check"]), 0);
        assert_eq!(clean.valid, Some(true));
        assert!(clean.errors.is_empty());
        let bad = [
            "ex-a.2-report.md",
            "old/new.html",
            "docs/adr/001-test.md",
            "docs/specs/Bad.md",
            "notes/2023-02-29-audit-repo.md",
            "builds/ex-a/message.md",
            "builds/ex-a/report-r1.md",
            "src/abc.md",
            "space name.HTML",
        ];
        stage(root, &bad);
        let value = result(&docket(root, &["check"]), 2);
        let errors = value.errors;
        assert_eq!(errors.len(), bad.len());
        for path in bad {
            assert!(errors.iter().any(|e| {
                e.file == path
                    && e.command
                        .as_deref()
                        .is_some_and(|cmd| cmd.starts_with("docket doc path "))
            }));
        }
        assert!(
            errors
                .iter()
                .any(|e| e.command.as_deref() == Some("docket doc path report ex-a.2 --next"))
        );
    }
    fn allow_config(root: &Path, pattern: &str) {
        put(
            root.join("docket.toml"),
            format!("prefix='ex'\n[docs]\nallow=['{pattern}']"),
        )
        .expect("config");
    }
    #[test]
    fn listed_fixture_paths_pass_and_the_same_file_elsewhere_fails() {
        let dir = fixture();
        let root = dir.path();
        allow_config(root, "evals/**/fixtures/**");
        stage(
            root,
            &[
                "evals/code-review/fixtures/SPEC.md",
                "evals/code-review/fixtures/deep/REQUEST.md",
                "evals/other/SPEC.md",
            ],
        );
        let errors = result(&docket(root, &["check"]), 2).errors;
        let files: Vec<&str> = errors.iter().map(|e| e.file.as_str()).collect();
        assert_eq!(files, ["evals/other/SPEC.md"]);
    }
    #[test]
    fn no_allow_setting_rejects_fixture_documents() {
        let dir = fixture();
        let root = dir.path();
        stage(root, &["evals/code-review/fixtures/SPEC.md"]);
        let errors = result(&docket(root, &["check"]), 2).errors;
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].file, "evals/code-review/fixtures/SPEC.md");
    }
    #[test]
    fn allow_refuses_whole_repo_patterns_and_names_them() {
        let dir = fixture();
        let root = dir.path();
        for pattern in [
            "**",
            "*",
            "**/*",
            "*/**",
            "**/*.md",
            "*.md",
            "**/fixtures/**",
            "",
        ] {
            allow_config(root, pattern);
            let errors = result(&docket(root, &["check"]), 2).errors;
            assert_eq!(errors.len(), 1, "{pattern:?}");
            assert_eq!(errors[0].file, "docs.allow", "{pattern:?}");
            assert!(
                errors[0].reason.contains(&format!("{pattern:?}")),
                "{pattern:?}: {}",
                errors[0].reason
            );
        }
    }
    #[test]
    fn allow_refuses_patterns_covering_document_directories() {
        let dir = fixture();
        let root = dir.path();
        for pattern in [
            "docs/**",
            "builds/**",
            "tickets/*",
            "notes/**/*.md",
            "README.md",
        ] {
            allow_config(root, pattern);
            let errors = result(&docket(root, &["check"]), 2).errors;
            assert_eq!(errors.len(), 1, "{pattern:?}");
            assert_eq!(errors[0].file, "docs.allow", "{pattern:?}");
            assert!(
                errors[0].reason.contains(&format!("{pattern:?}")),
                "{pattern:?}: {}",
                errors[0].reason
            );
        }
    }
    #[test]
    fn docket_registry_wins_and_foreman_registry_is_a_noticed_fallback() {
        let repo = fixture();
        let root = repo.path();
        fs::remove_file(root.join("docket.toml")).expect("remove local");
        let (config, legacy) = (root.join("config"), root.join("legacy"));
        fs::create_dir(&config).expect("config");
        fs::create_dir(&legacy).expect("legacy");
        let registry = |prefix: &str| {
            format!(
                "[[repos]]\nkey='fixture'\npath='{}'\nprefix='{prefix}'\n",
                root.display()
            )
        };
        // Exit code for `doc path` with this prefix, and stderr.
        let resolve = |prefix: &str| {
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .envs(super::support::sandbox(root))
                .current_dir(root)
                .env("DOCKET_CONFIG_DIR", &config)
                .env("FOREMAN_CONFIG_DIR", &legacy)
                .args(["doc", "path", "review", &format!("{prefix}-a"), "--json"])
                .output()
                .expect("docket");
            let stderr = String::from_utf8(out.stderr).expect("stderr");
            (out.status.code(), stderr)
        };
        let notices = |stderr: &str| stderr.lines().filter(|l| l.starts_with("docket: ")).count();

        let old = registry("old");
        put(legacy.join("foreman.toml"), &old).expect("legacy");
        put(legacy.join("foreman.local.toml"), "").expect("legacy local");
        let (code, stderr) = resolve("old");
        assert_eq!(code, Some(0), "{stderr}");
        assert_eq!(notices(&stderr), 1, "{stderr}");
        for (from, to) in [
            ("foreman.toml", "projects.toml"),
            ("foreman.local.toml", "projects.local.toml"),
        ] {
            let copy = format!(
                "{} to {}",
                legacy.join(from).display(),
                config.join(to).display()
            );
            assert!(stderr.contains(&copy), "{stderr}");
        }

        put(config.join("projects.toml"), &old).expect("copied");
        put(config.join("projects.local.toml"), "").expect("copied local");
        let (code, stderr) = resolve("old");
        assert_eq!((code, notices(&stderr)), (Some(0), 0), "{stderr}");

        put(config.join("projects.toml"), registry("new")).expect("changed");
        let (code, stderr) = resolve("new");
        assert_eq!((code, notices(&stderr)), (Some(0), 1), "{stderr}");
        assert!(stderr.contains("ignoring foreman's"), "{stderr}");
        assert_eq!(resolve("old").0, Some(2));
        assert_eq!(
            fs::read_to_string(legacy.join("foreman.toml")).expect("legacy"),
            old
        );

        // A broken or missing foreman registry cannot break docket's.
        put(legacy.join("foreman.toml"), "not = [toml").expect("broken");
        assert_eq!(resolve("new").0, Some(0));
        fs::remove_dir_all(&legacy).expect("uninstall foreman");
        let (code, stderr) = resolve("new");
        assert_eq!((code, notices(&stderr)), (Some(0), 0), "{stderr}");

        // A file where docket's config folder belongs reads as no registry there.
        fs::remove_dir_all(&config).expect("config");
        put(&config, "").expect("file");
        fs::create_dir(&legacy).expect("legacy");
        put(legacy.join("foreman.toml"), &old).expect("legacy");
        let (code, stderr) = resolve("old");
        assert_eq!((code, notices(&stderr)), (Some(0), 1), "{stderr}");
    }
    #[test]
    fn foreman_fallback_is_read_only_and_local_config_wins() {
        let repo = fixture();
        let root = repo.path();
        fs::remove_file(root.join("docket.toml")).expect("remove local");
        let registry = format!(
            "[[repos]]\nkey='fixture'\npath='{}'\nprefix='old'\ndocs={{allow=['custom/**']}}",
            root.display()
        );
        put(root.join("foreman.toml"), &registry).expect("registry");
        stage(root, &["custom/test.md"]);
        result(&docket(root, &["check"]), 0);
        result(
            &docket(root, &["doc", "path", "review", "old-a", "--json"]),
            0,
        );
        put(root.join("docket.toml"), "prefix='new'").expect("cutover");
        result(&docket(root, &["check"]), 2);
        assert_eq!(
            docket(root, &["doc", "path", "review", "old-a"])
                .status
                .code(),
            Some(2)
        );
        assert_eq!(
            fs::read_to_string(root.join("foreman.toml")).expect("registry"),
            registry
        );
    }
    #[test]
    fn configured_prefix_overrides_inferred_prefix() {
        let dir = fixture();
        let root = dir.path();
        put(
            root.join("tickets/test-1.md"),
            include_str!("../../docket-core/tests/fixtures/canonical.ticket"),
        )
        .expect("ticket");
        let repo = docket_core::Repository::load(root).expect("load");
        assert_eq!(repo.prefix(), Some("ex"));
    }
    #[cfg(unix)]
    #[test]
    fn repository_hook_rejects_a_broken_ticket_header() {
        let repo = fixture();
        let root = repo.path();
        let hooks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.foreman/hooks");
        git(
            root,
            &["config", "core.hooksPath", hooks.to_str().expect("hooks")],
        );
        let bin = Path::new(env!("CARGO_BIN_EXE_docket"))
            .parent()
            .expect("bin");
        assert!(
            !bin.join("hc")
                .try_exists()
                .expect("no real client beside docket")
        );
        let path = std::env::join_paths([bin, Path::new("/usr/bin")]).expect("PATH");
        let commit = || {
            Command::new("git")
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("PATH", &path)
                .env("FOREMAN_CONFIG_DIR", root)
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.org",
                    "commit",
                    "--no-gpg-sign",
                    "-qm",
                    "ticket",
                ])
                .output()
                .expect("commit")
        };
        let ticket = include_str!("../../docket-core/tests/fixtures/canonical.ticket");
        let file = root.join("tickets/test-1.md");
        put(&file, ticket.replace("status: open", "status: broken")).expect("invalid status");
        git(root, &["add", "tickets"]);
        // Exercise the hook and direct check against the same deprecated setting.
        fs::create_dir_all(root.join("docket")).expect("scratch config directory");
        put(root.join("docket/config.toml"), "coordinator = 't77'\n").expect("scratch config");
        let rejected = commit();
        assert!(!rejected.status.success(), "{rejected:?}");
        let check = docket(root, &["check"]);
        assert_eq!(check.status.code(), Some(2));
        assert_eq!(rejected.stderr, check.stdout);
        assert!(
            result(&check, 2)
                .warnings
                .iter()
                .any(|w| w.contains("role=global-coordinator"))
        );
        put(file, ticket).expect("repair");
        git(root, &["add", "tickets"]);
        let accepted = commit();
        assert!(accepted.status.success(), "{accepted:?}");
    }
    #[test]
    fn check_warns_only_for_old_unpublished_tickets_in_the_main_checkout() {
        use std::time::{Duration, SystemTime};

        let repo = fixture();
        let root = repo.path();
        let ticket = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        let write = |dir: &Path, id: &str, body: &str| {
            let path = dir.join(format!("tickets/{id}.md"));
            put(
                &path,
                ticket
                    .replace("test-1", id)
                    .replace("status: open", "status: deferred")
                    + "## Details\n"
                    + body,
            )
            .expect("ticket");
            path
        };
        for id in ["test-1", "test-2", "test-3"] {
            write(root, id, "");
        }
        let old = SystemTime::now()
            .checked_sub(Duration::from_hours(25))
            .expect("yesterday");
        let backdate = |path: std::path::PathBuf| {
            fs::File::open(path)
                .expect("ticket")
                .set_modified(old)
                .expect("mtime");
        };
        backdate(root.join("tickets/test-3.md"));
        let report = result(&docket(root, &["check", "--json"]), 0);
        assert_eq!(
            report.warnings,
            [
                "ticket test-3 has been uncommitted for 25 hours; publish it in a records pull request"
            ]
        );
        let commit = |message: &str| {
            git(
                root,
                &[
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.org",
                    "commit",
                    "-qm",
                    message,
                ],
            );
        };
        git(root, &["add", "tickets", "docket.toml"]);
        commit("base");
        // A mode-only commit has no patch body but the ticket is still clean.
        git(root, &["add", "--chmod=+x", "tickets/test-3.md"]);
        commit("mode only");
        git(root, &["checkout-index", "-f", "tickets/test-3.md"]);
        backdate(root.join("tickets/test-3.md"));
        git(root, &["worktree", "add", "--detach", "linked"]);
        let linked = root.join("linked");
        write(root, "test-2", "Fresh edit");
        backdate(write(root, "test-1", "Old edit"));
        backdate(write(root, "test-4", "Untracked"));
        backdate(write(&linked, "test-2", "Linked edit"));
        for dir in [root, linked.as_path()] {
            if dir == linked {
                git(root, &["add", "tickets/test-1.md"]);
            }
            let report = result(&docket(dir, &["check", "--json"]), 0);
            assert_eq!(report.valid, Some(true));
            assert_eq!(
                report.warnings,
                [
                    "ticket test-1 has been uncommitted for 25 hours; publish it in a records pull request",
                    "ticket test-4 has been uncommitted for 25 hours; publish it in a records pull request",
                ]
            );
        }
    }
    #[test]
    fn validates_tickets_and_warns_only_before_hook_cutover() {
        let repo = fixture();
        let root = repo.path();
        let file = root.join("tickets/test-1.md");
        let ticket = include_str!("../../docket-core/tests/fixtures/complete.ticket")
            .replace("status: open", "status: deferred");
        put(
            &file,
            ticket.replace("blocked_by: []", "blocked_by: [test-9]"),
        )
        .expect("broken");
        assert!(
            result(&docket(root, &["check"]), 2)
                .errors
                .iter()
                .any(|e| e.reason.contains("missing blocker"))
        );
        put(
            &file,
            ticket.replace("status: deferred", "status: deferred\nstage: review"),
        )
        .expect("stage");
        stage(root, &["questions/ex-q1.md"]);
        git(root, &["config", "core.hooksPath", "hooks"]);
        fs::create_dir(root.join("hooks")).expect("hooks");
        let hook = root.join("hooks/pre-commit");
        put(&hook, "#!/bin/sh\nforeman check || exit $?\n").expect("hook");
        let warnings = result(&docket(root, &["check"]), 0).warnings.join(" ");
        assert!(
            warnings.contains("stage")
                && !warnings.contains("questions/")
                && warnings.contains("foreman")
        );
        put(&hook, "#!/bin/sh\n# foreman check\ndocket check\n").expect("cutover");
        assert_eq!(
            result(&docket(root, &["check"]), 0).warnings,
            Vec::<String>::new()
        );
    }
    #[test]
    fn check_distinguishes_notes_builds_and_single_directory_globs() {
        let dir = fixture();
        let root = dir.path();
        put(
            root.join("docket.toml"),
            "prefix='ex'\n[docs]\nallow=['custom/*.md']",
        )
        .expect("config");
        stage(
            root,
            &[
                "custom/a.md",
                "custom/nested/b.md",
                "docs/a.html",
                "docs/.md",
                ".md",
                "scratch.txt",
                "message-2026-team-sync.md",
                "report.md",
                "builds/bad/message.md",
                "builds/ex-a/message-r0.md",
            ],
        );
        let issues = result(&docket(root, &["check"]), 2).errors;
        let suggestions: std::collections::BTreeMap<_, _> = issues
            .iter()
            .map(|i| (i.file.as_str(), i.command.as_deref()))
            .collect();
        assert_eq!(suggestions.len(), 6, "{suggestions:?}");
        for file in ["custom/nested/b.md", "docs/a.html"] {
            assert!(suggestions.contains_key(file));
        }
        for (file, command) in [
            (
                "message-2026-team-sync.md",
                "docket doc path note message team-sync",
            ),
            ("report.md", "docket doc path report <ticket-id> --next"),
            (
                "builds/bad/message.md",
                "docket doc path message <ticket-id> --next",
            ),
            (
                "builds/ex-a/message-r0.md",
                "docket doc path message ex-a --next",
            ),
        ] {
            assert_eq!(suggestions.get(file), Some(&Some(command)), "{file}");
        }
    }

    #[test]
    fn questions_no_longer_trigger_foreman_warnings() {
        let dir = fixture();
        let root = dir.path();
        fs::create_dir(root.join("questions")).expect("questions");
        git(root, &["config", "core.hooksPath", "hooks"]);
        let hook = root.join("lefthook.yml");
        put(&hook, "run: foreman ready").expect("hook");
        assert_eq!(
            result(&docket(root, &["check"]), 0).warnings,
            Vec::<String>::new()
        );
        put(&hook, "run: foreman check").expect("hook");
        let warnings = result(&docket(root, &["check"]), 0).warnings;
        assert_eq!(warnings, Vec::<String>::new());
    }

    #[test]
    fn round_scans_are_opt_in_and_propagate_read_errors() {
        use docket_core::doc::{build_path, note_path};
        let dir = fixture();
        let root = dir.path();
        let build = root.join("builds/ex-a");
        fs::create_dir_all(&build).expect("build");
        put(build.join("report.md"), "").expect("report");
        assert_eq!(
            build_path(root, "report", "ex-a", false).expect("first"),
            build.join("report.md")
        );
        put(root.join("builds/ex-b"), "").expect("not a directory");
        assert!(build_path(root, "report", "ex-b", true).is_err());
        assert!(build_path(root, "plan", "ex-b", true).is_ok());
        for (date, kind, slug) in [
            ("2026-12-01", "brief", "abc"),
            ("2026-12-01", "audit", "Bad"),
            ("2026-02-29", "audit", "abc"),
        ] {
            assert!(note_path(root, date, kind, slug).is_err());
        }
    }

    #[test]
    fn registry_merges_local_paths_by_key_and_resolves_from_outside_git() {
        let dir = checkout_dir();
        let root = dir.path();
        put(
            root.join("projects.toml"),
            "[[repos]]\nkey='app'\nprefix='ex'\npath='/old'",
        )
        .expect("base");
        let docs = root.join("records");
        put(
            root.join("projects.local.toml"),
            format!(
                "[[repos]]\nkey='app'\npath='{}'\ncode_path='{}'",
                docs.display(),
                root.display()
            ),
        )
        .expect("local");
        // TMPDIR can itself be inside a checkout. Only discover the fixture's Git root.
        let resolve = |args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("DOCKET_CONFIG_DIR", root)
                .env(
                    "GIT_CEILING_DIRECTORIES",
                    root.parent().expect("temp parent"),
                )
                .args(["doc", "path"])
                .args(args)
                .arg("--json")
                .output()
                .expect("doc path")
        };
        let build = || resolve(&["report", "ex-a"]);
        let note = || resolve(&["note", "audit", "abc"]);
        assert_eq!(
            result(&build(), 0).path.as_deref(),
            docs.join("builds/ex-a/report.md").to_str()
        );
        let outside = note();
        assert_eq!(outside.status.code(), Some(2));
        assert!(
            String::from_utf8(outside.stderr)
                .expect("stderr")
                .contains("not inside a git checkout")
        );
        git(root, &["init", "-q"]);
        let path = result(&note(), 0).path.expect("note");
        assert!(Path::new(&path).starts_with(docs.join("notes")));
    }

    #[test]
    fn inferred_build_prefix_must_match_and_unreadable_config_is_not_absent() {
        let dir = checkout_dir();
        let root = dir.path();
        git(root, &["init", "-q"]);
        fs::create_dir(root.join("tickets")).expect("tickets");
        put(
            root.join("tickets/test-1.md"),
            include_str!("../../docket-core/tests/fixtures/canonical.ticket"),
        )
        .expect("ticket");
        let path = || docket(root, &["doc", "path", "report", "test-1", "--json"]);
        assert_eq!(
            result(&path(), 0).path.as_deref(),
            root.join("builds/test-1/report.md").to_str()
        );
        fs::create_dir(root.join("docket.toml")).expect("not a file");
        assert_eq!(path().status.code(), Some(2));
    }

    #[test]
    fn piped_doc_path_is_a_bare_path_for_command_substitution() {
        let repo = fixture();
        let root = repo.path();
        let out = docket(root, &["doc", "path", "report", "ex-a", "--next"]);
        assert!(out.status.success(), "{out:?}");
        let expected = root.join("builds/ex-a/report.md");
        assert_eq!(out.stdout, format!("{}\n", expected.display()).as_bytes());
        let json = docket(root, &["--json", "doc", "path", "report", "ex-a", "--next"]);
        assert_eq!(result(&json, 0).path.as_deref(), expected.to_str());
    }
    #[test]
    fn paths_use_main_even_from_a_nested_worktree_directory() {
        let repo = fixture();
        let root = repo.path();
        git(root, &["add", "docket.toml"]);
        git(
            root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "fixture",
            ],
        );
        git(root, &["worktree", "add", "--detach", "linked"]);
        let nested = root.join("linked/sub");
        fs::create_dir(&nested).expect("subdir");
        let build = root.join("builds/ex-a.1");
        fs::create_dir_all(&build).expect("build");
        put(build.join("report-r4.md"), "").expect("round");
        for cwd in [root, nested.as_path()] {
            for (kind, name) in [
                ("brief", "brief.md"),
                ("report", "report-r5.md"),
                ("message", "message-r1.md"),
                ("review", "review.md"),
                ("pr", "pr.md"),
                ("plan", "plan.md"),
                ("loop", "loop.md"),
                ("evidence", "evidence"),
            ] {
                assert_eq!(
                    result(
                        &docket(cwd, &["doc", "path", kind, "ex-a.1", "--next", "--json"]),
                        0
                    )
                    .path
                    .as_deref(),
                    build.join(name).to_str()
                );
            }
            for kind in [
                "research",
                "diagnostic",
                "audit",
                "update",
                "message",
                "check",
                "decision",
                "retro",
            ] {
                let value = result(
                    &docket(cwd, &["doc", "path", "note", kind, "my-slug", "--json"]),
                    0,
                );
                let path = value.path.as_deref().expect("path");
                assert!(
                    Path::new(path).starts_with(root.join("notes"))
                        && path.ends_with(&format!("-{kind}-my-slug.md"))
                );
            }
        }
        assert!(!root.join("notes").exists());
        fs::remove_file(root.join("linked/docket.toml")).expect("simulate pre-cutover worktree");
        result(
            &docket(&nested, &["doc", "path", "brief", "ex-a", "--json"]),
            0,
        );
        fs::create_dir(root.join("linked/tickets")).expect("linked tickets");
        stage(&root.join("linked"), &["stray.md"]);
        result(&docket(&nested, &["check"]), 2);
        result(&docket(root, &["check"]), 0);
        for args in [
            ["doc", "path", "report", "ex-../oops"],
            ["doc", "path", "report", "other-1"],
            ["doc", "path", "unknown", "ex-a"],
        ] {
            assert_eq!(docket(root, &args).status.code(), Some(2));
        }
    }
}
