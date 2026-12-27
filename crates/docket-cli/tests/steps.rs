mod executable;
mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use super::fixtures::proposal;
    use serde::Deserialize;
    use std::{
        fs,
        io::Write,
        os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
        process::Command,
    };
    #[derive(Deserialize)]
    struct Item {
        id: String,
        state: String,
        delivered: Option<bool>,
    }
    #[derive(Deserialize)]
    struct Ticket {
        id: String,
    }
    fn setup(root: &std::path::Path) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("docket"))
            .unwrap();
        writeln!(
            fs::File::create_new(root.join("docket/config.toml")).unwrap(),
            "repos = [{root:?}]\ncoordinator = 't8'"
        )
        .unwrap();
        let hc = root.join("hc");
        crate::executable::install(
            &hc,
            r#"#!/bin/sh
case "$1" in
ls) echo '{"terminals":[{"address":"t8","labels":{},"name":"desk","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}]}';;
get) echo '{"address":"t8","labels":{},"name":"desk","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}';;
send) echo "$*" >> messages; test ! -f fail || exit 1; echo '{}';;
esac
"#,
            0o700,
        );
    }
    fn refused(root: &std::path::Path, id: &str, reason: &str, expected: &str) {
        refused_command(
            root,
            &["hold", id, "--waits-on", "owner", "--reason", reason],
            expected,
        );
    }
    fn refused_command(root: &std::path::Path, args: &[&str], expected: &str) {
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HOME", root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("HC_TERMINAL_ID", "t42")
            .env_remove("DOCKET_WINDOW_PID")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        let message = String::from_utf8(out.stderr).unwrap();
        assert!(message.contains(expected), "{message}");
    }
    #[test]
    fn instruction_hold_checks_the_id_and_round_trips_without_a_step() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Display", "--body", proposal()]))
            .unwrap()
            .id;
        run(&["go", &id, "--owner"]);
        for target in [
            "instruction:",
            "instruction:f960114c3a0",
            "instruction:f960114c3a070",
            "instruction:F960114c3a07",
            "instruction:g960114c3a07",
        ] {
            refused_command(
                root,
                &["hold", &id, "--waits-on", target, "--reason", "Stopped"],
                "expected a valid wait target",
            );
        }
        let target = "instruction:f960114c3a07";
        run(&["hold", &id, "--waits-on", target, "--reason", "Stopped"]);
        run(&["check"]);
        let holds: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
            serde_json::from_slice(&run(&["hold", "--list"])).unwrap();
        assert_eq!(holds[&id].waits_on, target);
        assert_eq!(run(&["step", "list"]), b"[]\n");
        run(&["release", &id]);
        assert_eq!(run(&["hold", "--list"]), b"{}\n");
    }

    const PULL: &str = "https://github.com/demo/app/pull/12";

    #[test]
    fn pull_hold_names_the_pull_without_a_step_until_merged_or_closed() {
        let temp = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()
            .unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Display", "--body", proposal()]))
            .unwrap()
            .id;
        run(&["go", &id, "--owner"]);
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["remote", "add", "origin", "https://github.com/demo/app.git"])
                .status()
                .unwrap()
                .success()
        );
        let gh = root.join("gh");
        crate::executable::install(&gh, "#!/bin/sh\necho called >> calls\ncat reply\n", 0o700);
        let reply = |state: &str| {
            writeln!(fs::File::create(root.join("reply")).unwrap(),
                r#"{{"url":"{PULL}","state":"{state}","headRefOid":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","headRefName":"feat/test-1","baseRefName":"main"}}"#).unwrap();
        };
        for state in ["MERGED", "CLOSED"] {
            run(&[
                "hold",
                &id,
                "--waits-on",
                PULL,
                "--reason",
                "Wait for review",
            ]);
            let steps: Vec<Item> = serde_json::from_slice(&run(&["step", "list"])).unwrap();
            assert!(steps.is_empty());
            // A pending response for the same URL predates this hold.
            docket_core::Repository::retire_pull_holds(root, PULL, std::time::UNIX_EPOCH).unwrap();
            let rows: Vec<Row> = serde_json::from_slice(&run(&["ready", "--go"])).unwrap();
            assert_eq!(rows[0].hold.waits_on, PULL);
            assert_eq!(rows[0].pickup, "held");
            if state == "MERGED" {
                assert!(!root.join("calls").exists());
            }
            reply("OPEN");
            run(&["pull", "show", PULL]);
            let holds: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
                serde_json::from_slice(&run(&["hold", "--list"])).unwrap();
            assert_eq!(holds[&id].waits_on, PULL);
            reply(state);
            let runtime = root.join("docket");
            assert_eq!(root.symlink_metadata().unwrap().mode() & 0o7777, 0o700);
            assert_eq!(runtime.symlink_metadata().unwrap().mode() & 0o7777, 0o700);
            let path = runtime.join("123.sock");
            let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
            listener.set_nonblocking(true).unwrap();
            let with_hold = run(&["pull", "show", PULL]);
            let socket = listener.accept().unwrap().0.into();
            let (request, _) = docket_wire::read::<docket_wire::Request>(&socket).unwrap();
            assert!(matches!(request, docket_wire::Request::PullFinished(url) if url == PULL));
            fs::remove_file(path).unwrap();
            assert_eq!(run(&["hold", "--list"]), b"{}\n");
            assert_eq!(with_hold, run(&["pull", "show", PULL]));
            let other = "https://github.com/demo/app/pull/13";
            run(&["hold", &id, "--waits-on", other, "--reason", "Other review"]);
            assert_eq!(with_hold, run(&["pull", "show", PULL]));
            let other_rows: Vec<Row> = serde_json::from_slice(&run(&["ready", "--go"])).unwrap();
            assert_eq!(other_rows[0].hold.waits_on, other);
        }
        let before = run(&["pull", "show", PULL]);
        // A broken hold store cannot change the pull verdict or its exit status.
        fs::File::create_new(root.join(".git/docket/hold/invalid")).unwrap();
        assert_eq!(before, run(&["pull", "show", PULL]));
    }

    #[test]
    fn pull_approval_is_not_an_owner_hold_or_step() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Display", "--body", proposal()]))
            .unwrap()
            .id;
        run(&["go", &id, "--owner"]);
        for reason in [
            "approve pull request 12",
            "waiting for your Approve on pull request 12",
            "Merge PR #12",
        ] {
            refused(root, &id, reason, "--waits-on <pull-request-url>");
        }
        for instruction in [
            "Approve pull request 12",
            "Ship https://github.com/demo/app/pull/12",
        ] {
            refused_command(
                root,
                &["step", "create", instruction, "--then", "Resume"],
                "--waits-on <pull-request-url>",
            );
        }
        run(&[
            "step",
            "create",
            "Approve the display permission",
            "--then",
            "Check display",
        ]);
        let steps: Vec<Item> = serde_json::from_slice(&run(&["step", "list"])).unwrap();
        assert_eq!(steps.len(), 1);
    }

    #[test]
    fn owner_hold_does_not_duplicate_a_step() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Display", "--body", proposal()]))
            .unwrap()
            .id;
        run(&["go", &id, "--owner"]);
        let step = serde_json::from_slice::<Item>(&run(&[
            "step",
            "create",
            "Connect display",
            "--then",
            "Check layout",
            "--ticket",
            &id,
        ]))
        .unwrap();
        refused(root, &id, "Try the display", &step.id);
        linked(root, &id, &step.id, "Connect display", 1);
        run(&["step", "done", &step.id, "--owner"]);
        released(root, &id, &step.id);
    }
    #[derive(Deserialize)]
    struct Row {
        pickup: String,
        hold: docket_core::pickup::Hold,
    }
    fn linked(root: &std::path::Path, id: &str, ask: &str, text: &str, count: usize) {
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&[
            "hold",
            id,
            "--waits-on",
            ask,
            "--reason",
            "Waiting on review",
        ]);
        let steps: Vec<Item> = serde_json::from_slice(&run(&["step", "list"])).unwrap();
        assert_eq!(steps.len(), count);
        let rows: Vec<Row> = serde_json::from_slice(&run(&["ready", "--go"])).unwrap();
        assert_eq!(rows[0].pickup, "waiting_on_you");
        assert_eq!(rows[0].hold.waits_on, ask);
        assert_eq!(rows[0].hold.reason, "Waiting on review");
        assert_eq!(rows[0].hold.ask_text.as_deref(), Some(text));
    }
    fn released(root: &std::path::Path, id: &str, ask: &str) {
        let holds = invoke(root, "t42", &["hold", "--list"], true);
        assert_eq!(String::from_utf8(holds).unwrap().trim(), "{}");
        assert!(!root.join(".git/docket/hold").join(id).exists());
        invoke(
            root,
            "t42",
            &["hold", id, "--waits-on", ask, "--reason", "Review"],
            false,
        );
    }
    #[test]
    fn owner_hold_does_not_duplicate_a_question_or_publish_a_note() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Display", "--body", proposal()]))
            .unwrap()
            .id;
        run(&["go", &id, "--owner"]);
        for note in [
            "Waits for approval",
            " waiting",
            "BLOCKED: review",
            "Pending decision",
        ] {
            refused(root, &id, note, "what to do and what to expect");
        }
        let question = serde_json::from_slice::<docket_core::question::Question>(&run(&[
            "question", "new", "--ticket", &id, "--title", "Ship?", "--kind", "confirm", "--ask",
            "Ready?",
        ]))
        .unwrap()
        .header
        .id;
        refused(root, &id, "Try it", &question);
        linked(root, &id, &question, "Ship?", 0);
        run(&["question", "answer", &question, "--owner", "--accept"]);
        released(root, &id, &question);
    }
    #[test]
    fn a_step_filed_over_an_owner_hold_replaces_it() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Display", "--body", proposal()]))
            .unwrap()
            .id;
        run(&["go", &id, "--owner"]);
        run(&[
            "hold",
            &id,
            "--waits-on",
            "owner",
            "--reason",
            "Try the display",
        ]);
        let list = || String::from_utf8(run(&["hold", "--list"])).unwrap();
        assert!(!list().contains("other_open_ask"));
        // Filing an ask replaces the hold, so no duplicate can arise through the CLI.
        let step = serde_json::from_slice::<Item>(&run(&[
            "step",
            "create",
            "Connect display",
            "--then",
            "Check layout",
            "--ticket",
            &id,
        ]))
        .unwrap();
        assert_eq!(list(), "{}\n");
        run(&["step", "withdraw", &step.id]);
        assert_eq!(list(), "{}\n");
    }
    #[test]
    fn blocked_ticket_and_owner_flag_boundaries() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str], ok: bool| invoke(root, "t42", args, ok);
        run(&["init", "--prefix", "app"], true);
        let task = |title: &str| {
            serde_json::from_slice::<Ticket>(&run(&["new", title, "--body", proposal()], true))
                .unwrap()
                .id
        };
        let id = task("Blocked");
        let other = task("Blocker");
        run(&["dep", "add", &id, &other], true);
        let create = [
            "step",
            "create",
            "Connect display",
            "--then",
            "Check layout",
            "--ticket",
            &id,
        ];
        let s = serde_json::from_slice::<Item>(&run(&create, true)).unwrap();
        run(&["step", "withdraw", &s.id, "--owner"], false);
        run(&["step", "cannot-do", &s.id, "--reason", "Busy"], false);
        assert!(!root.join("messages").exists());
    }
    fn invoke_output(root: &std::path::Path, who: &str, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("HOME", root)
            .env("XDG_DATA_HOME", root)
            .env("HC_TERMINAL_ID", who)
            .env_remove("DOCKET_WINDOW_PID")
            .args(args)
            .arg("--json")
            .output()
            .unwrap()
    }
    fn invoke(root: &std::path::Path, who: &str, args: &[&str], ok: bool) -> Vec<u8> {
        let out = invoke_output(root, who, args);
        assert_eq!(
            out.status.success(),
            ok,
            "{args:?} {}",
            String::from_utf8(out.stderr).unwrap()
        );
        if ok { out.stdout } else { out.stderr }
    }
    #[test]
    fn unreadable_local_step_does_not_hide_or_block_readable_steps() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let create = |instruction| {
            serde_json::from_slice::<Item>(&run(&[
                "step",
                "create",
                instruction,
                "--then",
                "Verify",
            ]))
            .unwrap()
            .id
        };
        let bad = create("Check maps");
        let good = create("Check captions");
        let path = root.join(format!(".git/docket/steps/{bad}.json"));
        let original = fs::read_to_string(&path).unwrap();
        fs::create_dir(root.join("steps")).unwrap();
        let legacy = root.join(format!("steps/{bad}.json"));
        fs::File::create(&legacy)
            .unwrap()
            .write_all(original.as_bytes())
            .unwrap();
        let corrupt = original.replacen("\"id\":", "\"future_field\": true, \"id\":", 1);
        fs::File::create(&path)
            .unwrap()
            .write_all(corrupt.as_bytes())
            .unwrap();

        let out = invoke_output(root, "t42", &["step", "list"]);
        let warnings = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success(), "{warnings}");
        assert_eq!(
            warnings,
            format!("warning: step {bad:?} unreadable. Update docket to read it.\n")
        );
        let listed: Vec<Item> = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, good);
        assert_eq!(
            serde_json::from_slice::<Item>(&run(&["step", "show", &good]))
                .unwrap()
                .id,
            good
        );
        run(&["step", "done", &good, "--owner"]);
        assert_eq!(
            serde_json::from_slice::<Item>(&run(&["step", "show", &good]))
                .unwrap()
                .state,
            "done"
        );
        for args in [
            &["step", "show", bad.as_str()][..],
            &["step", "done", &bad, "--owner"],
            &["step", "cannot-do", &bad, "--reason", "Busy", "--owner"],
        ] {
            refused_command(root, args, "unknown field `future_field`");
        }
        assert_eq!(fs::read_to_string(path).unwrap(), corrupt);
        assert_eq!(fs::read_to_string(legacy).unwrap(), original);
    }

    #[test]
    fn legacy_steps_copy_once_and_local_outcomes_win() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let create = || {
            serde_json::from_slice::<Item>(&run(&[
                "step",
                "create",
                "Attach drive",
                "--then",
                "Verify",
            ]))
            .unwrap()
            .id
        };
        let first = create();
        let second = create();
        fs::rename(root.join(".git/docket/steps"), root.join("steps")).unwrap();
        let legacy = root.join(format!("steps/{first}.json"));
        let original = fs::read(&legacy).unwrap();
        run(&["step", "done", &first, "--owner"]);
        let copy = || serde_json::from_slice::<Vec<String>>(&run(&["copy-records"])).unwrap();
        assert_eq!(copy(), [format!("steps/{second}.json")]);
        assert_eq!(copy(), Vec::<String>::new());
        assert_eq!(fs::read(legacy).unwrap(), original);
        let rows: Vec<Item> = serde_json::from_slice(&run(&["step", "list", "--all"])).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .any(|row| row.id == first && row.state == "done")
        );
    }
    #[test]
    fn unconfigured_repo_keeps_outcome_without_pasting() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let step = serde_json::from_slice::<Item>(&run(&[
            "step",
            "create",
            "Attach drive",
            "--then",
            "Verify",
        ]))
        .unwrap();
        writeln!(
            fs::File::create(root.join("docket/config.toml")).unwrap(),
            "coordinator = 't8'"
        )
        .unwrap();
        let result =
            serde_json::from_slice::<Item>(&run(&["step", "done", &step.id, "--owner"])).unwrap();
        assert_eq!(result.delivered, Some(false));
        assert_eq!(result.state, "done");
        assert!(!root.join("messages").exists());
    }
    #[test]
    fn rich_steps() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["remote", "add", "origin", "git@github.com:demo/app.git"])
                .status()
                .unwrap()
                .success()
        );
        let image = "https://github.com/demo/app/blob/0123456789abcdef0123456789abcdef01234567/app-1/demo/chart.png?raw=true";
        let create = ["step", "create", "Check export", "--then", "Publish"];
        check_invalid_steps(root, &create, image);
        assert!(
            serde_json::from_slice::<Vec<Item>>(&run(&["step", "list"]))
                .unwrap()
                .is_empty()
        );
        check_saved_step(root, &create, image);
    }
    fn check_invalid_steps(root: &std::path::Path, create: &[&str], image: &str) {
        for (bad, hint) in [
            (vec!["--run", "ls"], "--action"),
            (vec!["--expect", "files"], "--action"),
            (
                vec!["--action", "List", "--expect", "files", "--expect", "12"],
                "--expect",
            ),
            (vec!["--action", "List", "--expect", " "], "--expect"),
            (["--image", image].repeat(17), "16"),
            (vec!["--action", "List", "--run", "ls"], "--expect"),
            (
                vec!["--action", "List", "--run", "ls", "--run", "pwd"],
                "--run",
            ),
            (
                vec!["--action", "List", "--run", "ls\npwd", "--expect", "files"],
                "--run",
            ),
            (
                vec!["--action", "List", "--expect", "files", "--copy", "ls"],
                "--copy",
            ),
            (vec!["--image", "file:///tmp/test.png"], "--image"),
            (
                vec!["--image", &image.replace("demo/app", "other/app")],
                "--image",
            ),
            (
                vec!["--image", &image.replace("/demo/chart", "/../chart")],
                "--image",
            ),
            (
                vec![
                    "--image",
                    &image.replace("0123456789abcdef0123456789abcdef01234567", "main"),
                ],
                "--image",
            ),
        ] {
            let msg = invoke(root, "t42", &[create, &bad].concat(), false);
            let error = String::from_utf8(msg).unwrap();
            assert!(error.contains(hint), "{error}");
        }
        for long in ["1. List files 2. Report total".to_owned(), "a".repeat(121)] {
            let msg = invoke(
                root,
                "t42",
                &["step", "create", &long, "--then", "Publish"],
                false,
            );
            assert!(String::from_utf8(msg).unwrap().contains("--action"));
        }
    }
    fn check_saved_step(root: &std::path::Path, create: &[&str], image: &str) {
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        let raw = run(&[
            create,
            &[
                "--machine",
                "work_mac",
                "--report",
                "Send total",
                "--note",
                "Demo only",
                "--image",
                image,
                "--action",
                "List",
                "--run",
                "ls",
                "--expect",
                "files",
                "--warning",
                "Local only",
                "--action",
                "Count",
                "--expect",
                "12",
            ],
        ]
        .concat());
        let step: Item = serde_json::from_slice(&raw).unwrap();
        let show = run(&["step", "show", &step.id]);
        assert_eq!(show, raw);
        let text = String::from_utf8(show).unwrap();
        for item in [
            "work_mac",
            "Send total",
            "Demo only",
            image,
            "Local only",
            "files",
        ] {
            assert!(text.contains(item));
        }
        assert!(text.find("List") < text.find("Count"));
        run(&["step", "done", &step.id, "--owner"]);
        assert!(
            String::from_utf8(run(&["step", "show", &step.id]))
                .unwrap()
                .contains(image)
        );
        let record: docket_core::steps::OwnerStep = serde_json::from_slice(&raw).unwrap();
        let details = record.details.unwrap();
        assert_eq!(details.context.warnings, Vec::<String>::new());
        assert_eq!(details.actions[0].context.warnings, ["Local only"]);
        assert_eq!(details.actions[1].expect, "12");
    }
    #[test]
    fn evidence_and_result_round_trip() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let create = [
            "step",
            "create",
            "Check",
            "--then",
            "Verify",
            "--evidence",
            "guide.md",
            "--evidence",
        ];
        for bad in [
            "../outside",
            "/absolute",
            "https://example.org",
            "",
            "two\nlines",
        ] {
            invoke(root, "t42", &[&create[..], &[bad]].concat(), false);
        }
        let step: Item = serde_json::from_slice(&run(&[&create[..], &["app-1"]].concat())).unwrap();
        let show = || {
            serde_json::from_slice::<docket_core::steps::OwnerStep>(&run(&[
                "step", "show", &step.id,
            ]))
            .unwrap()
        };
        assert_eq!(show().evidence, ["guide.md", "app-1"]);
        assert_eq!(show().result, None);
        let result = "Backup complete\n42 files";
        run(&["step", "done", &step.id, "--owner", "--result", result]);
        assert_eq!(show().result.as_deref(), Some(result));
        assert!(
            fs::read_to_string(root.join("messages"))
                .unwrap()
                .contains(result)
        );
        assert!(!root.join("steps").exists());
        let path = root
            .join(".git/docket/steps")
            .join(format!("{}.json", step.id));
        writeln!(fs::File::create(path).unwrap(), r#"{{"id":"{}","repo":"app","instruction":"Check","then":"Verify","asked_by":"t42","created":"2026-01-01T00:00:00Z","state":"open"}}"#, step.id).unwrap();
        assert_eq!(show().evidence, Vec::<String>::new());
        assert_eq!(show().result, None);
        run(&["step", "done", &step.id, "--owner"]);
    }
    #[test]
    fn owner_steps() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let call = |who: &str, args: &[&str], ok: bool| invoke(root, who, args, ok);
        let run = |args: &[&str]| call("t42", args, true);
        let item = |args: &[&str]| serde_json::from_slice::<Item>(&run(args)).unwrap();
        run(&["init", "--prefix", "app"]);
        let s = item(&[
            "step",
            "create",
            "Attach drive",
            "--then",
            "Run backup",
            "--copy",
            "/mnt/backup",
            "--machine",
            "work_mac",
        ]);
        assert_eq!(s.state, "open");
        call("t7", &["step", "withdraw", &s.id], false);
        call("t42", &["step", "done", &s.id], false);
        call(
            "t42",
            &["step", "cannot-do", &s.id, "--owner", "--reason", " "],
            false,
        );
        assert_eq!(
            item(&["step", "cannot-do", &s.id, "--owner", "--reason", "private"]).delivered,
            Some(true)
        );
        call("t42", &["step", "done", &s.id, "--owner"], false);
        assert_eq!(item(&["step", "show", &s.id]).state, "cannot_do");
        let s = item(&["step", "create", "Check theme", "--then", "Ship"]);
        assert_eq!(item(&["step", "withdraw", &s.id]).state, "withdrawn");
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Backup", "--body", proposal()]))
            .unwrap()
            .id;
        let create = [
            "step",
            "create",
            "Mount drive",
            "--then",
            "Verify",
            "--ticket",
            &id,
        ];
        let s = item(&create);
        run(&["go", &id, "--owner"]);
        let pickup = || String::from_utf8(run(&["ready", "--go"])).unwrap();
        assert!(pickup().contains("waiting_on_you"));
        assert_eq!(
            item(&["step", "done", &s.id, "--owner"]).delivered,
            Some(true)
        );
        run(&[
            "hold",
            &id,
            "--reason",
            "Check results",
            "--waits-on",
            "owner",
        ]);
        let list = || serde_json::from_slice::<Vec<Item>>(&run(&["step", "list"])).unwrap();
        assert_eq!(list().len(), 1);
        let legacy = &list()[0].id;
        assert!(pickup().contains("waiting_on_you"));
        assert_eq!(item(&["step", "done", legacy, "--owner"]).state, "done");
        assert!(list().is_empty());
        assert!(pickup().contains("waiting_for_slot"));
        assert_eq!(item(&["step", "show", legacy]).state, "done");
        run(&["update", &id, "--status", "in_progress"]);
        let started = item(&create);
        fs::File::create_new(root.join("fail")).unwrap();
        assert_eq!(
            item(&["step", "done", &started.id, "--owner"]).delivered,
            Some(false)
        );
        assert_eq!(item(&["step", "show", &started.id]).state, "done");
        call("t42", &["step", "done", &started.id, "--owner"], false);
        run(&["close", &id, "--reason", "finished"]);
        call("t42", &create, false);
        let sent = fs::read_to_string(root.join("messages")).unwrap();
        assert_eq!(sent.lines().count(), 4);
        assert!(!sent.contains("private"));
        assert!(sent.contains("docket step show"));
    }

    #[derive(Deserialize)]
    struct Filed {
        id: String,
        #[serde(default)]
        reused: bool,
    }
    fn two_tickets(root: &std::path::Path) -> (String, String) {
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let new = || {
            serde_json::from_slice::<Ticket>(&run(&["new", "Display", "--body", proposal()]))
                .unwrap()
                .id
        };
        (new(), new())
    }
    fn file_step(root: &std::path::Path, ticket: &str, text: &str) -> std::process::Output {
        invoke_output(
            root,
            "t42",
            &[
                "step", "create", text, "--ticket", ticket, "--then", "Verify",
            ],
        )
    }
    fn filed(out: &std::process::Output) -> Filed {
        assert!(
            out.status.success(),
            "{}",
            std::str::from_utf8(&out.stderr).unwrap()
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn file_question(root: &std::path::Path, ticket: &str, title: &str) -> std::process::Output {
        invoke_output(
            root,
            "t42",
            &[
                "question",
                "new",
                "--ticket",
                ticket,
                "--title",
                title,
                "--kind",
                "text",
                "--ask",
                "Which one?",
                "--evidence",
                "none",
                "--recommendation",
                "a",
            ],
        )
    }

    #[test]
    fn the_same_step_ask_is_reused_and_a_different_one_files_a_new_one() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, b) = two_tickets(root);
        let first = filed(&file_step(root, &a, "Check the display"));
        assert!(!first.reused);
        let again = filed(&file_step(root, &a, "  Check the display "));
        assert!(again.reused);
        assert_eq!(again.id, first.id);
        let rows: Vec<Item> =
            serde_json::from_slice(&invoke(root, "t42", &["step", "list"], true)).unwrap();
        assert_eq!(rows.len(), 1);
        // A different ask on the same ticket files a new record.
        let cable = filed(&file_step(root, &a, "Check the cable"));
        assert!(!cable.reused);
        assert_ne!(cable.id, first.id);
        // The first ask is still matched by its own text.
        assert_eq!(
            filed(&file_step(root, &a, "Check the display")).id,
            first.id
        );
        // Another ticket is its own ask.
        let other = filed(&file_step(root, &b, "Check the display"));
        assert!(!other.reused);
        assert_ne!(other.id, first.id);
        let rows: Vec<Item> =
            serde_json::from_slice(&invoke(root, "t42", &["step", "list"], true)).unwrap();
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn the_same_question_is_reused_by_kind_title_and_ask() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, _) = two_tickets(root);
        let first = filed(&file_question(root, &a, "Pick one"));
        assert!(!first.reused);
        let same = filed(&file_question(root, &a, " Pick one "));
        assert!(same.reused);
        assert_eq!(same.id, first.id);
        // A different title on the same ticket files a new question.
        let other = filed(&file_question(root, &a, "Other"));
        assert!(!other.reused);
        assert_ne!(other.id, first.id);
    }

    fn one_step(root: &std::path::Path, ticket: &str, text: &str) -> std::process::Output {
        invoke_output(
            root,
            "t42",
            &[
                "step",
                "create",
                text,
                "--ticket",
                ticket,
                "--then",
                "Verify",
                "--one-ask",
                "--json",
            ],
        )
    }
    fn one_question(root: &std::path::Path, ticket: &str, title: &str) -> std::process::Output {
        invoke_output(
            root,
            "t42",
            &[
                "question",
                "new",
                "--one-ask",
                "--ticket",
                ticket,
                "--title",
                title,
                "--kind",
                "text",
                "--ask",
                "Which one?",
                "--evidence",
                "none",
                "--recommendation",
                "a",
                "--json",
            ],
        )
    }
    fn refusal(out: &std::process::Output, code: i32, message: &str) {
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert_eq!(std::str::from_utf8(&out.stderr).unwrap(), message);
        let reply: std::collections::BTreeMap<String, String> =
            serde_json::from_slice(&out.stdout).unwrap();
        let expected = if code == 2 {
            "ask_conflict"
        } else {
            "docket_failed"
        };
        assert_eq!(reply.len(), 2, "{reply:?}");
        assert_eq!(reply["code"], expected);
        assert_eq!(reply["message"], message.trim_end());
    }
    #[derive(Deserialize)]
    struct Listed {}
    fn open_asks(root: &std::path::Path) -> usize {
        let steps: Vec<Listed> =
            serde_json::from_slice(&invoke(root, "t42", &["step", "list"], true)).unwrap();
        // `question ls` lists the open questions.
        let questions: Vec<Listed> =
            serde_json::from_slice(&invoke(root, "t42", &["question", "ls"], true)).unwrap();
        steps.len().saturating_add(questions.len())
    }
    #[derive(Deserialize)]
    struct Said {
        pull: String,
        reused: bool,
    }

    #[test]
    fn one_ask_refuses_a_different_open_ask_and_reuses_the_same_one() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, b) = two_tickets(root);
        let step = filed(&one_step(root, &a, "Check the display"));
        assert!(!step.reused);
        let again = filed(&one_step(root, &a, "Check the display"));
        assert!(again.reused && again.id == step.id);
        let other = format!(
            "refused: {a} already has open step {}; withdraw it with `docket step withdraw {}`, \
             then file one ask that covers both\n",
            step.id, step.id
        );
        // A different step, and a question, are refused while the step is open.
        refusal(&one_step(root, &a, "Check the cable"), 2, &other);
        refusal(&one_question(root, &a, "Pick one"), 2, &other);
        assert_eq!(open_asks(root), 1);
        // Another ticket has its own ask.
        assert!(!filed(&one_step(root, &b, "Check the cable")).reused);
        // Without the flag a different ask still files alongside.
        assert!(!filed(&file_step(root, &a, "Check the cable")).reused);
        assert_eq!(open_asks(root), 3);
    }

    #[test]
    fn one_ask_refuses_a_different_open_question_and_reuses_the_same_one() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, _) = two_tickets(root);
        let first = filed(&one_question(root, &a, "Pick one"));
        assert!(!first.reused);
        let same = filed(&one_question(root, &a, "Pick one"));
        assert!(same.reused && same.id == first.id);
        let other = format!(
            "refused: {a} already has open question {}; withdraw it with \
             `docket question withdraw {}`, then file one ask that covers both\n",
            first.id, first.id
        );
        refusal(&one_question(root, &a, "Other"), 2, &other);
        refusal(&one_step(root, &a, "Check the cable"), 2, &other);
        assert_eq!(open_asks(root), 1);
        assert!(!filed(&file_question(root, &a, "Other")).reused);
    }

    fn with_open_pull(root: &std::path::Path, body: &str) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args([
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/demo/alpha.git"
                ])
                .status()
                .unwrap()
                .success()
        );
        crate::executable::install(
            &root.join("gh"),
            &format!("#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\n{body}\n"),
            0o700,
        );
    }

    #[test]
    fn one_ask_treats_an_open_pull_request_as_the_ask() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, b) = two_tickets(root);
        let listing = format!(
            r#"echo '[{{"number":7,"body":"Tickets: {a}.","files":[],"title":"Rebuild","headRefName":"feat/other","headRefOid":"abcdef1234567890abcdef1234567890abcdef12","baseRefName":"main","url":"https://github.com/demo/alpha/pull/7","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[]}}]'"#
        );
        with_open_pull(root, &listing);
        for out in [
            one_step(root, &a, "Check the display"),
            one_question(root, &a, "Pick one"),
        ] {
            assert!(out.status.success(), "{out:?}");
            let said: Said = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(said.pull, "https://github.com/demo/alpha/pull/7");
            assert!(said.reused);
        }
        assert_eq!(open_asks(root), 0, "the pull request is the ask");
        // Without the flag the ask files as before.
        assert!(!filed(&file_step(root, &a, "Check the display")).reused);
        // A ticket no pull request names files normally, and then holds the ask.
        assert!(!filed(&one_step(root, &b, "Check the display")).reused);
    }

    #[test]
    fn one_ask_is_refused_when_the_pull_request_read_fails() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, _) = two_tickets(root);
        with_open_pull(root, "echo 'not json'");
        refusal(
            &one_step(root, &a, "Check the display"),
            1,
            "refused: Pull request read skipped.\n",
        );
        refusal(
            &one_question(root, &a, "Pick one"),
            1,
            "refused: Pull request read skipped.\n",
        );
        assert_eq!(open_asks(root), 0);
        // Without the flag nothing reads the forge.
        assert!(!filed(&file_step(root, &a, "Check the display")).reused);
    }

    #[test]
    fn two_processes_filing_the_same_ask_make_one_record() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, _) = two_tickets(root);
        let outs: Vec<_> = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..4)
                .map(|_| s.spawn(|| file_step(root, &a, "Check the display")))
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        let all: Vec<Filed> = outs.iter().map(filed).collect();
        assert_eq!(all.iter().filter(|f| !f.reused).count(), 1);
        assert!(all.iter().all(|f| f.id == all[0].id));
        let rows: Vec<Item> =
            serde_json::from_slice(&invoke(root, "t42", &["step", "list"], true)).unwrap();
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn a_new_ask_replaces_the_owner_hold() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, b) = two_tickets(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        for ticket in [&a, &b] {
            run(&["go", ticket, "--owner"]);
            run(&[
                "hold",
                ticket,
                "--waits-on",
                "owner",
                "--reason",
                "Try the display",
            ]);
        }
        let first = filed(&file_step(root, &a, "Check the display"));
        assert!(!first.reused);
        let holds: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
            serde_json::from_slice(&run(&["hold", "--list"])).unwrap();
        assert!(!holds.contains_key(&a) && holds.contains_key(&b));
        // The same for a question.
        assert!(!filed(&file_question(root, &b, "Pick")).reused);
        let holds: std::collections::BTreeMap<String, docket_core::pickup::Hold> =
            serde_json::from_slice(&run(&["hold", "--list"])).unwrap();
        assert!(holds.is_empty());
    }

    #[test]
    fn copy_and_run_steps_need_a_named_machine() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (a, _) = two_tickets(root);
        let expected = "for --copy or --run add --machine <name>, for example --machine work_mac";
        for extra in [
            vec!["--copy", "make test"],
            vec!["--action", "Run it", "--run", "make test", "--expect", "ok"],
            vec!["--copy", "make test", "--machine", "  "],
        ] {
            let mut args = vec![
                "step",
                "create",
                "Run the checks",
                "--ticket",
                &a,
                "--then",
                "Verify",
            ];
            args.extend(extra);
            let message = String::from_utf8(invoke(root, "t42", &args, false)).unwrap();
            assert!(message.contains(expected), "{message}");
        }
        let ok = invoke_output(
            root,
            "t42",
            &[
                "step",
                "create",
                "Run the checks",
                "--ticket",
                &a,
                "--then",
                "Verify",
                "--copy",
                "make test",
                "--machine",
                "work_mac",
            ],
        );
        assert!(!filed(&ok).reused);
    }
}
