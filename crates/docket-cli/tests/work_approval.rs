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

    #[derive(serde::Deserialize, Debug, Eq, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Mark {
        by: String,
        at: String,
    }
    #[derive(serde::Deserialize)]
    struct Approved {
        id: String,
        go: Mark,
        pickup: Option<String>,
    }

    #[test]
    fn owner_request_is_a_source_not_a_role() {
        let dir = scratch();
        let root = dir.path();
        let quote = "  restore the menu\nplease  ";
        let body = COMPLETE.split_once("\n---\n").unwrap().1;
        let args = [
            "new",
            "Restore",
            "--body",
            body,
            "--owner-request",
            quote,
            "--json",
        ];
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HC_TERMINAL_ID", "t84")
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let row: Approved = serde_json::from_slice(&out.stdout).unwrap();
        let id = &row.id;
        assert_eq!(row.go.by, "owner_request");
        let [ready]: [Approved; 1] =
            serde_json::from_str(&ok(root, &["ready", "--go", "--json"])).unwrap();
        assert_eq!(ready.go, row.go);
        assert_eq!(ready.pickup.as_deref(), Some("waiting_for_undo"));
        assert_eq!(
            ok(root, &["ready", "--go", "--unclaimed", "--json"]).trim(),
            "[]"
        );
        let history = root.join(".git/docket/go/history").join(id);
        let record: docket_core::owner_request::Request =
            serde_json::from_slice(&fs::read(&history).unwrap()).unwrap();
        assert_eq!(record.quote, quote);
        assert_eq!(record.terminal, "t84");
        assert_eq!(record.at, row.go.at);
        assert!(
            !fs::read_to_string(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .contains("restore the menu")
        );
        fs::remove_file(history).unwrap();
        assert!(!run(root, &["ready", "--go", "--json"]).status.success());
    }

    fn request(root: &Path, args: &[&str], herdr: bool) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_docket"));
        cmd.current_dir(root)
            .envs(super::support::sandbox(root))
            .env_remove("HC_TERMINAL_ID");
        if herdr {
            cmd.env("HC_TERMINAL_ID", "t72");
        }
        cmd.args(args).output().unwrap()
    }

    #[test]
    fn request_refusals_and_other_writers() {
        let dir = scratch();
        let root = dir.path();
        let body = COMPLETE.split_once("\n---\n").unwrap().1;
        let quote = "Fix search";
        for (proposal, text, kind, live) in [
            (body, " \n", "bug", true),
            ("missing", quote, "task", true),
            (body, quote, "epic", true),
            (body, quote, "task", false),
        ] {
            let out = request(
                root,
                &[
                    "new",
                    "Fix",
                    "--type",
                    kind,
                    "--body",
                    proposal,
                    "--owner-request",
                    text,
                ],
                live,
            );
            assert!(!out.status.success(), "{out:?}");
        }
        assert!(
            request(root, &["new", "Ordinary", "--body", body], false)
                .status
                .success()
        );
        seed(root, COMPLETE);
        for args in [
            vec!["update", "test-1", "--owner-request", quote],
            vec!["go", "test-1"],
            vec!["triage", "test-1", "mark-go"],
            vec![
                "new",
                "Fix",
                "--body",
                body,
                "--owner-request",
                quote,
                "--owner-request",
                quote,
            ],
        ] {
            assert!(!request(root, &args, true).status.success(), "{args:?}");
        }
        ok(
            root,
            &[
                "update",
                "test-1",
                "--body",
                &format!("{quote}\n{body}"),
                "--labels",
                "owner_request",
            ],
        );
        assert_eq!(ok(root, &["ready", "--go", "--json"]).trim(), "[]");
        let path = root.join("tickets/test-1.md");
        fs::remove_file(&path).unwrap();
        seed(root, &format!("{COMPLETE}\n--owner-request {quote}\n"));
        assert_eq!(ok(root, &["ready", "--go", "--json"]).trim(), "[]");
        fs::remove_file(path).unwrap();
        seed(
            root,
            &COMPLETE.replace(
                "priority: 2",
                "priority: 2\ngo: {by: owner_request, at: 2026-12-16T15:42:00Z}",
            ),
        );
        assert!(!run(root, &["ready", "--go", "--json"]).status.success());
        assert!(!root.join(".git/docket/go/history").exists());
    }

    #[test]
    fn request_undo_rechecks_and_keeps_history_under_an_epic() {
        use docket_core::{Repository, Role::Owner, Triage};
        let dir = scratch();
        let root = dir.path();
        seed(root, &COMPLETE.replace("type: task", "type: epic"));
        ok(root, &["go", "test-1", "--owner"]);
        let body = COMPLETE.split_once("\n---\n").unwrap().1;
        let out = request(
            root,
            &[
                "new",
                "Fix",
                "--body",
                body,
                "--parent",
                "test-1",
                "--owner-request",
                "Fix search",
            ],
            true,
        );
        assert!(out.status.success(), "{out:?}");
        let id = "test-1.1";
        let history = root.join(".git/docket/go/history").join(id);
        let original = fs::read(&history).unwrap();
        assert!(
            !run(root, &["update", id, "--type", "epic"])
                .status
                .success()
        );
        ok(
            root,
            &[
                "update",
                id,
                "--title",
                "Edited",
                "--labels",
                "edited",
                "--body",
                &body.replace("archived", "past"),
            ],
        );
        let load = || Repository::load(root).unwrap();
        let mut stale = load();
        let idle = std::collections::BTreeSet::new();
        let live = std::collections::BTreeSet::from([id.to_owned()]);
        for reading in [None, Some(&live)] {
            assert!(load().withdraw_approval(id, true, reading, Owner).is_err());
        }
        ok(root, &["update", id, "--status", "in_progress"]);
        assert!(
            stale
                .withdraw_approval(id, true, Some(&idle), Owner)
                .is_err()
        );
        assert!(
            load()
                .withdraw_approval(id, true, Some(&idle), Owner)
                .is_err()
        );
        ok(root, &["update", id, "--status", "open"]);
        let mut stale = load();
        load()
            .withdraw_approval(id, true, Some(&idle), Owner)
            .unwrap();
        assert!(load().get(id).unwrap().is_backlogged());
        assert!(load().go_source(id).is_none());
        assert!(!ok(root, &["ready", "--go", "--json"]).contains(id));
        Repository::triage(root, id, Triage::MarkGo, Owner).unwrap();
        assert!(
            stale
                .withdraw_approval(id, true, Some(&idle), Owner)
                .is_err()
        );
        let row: Approved = serde_json::from_str(&ok(root, &["show", id, "--json"])).unwrap();
        assert_eq!(row.go.by, "owner");
        assert_eq!(fs::read(history).unwrap(), original);
    }

    #[test]
    fn reader_restore_after_a_request_is_a_separate_owner_grant() {
        use docket_core::{Repository, Role::Owner};
        let dir = scratch();
        let root = dir.path();
        let body = COMPLETE.split_once("\n---\n").unwrap().1;
        let out = request(
            root,
            &[
                "new",
                "Fix",
                "--body",
                body,
                "--owner-request",
                "Fix search",
                "--json",
            ],
            true,
        );
        let row: Approved = serde_json::from_slice(&out.stdout).unwrap();
        let idle = std::collections::BTreeSet::new();
        let mut repo = Repository::load(root).unwrap();
        let receipt = repo
            .withdraw_approval(&row.id, true, Some(&idle), Owner)
            .unwrap();
        receipt
            .restore_approval(&mut repo, Some(&idle), Owner)
            .unwrap();
        let restored: Approved =
            serde_json::from_str(&ok(root, &["show", &row.id, "--json"])).unwrap();
        assert_eq!(restored.go.by, "owner");
        assert_ne!(restored.go.at, row.go.at);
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
    fn check_refuses_visual_yes_with_same_line_prose() {
        #[derive(serde::Deserialize)]
        struct Finding {
            file: String,
            reason: String,
        }
        #[derive(serde::Deserialize)]
        struct Report {
            valid: bool,
            errors: [Finding; 1],
        }
        let dir = scratch();
        let root = dir.path();
        seed(
            root,
            &COMPLETE.replace("\nNo\n", "\nYes: the card shows a badge\n"),
        );
        let out = run(root, &["check", "--json"]);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let report: Report = serde_json::from_slice(&out.stdout).unwrap();
        assert!(!report.valid);
        let [error] = report.errors;
        assert_eq!(error.file, "tickets/test-1.md");
        assert_eq!(
            error.reason,
            "Invalid ## Visual change. Write Yes alone on its line."
        );
    }

    #[test]
    fn check_leaves_other_legacy_visual_gaps_advisory() {
        for answer in ["Yesterday", "Nobody", "Yes\nExtra paragraph.", "Yes or No"] {
            let dir = scratch();
            let root = dir.path();
            seed(root, &COMPLETE.replace("\nNo\n", &format!("\n{answer}\n")));
            let report = ok(root, &["check", "--json"]);
            assert!(report.contains("test-1:"), "{answer}: {report}");
            assert!(!report.contains("alone on its line"), "{answer}: {report}");
        }
    }

    #[test]
    fn update_refuses_visual_yes_with_same_line_prose_on_approved_ticket() {
        let dir = scratch();
        let root = dir.path();
        seed(root, COMPLETE);
        ok(root, &["go", "test-1", "--owner"]);
        let body = COMPLETE
            .split_once("\n---\n")
            .unwrap()
            .1
            .replace("\nNo\n", "\nYes: the card shows a badge\n");
        refuse(
            root,
            &["update", "test-1", "--body", &body],
            "Invalid ## Visual change. Write Yes alone on its line.",
        );
    }

    #[test]
    fn new_refuses_visual_no_with_same_line_prose() {
        let dir = scratch();
        let root = dir.path();
        let body = COMPLETE
            .split_once("\n---\n")
            .unwrap()
            .1
            .replace("\nNo\n", "\nNo, because only the index changes\n");
        seed(root, &COMPLETE.replace("type: task", "type: epic"));
        let before = snapshot(root);
        let out = run(
            root,
            &["new", "Fix search", "--parent", "test-1", "--body", &body],
        );
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert_eq!(out.stdout, Vec::<u8>::new());
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.starts_with("docket new: nothing saved. test-1.1: Invalid ## Visual change. Write No alone on its line.\n"),
            "{stderr}"
        );
        assert_eq!(snapshot(root), before);
    }

    #[test]
    fn short_form_repair_and_visual_pickup() {
        #[derive(serde::Deserialize)]
        struct Created {
            id: String,
        }
        #[derive(serde::Deserialize)]
        struct Shown {
            proposal_complete: bool,
            visual: String,
            visual_quote: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Ready {
            pickup: String,
        }
        for (answer, visual, quote, pickup) in [
            ("No", "no", None, "unclaimed"),
            ("Yes", "yes", None, "needs_design"),
            (
                "Specified\n> Move it left.\n> Keep the colour.",
                "specified",
                Some("Move it left.\nKeep the colour."),
                "unclaimed",
            ),
        ] {
            let dir = scratch();
            let root = dir.path();
            let body = format!(
                "## For you\nFix alignment\n## How to check\nOpen it\n## Visual change\n{answer}"
            );
            let mut args = vec!["new", "Align", "--type", "bug", "--body", &body];
            if visual == "yes" {
                args.extend(["--labels", "design"]);
            }
            let created: Created = serde_json::from_str(&ok(root, &args)).unwrap();
            let id = created.id.as_str();
            ok(root, &["check", "--json"]);
            let shown: Shown = serde_json::from_str(&ok(root, &["show", id, "--json"])).unwrap();
            assert!(shown.proposal_complete);
            assert_eq!(shown.visual, visual);
            assert_eq!(shown.visual_quote.as_deref(), quote);
            if visual == "specified" {
                for args in [
                    ["update", id, "--labels", "design"],
                    ["update", id, "--type", "feature"],
                ] {
                    assert!(!run(root, &args).status.success());
                }
            }
            ok(root, &["go", id, "--owner"]);
            let ready = ok(root, &["ready", "--go", "--json"]);
            assert!(!ready.contains("\"visual\":") && !ready.contains("\"visual_quote\":"));
            let [row]: [Ready; 1] = serde_json::from_str(&ready).unwrap();
            assert_eq!(row.pickup, pickup);
        }
    }

    #[test]
    fn approved_visual_edits_guard_only_the_specified_contract() {
        let specified = "## Visual change\nSpecified\n> Move it left.";
        for (answer, edit, value, accepted) in [
            ("Specified\n> Move it left.", "--labels", "design", false),
            (
                "Specified\n> Move it left.",
                "--body",
                "## Visual change\nSpecified",
                false,
            ),
            ("Yes", "--body", specified, false),
            ("No", "--body", "## Visual change\nSpecified\n> ", false),
            ("No", "--body", specified, true),
            ("Specified\n> Move it left.", "--labels", "urgent", true),
        ] {
            let dir = scratch();
            let root = dir.path();
            let mut ticket = COMPLETE.replace(
                "## Visual change\nNo",
                &format!("## Visual change\n{answer}"),
            );
            if answer == "Yes" {
                ticket = ticket.replace("labels: []", "labels: [design]");
            }
            seed(root, &ticket);
            ok(root, &["go", "test-1", "--owner"]);
            let before = snapshot(root);
            let result = run(root, &["update", "test-1", edit, value]);
            assert_eq!(
                result.status.success(),
                accepted,
                "{answer} {edit} {value}: {result:?}"
            );
            if !accepted {
                assert_eq!(snapshot(root), before);
                assert!(
                    String::from_utf8(result.stderr)
                        .unwrap()
                        .contains("Visual change")
                );
            }
        }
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
            &["update", "test-1", "--type", "feature"][..],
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
        args.push("## For you\nSearch");
        let out = run(root, &args);
        assert!(!out.status.success());
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains("Missing: ## How to check, ## Visual change."));
        assert_eq!(
            stderr
                .lines()
                .filter(|line| line.starts_with("## "))
                .collect::<Vec<_>>(),
            ["## For you", "## How to check", "## Visual change"]
        );
        let body = stderr
            .split_once("not the headings.\n")
            .expect("instructions")
            .1
            .lines()
            .map(|line| {
                if line.starts_with("## ") {
                    line
                } else if line == "Yes, No or Specified" {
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
