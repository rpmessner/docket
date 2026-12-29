mod support;
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{collections::BTreeMap, fs, io::Write as _, path::Path, process::Command};

    #[derive(Deserialize)]
    struct Stalled {
        tickets: Vec<StalledRow>,
        go_outside_queue: Vec<OutsideQueue>,
    }

    #[derive(Deserialize)]
    struct OutsideQueue {
        id: String,
    }

    #[derive(Deserialize)]
    struct StalledRow {
        id: String,
        accounted: Accounted,
    }

    #[derive(Debug, Deserialize)]
    struct Accounted {
        kind: String,
        ticket: Option<String>,
        error: Option<String>,
    }

    #[derive(Deserialize)]
    struct Check {
        foreign_blockers: BTreeMap<String, ForeignBlocker>,
    }

    #[derive(Deserialize)]
    struct ForeignBlocker {
        error: String,
    }

    #[derive(Deserialize)]
    struct ReadyGo {
        id: String,
        pickup: String,
    }

    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("create")
            .write_all(text.as_bytes())
            .expect("write");
    }
    fn assert_waiting(report: &Stalled, error: Option<&str>) {
        let row = &report.tickets[0];
        assert_eq!(row.id, "aa-1");
        let account = &row.accounted;
        assert_eq!(account.kind, "blocked_by", "{account:?}");
        assert_eq!(account.ticket.as_deref(), Some("bb-1"));
        assert_eq!(account.error.as_deref(), error);
        let outside: Vec<_> = report.go_outside_queue.iter().map(|row| &row.id).collect();
        assert_eq!(outside, Vec::<&String>::new());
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
                &include_str!("../../docket-core/tests/fixtures/complete.ticket")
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
                .env("DOCKET_CONFIG_DIR", root)
                .args(args)
                .arg("--json")
                .output()
                .expect("run");
            assert_eq!(out.status.success(), ok, "{args:?}: {out:?}");
            String::from_utf8(out.stdout).expect("json")
        };
        run(&a, &["go", "aa-1", "--owner"], true);
        run(&b, &["go", "bb-1", "--owner"], true);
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
        let stalled =
            || serde_json::from_str::<Stalled>(&run(&a, &["stalled"], true)).expect("stalled");
        let assert_not_ready = || {
            for args in [&["ready"][..], &["ready", "--go"]] {
                assert_eq!(run(&a, args, true).trim(), "[]", "{args:?}");
            }
        };
        assert_not_ready();
        assert_waiting(&stalled(), None);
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
        let check: Check = serde_json::from_str(&run(&a, &["check"], false)).expect("check");
        let error = check.foreign_blockers["bb-1"].error.as_str();
        assert!(error.contains("unreadable"), "{error}");
        assert_not_ready();
        assert_waiting(&stalled(), Some(error));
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
        let go: Vec<ReadyGo> =
            serde_json::from_str(&run(&a, &["ready", "--go"], true)).expect("ready Go");
        assert_eq!(go[0].id, "aa-1");
        assert_eq!(go[0].pickup, "unclaimed");
        assert!(run(&a, &["dep", "rm", "aa-1", "bb-1"], true).contains("beta"));
    }
}
