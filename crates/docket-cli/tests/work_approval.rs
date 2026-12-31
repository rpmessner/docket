mod board_fixture;
mod executable;
mod support;

#[cfg(test)]
mod tests {
    use docket_core::column::{Actor, Column, Event, Run};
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
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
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

    #[derive(serde::Deserialize)]
    struct Filed {
        id: String,
    }

    #[derive(serde::Deserialize)]
    struct ShownRequest {
        provenance: Provenance,
        go: Option<serde::de::IgnoredAny>,
    }

    #[derive(serde::Deserialize)]
    struct Provenance {
        raised_by: String,
        source_kind: String,
        source_ref: String,
        raised_at: jiff::Timestamp,
    }

    #[derive(Debug, serde::Deserialize)]
    struct Capacity {
        free: usize,
        next: Vec<String>,
        granted: Vec<Grant>,
    }

    #[derive(Debug, serde::Deserialize)]
    struct Grant {
        job: String,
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
        super::executable::install(
            &root.join("hc"),
            "#!/bin/sh\necho '{\"terminals\":[]}'\n",
            0o700,
        );
        ok(root, &["build-limit", "1", "--owner"]);
        let before = jiff::Timestamp::now();
        let out = request(root, &args, true);
        let after = jiff::Timestamp::now();
        assert!(out.status.success(), "{out:?}");
        let filed: Filed = serde_json::from_slice(&out.stdout).unwrap();
        let id = filed.id.as_str();
        let shown: ShownRequest = serde_json::from_str(&ok(root, &["show", id, "--json"])).unwrap();
        assert_eq!(shown.provenance.raised_by, "owner");
        assert_eq!(shown.provenance.source_kind, "owner_chat");
        assert_eq!(shown.provenance.source_ref, "t72");
        assert!((before..=after).contains(&shown.provenance.raised_at));
        assert!(shown.go.is_none());
        let board = docket_core::Repository::load(root).unwrap();
        assert_eq!(board.get(id).unwrap().column(), Column::Backlog);
        assert_eq!(ok(root, &["ready", "--json"]).trim(), "[]");
        let capacity: Capacity = serde_json::from_str(&ok(root, &["capacity", "--json"])).unwrap();
        assert_eq!(capacity.free, 1, "{capacity:?}");
        assert!(capacity.next.is_empty(), "{capacity:?}");
        assert!(capacity.granted.is_empty(), "{capacity:?}");
        assert!(
            !fs::read_to_string(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .contains("restore the menu")
        );
        assert!(!root.join(".git/docket/go").exists());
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
            vec![
                "new",
                "Fix",
                "--body",
                body,
                "--owner-request",
                quote,
                "--provenance",
                r#"{"raised_by":"owner","source_kind":"owner_chat","source_ref":"t72","raised_at":"2026-12-16T15:20:00Z"}"#,
            ],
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
        assert_eq!(ok(root, &["ready", "--json"]).trim(), "[]");
        let path = root.join("tickets/test-1.md");
        fs::remove_file(&path).unwrap();
        seed(root, &format!("{COMPLETE}\n--owner-request {quote}\n"));
        assert_eq!(ok(root, &["ready", "--json"]).trim(), "[]");
        assert!(!root.join(".git/docket/go/history").exists());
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
    fn update_refuses_visual_yes_with_same_line_prose_on_ready_card() {
        let dir = scratch();
        let root = dir.path();
        seed(root, COMPLETE);
        schedule(root, "test-1");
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

    fn schedule(root: &Path, id: &str) {
        super::board_fixture::move_card(root, id, Actor::Owner, Event::Schedule, Run::Idle);
    }

    #[test]
    fn short_form_visual_answers_and_design_admission() {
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
        for (answer, visual, quote, job) in [
            ("No", "no", None, "new"),
            ("Yes", "yes", None, "design_round"),
            (
                "Specified\n> Move it left.\n> Keep the colour.",
                "specified",
                Some("Move it left.\nKeep the colour."),
                "new",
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
            schedule(root, id);
            let ready = ok(root, &["ready", "--json"]);
            let [row]: [Created; 1] = serde_json::from_str(&ready).unwrap();
            assert_eq!(row.id, id);
            super::executable::install(
                &root.join("hc"),
                "#!/bin/sh\necho '{\"terminals\":[]}'\n",
                0o700,
            );
            ok(root, &["build-limit", "1", "--owner"]);
            let capacity: Capacity =
                serde_json::from_str(&ok(root, &["capacity", "--json"])).unwrap();
            assert_eq!(capacity.next, [id], "{capacity:?}");
            let [grant] = capacity.granted.as_slice() else {
                panic!("{capacity:?}")
            };
            assert_eq!(grant.job, job);
        }
    }

    #[test]
    fn ready_card_visual_edits_enforce_the_specified_contract() {
        let specified = "## Visual change\nSpecified\n> Move it left.";
        let valid_body = COMPLETE.split_once("\n---\n").unwrap().1;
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
            schedule(root, "test-1");
            let before = snapshot(root);
            let edited = valid_body.replace("## Visual change\nNo", value);
            let value = if edit == "--body" { &edited } else { value };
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
    fn putting_a_card_aside_preserves_the_incomplete_proposal() {
        let dir = scratch();
        let root = dir.path();
        seed(root, &incomplete());
        schedule(root, "test-1");
        let moved = super::board_fixture::move_card(
            root,
            "test-1",
            Actor::Owner,
            Event::PutAside,
            Run::Idle,
        );
        assert_eq!(moved.column(), Column::Backlog);
        assert_eq!(
            fs::read_to_string(root.join("tickets/test-1.md")).unwrap(),
            incomplete()
        );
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
        ok(root, &["note", "test-1", "Keep this note"]);
        assert!(ok(root, &["check", "--json"]).contains(&warning));
        refuse(root, &["update", "test-1", "--type", "feature"], GAPS);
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
        assert!(ok(root, &["show", "test-1"]).contains("Keep this note"));
    }

    #[test]
    fn close_incomplete_work_but_require_a_proposal_to_reopen() {
        let dir = scratch();
        let root = dir.path();
        seed(root, &incomplete());
        ok(root, &["close", "test-1", "--reason", "done"]);
        assert!(!ok(root, &["check", "--json"]).contains(GAPS));
        refuse(root, &["reopen", "test-1"], GAPS);
    }

    #[test]
    fn retry_from_stderr_for_child_of_an_epic() {
        let dir = scratch();
        let root = dir.path();
        seed(root, &COMPLETE.replace("type: task", "type: epic"));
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
