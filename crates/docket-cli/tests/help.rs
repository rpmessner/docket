mod support;
#[cfg(test)]
mod tests {
    use std::process::{Command, Output};

    fn run(args: &[&str]) -> Output {
        let dir = tempfile::tempdir().expect("outside a repository");
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(dir.path())
            .envs(super::support::sandbox(dir.path()))
            .args(args)
            .output()
            .expect("docket")
    }
    fn help(args: &[&str]) -> String {
        let out = run(args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
        assert_eq!(out.stderr, b"");
        String::from_utf8(out.stdout).expect("help text")
    }
    #[test]
    fn column_wait_help_explains_its_public_reason_and_target() {
        let page = help(&["column", "wait", "--help"]);
        assert!(page.contains("Block"));
        assert!(page.contains("Public reason"));
        assert!(page.contains("Optional question, step, or dependency ID"));
    }

    #[test]
    fn root_fits_one_screen() {
        let root = help(&["--help"]);
        assert_eq!(root, include_str!("fixtures/help.txt"));
        assert!(root.lines().count() <= 30);
    }

    #[test]
    fn migration_is_a_help_topic_not_a_command() {
        assert_eq!(
            help(&["help", "migration"]),
            include_str!("fixtures/migration.txt")
        );
        for args in [&["migration"][..], &["help", "migration", "extra"]] {
            assert_eq!(run(args).status.code(), Some(2));
        }
        for verb in ["check", "ready", "column"] {
            let page = help(&[verb, "--help"]);
            for hidden in ["--migrate", "--clean-go", "--unmarked", "park-unmarked"] {
                assert!(!page.contains(hidden), "{page}");
            }
        }
        let repair = help(&["check", "--help"]);
        assert!(repair.contains("--clean-closed ID"), "{repair}");
        assert!(repair.contains("closed in the main checkout"), "{repair}");
        assert!(!help(&["--skill"]).contains("--clean-closed"));
        for verb in [
            "go",
            "triage",
            "hold",
            "park-unmarked",
            "first",
            "pause",
            "resume",
            "park",
            "unpark",
            "release",
        ] {
            assert_eq!(run(&[verb, "--help"]).status.code(), Some(2), "{verb}");
        }
        assert_eq!(run(&["column", "switch", "--help"]).status.code(), Some(2));
    }

    #[test]
    fn every_command_has_both_help_routes() {
        let root = help(&["help"]);
        let missing = run(&[]);
        assert_eq!(missing.status.code(), Some(2));
        assert!(
            String::from_utf8(missing.stderr)
                .unwrap()
                .contains("docket repo add --owner")
        );
        assert_eq!(root, help(&["--help"]));
        assert!(root.lines().all(|line| line.len() <= 80));
        for path in [
            "pull",
            "pull show",
            "pull sent-back",
            "coordinator",
            "repo",
            "repo request",
            "repo status",
            "repo withdraw",
            "column",
            "column wait",
            "column clear",
            "step",
            "step create",
            "step list",
            "step show",
            "step withdraw",
            "step done",
            "step cannot-do",
            "ui install-launcher",
            "ui relaunch",
            "init",
            "repo add",
            "show",
            "ls",
            "ages",
            "ready",
            "branch",
            "capacity",
            "stalled",
            "build-limit",
            "tree",
            "graph",
            "check",
            "new",
            "update",
            "note",
            "close",
            "reopen",
            "stage",
            "dep",
            "dep add",
            "dep rm",
            "doc",
            "doc path",
            "question",
            "copy-records",
            "question new",
            "question ls",
            "question show",
            "question answer",
            "question evidence",
            "question withdraw",
            "question wait",
            "question reopen",
            "ui",
            "ui state",
            "ui events",
            "ui send",
            "ui shot",
        ] {
            let words: Vec<_> = path.split_whitespace().collect();
            let page = help(&[&["help"][..], &words].concat());
            assert_eq!(page, help(&[&words[..], &["--help"]].concat()));
            assert!(page.contains(&format!("Usage: docket {path}")), "{page}");
            if path == "ui send" {
                assert!(
                    page.contains("document NAME")
                        && page.contains("ui send back")
                        && page.contains("records a real answer")
                        && page.contains("Agents must not answer"),
                    "{page}"
                );
            }
            for heading in ["Examples", "Output", "Exit"] {
                assert!(page.contains(heading), "{page}");
            }
            assert!(
                page.lines()
                    .filter(|line| line.starts_with("  docket "))
                    .count()
                    >= 2,
                "{page}"
            );
        }
    }
    #[test]
    fn first_steps_are_safe_to_follow() {
        let guide = help(&["--skill"]);
        assert!(guide.contains("exactly six keys"));
        assert!(guide.contains("approved_at"));
        assert!(guide.contains("exactly one GitHub URL for `origin`"));
        for page in [help(&["help"]), help(&["new", "--help"]), guide.clone()] {
            assert!(page.contains("docket init --prefix app"));
        }
        for (page, marker) in [
            (guide, "`docket ui events "),
            (help(&["ui", "events", "--help"]), "  docket ui events "),
        ] {
            let (before, example) = page.split_once(marker).expect("events example");
            assert!(before.contains("docket ui state") && before.contains("user's"));
            assert!(example.starts_with("--since"));
        }
    }
    fn private_runtime() -> tempfile::TempDir {
        use std::os::unix::fs::PermissionsExt;
        tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir()
            .expect("private runtime")
    }

    #[test]
    fn summary_prints_actions_once_and_reads_older_log_records() {
        use std::os::unix::fs::DirBuilderExt;
        assert!(help(&["ui", "events", "--help"]).contains("--summary"));
        assert!(help(&["--skill"]).contains("--summary"));
        let dir = private_runtime();
        let root = dir.path().join("docket");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&root)
            .expect("docket");
        let listener = std::os::unix::net::UnixListener::bind(root.join("42.sock")).expect("bind");
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            let socket = socket.into();
            let (request, _reader) =
                docket_wire::read::<docket_wire::Request>(&socket).expect("request");
            assert!(matches!(
                request,
                docket_wire::Request::Events { since: 100, .. }
            ));
            let lines=br#"{"time":100,"pid":42,"source":"click","repo":"demo","kind":"navigation","state":"Dashboard","event":"Pick","next":"Reading","target":"test-1"}
{"time":100,"pid":42,"source":"window","repo":"demo","kind":"click","hit":"Pick"}
{"time":101,"pid":42,"source":"window","repo":"demo","kind":"drag_end","pan":[200,300]}
{"time":102,"pid":42,"source":"window","repo":"demo","kind":"zoom","percent":130,"pan":[200,300]}
{"time":103,"pid":42,"source":"window","repo":"demo","kind":"click","hit":null}
{"time":104,"pid":42,"source":"window","repo":"demo","kind":"navigation","state":"Reading","event":"Go","next":"Reading","target":"test-1.1"}
{"time":105,"pid":42,"source":"window","repo":"demo","kind":"click","hit":"go-all"}
{"time":106,"pid":42,"source":"window","repo":"demo","epic":"test-1","kind":"batch_go","scope":"all","count":2,"ids":["test-1.2","test-2.1"]}
{"time":107,"pid":42,"source":"window","repo":"demo","kind":"batch_undo","count":2,"ids":["test-1.2","test-2.1"]}
{"time":108,"pid":42,"source":"window","repo":"demo","epic":"test-1","kind":"batch_go","scope":"epic","count":0,"ids":[],"reason":"Repository unavailable"}
"#;
            docket_wire::write(
                &socket,
                &docket_wire::Reply::Events(docket_wire::Cursor {
                    inode: 1,
                    offset: 0,
                }),
                lines,
            )
            .expect("reply");
        });
        let result = Command::new(env!("CARGO_BIN_EXE_docket"))
            .envs(super::support::sandbox(dir.path()))
            .env("DOCKET_WINDOW_PID", "42")
            .args(["ui", "events", "--summary", "--since", "100"])
            .output()
            .expect("summary");
        assert!(result.status.success(), "{result:?}");
        server.join().expect("server");
        let text = String::from_utf8(result.stdout).expect("plain");
        let actions = [
            "open test-1",
            "pan",
            "zoom 130%",
            "empty space",
            "Go test-1.1",
            "Go (all epics): marked 2",
            "Undo Go: cleared 2",
            "Go (test-1): marked 0; Repository unavailable",
        ];
        assert_eq!(text.lines().count(), actions.len(), "{text}");
        for (line, expected) in text.lines().zip(actions) {
            assert!(line.contains(expected), "{text}");
        }
    }
    #[test]
    fn window_commands_need_a_live_window() {
        let tmp = private_runtime();
        for args in [
            &["state"][..],
            &["events"],
            &["send", "board"],
            &["send", "document", "brief.md"],
            &["send", "back"],
            &["send", "question", "test-q-1"],
            &["send", "evidence", "test-q-1", "1"],
            &["send", "answer", "test-q-1", "pick", "A", "B"],
            &["shot", "board.png"],
        ] {
            let result = Command::new(env!("CARGO_BIN_EXE_docket"))
                .envs(super::support::sandbox(tmp.path()))
                .arg("ui")
                .args(args)
                .output()
                .expect("run");
            assert!(!result.status.success());
            assert!(
                std::str::from_utf8(&result.stderr)
                    .expect("stderr")
                    .contains("no running docket window"),
                "{result:?}"
            );
        }
    }
    #[test]
    fn help_is_quiet_when_the_reader_stops_after_one_line() {
        use std::io::BufRead;
        use std::process::Stdio;
        let config = tempfile::tempdir().expect("scratch config");
        for args in [&["help"][..], &["ui", "--help"]] {
            let mut child = Command::new(env!("CARGO_BIN_EXE_docket"))
                .envs(super::support::sandbox(config.path()))
                .args(args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("docket");
            let mut line = String::new();
            std::io::BufReader::new(child.stdout.take().expect("reader"))
                .read_line(&mut line)
                .expect("line");
            assert!(line.ends_with('\n'));
            let out = child.wait_with_output().expect("wait");
            assert_eq!(out.status.code(), Some(0), "{out:?}");
            assert_eq!(out.stderr, b"");
        }
    }

    #[test]
    fn closed_stdout_is_success_for_text_but_not_invalid_arguments() {
        let config = tempfile::tempdir().expect("scratch config");
        // A short page can fit in the pipe before the first reader closes.
        // Close before spawn as well to guarantee a failed write.
        for (args, code) in [
            (&["help"][..], 0),
            (&["ui", "--help"], 0),
            (&["--skill"], 0),
            (&["--version"], 0),
            (&["show"], 2),
        ] {
            let (reader, writer) = std::io::pipe().expect("pipe");
            drop(reader);
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .envs(super::support::sandbox(config.path()))
                .args(args)
                .stdout(writer)
                .output()
                .expect("docket");
            assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
            if code == 0 {
                assert_eq!(out.stderr, b"");
            }
        }
    }

    #[test]
    fn cli_only_build_excludes_window_and_gpui() {
        let tree = Command::new(env!("CARGO"))
            .args([
                "tree",
                "--locked",
                "-p",
                "docket-cli",
                "--no-default-features",
                "--edges=normal,build",
                "--prefix=none",
            ])
            .output()
            .expect("cargo tree");
        assert!(tree.status.success(), "{tree:?}");
        let deps = String::from_utf8(tree.stdout).expect("dependency list");
        for line in deps.lines() {
            assert!(
                !line.starts_with("docket-window ") && !line.starts_with("gpui"),
                "unexpected CLI dependency: {line}"
            );
        }
    }

    #[test]
    fn window_dispatch_rejects_explicit_json() {
        let out = run(&["ui", "--json"]);
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(out.stdout, b"");
        let err = String::from_utf8(out.stderr).expect("stderr");
        assert!(err.contains("ui does not support --json"), "{err}");
    }

    #[test]
    fn errors_point_to_the_relevant_page() {
        for (args, hint) in [
            (&["raedy"][..], "ready"),
            (&["question", "answr"], "answer"),
            (&["ls", "--type"], "docket ls --help"),
            (&["new", "--wat"], "docket new --help"),
            (
                &["question", "wait", "q", "--timeout"],
                "docket question wait --help",
            ),
        ] {
            let out = run(args);
            assert_eq!(out.status.code(), Some(2));
            assert_eq!(out.stdout, b"");
            let err = String::from_utf8(out.stderr).expect("stderr");
            assert!(err.contains(hint) && err.contains("Usage: docket"), "{err}");
        }
    }
}
