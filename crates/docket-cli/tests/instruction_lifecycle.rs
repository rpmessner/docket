mod support;

#[cfg(test)]
mod tests {
    use docket_core::consumer_contract::Contract;
    use serde::{Deserialize, de::DeserializeOwned};
    use std::{
        fs,
        io::Write,
        path::Path,
        process::{Command, Output},
    };
    use tempfile::TempDir;

    const TICKET: &str = "test-1";

    fn run(root: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env_remove("HC_TERMINAL_ID")
            .args(args)
            .output()
            .expect("docket")
    }

    #[derive(Deserialize)]
    struct Made {
        id: String,
    }

    #[derive(Deserialize)]
    struct Row {
        id: String,
        kind: String,
        status: String,
    }

    fn ok<T: DeserializeOwned>(root: &Path, args: &[&str]) -> T {
        let out = run(root, args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn refused(root: &Path, args: &[&str], reason: &str) {
        let out = run(root, args);
        assert!(!out.status.success(), "{args:?}: {out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains(reason), "{stderr}");
    }

    fn scratch() -> TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        assert!(run(root, &["init", "--prefix", "test"]).status.success());
        fs::File::create(root.join("tickets/test-1.md"))
            .unwrap()
            .write_all(include_bytes!(
                "../../docket-core/tests/fixtures/complete.ticket"
            ))
            .unwrap();
        dir
    }

    fn new(root: &Path, text: &str) -> String {
        let made = ok::<Made>(
            root,
            &[
                "instruction",
                "new",
                TICKET,
                "--text",
                text,
                "--actor",
                "coordinator",
                "--json",
            ],
        );
        made.id
    }

    fn outcome(root: &Path, id: &str, status: &str, evidence: &str) -> Output {
        run(
            root,
            &[
                "instruction",
                "outcome",
                TICKET,
                id,
                status,
                "--evidence",
                evidence,
                "--actor",
                "build",
                "--json",
            ],
        )
    }

    fn statuses(root: &Path) -> Vec<(String, String, String)> {
        ok::<Vec<Row>>(root, &["instruction", "status", TICKET, "--json"])
            .into_iter()
            .map(|row| (row.id, row.kind, row.status))
            .collect()
    }

    #[test]
    fn an_ordinary_instruction_runs_to_done_and_leaves_pending() {
        let dir = scratch();
        let root = dir.path();
        let id = new(root, "use the shared helper");
        assert_eq!(id.len(), 12);
        assert_eq!(
            statuses(root),
            [(id.clone(), "ordinary".into(), "recorded".into())]
        );
        let pending = ok::<Vec<Made>>(root, &["instruction", "pending", "--json"]);
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, id);
        for status in ["seen", "acting", "done"] {
            assert!(outcome(root, &id, status, "ok").status.success());
        }
        assert_eq!(statuses(root)[0].2, "done");
        let pending = ok::<Vec<Made>>(root, &["instruction", "pending", "--json"]);
        assert_eq!(pending.len(), 0);
        // The record is the ticket note instruct.py reads.
        let body = fs::read_to_string(root.join("tickets/test-1.md")).unwrap();
        assert!(body.contains(&format!("[instruction {id}] use the shared helper")));
        assert!(body.contains(&format!("[instruction {id} done] ok")));
    }

    #[test]
    fn refusals_name_the_rule_and_exit_nonzero() {
        let dir = scratch();
        let root = dir.path();
        let id = new(root, "do the thing");
        refused(
            root,
            &[
                "instruction",
                "outcome",
                TICKET,
                &id,
                "done",
                "--evidence",
                "x",
            ],
            "illegal transition",
        );
        refused(
            root,
            &[
                "instruction",
                "stop",
                TICKET,
                &id,
                "seen",
                "--evidence",
                "x",
            ],
            "not a stop",
        );
        refused(
            root,
            &[
                "instruction",
                "outcome",
                TICKET,
                &id,
                "seen",
                "--evidence",
                " ",
            ],
            "empty text or evidence",
        );
        refused(
            root,
            &[
                "instruction",
                "outcome",
                TICKET,
                "000000000000",
                "seen",
                "--evidence",
                "x",
            ],
            "000000000000",
        );
    }

    #[test]
    fn a_stop_and_its_resume_run_through_the_cli() {
        let dir = scratch();
        let root = dir.path();
        let stop = ok::<Made>(
            root,
            &[
                "instruction",
                "new",
                TICKET,
                "--stop",
                "--round",
                "1",
                "--terminal",
                "t9",
                "--text",
                "stop now",
                "--json",
            ],
        )
        .id;
        assert_eq!(statuses(root)[0].1, "stop");
        assert!(outcome(root, &stop, "seen", "interrupted").status.success());
        for status in ["acting", "done"] {
            let out = run(
                root,
                &[
                    "instruction",
                    "stop",
                    TICKET,
                    &stop,
                    status,
                    "--evidence",
                    "halted",
                ],
            );
            assert!(out.status.success(), "{out:?}");
        }
        let resume = ok::<Made>(root, &["instruction", "resume", TICKET, "--json"]).id;
        assert_eq!(
            statuses(root).last().unwrap(),
            &(resume.clone(), "resume".into(), "recorded".into())
        );
        for status in ["seen", "acting", "done"] {
            assert!(outcome(root, &resume, status, "ok").status.success());
        }
    }

    #[test]
    fn check_refuses_a_submission_while_a_stop_binds() {
        let dir = scratch();
        let root = dir.path();
        assert!(
            run(root, &["instruction", "check", TICKET])
                .status
                .success()
        );
        // An ordinary instruction never blocks a submission.
        let work = new(root, "one more thing");
        assert!(
            run(root, &["instruction", "check", TICKET])
                .status
                .success()
        );
        let stop = ok::<Made>(
            root,
            &[
                "instruction",
                "new",
                TICKET,
                "--stop",
                "--round",
                "1",
                "--terminal",
                "t9",
                "--text",
                "stop now",
                "--json",
            ],
        )
        .id;
        refused(root, &["instruction", "check", TICKET], &stop);
        for status in ["seen", "acting", "done"] {
            let out = run(
                root,
                &[
                    "instruction",
                    "stop",
                    TICKET,
                    &stop,
                    status,
                    "--evidence",
                    "ok",
                ],
            );
            assert!(out.status.success(), "{out:?}");
        }
        refused(root, &["instruction", "check", TICKET], &stop);
        // Work finished before the stop does not free it; a later one does.
        for status in ["seen", "acting", "done"] {
            assert!(outcome(root, &work, status, "ok").status.success());
        }
        refused(root, &["instruction", "check", TICKET], &stop);
        let resume = ok::<Made>(root, &["instruction", "resume", TICKET, "--json"]).id;
        for status in ["seen", "acting", "done"] {
            assert!(outcome(root, &resume, status, "ok").status.success());
        }
        assert!(
            run(root, &["instruction", "check", TICKET])
                .status
                .success()
        );
    }

    #[test]
    fn notes_written_by_instruct_py_read_back() {
        let dir = scratch();
        let root = dir.path();
        let note = |text: &str| {
            let out = run(root, &["note", TICKET, text, "--actor", "coordinator"]);
            assert!(out.status.success(), "{out:?}");
        };
        note("[instruction aaaaaaaaaaaa] older work");
        note("[instruction aaaaaaaaaaaa seen] read it");
        note("[instruction bbbbbbbbbbbb stop round 2 terminal t3] stop");
        let rows = statuses(root);
        assert_eq!(
            rows,
            [
                ("aaaaaaaaaaaa".into(), "ordinary".into(), "seen".into()),
                ("bbbbbbbbbbbb".into(), "stop".into(), "recorded".into()),
            ]
        );
    }

    #[test]
    fn the_contract_lists_the_instruction_verbs() {
        let dir = scratch();
        let out = ok::<Contract>(dir.path(), &["contract", "--json"]);
        for verb in [
            "instruction new",
            "instruction outcome",
            "instruction stop",
            "instruction resume",
            "instruction status",
            "instruction pending",
            "instruction check",
        ] {
            assert!(out.commands.contains_key(verb), "{verb}");
        }
        let flags = &out.commands["instruction new"];
        for flag in ["--text", "--stop", "--round", "--terminal", "--actor"] {
            assert!(flags.iter().any(|f| f == flag), "{flag}");
        }
    }
}
