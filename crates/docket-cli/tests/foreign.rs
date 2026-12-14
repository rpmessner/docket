mod support;
#[cfg(test)]
mod tests {
    use std::{fs, io::Write as _, path::Path, process::Command};
    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("create")
            .write_all(text.as_bytes())
            .expect("write");
    }
    #[test]
    fn foreign_blocker_lifecycle() {
        let tmp = tempfile::tempdir().expect("tmp");
        let root = tmp.path();
        let a = root.join("alpha");
        let b = root.join("beta");
        for (dir, prefix) in [(&a, "aa"), (&b, "bb")] {
            assert!(
                Command::new("git")
                    .args(["init", "-q"])
                    .arg(dir)
                    .status()
                    .expect("git")
                    .success()
            );
            fs::create_dir(dir.join("tickets")).expect("tickets");
            put(&dir.join("docket.toml"), &format!("prefix='{prefix}'"));
            put(
                &dir.join(format!("tickets/{prefix}-1.md")),
                &include_str!("../../docket-core/tests/fixtures/canonical.ticket")
                    .replace("test-1", &format!("{prefix}-1")),
            );
        }
        fs::create_dir(root.join("docket")).expect("config");
        let config = root.join("docket/config.toml");
        let both = format!("repos=['{}','{}']", a.display(), b.display());
        put(&config, &both);
        let run = |dir: &Path, args: &[&str], ok: bool| {
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(dir)
                .envs(super::support::sandbox(root))
                .env("FOREMAN_CONFIG_DIR", root)
                .args(args)
                .arg("--json")
                .output()
                .expect("run");
            assert_eq!(out.status.success(), ok, "{args:?}: {out:?}");
            String::from_utf8(out.stdout).expect("json")
        };
        run(&a, &["go", "aa-1", "--owner"], true);
        let target = b.join("tickets/bb-1.md");
        let original = fs::read_to_string(&target).expect("original");
        for args in [
            &["dep", "add", "aa-1", "bb-1"][..],
            &["show", "aa-1"],
            &["tree"],
            &["check"],
        ] {
            assert!(run(&a, args, true).contains("beta"));
        }
        assert_eq!(run(&a, &["ready"], true).trim(), "[]");
        put(&config, "repos=[]");
        assert!(run(&a, &["check"], false).contains("not configured"));
        assert_eq!(run(&a, &["ready"], true).trim(), "[]");
        put(&config, &both);
        assert_eq!(fs::read_to_string(&target).expect("unchanged"), original);
        run(&b, &["dep", "add", "bb-1", "aa-1"], false);
        put(
            &target,
            &original.replace("blocked_by: []", "blocked_by: [\"aa-1\"]"),
        );
        for dir in [&a, &b] {
            assert!(run(dir, &["check"], false).contains("blocked_by cycle"));
        }
        put(&target, "invalid");
        assert!(run(&a, &["check"], false).contains("unreadable"));
        assert_eq!(run(&a, &["ready"], true).trim(), "[]");
        fs::rename(&target, b.join("saved")).expect("hide");
        assert!(run(&a, &["check"], false).contains("missing blocker"));
        assert_eq!(run(&a, &["ready"], true).trim(), "[]");
        put(&target, &original);
        run(&b, &["close", "bb-1", "--reason", "done"], true);
        let duplicate = root.join("duplicate");
        fs::create_dir_all(duplicate.join("tickets")).expect("duplicate");
        put(&duplicate.join("docket.toml"), "prefix='bb'");
        put(
            &config,
            &format!("repos=['{}','{}']", b.display(), duplicate.display()),
        );
        assert!(run(&a, &["check"], false).contains("ambiguous"));
        assert_eq!(run(&a, &["ready"], true).trim(), "[]");
        put(&config, &both);
        assert!(run(&a, &["ready"], true).contains("beta"));
        assert!(run(&a, &["dep", "rm", "aa-1", "bb-1"], true).contains("beta"));
    }
}
