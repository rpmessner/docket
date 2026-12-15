mod support;

#[cfg(test)]
mod tests {
    use std::{
        collections::BTreeMap,
        fs,
        path::{Path, PathBuf},
        process::{Command, Output},
    };
    use tempfile::TempDir;

    const COMPLETE: &str = include_str!("../../docket-core/tests/fixtures/complete.ticket");
    const SPEC: &str = include_str!("../../../docs/specs/work-approval.md");
    const GAPS: &str = "Missing: ## Touches, ## Leaves alone.";

    fn incomplete() -> String {
        COMPLETE.replace("## Touches\nSearch index.\n## Leaves alone\nSorting.\n", "")
    }

    fn seed(root: &Path, text: &str) {
        use std::io::Write;
        fs::File::create_new(root.join("tickets/test-1.md"))
            .expect("fixture")
            .write_all(text.as_bytes())
            .expect("ticket");
    }

    fn run(root: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HOME", root)
            .args(args)
            .output()
            .expect("docket")
    }

    fn ok(root: &Path, args: &[&str]) -> String {
        let out = run(root, args);
        assert!(out.status.success(), "{args:?} {out:?}");
        String::from_utf8(out.stdout).expect("UTF8")
    }

    fn scratch() -> TempDir {
        let dir = tempfile::tempdir().expect("scratch");
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(dir.path())
                .status()
                .expect("git")
                .success()
        );
        ok(dir.path(), &["init", "--prefix", "test"]);
        dir
    }

    fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut result = BTreeMap::new();
        for entry in fs::read_dir(root).expect("dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                result.extend(snapshot(&path));
            } else {
                result.insert(path.clone(), fs::read(path).expect("bytes"));
            }
        }
        result
    }

    fn refuse(root: &Path, args: &[&str], diagnostic: &str) -> String {
        let before = snapshot(root);
        let out = run(root, args);
        assert!(!out.status.success(), "{args:?} {out:?}");
        assert_eq!(out.stdout, Vec::<u8>::new());
        assert_eq!(snapshot(root), before);
        let mut blocks = SPEC
            .split("```text\n")
            .skip(1)
            .filter_map(|s| s.split_once("```").map(|(text, _)| text));
        let mut expected = blocks
            .next()
            .expect("new")
            .replace("Missing: ## Leaves alone, ## Risk or cost.", diagnostic);
        if let [verb, id, ..] = args
            && *verb != "new"
        {
            let mut retry = blocks.next().expect("existing").replace("ID", id);
            if *verb == "update" {
                retry = format!(
                    "{}\nRetry docket update {id} with the corrected --body and all intended options.\n",
                    retry.lines().next().expect("read")
                );
            }
            expected = expected
                .replace("docket new:", &format!("docket {verb} {id}:"))
                .replace(
                    "Retry the same command with --body containing these headings in order.\n",
                    &retry,
                );
        }
        let stderr = String::from_utf8(out.stderr).expect("UTF8");
        assert_eq!(stderr, expected);
        stderr
    }

    #[test]
    fn title_only_and_multiple_gaps_refuse_before_any_write() {
        let dir = scratch();
        let root = dir.path();
        refuse(
            root,
            &["new", "Title only"],
            "Missing: ## For you, ## Why now, ## Touches, ## Leaves alone, ## How to check, ## Risk or cost, ## Visual change.",
        );
        let body = COMPLETE.split_once("Hello.").expect("body").1;
        let missing = body
            .replace("## Leaves alone", "## Extra")
            .replace("## Risk or cost", "## More");
        refuse(
            root,
            &["new", "Two gaps", "--body", &missing],
            "Missing: ## Leaves alone, ## Risk or cost.",
        );
        refuse(
            root,
            &[
                "new",
                "Three gaps",
                "--body",
                &missing.replace("\nNo\n", "\nYes\n"),
            ],
            "Missing: ## Leaves alone, ## Risk or cost. Add design to --labels. Keep the other labels.",
        );
        let help = ok(root, &["new", "--help"]);
        let proposal = help
            .split_once("--body '")
            .expect("quoted example")
            .1
            .split_once('\'')
            .expect("end")
            .0;
        ok(
            root,
            &["new", "Fix search", "--type", "bug", "--body", proposal],
        );
    }

    #[test]
    fn parking_does_not_require_repair_but_replacing_the_proposal_does() {
        let dir = scratch();
        let root = dir.path();
        seed(root, &incomplete());
        ok(root, &["update", "test-1", "--status", "deferred"]);
        refuse(
            root,
            &[
                "update",
                "test-1",
                "--body",
                "## Notes\n- 2026-12-14 owner: Backlog\n",
            ],
            "Missing: ## For you, ## Why now, ## Touches, ## Leaves alone, ## How to check, ## Risk or cost, ## Visual change.",
        );
    }

    #[test]
    fn hand_written_waiting_rows_warn_and_refuse_until_repaired_with_notes() {
        let dir = scratch();
        let root = dir.path();
        let file = root.join("tickets/test-1.md");
        seed(root, &incomplete());
        let warning = format!("test-1: {GAPS}");
        assert!(ok(root, &["check", "--json"]).contains(&warning));
        refuse(root, &["go", "test-1", "--owner"], GAPS);
        ok(root, &["note", "test-1", "Keep this note"]);
        assert!(ok(root, &["check", "--json"]).contains(&warning));
        for args in [
            &["update", "test-1", "--type", "chore"][..],
            &["go", "test-1", "--owner"],
            &["triage", "test-1", "bring-back", "--owner"],
        ] {
            refuse(root, args, GAPS);
        }
        let text = fs::read_to_string(file).expect("ticket");
        let notes = text.split_once("## Notes").expect("notes").1;
        let body = format!(
            "{}\n## Notes{notes}",
            COMPLETE.split_once("Hello.").expect("body").1
        );
        ok(root, &["update", "test-1", "--body", &body]);
        assert!(!ok(root, &["check", "--json"]).contains(&warning));
        refuse(
            root,
            &["update", "test-1", "--labels", "design"],
            "Visual change conflicts with design. Confirm scope with the coordinator before retrying.",
        );
        refuse(
            root,
            &[
                "update",
                "test-1",
                "--body",
                &body.replace("## Touches", "## Removed"),
            ],
            "Missing: ## Touches.",
        );
        assert!(ok(root, &["go", "test-1", "--owner"]).contains("Keep this note"));
    }

    #[test]
    fn close_and_park_legacy_work_but_refuse_reopen() {
        let dir = scratch();
        let root = dir.path();
        seed(root, &incomplete());
        ok(root, &["triage", "test-1", "park", "--owner"]);
        assert!(!ok(root, &["check", "--json"]).contains(GAPS));
        refuse(root, &["go", "test-1", "--owner"], GAPS);
        ok(root, &["close", "test-1", "--reason", "done"]);
        refuse(root, &["reopen", "test-1"], GAPS);
    }

    #[test]
    fn retry_from_stderr_for_child_of_approved_epic() {
        let dir = scratch();
        let root = dir.path();
        seed(root, &COMPLETE.replace("type: task", "type: epic"));
        ok(root, &["go", "test-1", "--owner"]);
        let mut args = vec![
            "new", "Search", "--type", "chore", "--parent", "test-1", "--body",
        ];
        let text = incomplete();
        args.push(text.split_once("Hello.").expect("body").1);
        let stderr = refuse(root, &args, GAPS);
        let body = stderr
            .split_once("not the headings.\n")
            .expect("instructions")
            .1
            .lines()
            .map(|line| {
                if line.starts_with("## ") {
                    line
                } else if line == "Yes or No" {
                    "No"
                } else {
                    "Search archived notes."
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        args.pop();
        args.push(&body);
        let saved = ok(root, &args);
        assert!(saved.contains("test-1.1") && saved.contains("\"status\":\"open\""));
    }
}
