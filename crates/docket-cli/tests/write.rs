#[cfg(test)]
mod tests {
    use std::{
        fs,
        io::Write,
        process::{Command, Output},
    };
    use tempfile::TempDir;

    const ORIGINAL: &str = include_str!("../../docket-core/tests/fixtures/canonical.ticket");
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
            write!(
                fs::File::create_new(root.join("foreman.toml")).expect("config"),
                "[[repos]]\nkey = 'test'\npath = '{}'\nprefix = 'test'\ntickets = 'files'\n",
                root.display()
            )
            .expect("config");
            Self(dir)
        }
        fn run(&self, bin: &str, args: &[&str]) -> Output {
            Command::new(bin)
                .args(args)
                .current_dir(self.0.path())
                .env("TZ", "UTC")
                .env("FOREMAN_CONFIG_DIR", self.0.path())
                .env_remove("FOREMAN_ACTOR")
                .output()
                .expect("CLI")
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
        assert_eq!(pair.compare(&["reopen", id], id), ORIGINAL);
        assert_eq!(pair.compare(&["reopen", id], id), ORIGINAL);
    }

    #[test]
    fn note_appends_inside_first_notes_section() {
        let pair = Pair::new();
        let id = "test-1";
        let first = pair.compare(&["note", id, "first"], id);
        assert!(first.contains("Hello.\n\n## Notes\n- "));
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
        pair.compare(&["new", "child", "--parent", id], child);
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
            &["new", "--title", "Nested", "--parent", "test-1.2"],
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
        let args = ["new", "Root", "--json"];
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
                "Replacement",
            ],
            "test-1",
        );
        assert!(file.contains("status: deferred\npriority: 0"));
        assert!(file.contains(r#"labels: ["a","z"]"#));
        assert!(file.ends_with("kind: internal\n---\n\nReplacement\n"));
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
    fn stage_is_optional_free_text() {
        let repo = Repo::new();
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
