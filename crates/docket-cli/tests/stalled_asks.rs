mod executable;
mod support;
#[cfg(test)]
mod tests {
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
        why: Option<String>,
        reason: Option<String>,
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
    fn accounted(root: &Path, dir: &Path) -> Accounted {
        let report: Report = serde_json::from_slice(&run(root, dir, &["stalled"])).expect("json");
        report
            .tickets
            .into_iter()
            .find(|row| row.id == "aa-1")
            .expect("row")
            .accounted
    }

    #[test]
    fn an_open_owner_step_on_a_backlog_root_makes_the_dependent_wait() {
        let tmp = tempfile::tempdir().expect("tmp");
        let root = tmp.path();
        let (a, b) = (root.join("alpha"), root.join("beta"));
        repo(&a, "aa");
        repo(&b, "bb");
        ticket(&a, "aa-1", "task", "open", "null");
        ticket(&b, "bb-1", "task", "deferred", "bb-2");
        ticket(&b, "bb-2", "epic", "open", "null");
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
        run(root, &a, &["go", "aa-1", "--owner"]);
        run(root, &a, &["dep", "add", "aa-1", "bb-1"]);

        // Without an ask the Backlog root is a stall.
        let before = accounted(root, &a);
        assert_eq!(before.kind, "stalled", "{before:?}");
        assert!(
            before.why.as_deref().unwrap().contains("Backlog"),
            "{before:?}"
        );

        // An open step on the root's epic, filed in the root's repo, is a wait.
        let step: Step = serde_json::from_slice(&run(
            root,
            &b,
            &[
                "step",
                "create",
                "Approve the epic",
                "--then",
                "Go",
                "--ticket",
                "bb-2",
            ],
        ))
        .expect("step");
        let id = step.id;
        let waiting = accounted(root, &a);
        assert_eq!(waiting.kind, "blocked_by", "{waiting:?}");
        assert!(
            waiting.reason.as_deref().unwrap().contains(&id),
            "{waiting:?}"
        );

        // A finished ask stops covering it.
        run(root, &b, &["step", "done", &id, "--owner"]);
        let after = accounted(root, &a);
        assert_eq!(after.kind, "stalled", "{after:?}");
    }
}
