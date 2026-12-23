mod executable;
mod support;
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{
        collections::BTreeMap,
        fs,
        io::Write,
        path::{Path, PathBuf},
        process::Command,
    };

    const ROOT: &str = "docket-dnc.37.3";
    const LONE: &str = "docket-dnc.38";
    #[derive(Deserialize)]
    struct Report {
        tickets: Vec<Row>,
        skipped: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Row {
        id: String,
        accounted: Value,
    }
    #[derive(Deserialize)]
    struct Value {
        kind: String,
        why: Option<String>,
        root: Option<String>,
        ticket: Option<String>,
        reason: Option<String>,
        id: Option<String>,
        terminal: Option<String>,
        pull: Option<u64>,
    }

    fn cmd(root: &Path) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_docket"));
        c.current_dir(root)
            .envs(super::support::sandbox(root))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("XDG_DATA_HOME", root)
            .env("XDG_RUNTIME_DIR", root)
            .env("HC_TERMINAL_ID", "t42");
        c
    }
    fn run(root: &Path, args: &[&str]) -> String {
        let out = cmd(root).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }
    fn run_human(root: &Path, args: &[&str]) -> String {
        let mut script = Command::new("script");
        // BSD script takes an argv; util-linux takes a shell command.
        #[cfg(target_os = "macos")]
        script
            .args(["-q", "/dev/null", env!("CARGO_BIN_EXE_docket")])
            .args(args);
        #[cfg(not(target_os = "macos"))]
        script.args([
            "-qec",
            &format!("\"$DOCKET\" {}", args.join(" ")),
            "/dev/null",
        ]);
        let out = script
            .current_dir(root)
            .env("SHELL", "/bin/sh")
            .envs(super::support::sandbox(root))
            .env("XDG_DATA_HOME", root)
            .env("XDG_RUNTIME_DIR", root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("DOCKET", env!("CARGO_BIN_EXE_docket"))
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
    }

    fn report(root: &Path, kind: &str) -> Report {
        let json = run(root, &["stalled", "--json"]);
        let report: Report = serde_json::from_str(&json).unwrap();
        assert_eq!(report.tickets.len(), 7);
        for row in &report.tickets {
            let expected = if row.id == ROOT {
                kind
            } else if row.id == LONE {
                "stalled"
            } else {
                "blocked_by"
            };
            assert_eq!(row.accounted.kind, expected);
            if row.id == "docket-dnc.39" {
                assert_eq!(row.accounted.ticket.as_deref(), Some(ROOT));
                let reason = row.accounted.reason.as_deref().unwrap();
                assert_ne!(reason, "");
                if kind == "stalled" {
                    assert!(reason.contains(ROOT));
                }
            }
            if expected == "stalled" {
                assert_eq!(
                    row.accounted.root.as_deref(),
                    Some(if row.id == LONE { LONE } else { ROOT })
                );
            }
        }
        report
    }
    fn fixture(root: &Path) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        run(root, &["init", "--prefix", "docket"]);
        run(root, &["build-limit", "2", "--owner"]);
        for (name, script) in [
            (
                "hc",
                r#"#!/bin/sh
[ -f live ] || exit 1
echo "$*" >> calls
case "$1" in
ls) echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
get) echo '{"address":"t8","state":"live","labels":{"ticket":"docket-dnc.37.3"}}' ;;
*) exit 1;;
esac"#,
            ),
            (
                "gh",
                r#"#!/bin/sh
[ "$1 $2" = 'pr list' ] || exit 1
[ -f pull ] || exit 1
read -r response < pull
case "$response" in
closed|merged) echo '[]'; exit 0;;
invalid) echo 'not json'; exit 0;;
esac
body=docket-dnc.37.3
branch=docket-dnc.380
if [ -s pull ]; then body=docket-dnc.380; branch=docket-dnc.37.3; fi
echo '[{"number":7,"body":"Tickets: '"$body"'.","files":[],"title":"Rebuild index","headRefName":"feat/'"$branch"'-index","headRefOid":"abcdef1234567890abcdef1234567890abcdef12","baseRefName":"main","url":"https://github.com/demo/alpha/pull/7","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[]}]'"#,
            ),
        ] {
            let path = root.join(name);
            crate::executable::install(&path, script, 0o700);
        }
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
        let mut blocker = String::new();
        for (id, title) in [
            (LONE, "Choose an owner"),
            (ROOT, "Land integration"),
            ("docket-dnc.39", "Refresh index"),
            ("docket-dnc.40", "Update view"),
            ("docket-dnc.41", "Review queue"),
            ("docket-dnc.42", "Publish"),
            ("docket-dnc.43", "Verify release"),
        ] {
            let text = include_str!("../../docket-core/tests/fixtures/complete.ticket")
                .replace("test-1", id)
                .replace("Read me", title)
                .replace("blocked_by: []", &format!("blocked_by: [{blocker}]"));
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
            run(root, &["go", id, "--owner"]);
            if id != LONE {
                blocker = id.into();
            }
        }
    }
    #[test]
    fn unreadable_hold_blocks_only_its_ticket_without_hiding_a_live_build() {
        #[derive(Deserialize)]
        struct ReadyHold {
            id: String,
            pickup: String,
            #[serde(default)]
            unreadable_hold: bool,
        }
        #[derive(Deserialize)]
        struct Slots {
            running: usize,
            ids: Vec<String>,
            next: Vec<String>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        crate::executable::install(
            &root.join("hc"),
            r#"#!/bin/sh
case "$1" in
ls) if [ -f live ]; then echo '{"terminals":[{"address":"t8","state":"live"}]}'; else echo '{"terminals":[]}'; fi ;;
get) echo '{"address":"t8","state":"live","labels":{"ticket":"docket-dnc.37.3"},"status":{"state":"working"}}' ;;
*) exit 1 ;;
esac"#,
            0o700,
        );
        let capacity =
            || serde_json::from_str::<Slots>(&run(root, &["capacity", "--json"])).unwrap();
        assert!(capacity().next.iter().any(|id| id == ROOT));
        run(
            root,
            &[
                "hold",
                ROOT,
                "--reason",
                "Await another check",
                "--waits-on",
                "rescope",
            ],
        );
        let path = root.join(".git/docket/hold").join(ROOT);
        let record = fs::read_to_string(&path).unwrap();
        let text = format!(
            "{},\"future_field\":true}}",
            record.strip_suffix('}').unwrap()
        );
        fs::File::create(&path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();

        let ready: Vec<ReadyHold> =
            serde_json::from_str(&run(root, &["ready", "--go", "--json"])).unwrap();
        let held = ready.iter().find(|row| row.id == ROOT).unwrap();
        assert_eq!(held.pickup, "held");
        assert!(held.unreadable_hold);
        let free: Vec<ReadyHold> =
            serde_json::from_str(&run(root, &["ready", "--go", "--unclaimed", "--json"])).unwrap();
        assert_eq!(
            free.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
            [LONE]
        );
        let stalled = report(root, "held");
        let held = stalled.tickets.iter().find(|row| row.id == ROOT).unwrap();
        assert_eq!(held.accounted.reason.as_deref(), Some("Hold unreadable"));
        assert!(
            run_human(root, &["stalled"])
                .contains(&format!("{ROOT} Land integration — held: Hold unreadable"))
        );
        assert_eq!(capacity().next, [LONE]);
        fs::File::create(root.join("live")).unwrap();
        let working = capacity();
        assert_eq!(working.running, 1);
        assert_eq!(working.ids, [ROOT]);
        assert_eq!(fs::read_to_string(path).unwrap(), text);
    }

    fn scoped_fixture(root: &Path) {
        fixture(root);
        for (id, kind, parent) in [
            ("docket-a", "epic", "null"),
            ("docket-a.1", "epic", "docket-a"),
            ("docket-b", "epic", "null"),
            ("docket-c", "epic", "null"),
            (ROOT, "task", "docket-a.1"),
            (LONE, "task", "docket-b"),
            ("docket-z", "task", "docket-c"),
            ("docket-y", "task", "null"),
        ] {
            let text = include_str!("../../docket-core/tests/fixtures/complete.ticket")
                .replace("test-1", id)
                .replace("type: task", &format!("type: {kind}"))
                .replace("parent: null", &format!("parent: {parent}"));
            fs::File::create(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        for id in ["docket-y", "docket-z"] {
            run(root, &["go", id, "--owner"]);
        }
        crate::executable::install(
            &root.join("hc"),
            r#"#!/bin/sh
if [ "$2" = --all ]; then echo '{"terminals":[{"address":"t8","state":"finished"}]}'; exit 0; fi
case "$1" in
ls) echo ls >> calls; echo '{"terminals":[{"address":"t1","state":"live"},{"address":"t2","state":"live"},{"address":"t3","state":"live"}]}' ;;
get) case "$2" in
t1) scope=''; if [ -f conflict ]; then scope=',"scope":"docket-a"'; fi ;;
t2) scope=',"scope":"docket-a"' ;;
t3) scope=',"scope":"docket-b"' ;;
esac
echo '{"address":"'"$2"'","state":"live","cwd":"'"$PWD"'","labels":{"role":"coordinator"'"$scope"'},"foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"}}' ;;
*) exit 1;;
esac"#,
            0o700,
        );
    }

    fn inherited_go_fixture(root: &Path) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        run(root, &["init", "--prefix", "test"]);
        run(root, &["build-limit", "4", "--owner"]);
        fs::create_dir_all(root.join("docket")).unwrap();
        writeln!(
            fs::File::create(root.join("docket/config.toml")).unwrap(),
            "repos = ['{}']\n[builds]\nglobal = 4",
            root.display()
        )
        .unwrap();
        crate::executable::install(
            &root.join("hc"),
            "#!/bin/sh\necho '{\"terminals\":[]}'\n",
            0o700,
        );
        for (id, kind, parent) in [
            ("test-1", "epic", "null"),
            ("test-1.1", "task", "test-1"),
            ("test-1.1.1", "task", "test-1.1"),
            ("test-1.1.1.1", "task", "test-1.1.1"),
            ("test-1.1.1.2", "task", "test-1.1.1"),
        ] {
            let text = include_str!("../../docket-core/tests/fixtures/complete.ticket")
                .replace("id: test-1", &format!("id: {id}"))
                .replace("type: task", &format!("type: {kind}"))
                .replace("parent: null", &format!("parent: {parent}"));
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        run(root, &["go", "test-1", "--owner"]);
    }

    #[test]
    fn children_keep_inherited_go_and_slots_after_their_task_parent_closes() {
        #[derive(Debug, Deserialize, PartialEq, Eq)]
        struct Ready {
            id: String,
            go_from: Option<String>,
            pickup: String,
        }
        #[derive(Deserialize)]
        struct Capacity {
            next: Vec<String>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        inherited_go_fixture(root);
        let parent = "test-1.1.1";
        let children = ["test-1.1.1.1", "test-1.1.1.2"];
        let read_children = || {
            serde_json::from_str::<Vec<Ready>>(&run(root, &["ready", "--go", "--json"]))
                .unwrap()
                .into_iter()
                .filter(|row| children.contains(&row.id.as_str()))
                .collect::<Vec<_>>()
        };
        let before = read_children();
        assert_eq!(before.len(), 2);
        assert!(
            before
                .iter()
                .all(|row| row.go_from.as_deref() == Some("test-1") && row.pickup == "unclaimed"),
            "{before:?}"
        );
        run(root, &["close", parent, "--reason", "Parent work finished"]);
        assert_eq!(read_children(), before);

        let slots: Capacity = serde_json::from_str(&run(root, &["capacity", "--json"])).unwrap();
        assert_eq!(slots.next, ["test-1.1", children[0], children[1]]);
        assert!(read_children().iter().all(|row| row.pickup == "granted"));

        run(root, &["go", children[0], "--owner"]);
        run(
            root,
            &[
                "hold",
                children[0],
                "--reason",
                "Pause",
                "--waits-on",
                "rescope",
            ],
        );
        run(
            root,
            &[
                "triage",
                children[1],
                "park",
                "--reason",
                "Later",
                "--owner",
            ],
        );
        assert_eq!(
            read_children(),
            [Ready {
                id: children[0].into(),
                go_from: None,
                pickup: "held".into(),
            }]
        );
        let slots: Capacity = serde_json::from_str(&run(root, &["capacity", "--json"])).unwrap();
        assert_eq!(slots.next, ["test-1.1"]);
    }

    #[test]
    fn scoped_report_reminder_has_one_owner() {
        #[derive(Deserialize)]
        struct Reports {
            unreported: Vec<Item>,
        }
        #[derive(Deserialize)]
        struct Item {
            id: String,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        scoped_fixture(root);
        run(root, &["update", ROOT, "--status", "in_progress"]);
        let folder = root.canonicalize().unwrap().join("builds").join(ROOT);
        fs::create_dir_all(&folder).unwrap();
        let report = folder.join("report.md");
        fs::File::create(&report).unwrap();
        writeln!(
            fs::File::create(folder.join("loop.md")).unwrap(),
            "- Branch: feat/unpublished\n- Terminal: t8\n- Report: {}",
            report.display()
        )
        .unwrap();
        writeln!(fs::File::create(root.join("pull")).unwrap(), "closed").unwrap();
        for scope in ["docket-a", "docket-b", "repo"] {
            let rows: Reports =
                serde_json::from_str(&run(root, &["stalled", "--scope", scope, "--json"])).unwrap();
            let expected = (scope == "docket-a").then_some(ROOT);
            assert!(
                rows.unreported
                    .iter()
                    .map(|row| row.id.as_str())
                    .eq(expected),
                "{scope}"
            );
        }
    }

    fn research_build(root: &Path) {
        fixture(root);
        let ticket = root.join(format!("tickets/{ROOT}.md"));
        let text = fs::read_to_string(&ticket).unwrap();
        write!(
            fs::File::create(ticket).unwrap(),
            "{}",
            text.replace("labels: []", "labels: [wayfinder:research]")
        )
        .unwrap();
        run(root, &["update", ROOT, "--status", "in_progress"]);
        writeln!(fs::File::create(root.join("pull")).unwrap(), "closed").unwrap();
        crate::executable::install(
            &root.join("hc"),
            r#"#!/bin/sh
case "$2" in
--json) echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
--all) echo '{"terminals":[{"address":"t8","state":"finished"}]}' ;;
t8) echo '{"address":"t8","state":"live","labels":{"ticket":"docket-dnc.37.3"},"status":{"state":"done"}}' ;;
esac"#,
            0o700,
        );
    }

    fn write_research_report(path: &Path) {
        let folder = path.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        writeln!(fs::File::create(path).unwrap(), "# Findings").unwrap();
        writeln!(
            fs::File::create(folder.join("loop.md")).unwrap(),
            "- Branch: feat/unpublished\n- Terminal: t8\n- Report: {}",
            path.display()
        )
        .unwrap();
    }

    fn send_back_research(root: &Path, report: &str) -> String {
        use docket_core::question::{
            Action, Questions,
            review::{Comment, Decision, Verdict},
        };
        #[derive(Deserialize)]
        struct Card {
            id: String,
        }
        let note = "notes/research/details.md";
        fs::create_dir_all(root.join("notes/research")).unwrap();
        writeln!(fs::File::create(root.join(note)).unwrap(), "# Details").unwrap();
        let card: Card = serde_json::from_str(&run(
            root,
            &[
                "review", "report", ROOT, "--note", note, "--note", report, "--json",
            ],
        ))
        .unwrap();
        let store = Questions::open(root).unwrap();
        store
            .respond(
                &store.show(&card.id).unwrap(),
                Action::Review(Verdict {
                    decision: Decision::SendBack,
                    next: None,
                    comments: vec![Comment {
                        note: report.into(),
                        section: String::new(),
                        text: "Check the sample.".into(),
                    }],
                }),
            )
            .unwrap();
        card.id
    }

    #[test]
    fn research_send_back_accounts_for_the_reviewed_report() {
        #[derive(Deserialize)]
        struct Board {
            tickets: Vec<QueueRow>,
            needs_attention: Vec<Stop>,
            unreported: Vec<ReportFile>,
        }
        #[derive(Deserialize)]
        struct QueueRow {
            id: String,
            send_back: Option<SendBack>,
            pickup: Option<String>,
            stale_claim: Option<bool>,
        }
        #[derive(Deserialize)]
        struct Stop {
            id: String,
            kind: String,
        }
        #[derive(Debug, Deserialize, PartialEq, Eq)]
        struct SendBack {
            question: String,
            reviewed: String,
        }
        #[derive(Debug, Deserialize, PartialEq, Eq)]
        struct ReportFile {
            id: String,
            report: PathBuf,
        }

        let dir = tempfile::tempdir().unwrap();
        let canonical = dir.path().canonicalize().unwrap();
        let root = canonical.as_path();
        research_build(root);
        let relative = format!("builds/{ROOT}/report.md");
        let report = root.join(&relative);
        let stalled = || serde_json::from_str::<Board>(&run(root, &["stalled", "--json"])).unwrap();
        write_research_report(&report);
        assert_eq!(
            stalled().unreported,
            [ReportFile {
                id: ROOT.into(),
                report: report.clone()
            }]
        );
        for args in [&["stalled", "--json"][..], &["ready", "--go", "--json"]] {
            assert!(!run(root, args).contains("\"send_back\""));
        }
        let id = send_back_research(root, &relative);
        let after = stalled();
        let ready: Vec<QueueRow> =
            serde_json::from_str(&run(root, &["ready", "--go", "--json"])).unwrap();
        assert_eq!(after.needs_attention[0].id, ROOT);
        assert_eq!(after.needs_attention[0].kind, "turn_ended");
        let ready_row = ready.iter().find(|row| row.id == ROOT).unwrap();
        assert_eq!(ready_row.pickup.as_deref(), Some("turn_ended"));
        assert_eq!(ready_row.stale_claim, Some(true));
        let expected = SendBack {
            question: id.clone(),
            reviewed: relative,
        };
        for rows in [&after.tickets, &ready] {
            let row = rows.iter().find(|row| row.id == ROOT).unwrap();
            assert_eq!(row.send_back.as_ref(), Some(&expected));
        }
        assert_eq!(after.unreported, Vec::<ReportFile>::new());
        for args in [&["stalled"][..], &["ready", "--go"]] {
            let text = run_human(root, args);
            assert_eq!(
                text.matches(&format!("Research sent back ({id})")).count(),
                1,
                "{text}"
            );
        }

        let revision = report.with_file_name("report-r2.md");
        write_research_report(&revision);
        assert_eq!(
            stalled().unreported,
            [ReportFile {
                id: ROOT.into(),
                report: revision
            }]
        );
    }

    #[test]
    fn scoped_conflict_returns_only_that_initiative_to_repo() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        scoped_fixture(root);
        fs::File::create_new(root.join("conflict")).unwrap();
        let ready = run(root, &["ready", "--go", "--json", "--scope", "repo"]);
        assert!(ready.contains(ROOT));
        assert!(!ready.contains(LONE));
        let board: Report =
            serde_json::from_str(&run(root, &["stalled", "--json", "--scope", "repo"])).unwrap();
        assert!(board.tickets.iter().any(|row| row.id == ROOT));
        assert!(!board.tickets.iter().any(|row| row.id == LONE));
    }

    #[test]
    fn scoped_queues_share_one_observation_and_keep_repo_slot_order() {
        #[derive(Deserialize)]
        struct Mark {
            at: String,
        }
        #[derive(Deserialize)]
        struct ReadyRow {
            id: String,
            go: Mark,
            pickup: String,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        scoped_fixture(root);
        let all = run(root, &["ready", "--go", "--json"]);
        let board = run(root, &["stalled", "--json"]);
        let mut pinned = all.clone();
        for row in serde_json::from_str::<Vec<ReadyRow>>(&all).unwrap() {
            pinned = pinned.replace(&row.go.at, "TIME");
        }
        assert_eq!(pinned, include_str!("fixtures/unscoped-ready.json"));
        assert_eq!(board, include_str!("fixtures/unscoped-stalled.json"));
        for (scope, expected) in [
            ("docket-a", vec![ROOT]),
            ("docket-b", vec![LONE]),
            ("repo", vec!["docket-y", "docket-z"]),
        ] {
            let ready = run(root, &["ready", "--go", "--json", "--scope", scope]);
            let rows: Vec<ReadyRow> = serde_json::from_str(&ready).unwrap();
            assert_eq!(
                rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
                expected
            );
            for row in rows {
                assert_eq!(
                    row.pickup,
                    if scope == "repo" {
                        "waiting_for_slot"
                    } else {
                        "unclaimed"
                    }
                );
            }
            let json = run(root, &["stalled", "--json", "--scope", scope]);
            let scoped: Report = serde_json::from_str(&json).unwrap();
            assert_eq!(
                scoped
                    .tickets
                    .iter()
                    .filter(|r| r.accounted.kind != "blocked_by")
                    .map(|r| r.id.as_str())
                    .collect::<Vec<_>>(),
                expected
            );
        }
        assert_eq!(
            fs::read_to_string(root.join("calls")).unwrap(),
            "ls\n".repeat(8)
        );
        for invalid in ["docket-a.1", ROOT, "docket-missing", "bad scope"] {
            let result = cmd(root)
                .args(["ready", "--go", "--scope", invalid])
                .output()
                .unwrap();
            assert!(!result.status.success());
        }
    }
    #[test]
    fn board_distinguishes_hidden_marks_from_accounted_dependencies() {
        #[derive(Deserialize)]
        struct Summary {
            board: String,
            finished_epics: Vec<Epic>,
            go_outside_queue: Vec<Outside>,
            needs_design: Vec<Design>,
            tickets: Vec<Row>,
        }
        #[derive(Deserialize)]
        struct Epic {
            id: String,
            children: usize,
        }
        #[derive(Deserialize)]
        struct Outside {
            id: String,
            root: String,
            why: String,
            go: bool,
            status: String,
            blocked_by: Vec<String>,
        }
        #[derive(Deserialize)]
        struct Design {
            id: String,
            why: String,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let board = || serde_json::from_str::<Summary>(&run(root, &["stalled", "--json"])).unwrap();
        let save = |id: &str, text: String| {
            fs::File::create(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
        };
        let ticket = |id: &str| {
            include_str!("../../docket-core/tests/fixtures/complete.ticket").replace("test-1", id)
        };
        save(
            "docket-abc",
            ticket("docket-abc").replace("type: task", "type: epic"),
        )
        .unwrap();
        save(
            "docket-abc.1",
            ticket("docket-abc.1")
                .replace("parent: null", "parent: docket-abc")
                .replace("status: open", "status: closed")
                .replace("closed: null", "closed: 2026-12-14")
                .replace("close_reason: null", "close_reason: Done"),
        )
        .unwrap();
        save(
            "docket-abc.1.1",
            ticket("docket-abc.1.1").replace("parent: null", "parent: docket-abc.1"),
        )
        .unwrap();
        save(
            ROOT,
            ticket(ROOT).replace("blocked_by: []", "blocked_by: [docket-abc.1.1]"),
        )
        .unwrap();
        save(LONE, ticket(LONE).replace("labels: []", "labels: [design]")).unwrap();
        let result = board();
        assert!(result.finished_epics.is_empty());
        assert_eq!(result.board, "work");
        assert_eq!(result.needs_design[0].id, LONE);
        assert_eq!(result.needs_design[0].why, "missing");
        let idle = result.tickets.iter().find(|row| row.id == LONE).unwrap();
        assert_eq!(idle.accounted.kind, "stalled");
        assert_eq!(result.go_outside_queue.len(), 1);
        let hidden = &result.go_outside_queue[0];
        assert_eq!(hidden.id, ROOT);
        assert!(hidden.go);
        assert_eq!(hidden.status, "open");
        assert_eq!(hidden.blocked_by, ["docket-abc.1.1"]);
        assert_eq!(hidden.root, "docket-abc.1.1");
        assert!(hidden.why.contains("no Go"));
        run(root, &["close", "docket-abc.1.1", "--reason", "Done"]);
        let finished = board();
        assert!(finished.go_outside_queue.is_empty());
        assert_eq!(finished.finished_epics[0].id, "docket-abc");
        assert_eq!(finished.finished_epics[0].children, 1);
        let scoped: Summary =
            serde_json::from_str(&run(root, &["stalled", "--scope", "docket-abc", "--json"]))
                .unwrap();
        assert_eq!(scoped.finished_epics[0].id, "docket-abc");
        assert!(scoped.needs_design.is_empty());
        assert!(scoped.tickets.is_empty());
    }

    #[test]
    fn reports_require_a_stopped_terminal_and_an_unpublished_current_round() {
        #[derive(Deserialize)]
        struct Board {
            unreported: Option<Vec<ReportFile>>,
            unreported_reason: Option<String>,
            needs_attention: Vec<Stop>,
            skipped_builds: Vec<Stop>,
        }
        #[derive(Deserialize)]
        struct ReportFile {
            id: String,
            report: String,
        }
        #[derive(Deserialize)]
        struct Stop {
            id: String,
            kind: String,
            terminal: String,
            reason: Option<String>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        run(root, &["update", ROOT, "--status", "in_progress"]);
        let board = || serde_json::from_str::<Board>(&run(root, &["stalled", "--json"])).unwrap();
        let absent = board();
        assert!(absent.unreported.is_none());
        assert_eq!(
            absent.unreported_reason.as_deref(),
            Some("Terminals were not read.")
        );
        let folder = root.canonicalize().unwrap().join("builds").join(ROOT);
        fs::create_dir_all(&folder).unwrap();
        let report = folder.join("report-r2.md");
        let write_loop = |branch: &str, terminal: &str| {
            writeln!(
                fs::File::create(folder.join("loop.md")).unwrap(),
                "- Branch: {branch}\n- Terminal: {terminal}\n- Report: {}",
                report.display()
            )
            .unwrap();
        };
        write_loop("feat/unpublished", "t8");
        fs::File::create(folder.join("report.md")).unwrap();
        crate::executable::install(
            &root.join("hc"),
            r#"#!/bin/sh
case "$2" in
--json) echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
--all) echo '{"terminals":[{"address":"t8","state":"finished"},{"address":"peer/t8","state":"live","status":"idle"}]}' ;;
t8) echo '{"address":"t8","state":"live","labels":{"ticket":"docket-dnc.37.3"},"status":{"state":"done"}}' ;;
esac"#,
            0o700,
        );
        let failed = board();
        assert!(failed.needs_attention.is_empty());
        assert_eq!(
            failed.skipped_builds[0].reason.as_deref(),
            Some("Pull request read skipped.")
        );
        let mut pull = fs::File::create(root.join("pull")).unwrap();
        writeln!(pull, "closed").unwrap();
        let ready = board();
        assert!(ready.unreported.unwrap().is_empty());
        let stop = &ready.needs_attention[0];
        assert_eq!(
            (&*stop.id, &*stop.kind, &*stop.terminal),
            (ROOT, "turn_ended", "t8")
        );
        assert!(ready.skipped_builds.is_empty());
        fs::File::create(&report).unwrap();
        let rows = board().unreported.unwrap();
        assert_eq!(rows[0].id, ROOT);
        assert_eq!(Path::new(&rows[0].report), report);
        fs::remove_file(&report).unwrap();
        std::os::unix::fs::symlink(folder.join("report.md"), &report).unwrap();
        assert!(board().unreported.unwrap().is_empty());
        fs::remove_file(&report).unwrap();
        fs::File::create(&report).unwrap();
        write_loop("feat/unpublished", "peer/t8");
        assert!(board().unreported.unwrap().is_empty());
        write_loop("feat/docket-dnc.380-index", "t8");
        fs::File::create(root.join("pull")).unwrap();
        assert!(board().unreported.unwrap().is_empty());
    }

    #[test]
    fn absent_herdr_does_not_reoffer_claims_as_board_work() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        for id in [ROOT, LONE] {
            run(root, &["update", id, "--status", "in_progress"]);
        }
        assert_eq!(run(root, &["ready", "--go", "--json"]).trim(), "[]");
        assert!(run(root, &["stalled", "--json"]).contains(r#""board":"empty""#));
        fs::remove_file(root.join("hc")).unwrap();
        let capacity = run(root, &["capacity", "--json"]);
        for field in ["running", "repo_running", "remaining"] {
            assert!(
                capacity.contains(&format!(r#""{field}":null"#)),
                "{capacity}"
            );
        }
        assert!(capacity.contains("running count unknown"), "{capacity}");
    }

    #[test]
    fn stripped_path_finds_the_user_client_on_linux_and_mac() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let bin = root.join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::rename(root.join("hc"), bin.join("hc")).unwrap();
        fs::File::create(root.join("live")).unwrap();
        let capacity = run(root, &["capacity", "--json"]);
        if cfg!(any(target_os = "linux", target_os = "macos")) {
            assert!(capacity.contains(r#""running":1"#), "{capacity}");
            assert!(capacity.contains("docket-dnc.37.3"), "{capacity}");
        } else {
            assert!(capacity.contains("running count unknown"), "{capacity}");
        }
    }

    #[test]
    fn parking_preserves_live_build_and_restores_queue() {
        #[derive(Deserialize)]
        struct Slots {
            next: Vec<String>,
            status: String,
            running: usize,
            limit: usize,
            excluded: Option<serde::de::IgnoredAny>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        fs::create_dir_all(root.join("docket")).unwrap();
        // The shared fixture already set a limit; this test also needs the checkout listed.
        writeln!(
            fs::File::create(root.join("docket/config.toml")).unwrap(),
            "repos = ['{}']\n[builds]\nglobal = 3",
            root.display()
        )
        .unwrap();
        fs::File::create_new(root.join("live")).unwrap();
        let slots = || serde_json::from_str::<Slots>(&run(root, &["capacity", "--json"])).unwrap();
        let stalled =
            || serde_json::from_str::<Report>(&run(root, &["stalled", "--json"])).unwrap();
        for action in ["park", "unpark"] {
            assert!(!cmd(root).arg(action).output().unwrap().status.success());
            run(root, &[action, "--owner"]);
            if action == "park" {
                use std::collections::BTreeMap;
                let routes: BTreeMap<String, BTreeMap<String, String>> =
                    serde_json::from_str(&run(root, &["coordinator", "--json"])).unwrap();
                assert_eq!(
                    routes.get(root.to_str().unwrap()),
                    Some(&BTreeMap::from([("source".into(), "parked".into())]))
                );
                assert_eq!(stalled().tickets.len(), 0);
                let cap = slots();
                assert_eq!(cap.status, "parked");
                assert_eq!(cap.next.len(), 0);
                assert!(cap.excluded.is_none());
                assert_eq!(cap.running, 1);
                assert_eq!(cap.limit, 3);
            }
        }
        assert_eq!(stalled().tickets.len(), 7);
        assert_eq!(slots().next, [LONE]);
    }

    fn add_wait(root: &Path, wait: &str) {
        match wait {
            "question" => {
                run(
                    root,
                    &[
                        "question", "new", "--ticket", ROOT, "--title", "Ship?", "--kind",
                        "confirm", "--ask", "Ready?",
                    ],
                );
            }
            "step" => {
                run(
                    root,
                    &[
                        "step", "create", "Try it", "--then", "Ship", "--ticket", ROOT,
                    ],
                );
            }
            "pull" => {
                fs::File::create_new(root.join("pull"))
                    .unwrap()
                    .write_all(b"branch match")
                    .unwrap();
            }
            target => {
                run(
                    root,
                    &["hold", ROOT, "--reason", "Wait", "--waits-on", target],
                );
            }
        }
    }

    #[test]
    fn review_without_terminal_agrees_across_commands() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        assert_turn(root, "", "stalled", Some("unclaimed"), 0);
        // Each capacity read grants ROOT the free slot when it can start, and
        // ready --go then reads it as granted; review ends the grant (left).
        for (response, reviewed, checked, granted) in [
            ("branch", true, true, false),
            ("closed", false, true, false),
            ("", false, true, true), // body only: a prose mention never reviews
            ("merged", false, true, true),
            ("branch", true, true, false),
            ("invalid", false, false, false),
        ] {
            fs::File::create(root.join("pull"))
                .unwrap()
                .write_all(response.as_bytes())
                .unwrap();
            let (kind, pickup) = match (reviewed, granted) {
                (true, _) => ("in_review", "in_review"),
                (false, true) => ("stalled", "granted"),
                (false, false) => ("stalled", "unclaimed"),
            };
            assert_turn(root, "", kind, Some(pickup), 0);
            let ready = run(root, &["ready", "--go", "--json"]);
            assert!(ready.contains(&format!("\"pulls_checked\":{checked}")));
            let free = run(root, &["ready", "--go", "--unclaimed", "--json"]);
            assert_eq!(free.contains(ROOT), !reviewed);
            assert!(run(root, &["ready", "--json"]).contains(ROOT));
        }
    }

    #[test]
    fn request_wait_ready_building_and_undo() {
        use docket_core::{Repository, Role::Owner};
        #[derive(Deserialize)]
        struct Filed {
            id: String,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let body = include_str!("../../docket-core/tests/fixtures/complete.ticket")
            .split_once("\n---\n")
            .unwrap()
            .1;
        let Filed { id } = serde_json::from_str(&run(
            root,
            &[
                "new",
                "Restore menu",
                "--priority",
                "0",
                "--body",
                body,
                "--owner-request",
                "Please restore the menu.",
                "--json",
            ],
        ))
        .unwrap();
        let observe =
            || -> Report { serde_json::from_str(&run(root, &["stalled", "--json"])).unwrap() };
        let kind = |report: Report| {
            report
                .tickets
                .into_iter()
                .find(|r| r.id == id)
                .map(|r| r.accounted.kind)
        };
        let mut repo = Repository::load(root).unwrap();
        let idle = std::collections::BTreeSet::new();
        assert_eq!(
            kind(observe()).as_deref(),
            Some("waiting_for_undo"),
            "offline"
        );
        crate::executable::install(
            &root.join("hc"),
            "#!/bin/sh\necho '{\"terminals\":[]}'\n",
            0o700,
        );
        let report = observe();
        for row in &report.tickets {
            if row.id == LONE || row.id == ROOT {
                assert_eq!(
                    row.accounted.kind, "stalled",
                    "both free slots still available"
                );
            }
        }
        let waiting = kind(report);
        repo.withdraw_approval(&id, true, Some(&idle), Owner)
            .unwrap();
        assert_eq!(kind(observe()), None, "Undo removes the row");
        assert_eq!(waiting.as_deref(), Some("waiting_for_undo"));

        // Separate, already elapsed fixture. Never rewrite the original history or sleep.
        let go = root.join(".git/docket/go");
        let record = docket_core::owner_request::Request {
            id: ROOT.into(),
            terminal: "t42".into(),
            quote: "Restore search".into(),
            at: "2020-01-01T00:00:00Z".into(),
        };
        fs::File::create_new(go.join("history").join(ROOT))
            .unwrap()
            .write_all(&serde_json::to_vec(&record).unwrap())
            .unwrap();
        fs::File::create(go.join(ROOT))
            .unwrap()
            .write_all(br#"{"by":"owner_request","at":"2020-01-01T00:00:00Z"}"#)
            .unwrap();
        assert_turn(root, "", "stalled", Some("unclaimed"), 0);
        run(root, &["build-limit", "0", "--owner"]);
        let full = observe();
        let elapsed = full.tickets.iter().find(|r| r.id == ROOT).unwrap();
        assert_eq!(elapsed.accounted.kind, "waiting_for_slot");
        run(root, &["build-limit", "2", "--owner"]);
        assert_turn(root, "working", "building", None, 1);
    }

    #[test]
    fn review_frees_the_first_slot_for_the_next_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        run(root, &["build-limit", "1", "--owner"]);
        run(root, &["update", ROOT, "--priority", "0"]);
        add_wait(root, "pull");
        assert_turn(root, "", "in_review", Some("in_review"), 0);
        assert!(run(root, &["capacity", "--json"]).contains(LONE));
    }

    #[test]
    fn build_turns_agree_across_commands() {
        for (wait, kind, pickup) in [
            ("question", "asked", Some("waiting_on_you")),
            ("step", "asked", Some("waiting_on_you")),
            // An active owner hold projects an open step.
            ("owner", "asked", Some("waiting_on_you")),
            (LONE, "held", Some("held")),
            ("pull", "in_review", None),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            fixture(root);
            add_wait(root, wait);
            if wait == "owner" || wait == LONE {
                run(root, &["update", ROOT, "--status", "in_progress"]);
            }
            for (state, stopped) in [
                ("done", "turn_ended"),
                ("blocked", "build_blocked"),
                ("error", "build_error"),
            ] {
                // A stopped terminal still needs coordinator attention in the queue.
                assert_turn(root, state, kind, pickup.or(Some(stopped)), 0);
            }
            assert_turn(root, "working", "building", None, 1);
        }
        for (states, kind, pickup, running) in [
            ("done", "turn_ended", Some("turn_ended"), 0),
            ("idle", "turn_ended", Some("turn_ended"), 0),
            ("blocked", "build_blocked", Some("build_blocked"), 0),
            ("error", "build_error", Some("build_error"), 0),
            ("working", "building", None, 1),
            ("none", "building", None, 1),
            ("finished", "stalled", Some("unclaimed"), 0),
            ("scratch", "stalled", Some("unclaimed"), 0),
            ("chat", "stalled", Some("unclaimed"), 0),
            ("chat working", "building", None, 1),
            ("done scratch", "turn_ended", Some("turn_ended"), 0),
            ("done working", "building", None, 1),
            ("working working", "building", None, 1),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            fixture(root);
            assert_turn(root, states, kind, pickup, running);
        }
    }

    fn assert_turn(root: &Path, states: &str, kind: &str, pickup: Option<&str>, running: usize) {
        #[derive(Deserialize)]
        struct Ready {
            id: String,
            pickup: String,
        }
        #[derive(Deserialize)]
        struct Capacity {
            running: usize,
            repo_running: usize,
            next: Vec<String>,
            excluded: BTreeMap<String, usize>,
        }
        let mut entries = Vec::new();
        let mut replies = Vec::new();
        for (i, state) in states.split_whitespace().enumerate() {
            entries.push(format!(r#"{{"address":"t{i}","state":"live"}}"#));
            let life = if state == "finished" {
                "finished"
            } else {
                "live"
            };
            let scratch = if state == "scratch" { "1" } else { "0" };
            let role = if state == "chat" {
                "issue-chat"
            } else {
                "build"
            };
            let native = match state {
                "none" => "null".into(),
                "scratch" | "finished" | "chat" => r#"{"state":"working"}"#.into(),
                _ => format!(r#"{{"state":"{state}"}}"#),
            };
            replies.push(format!(r#"t{i}) echo '{{"state":"{life}","labels":{{"ticket":"{ROOT}","scratch":"{scratch}","role":"{role}"}},"status":{native}}}' ;;"#));
        }
        let script = format!(
            "#!/bin/sh\ncase \"$2\" in\n--json) echo '{{\"terminals\":[{}]}}' ;;\n{}\nesac\n",
            entries.join(","),
            replies.join("\n")
        );
        crate::executable::install(&root.join("hc"), &script, 0o700);
        let report: Report = serde_json::from_str(&run(root, &["stalled", "--json"])).unwrap();
        for row in report.tickets {
            let expected = if row.id == ROOT {
                kind
            } else if row.id == LONE {
                "stalled"
            } else {
                "blocked_by"
            };
            assert_eq!(row.accounted.kind, expected, "{states} {}", row.id);
            if row.id == LONE {
                assert_eq!(
                    row.accounted.why.as_deref(),
                    Some("Nothing is working on this")
                );
            }
        }
        let ready: Vec<Ready> =
            serde_json::from_str(&run(root, &["ready", "--go", "--json"])).unwrap();
        assert_eq!(
            ready
                .iter()
                .find(|r| r.id == ROOT)
                .map(|r| r.pickup.as_str()),
            pickup,
            "{states}"
        );
        let capacity: Capacity = serde_json::from_str(&run(root, &["capacity", "--json"])).unwrap();
        assert_eq!(
            (capacity.running, capacity.repo_running),
            (running, running),
            "{states}"
        );
        if kind != "stalled" {
            assert_eq!(
                capacity.excluded.get(pickup.unwrap_or("building")),
                Some(&1),
                "{states}"
            );
        }
        assert_eq!(
            capacity.next.iter().any(|id| id == ROOT),
            matches!(pickup, Some("unclaimed" | "granted")),
            "{states}"
        );
    }

    fn write_projects(root: &Path, repos: &[&Path]) {
        writeln!(
            fs::File::create(root.join("docket/config.toml")).unwrap(),
            "repos = {repos:?}"
        )
        .unwrap();
    }

    fn parked_hold_fixture(root: &Path) -> PathBuf {
        fixture(root);
        let project = root.join("other project");
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .arg(&project)
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir_all(root.join("docket")).unwrap();
        write_projects(root, &[root, &project]);
        crate::executable::install(
            &root.join("hc"),
            "#!/bin/sh\n[ ! -f offline ] || exit 1\nprintf '%s\\n' '{\"terminals\":[]}'\n",
            0o700,
        );
        project
    }

    fn parked_hold(root: &Path, project: &Path) -> std::process::Output {
        cmd(root)
            .args([
                "hold",
                ROOT,
                "--reason",
                "Wait for the other project",
                "--waits-on",
                &format!("parked-repo:{}", project.display()),
            ])
            .output()
            .unwrap()
    }

    #[test]
    fn parked_repo_hold_refuses_an_unregistered_checkout() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let project = parked_hold_fixture(&root);
        write_projects(&root, &[&root]);
        let output = parked_hold(&root, &project);
        assert!(!output.status.success(), "{output:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("use a main checkout path from docket coordinator --json"),
            "{error}"
        );
    }

    #[test]
    fn parked_repo_hold_refuses_a_project_that_is_not_parked() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let project = parked_hold_fixture(&root);
        let output = parked_hold(&root, &project);
        assert!(!output.status.success(), "{output:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("project is not parked; use a different wait target"),
            "{error}"
        );
    }

    fn park_project(root: &Path, project: &Path) {
        let output = cmd(root)
            .current_dir(project)
            .args(["park", "--owner"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    fn json<T: serde::de::DeserializeOwned>(root: &Path, args: &[&str]) -> T {
        serde_json::from_str(&run(root, args)).unwrap()
    }

    #[derive(Deserialize, Debug, PartialEq, Eq)]
    struct ParkedWait {
        waits_on: String,
        parked_repo: PathBuf,
        ready_to_resume: Option<bool>,
    }

    #[derive(Deserialize)]
    struct ListedHold {
        #[serde(flatten)]
        wait: ParkedWait,
        owner: String,
        reason: String,
        other_open_ask: Option<String>,
    }

    #[derive(Deserialize)]
    struct Ask {
        id: String,
    }

    #[derive(Deserialize)]
    struct HoldDiagnostic {
        id: String,
        other_open_ask: Option<String>,
    }

    #[derive(Deserialize)]
    struct ParkedBoard {
        board: String,
        tickets: Vec<Row>,
        stale_holds: Vec<HoldDiagnostic>,
        #[serde(default)]
        parked_holds: BTreeMap<String, ParkedWait>,
    }

    fn listed_holds(root: &Path) -> BTreeMap<String, ListedHold> {
        json(root, &["hold", "--list", "--json"])
    }

    fn parked_board(root: &Path) -> ParkedBoard {
        json(root, &["stalled", "--json"])
    }

    fn coordinator_source(root: &Path, project: &Path) -> String {
        #[derive(Deserialize)]
        struct Route {
            source: String,
        }
        let mut routes: BTreeMap<PathBuf, Route> = json(root, &["coordinator", "--json"]);
        routes.remove(project).unwrap().source
    }

    #[test]
    fn parked_repo_hold_is_persisted_as_a_coordinator_wait() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let project = parked_hold_fixture(&root);
        park_project(&root, &project);
        let path = project.to_str().unwrap();
        assert_eq!(coordinator_source(&root, &project), "parked");
        let output = parked_hold(&root, &project);
        assert!(output.status.success(), "{output:?}");
        let listed = listed_holds(&root);
        let hold = listed.get(ROOT).unwrap();
        assert_eq!(hold.wait.waits_on, format!("parked-repo:{path}"));
        assert_eq!(hold.owner, "coordinator");
        assert_eq!(hold.reason, "Wait for the other project");
        assert!(json::<Vec<Ask>>(&root, &["step", "list", "--json"]).is_empty());
    }

    fn parked_hold_kind(board: &ParkedBoard) -> &str {
        &board
            .tickets
            .iter()
            .find(|row| row.id == ROOT)
            .unwrap()
            .accounted
            .kind
    }

    fn hold_on_parked_project(root: &Path) -> PathBuf {
        let project = parked_hold_fixture(root);
        park_project(root, &project);
        let output = parked_hold(root, &project);
        assert!(output.status.success(), "{output:?}");
        project
    }

    fn unpark_project(root: &Path, project: &Path) {
        let output = cmd(root)
            .current_dir(project)
            .args(["unpark", "--owner"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    #[test]
    fn parked_repo_hold_does_not_age_into_a_stale_hold() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        hold_on_parked_project(&root);
        let path = root.join(".git/docket/hold").join(ROOT);
        let mut record: docket_core::pickup::Hold =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        record.at = "2000-01-01T00:00:00Z".into();
        serde_json::to_writer(fs::File::create(&path).unwrap(), &record).unwrap();
        let board = parked_board(&root);
        assert_eq!(parked_hold_kind(&board), "held");
        assert!(board.stale_holds.is_empty());
    }

    #[test]
    fn parked_repo_hold_signals_resume_after_unpark_without_releasing() {
        type Fields = BTreeMap<String, Option<serde::de::IgnoredAny>>;
        #[derive(Deserialize)]
        struct ParkedFields {
            parked_holds: BTreeMap<String, Fields>,
        }

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let project = hold_on_parked_project(&root);
        let path = project.to_str().unwrap();
        run(&root, &["close", LONE, "--reason", "Done"]);
        let record = root.join(".git/docket/hold").join(ROOT);
        let before = fs::read(&record).unwrap();
        let mut expected = ParkedWait {
            waits_on: format!("parked-repo:{path}"),
            parked_repo: project.clone(),
            ready_to_resume: None,
        };
        let assert_wait = |board: &ParkedBoard, expected: &ParkedWait| {
            let listed = listed_holds(&root);
            assert_eq!(&listed.get(ROOT).unwrap().wait, expected);
            assert_eq!(board.parked_holds.get(ROOT), Some(expected));
            assert_eq!(parked_hold_kind(board), "held");
        };
        let waiting = parked_board(&root);
        assert_eq!(waiting.board, "empty");
        assert_wait(&waiting, &expected);

        unpark_project(&root, &project);
        assert_eq!(coordinator_source(&root, &project), "unreachable");
        expected.ready_to_resume = Some(true);
        let output = run(&root, &["stalled", "--json"]);
        let fields: Fields = serde_json::from_str(&output).unwrap();
        let holds: ParkedFields = serde_json::from_str(&output).unwrap();
        let parked = holds.parked_holds.get(ROOT).unwrap();
        let contract: docket_core::consumer_contract::Contract =
            json(&root, &["contract", "--json"]);
        for (path, row) in [("stalled", &fields), ("stalled.parked_holds.*", parked)] {
            for key in contract.launcher_fields.get(path).unwrap() {
                assert!(row.contains_key(key), "{path} no longer reports {key}");
            }
        }
        let returned: ParkedBoard = serde_json::from_str(&output).unwrap();
        assert_eq!(returned.board, "work");
        assert_wait(&returned, &expected);
        assert_eq!(fs::read(&record).unwrap(), before);
        run(&root, &["release", ROOT]);
        assert!(!listed_holds(&root).contains_key(ROOT));
    }

    #[test]
    fn parked_repo_hold_does_not_signal_resume_on_an_inconclusive_read() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let project = hold_on_parked_project(&root);
        unpark_project(&root, &project);
        let offline = root.join("offline");
        fs::File::create_new(&offline).unwrap();
        let assert_no_resume = || {
            let listed = listed_holds(&root);
            let board = parked_board(&root);
            for row in [
                &listed.get(ROOT).unwrap().wait,
                board.parked_holds.get(ROOT).unwrap(),
            ] {
                assert_eq!(row.parked_repo, project);
                assert_eq!(row.ready_to_resume, None);
            }
            assert_eq!(parked_hold_kind(&board), "held");
        };
        assert_no_resume();
        fs::remove_file(offline).unwrap();
        fs::rename(&project, root.join("moved project")).unwrap();
        assert_no_resume();
        write_projects(&root, &[&root]);
        assert_no_resume();
    }

    #[test]
    fn parked_repo_hold_keeps_duplicate_ask_diagnostics() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        hold_on_parked_project(&root);
        let step: Ask = json(
            &root,
            &[
                "step",
                "create",
                "Choose target",
                "--then",
                "Ship",
                "--ticket",
                ROOT,
            ],
        );
        let list = listed_holds(&root);
        assert_eq!(
            list.get(ROOT).unwrap().other_open_ask.as_ref(),
            Some(&step.id)
        );
        let board = parked_board(&root);
        assert!(
            board
                .stale_holds
                .iter()
                .any(|row| row.id == ROOT && row.other_open_ask.as_ref() == Some(&step.id))
        );
        assert_eq!(parked_hold_kind(&board), "asked");
    }

    #[test]
    fn aged_rescope_reports_the_reason_only_at_the_root() {
        #[derive(Deserialize)]
        struct Board {
            stale_holds: Vec<Stale>,
        }
        #[derive(Deserialize)]
        struct Stale {
            id: String,
            reason: String,
            age_minutes: i64,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        run(root, &["hold", ROOT, "--reason", "Check layout"]);
        let stale = || {
            serde_json::from_str::<Board>(&run(root, &["stalled", "--json"]))
                .unwrap()
                .stale_holds
        };
        report(root, "held");
        assert!(stale().is_empty());
        let path = root.join(".git/docket/hold").join(ROOT);
        let mut hold: docket_core::pickup::Hold =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        hold.at = "2000-01-01T00:00:00Z".into();
        serde_json::to_writer(fs::File::create(&path).unwrap(), &hold).unwrap();
        report(root, "stalled");
        let rows = stale();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, ROOT);
        assert_eq!(rows[0].reason, "Check layout");
        assert!(rows[0].age_minutes > 60);
        hold.waits_on = LONE.into();
        serde_json::to_writer(fs::File::create(&path).unwrap(), &hold).unwrap();
        assert!(stale().is_empty());
        hold.waits_on = "rescope".into();
        serde_json::to_writer(fs::File::create(&path).unwrap(), &hold).unwrap();
        assert!(run(root, &["stalled", "--json"]).contains("without a wait target: Check layout"));
        assert_turn(root, "done", "stalled", Some("held"), 0);
        assert!(run(root, &["stalled", "--json"]).contains("without a wait target: Check layout"));
        assert_turn(root, "working", "building", None, 1);
    }

    #[test]
    fn owner_hold_beside_pull_requires_known_terminal_absence() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        run(
            root,
            &[
                "hold",
                ROOT,
                "--waits-on",
                "owner",
                "--reason",
                "Open Filters. You should see Saved.",
            ],
        );
        fs::File::create_new(root.join("pull"))
            .unwrap()
            .write_all(b"branch match")
            .unwrap();
        let flagged =
            || run(root, &["stalled", "--json"]).contains(r#""pull_request_is_the_ask":true"#);
        assert!(!flagged());
        fs::File::create_new(root.join("live")).unwrap();
        assert!(!flagged());
        crate::executable::install(
            &root.join("hc"),
            "#!/bin/sh\necho '{\"terminals\":[]}'\n",
            0o700,
        );
        report(root, "asked");
        assert!(flagged());
    }

    #[test]
    fn trial_is_waiting_not_an_idle_claim() {
        #[derive(Deserialize)]
        struct Ready {
            id: String,
            pickup: String,
            hold: Option<docket_core::pickup::Hold>,
            stale_claim: Option<bool>,
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        fs::File::create_new(root.join("live")).unwrap();
        run(root, &["update", LONE, "--status", "in_progress"]);
        let instruction = "Open Filters. You should see Saved.";
        run(
            root,
            &["hold", LONE, "--waits-on", "owner", "--reason", instruction],
        );
        let json = run(root, &["ready", "--go", "--json"]);
        let rows: Vec<Ready> = serde_json::from_str(&json).unwrap();
        let row = rows.into_iter().find(|r| r.id == LONE).unwrap();
        assert_eq!(row.pickup, "waiting_on_you");
        assert_eq!(row.hold.unwrap().reason, instruction);
        assert!(row.stale_claim.is_none());
        assert!(!run(root, &["ready", "--go", "--unclaimed"]).contains(LONE));
        assert!(!run(root, &["ready", "--json"]).contains(LONE));
    }

    #[test]
    fn december_chain_and_lone_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        assert_eq!(report(root, "stalled").skipped.len(), 2);
        let text = run_human(root, &["stalled"]);
        assert!(text.contains("docket-dnc.37.3 Land integration — build status unknown"));
        assert!(text.contains("docket-dnc.38 Choose an owner — build status unknown"));
        assert_eq!(
            text.lines()
                .filter(|line| line.starts_with("  docket-"))
                .count(),
            0
        );
        assert!(text.ends_with("2 stalled\n"));
        assert_eq!(
            cmd(root)
                .args(["stalled", "extra"])
                .output()
                .unwrap()
                .status
                .code(),
            Some(2)
        );
        run(
            root,
            &[
                "hold",
                ROOT,
                "--reason",
                "Wait for integration",
                "--waits-on",
                "rescope",
            ],
        );
        report(root, "held");
        run(root, &["release", ROOT]);
        run(
            root,
            &[
                "question", "new", "--ticket", ROOT, "--title", "Ship?", "--kind", "confirm",
                "--ask", "Ready?",
            ],
        );
        report(root, "asked");
        fs::File::create_new(root.join("live")).unwrap();
        let live = report(root, "building");
        assert!(
            live.tickets
                .iter()
                .any(|r| r.accounted.terminal.as_deref() == Some("t8"))
        );
        assert!(
            fs::read_to_string(root.join("calls"))
                .unwrap()
                .contains("get t8 --json")
        );
    }
    #[test]
    fn step_precedes_hold_and_review_and_expired_holds_are_not_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        fs::File::create_new(root.join("pull")).unwrap();
        run(
            root,
            &[
                "hold",
                ROOT,
                "--reason",
                "Wait for owner",
                "--waits-on",
                LONE,
            ],
        );
        report(root, "held");
        run(
            root,
            &[
                "step",
                "create",
                "Choose target",
                "--then",
                "Ship",
                "--ticket",
                ROOT,
            ],
        );
        let asked = report(root, "asked");
        assert!(run(root, &["stalled", "--json"]).contains(r#""other_open_ask":"docket-s-"#));
        assert!(asked.tickets.iter().any(|r| {
            r.accounted
                .id
                .as_ref()
                .is_some_and(|s| s.starts_with("docket-s-"))
        }));
        run(root, &["close", LONE, "--reason", "Done"]);
        let hold = root.join(".git/docket/hold").join(ROOT);
        let before = fs::read(&hold).unwrap();
        let json = run(root, &["stalled", "--json"]);
        assert!(!json.contains("\"stalled\""));
        assert_eq!(fs::read(&hold).unwrap(), before);
    }
    #[test]
    fn fixture_pull_accounts_for_entire_chain_not_id_prefixes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        fs::File::create_new(root.join("pull"))
            .unwrap()
            .write_all(b"branch match")
            .unwrap();
        let pulls = report(root, "in_review");
        assert_eq!(pulls.skipped.len(), 1);
        assert!(pulls.tickets.iter().any(|r| r.accounted.pull == Some(7)));
    }

    #[test]
    fn pull_reviews_a_ticket_only_through_branch_title_or_its_file() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        crate::executable::install(
            &root.join("gh"),
            r#"#!/bin/sh
[ "$1 $2" = 'pr list' ] || exit 1
cat listing.json"#,
            0o700,
        );
        let pull = |branch: &str, title: &str, body: &str, files: &str| {
            format!(
                r#"[{{"number":7,"body":"{body}","files":[{files}],"title":"{title}","headRefName":"{branch}","headRefOid":"abcdef1234567890abcdef1234567890abcdef12","baseRefName":"main","url":"https://github.com/demo/alpha/pull/7","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[]}}]"#
            )
        };
        for (listing, kind) in [
            (
                pull("feat/other", "Unrelated", "Tickets: docket-dnc.37.3.", ""),
                "stalled",
            ),
            (
                pull("feat/other", "Unrelated", "See docket-dnc.37.3.", ""),
                "stalled",
            ),
            (
                pull("feat/other", "Ship docket-dnc.37.3", "", ""),
                "in_review",
            ),
            (
                pull(
                    "feat/other",
                    "Docs",
                    "",
                    r#"{"path":"tickets/docket-dnc.37.3.md"}"#,
                ),
                "in_review",
            ),
            (pull("feat/docket-dnc.37.31-index", "", "", ""), "stalled"),
        ] {
            fs::File::create(root.join("listing.json"))
                .unwrap()
                .write_all(listing.as_bytes())
                .unwrap();
            report(root, kind);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn fresh_flock_waiter_stays_building_until_gate_limit_and_works_without_lock() {
        use std::{thread, time::Duration};

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let lock = root.join("gate.lock");
        let mut holder = Command::new("flock")
            .arg(&lock)
            .args(["sleep", "5"])
            .current_dir(root)
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(150));
        let mut waiter = Command::new("flock")
            .arg(&lock)
            .args(["true"])
            .current_dir(root)
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(150));

        let hc = format!(
            "#!/bin/sh\ncase \"$1\" in\nls) echo '{{\"terminals\":[{{\"address\":\"t8\",\"state\":\"live\"}}]}}' ;;\nget) echo '{{\"address\":\"t8\",\"state\":\"live\",\"pid\":{},\"labels\":{{\"ticket\":\"{}\"}},\"status\":{{\"state\":\"working\"}}}}' ;;\n*) exit 1 ;;\nesac\n",
            waiter.id(),
            ROOT
        );
        crate::executable::install(&root.join("hc"), &hc, 0o700);
        let result = report(root, "building");
        assert!(
            result
                .tickets
                .iter()
                .any(|r| r.id == ROOT && r.accounted.kind == "building")
        );

        drop(waiter.kill());
        drop(holder.kill());
        drop(waiter.wait());
        drop(holder.wait());
        drop(fs::remove_file(&lock));

        // Still works cleanly with no lock file present.
        report(root, "building");
    }

    #[derive(Deserialize)]
    struct ReadyPickup {
        id: String,
        pickup: String,
    }

    #[derive(Deserialize)]
    struct UsageLimitBoard {
        board: String,
        needs_attention: Vec<AttentionEntry>,
        tickets: Vec<UsageTicketRow>,
    }

    #[derive(Deserialize)]
    struct AttentionEntry {
        id: String,
        kind: String,
    }

    #[derive(Deserialize)]
    struct UsageTicketRow {
        id: String,
        accounted: UsageAccount,
    }

    #[derive(Deserialize)]
    struct UsageAccount {
        kind: String,
        terminal: Option<String>,
        harness: Option<String>,
        detail: Option<String>,
        reset_at: Option<String>,
    }

    fn remote_call(root: &Path, data: &Path, args: &[&str], payload: &[u8]) -> Vec<u8> {
        let mut command = cmd(root);
        command
            .env("XDG_DATA_HOME", data)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = command.spawn().unwrap();
        child.stdin.take().unwrap().write_all(payload).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        out.stdout
    }

    fn install_usage_hc(
        root: &Path,
        live_list: &str,
        all_list: &str,
        get_json: &str,
        screen_text: &str,
    ) {
        #[derive(serde::Serialize)]
        struct ScreenReply<'a> {
            complete: bool,
            how: &'static str,
            text: &'a str,
        }
        let read_json = serde_json::to_string(&ScreenReply {
            complete: true,
            how: "screen",
            text: screen_text,
        })
        .unwrap();
        let script = format!(
            "#!/bin/sh\ncase \"$1\" in\nls)\n  for a in \"$@\"; do\n    if [ \"$a\" = \"--all\" ]; then\n      printf '%s\\n' '{all_list}'\n      exit 0\n    fi\n  done\n  printf '%s\\n' '{live_list}'\n  ;;\nget)\n  printf '%s\\n' '{get_json}'\n  ;;\nread)\n  printf '%s\\n' '{read_json}'\n  ;;\n*) exit 1 ;;\nesac\n"
        );
        crate::executable::install(&root.join("hc"), &script, 0o700);
    }

    fn install_send_back_fakes(root: &Path, url: &str, head: &str) {
        fs::create_dir_all(root.join("docket")).unwrap();
        writeln!(
            fs::File::create(root.join("docket/config.toml")).unwrap(),
            "repos = [{root:?}]\n[coordinators]\n{root:?} = 't99'"
        )
        .unwrap();
        run(root, &["build-limit", "2", "--owner"]);
        let root_json = serde_json::to_string(&root.to_string_lossy()).unwrap();
        let hc = format!(
            "#!/bin/sh\necho \"$*\" >> calls\ncase \"$1\" in\nls) echo '{{\"terminals\":[{{\"address\":\"t99\",\"state\":\"live\"}}]}}' ;;\nget) echo '{{\"address\":\"t99\",\"name\":\"lead\",\"state\":\"live\",\"cwd\":{root_json},\"labels\":{{\"role\":\"coordinator\"}},\"status\":{{\"state\":\"idle\",\"app\":\"claude-code\"}},\"foreground\":{{\"name\":\"claude\"}}}}' ;;\nsend) echo '{{\"ok\":true}}' ;;\n*) exit 1 ;;\nesac\n"
        );
        crate::executable::install(&root.join("hc"), &hc, 0o700);
        let gh = format!(
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\nhead=$(cat head)\necho '[{{\"number\":7,\"body\":\"Fixes {ROOT}.\",\"files\":[],\"title\":\"Rebuild index\",\"headRefName\":\"feat/{ROOT}-index\",\"headRefOid\":\"'\"$head\"'\",\"baseRefName\":\"main\",\"url\":\"{url}\",\"createdAt\":\"2026-12-13T11:24:38Z\",\"isDraft\":false,\"mergeable\":\"MERGEABLE\",\"statusCheckRollup\":[{{\"name\":\"Tests\",\"conclusion\":\"FAILURE\",\"detailsUrl\":\"https://example.org/tests\"}}]}}]'\n"
        );
        crate::executable::install(&root.join("gh"), &gh, 0o700);
        fs::File::create(root.join("head"))
            .unwrap()
            .write_all(head.as_bytes())
            .unwrap();
    }

    #[test]
    fn sent_back_pull_wakes_coordinator_retires_pull_hold_and_leaves_in_review() {
        let dir = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let run_with_data = |args: &[&str]| {
            let out = cmd(root)
                .env("XDG_DATA_HOME", data.path())
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        let url = "https://github.com/demo/alpha/pull/7";
        let head_a = "abcdef1234567890abcdef1234567890abcdef12";
        let head_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        install_send_back_fakes(root, url, head_a);

        let before_ready: Vec<ReadyPickup> =
            serde_json::from_str(&run_with_data(&["ready", "--go", "--json"])).unwrap();
        assert_eq!(
            before_ready.iter().find(|r| r.id == ROOT).unwrap().pickup,
            "in_review"
        );

        run(
            root,
            &["hold", ROOT, "--reason", "Await merge", "--waits-on", url],
        );
        assert!(root.join(".git/docket/hold").join(ROOT).exists());

        let snap_bytes = remote_call(
            root,
            data.path(),
            &["remote", "snapshot", "--json"],
            br#"{"v":1,"read":"overview","lookup":[]}"#,
        );
        let snap: docket_core::remote::Overview = serde_json::from_slice(&snap_bytes).unwrap();
        let project = &snap.projects[0];
        let pull = &project.sections.pulls.rows.as_ref().unwrap()[0];
        let act_req = docket_core::remote::Request {
            v: 1,
            store: snap.store,
            id: "0123456789abcdef0123456789abcdef".into(),
            project: project.key.clone(),
            target: url.into(),
            version: pull.details.fix_version.clone().unwrap(),
            op: "send_back".into(),
            args: docket_core::remote::Args::Pull {
                url: url.into(),
                head: head_a.into(),
            },
        };
        let act_out = remote_call(
            root,
            data.path(),
            &["remote", "act", "--owner", "--json"],
            &serde_json::to_vec(&act_req).unwrap(),
        );
        let act_text = String::from_utf8(act_out).unwrap();
        assert!(act_text.contains("\"confirmed\""), "{act_text}");

        let calls = fs::read_to_string(root.join("calls")).unwrap();
        assert!(
            calls.contains(&format!(
                "send --json --if idle t99 [docket] alpha #7 sent back: checks failed: Tests at abcdef1. Run: docket pull sent-back {url}"
            )),
            "{calls}"
        );
        assert!(!root.join(".git/docket/hold").join(ROOT).exists());

        let after_ready: Vec<ReadyPickup> =
            serde_json::from_str(&run_with_data(&["ready", "--go", "--json"])).unwrap();
        assert_eq!(
            after_ready.iter().find(|r| r.id == ROOT).unwrap().pickup,
            "unclaimed"
        );
        let after_stalled: Report =
            serde_json::from_str(&run_with_data(&["stalled", "--json"])).unwrap();
        assert_eq!(
            after_stalled
                .tickets
                .iter()
                .find(|r| r.id == ROOT)
                .unwrap()
                .accounted
                .kind,
            "stalled"
        );

        fs::File::create(root.join("head"))
            .unwrap()
            .write_all(head_b.as_bytes())
            .unwrap();
        let repushed: Vec<ReadyPickup> =
            serde_json::from_str(&run_with_data(&["ready", "--go", "--json"])).unwrap();
        assert_eq!(
            repushed.iter().find(|r| r.id == ROOT).unwrap().pickup,
            "in_review"
        );
    }

    #[test]
    fn stalled_reports_usage_limit_stops_for_pi_agy_and_codex() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);

        for (live_list, all_list, get_json, screen, terminal, harness, needle, reset_at) in [
            (
                r#"{"terminals":[{"address":"t8","state":"live"}]}"#,
                r#"{"terminals":[{"address":"t8","state":"live"}]}"#,
                format!(
                    r#"{{"address":"t8","state":"live","labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"pi"}}}}"#
                ),
                "Working on ticket...\nError: HTTP 429 Too Many Requests: monthly allowance exceeded. Resets at 2026-12-19T00:00:00Z\nIf this looks like a pi bug, use /bug to report it.\n────────\n────────\n(google-ai-ultra) gemini-4-neon • high\n",
                "t8",
                "pi",
                "429",
                Some("2026-12-19T00:00:00Z"),
            ),
            (
                r#"{"terminals":[]}"#,
                r#"{"terminals":[{"address":"t9","state":"finished"}]}"#,
                format!(
                    r#"{{"address":"t9","state":"finished","finished_ms":1797600000000,"labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"agy"}}}}"#
                ),
                "Individual quota reached\nResets at 2026-12-18T22:00:00Z\n> Upgrade\n  Buy top-up credits\n  Not now\n────────\n────────\nauto · Gemini 4 Neon · high\n",
                "t9",
                "agy",
                "Individual quota reached",
                Some("2026-12-18T22:00:00Z"),
            ),
            (
                r#"{"terminals":[]}"#,
                r#"{"terminals":[{"address":"t10","state":"finished"}]}"#,
                format!(
                    r#"{{"address":"t10","state":"finished","finished_ms":1797600005000,"labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"codex"}}}}"#
                ),
                "You have hit your usage limit. Try again at 2026-12-18T23:00:00Z.\n",
                "t10",
                "codex",
                "usage limit",
                Some("2026-12-18T23:00:00Z"),
            ),
        ] {
            install_usage_hc(root, live_list, all_list, &get_json, screen);
            let parsed: UsageLimitBoard =
                serde_json::from_str(&run(root, &["stalled", "--json"])).unwrap();
            assert_eq!(parsed.board, "work");
            let row = parsed.tickets.iter().find(|r| r.id == ROOT).unwrap();
            assert_eq!(row.accounted.kind, "usage_limit");
            assert_eq!(row.accounted.terminal.as_deref(), Some(terminal));
            assert_eq!(row.accounted.harness.as_deref(), Some(harness));
            assert!(row.accounted.detail.as_deref().unwrap().contains(needle));
            assert_eq!(row.accounted.reset_at.as_deref(), reset_at);
            assert!(
                parsed
                    .needs_attention
                    .iter()
                    .any(|item| item.id == ROOT && item.kind == "usage_limit")
            );
        }
    }

    #[test]
    fn stalled_keeps_unknown_terminal_screens_and_quota_holds_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);

        install_usage_hc(
            root,
            r#"{"terminals":[{"address":"t11","state":"live"}]}"#,
            r#"{"terminals":[{"address":"t11","state":"live"}]}"#,
            &format!(
                r#"{{"address":"t11","state":"live","labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"pi"}}}}"#
            ),
            "Tests failed: 2 assertions did not match.\n",
        );
        report(root, "build_error");

        install_usage_hc(
            root,
            r#"{"terminals":[]}"#,
            r#"{"terminals":[{"address":"t12","state":"finished"}]}"#,
            &format!(
                r#"{{"address":"t12","state":"finished","finished_ms":1797600010000,"labels":{{"ticket":"{ROOT}"}},"status":{{"state":"done","app":"pi"}}}}"#
            ),
            "Done.\n",
        );
        report(root, "stalled");

        install_usage_hc(
            root,
            r#"{"terminals":[]}"#,
            r#"{"terminals":[{"address":"t9","state":"finished"}]}"#,
            &format!(
                r#"{{"address":"t9","state":"finished","finished_ms":1797600000000,"labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"agy"}}}}"#
            ),
            "Individual quota reached\nResets at 2099-01-01T00:00:00Z\n",
        );
        run(
            root,
            &[
                "hold",
                ROOT,
                "--reason",
                "Waiting for quota reset",
                "--waits-on",
                "condition:quota",
                "--reset-at",
                "2099-01-01T00:00:00Z",
            ],
        );
        report(root, "held");
    }
}
