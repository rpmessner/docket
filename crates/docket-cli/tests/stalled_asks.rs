mod board_fixture;
mod executable;
mod support;
#[cfg(test)]
mod tests {
    use docket_core::column::{Actor, Event, Run};
    use serde::Deserialize;
    use std::{fs, io::Write as _, os::unix::fs::DirBuilderExt as _, path::Path, process::Command};

    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("create")
            .write_all(text.as_bytes())
            .expect("write");
    }
    fn repo(dir: &Path, prefix: &str) {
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
    }
    fn ticket(dir: &Path, id: &str, kind: &str, status: &str, parent: &str) {
        let text = include_str!("../../docket-core/tests/fixtures/complete.ticket")
            .replace("test-1", id)
            .replace("type: task", &format!("type: {kind}"))
            .replace("status: open", &format!("status: {status}"))
            .replace("parent: null", &format!("parent: {parent}"));
        put(&dir.join(format!("tickets/{id}.md")), &text);
    }
    fn docket(root: &Path, dir: &Path, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(dir)
            .envs(super::support::sandbox(root))
            .env("DOCKET_CONFIG_DIR", root.join("docket"))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("HOME", root)
            .env("XDG_DATA_HOME", root)
            .env("HC_TERMINAL_ID", "t42")
            .env_remove("DOCKET_WINDOW_PID")
            .args(args)
            .arg("--json")
            .output()
            .expect("docket")
    }
    #[derive(Deserialize)]
    struct Step {
        id: String,
    }
    #[derive(Debug, Deserialize)]
    struct Accounted {
        kind: String,
        id: Option<String>,
        ticket: Option<String>,
    }
    #[derive(Deserialize)]
    struct Row {
        id: String,
        accounted: Accounted,
    }
    #[derive(Deserialize)]
    struct Report {
        tickets: Vec<Row>,
    }
    fn run(root: &Path, dir: &Path, args: &[&str]) -> Vec<u8> {
        let out = docket(root, dir, args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        out.stdout
    }
    fn accounted(root: &Path, dir: &Path, id: &str) -> Option<Accounted> {
        let report: Report = serde_json::from_slice(&run(root, dir, &["stalled"])).expect("json");
        report
            .tickets
            .into_iter()
            .find(|row| row.id == id)
            .map(|row| row.accounted)
    }

    #[test]
    fn a_root_step_and_a_dependent_board_wait_are_distinct() {
        let tmp = tempfile::tempdir().expect("tmp");
        let root = tmp.path();
        let (a, b) = (root.join("alpha"), root.join("beta"));
        repo(&a, "aa");
        repo(&b, "bb");
        ticket(&a, "aa-1", "task", "open", "null");
        ticket(&b, "bb-1", "task", "open", "null");
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("docket"))
            .expect("config dir");
        put(
            &root.join("docket/config.toml"),
            &format!(
                "repos=['{}','{}']\ncoordinator='t8'",
                a.display(),
                b.display()
            ),
        );
        let hc = root.join("hc");
        super::executable::install(
            &hc,
            r#"#!/bin/sh
case "$1" in
ls) echo '{"terminals":[{"address":"t8","labels":{},"name":"desk","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}]}';;
get) echo '{"address":"t8","labels":{},"name":"desk","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}';;
send) echo '{}';;
esac
"#,
            0o700,
        );
        super::board_fixture::move_card(&a, "aa-1", Actor::Owner, Event::Schedule, Run::Idle);
        run(root, &a, &["dep", "add", "aa-1", "bb-1"]);
        run(
            root,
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
        );
        assert!(accounted(root, &b, "bb-1").is_none());

        // The root's own Step surfaces in its project; the dependant names its blocker.
        let step: Step = serde_json::from_slice(&run(
            root,
            &b,
            &[
                "step",
                "create",
                "Connect the display",
                "--then",
                "Verify the layout",
                "--ticket",
                "bb-1",
            ],
        ))
        .expect("step");
        let id = step.id;
        let asked = accounted(root, &b, "bb-1").unwrap();
        assert_eq!(asked.kind, "asked", "{asked:?}");
        assert_eq!(asked.id.as_deref(), Some(id.as_str()));
        let waiting = accounted(root, &a, "aa-1").unwrap();
        assert_eq!(waiting.kind, "blocked_by", "{waiting:?}");
        assert_eq!(waiting.ticket.as_deref(), Some("bb-1"));

        run(root, &b, &["step", "done", &id, "--owner"]);
        assert!(accounted(root, &b, "bb-1").is_none());
        assert!(
            !docket(root, &a, &["column", "clear", "aa-1"])
                .status
                .success()
        );
        run(root, &b, &["close", "bb-1", "--reason", "Verified"]);
        run(root, &a, &["column", "clear", "aa-1"]);
        assert!(accounted(root, &a, "aa-1").is_none());
    }
}
