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
