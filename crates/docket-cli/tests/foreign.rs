mod board_fixture;
mod support;
#[cfg(test)]
mod tests {
    use docket_core::column::{Actor, Event, Run};
    use serde::Deserialize;
    use std::{collections::BTreeMap, fs, io::Write as _, path::Path, process::Command};

    #[derive(Deserialize)]
    struct Stalled {
        tickets: Vec<StalledRow>,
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
        reason: Option<String>,
    }

    #[derive(Deserialize)]
    struct Check {
        foreign_blockers: BTreeMap<String, ForeignBlocker>,
    }

    #[derive(Deserialize)]
    struct Ready {
        id: String,
    }

    #[derive(Deserialize)]
    struct ForeignBlocker {
        error: String,
    }

    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("create")
            .write_all(text.as_bytes())
            .expect("write");
    }
    fn assert_waiting(report: &Stalled) {
        let row = &report.tickets[0];
        assert_eq!(row.id, "aa-1");
        let account = &row.accounted;
        assert_eq!(account.kind, "blocked_by", "{account:?}");
        assert_eq!(account.ticket.as_deref(), Some("bb-1"));
        assert_eq!(account.reason.as_deref(), Some("Waiting on beta"));
    }

    fn seed_checkout(dir: &Path, prefix: &str) {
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

    #[test]
    fn foreign_blocker_lifecycle() {
        let tmp = tempfile::tempdir().expect("tmp");
        let root = tmp.path();
        let a = root.join("alpha");
        let b = root.join("beta");
        seed_checkout(&a, "aa");
        seed_checkout(&b, "bb");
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
        super::board_fixture::move_card(&a, "aa-1", Actor::Owner, Event::Schedule, Run::Idle);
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
        run(
            &a,
            &[
                "column",
                "wait",
                "aa-1",
                "--reason",
                "Waiting on beta",
                "--waits-on",
                "bb-1",
            ],
            true,
        );
        let assert_not_ready = || assert_eq!(run(&a, &["ready"], true).trim(), "[]");
        assert_not_ready();
        assert_waiting(&stalled());
        assert!(run(&a, &["column", "clear", "aa-1"], false).contains("dependency is still open"));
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
        assert_waiting(&stalled());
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
        run(&a, &["column", "clear", "aa-1"], true);
        let [ready]: [Ready; 1] = serde_json::from_str(&run(&a, &["ready"], true)).unwrap();
        assert_eq!(ready.id, "aa-1");
        assert!(run(&a, &["dep", "rm", "aa-1", "bb-1"], true).contains("beta"));
    }
}
