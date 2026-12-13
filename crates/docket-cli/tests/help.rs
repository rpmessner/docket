#[cfg(test)]
mod tests {
    use std::process::{Command, Output};

    fn run(args: &[&str]) -> Output {
        let dir = tempfile::tempdir().expect("outside a repository");
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(dir.path())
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
    fn every_command_has_both_help_routes() {
        let root = help(&["help"]);
        assert_eq!(root, help(&[]));
        assert_eq!(root, help(&["--help"]));
        assert!(root.lines().all(|line| line.len() <= 80));
        for path in [
            "show",
            "ls",
            "ready",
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
    fn window_commands_need_a_live_window() {
        let tmp = tempfile::tempdir().expect("runtime");
        for args in [
            &["state"][..],
            &["events"],
            &["send", "board"],
            &["shot", "board.png"],
        ] {
            let result = Command::new(env!("CARGO_BIN_EXE_docket"))
                .env("XDG_RUNTIME_DIR", tmp.path())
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
        for args in [&["help"][..], &["ui", "--help"]] {
            let mut child = Command::new(env!("CARGO_BIN_EXE_docket"))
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
