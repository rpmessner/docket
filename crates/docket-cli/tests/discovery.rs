mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use super::fixtures::proposal;
    use docket_core::question::{Action, Question, State};
    use serde::Deserialize;
    use std::io::Write;
    #[derive(Deserialize)]
    struct Ticket {
        id: String,
        title: String,
        status: String,
        body: String,
    }
    use std::{fs, process::Command};
    use tempfile::TempDir;

    const BIN: &str = env!("CARGO_BIN_EXE_docket");
    struct Repo(TempDir);
    impl Repo {
        fn new() -> Self {
            let dir = tempfile::tempdir().expect("scratch");
            assert!(
                Command::new("git")
                    .current_dir(dir.path())
                    .args(["init", "-q"])
                    .status()
                    .expect("git")
                    .success()
            );
            fs::create_dir(dir.path().join("tickets")).expect("tickets");
            fs::File::create_new(dir.path().join("docket.toml"))
                .expect("config")
                .write_all(b"prefix = 'app'\n")
                .expect("prefix");
            Self(dir)
        }
        fn cmd(&self, args: &[&str]) -> Command {
            let mut cmd = Command::new(BIN);
            cmd.current_dir(self.0.path())
                .env_remove("HC_TERMINAL_ID")
                .envs(super::support::sandbox(self.0.path()))
                .args(args);
            cmd
        }
        fn ticket(&self, args: &[&str]) -> Ticket {
            self.json(args)
        }
        fn json<T: serde::de::DeserializeOwned>(&self, args: &[&str]) -> T {
            let out = self.cmd(args).output().expect("docket");
            assert!(out.status.success(), "{args:?}: {out:?}");
            serde_json::from_slice(&out.stdout).expect("piped JSON")
        }
        #[cfg(target_os = "linux")]
        fn terminal(&self, args: &str) -> String {
            let out = Command::new("script")
                .current_dir(self.0.path())
                .env("DOCKET_BIN", BIN)
                .envs(super::support::sandbox(self.0.path()))
                .env("SHELL", "/bin/sh")
                .args(["-qec", &format!("\"$DOCKET_BIN\" {args}"), "/dev/null"])
                .output()
                .expect("util-linux script");
            assert!(out.status.success(), "{out:?}");
            String::from_utf8(out.stdout)
                .expect("terminal")
                .trim()
                .to_owned()
        }
    }
    #[test]
    fn skill_workflow_in_a_fresh_checkout() {
        let repo = Repo::new();
        let manual = repo.cmd(&["--skill"]).output().expect("skill");
        assert!(manual.status.success());
        assert_eq!(manual.stderr, b"");
        let guide = String::from_utf8(manual.stdout).expect("guide");
        for command in [
            "ready",
            "show",
            "update",
            "note",
            "close",
            "question new",
            "question wait",
        ] {
            assert!(guide.contains(&format!("docket {command}")));
        }
        assert!(guide.contains("Only the owner"));
        let created = repo.ticket(&["new", "Fix search", "--body", proposal()]);
        assert_eq!(created.status, "deferred");
        repo.ticket(&["go", &created.id, "--owner"]);
        let [ticket]: [Ticket; 1] = repo.json(&["ready"]);
        let id = &ticket.id;
        assert_eq!(repo.ticket(&["show", id]).title, "Fix search");
        assert_eq!(
            repo.ticket(&["update", id, "--status", "in_progress"])
                .status,
            "in_progress"
        );
        assert!(
            repo.ticket(&["note", id, "Reproduced"])
                .body
                .contains("Reproduced")
        );
        assert_eq!(
            repo.ticket(&["close", id, "--reason", "Verified"]).status,
            "closed"
        );
        assert!(
            repo.cmd(&["check"])
                .output()
                .expect("check")
                .status
                .success()
        );
        let q: Question = repo.json(&[
            "question",
            "new",
            "--ticket",
            id,
            "--kind",
            "confirm",
            "--title",
            "Release?",
            "--ask",
            "Ship the fix today?",
            "--recommend",
            "yes",
            "--evidence",
            id,
        ]);
        let qid = &q.header.id;
        let wait = repo
            .cmd(&["question", "wait", qid, "--timeout", "10"])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("wait");
        // Simulated human in this isolated fixture only.
        repo.json::<Question>(&["question", "answer", qid, "--owner", "--accept"]);
        let answer = wait.wait_with_output().expect("response");
        assert!(answer.status.success());
        let result: Question = serde_json::from_slice(&answer.stdout).expect("JSON");
        assert_eq!(result.header.status, State::Answered);
        assert_eq!(result.header.answer, Some(Action::Accept));
    }

    #[test]
    fn closed_stdout_does_not_turn_a_saved_edit_into_a_failure() {
        let repo = Repo::new();
        let ticket = repo.ticket(&["new", "First", "--body", proposal()]);
        let id = &ticket.id;
        let root = repo.0.path();
        let path =
            std::env::join_paths([root, std::path::Path::new("/usr/bin")]).expect("fixture path");
        let hc = root.join("hc");
        fs::File::create_new(&hc)
            .unwrap()
            .write_all(
                br#"#!/bin/sh
echo "$*" >> "$XDG_RUNTIME_DIR/calls"
test "$1" = ls || exit 1
echo '{"terminals":[]}'
"#,
            )
            .unwrap();
        assert!(
            Command::new("chmod")
                .arg("700")
                .arg(hc)
                .status()
                .unwrap()
                .success()
        );
        for args in [
            &["note", id, "Saved once"][..],
            &["show", id],
            &["ls"],
            &["ready"],
            &["tree"],
            &["graph"],
            &["check"],
            &["doc", "path", "report", id],
            &["question", "ls"],
        ] {
            let (reader, writer) = std::io::pipe().expect("pipe");
            drop(reader);
            let out = repo
                .cmd(args)
                .env("PATH", &path)
                .stdout(writer)
                .output()
                .expect("docket");
            assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
            assert_eq!(out.stderr, b"");
        }
        assert!(
            fs::read_to_string(root.join("calls"))
                .unwrap()
                .lines()
                .all(|line| line.starts_with("ls "))
        );
        assert_eq!(
            repo.ticket(&["show", id])
                .body
                .matches("Saved once")
                .count(),
            1
        );
    }

    #[test]
    fn existing_option_positions_and_literal_values_survive_help_parsing() {
        let repo = Repo::new();
        let ticket = repo.ticket(&["new", "--body", proposal(), "--", "--help"]);
        assert_eq!(ticket.title, "--help");
        let id = &ticket.id;
        let [found]: [Ticket; 1] = repo.json(&["--type=task", "ls"]);
        assert_eq!(found.id, *id);
        let path = repo
            .cmd(&["doc", "--next", "path", "report", id])
            .output()
            .expect("path");
        assert!(path.status.success(), "{path:?}");
        assert!(path.stdout.ends_with(b"/report.md\n"));
        let q: Question = repo.json(&[
            "question",
            "new",
            "--ticket",
            "--json",
            id,
            "--kind",
            "text",
            "--title",
            "Flag?",
            "--ask",
            "--literal",
            "--evidence",
            id,
            "--recommend",
            "yes",
        ]);
        assert_eq!(q.ask, "--literal");
        let q: Question = repo.json(&[
            "question",
            "answer",
            &q.header.id,
            "--owner",
            "--text",
            "--literal",
        ]);
        assert_eq!(q.header.answer, Some(Action::Write("--literal".into())));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn empty_lists_explain_themselves_only_on_a_terminal() {
        let repo = Repo::new();
        let warning =
            "warning: Herdr unavailable; build liveness unknown, using in_progress status.\r\n";
        for verb in ["ls", "tree", "ready"] {
            assert_eq!(repo.json::<Vec<String>>(&[verb]), Vec::<String>::new());
            let prefix = if verb == "ready" { warning } else { "" };
            assert_eq!(
                repo.terminal(&format!("{verb} --json")),
                format!("{prefix}[]")
            );
        }
        assert_eq!(repo.terminal("tree"), "No root tickets.");
        assert_eq!(repo.terminal("ls"), "No tickets.");
        let active = repo.ticket(&[
            "new",
            "First",
            "--body",
            proposal(),
            "--status",
            "in_progress",
        ]);
        repo.ticket(&["go", &active.id, "--owner"]);
        repo.ticket(&["update", &active.id, "--status", "in_progress"]);
        let blocked = repo.ticket(&[
            "new",
            "Second",
            "--body",
            proposal(),
            "--blocked-by",
            &active.id,
        ]);
        repo.ticket(&["go", &blocked.id, "--owner"]);
        repo.ticket(&["new", "Container", "--body", proposal(), "--type", "epic"]);
        assert_eq!(
            repo.terminal("ready"),
            format!("{warning}Nothing ready: 1 blocked, 1 in progress.")
        );
        assert_eq!(
            repo.terminal("ls --type bug --status closed"),
            "No tickets match status=closed, type=bug."
        );
        let fallback = repo
            .cmd(&["ready"])
            .env("PATH", "/usr/bin")
            .output()
            .expect("ready");
        assert!(fallback.status.success());
        assert_eq!(fallback.stdout, b"[]\n");
        assert_eq!(repo.terminal("ready --json"), format!("{warning}[]"));
    }
}
