mod board_fixture;
mod executable;
mod support;

#[cfg(test)]
mod tests {
    use super::{board_fixture::move_card, executable::install};
    use docket_core::column::{Actor, Event, Run};
    use serde::{Deserialize, de::DeserializeOwned};
    use std::{
        fs,
        io::Write as _,
        path::{Path, PathBuf},
        process::Command,
    };

    const ROOT: &str = "docket-dnc.37.3";
    const LONE: &str = "docket-dnc.38";
    const NEXT: &str = "docket-dnc.39";
    const PULL: &str = "https://github.com/demo/alpha/pull/7";

    #[derive(Debug, Deserialize)]
    struct Board {
        #[serde(rename = "board")]
        availability: String,
        tickets: Vec<Row>,
        skipped: Vec<String>,
        unreported: Option<Vec<ReportFile>>,
        unreported_reason: Option<String>,
        needs_attention: Vec<Attention>,
        skipped_builds: Vec<Attention>,
        finished_epics: Vec<Epic>,
        needs_design: Vec<Design>,
        #[serde(default)]
        slot_waits: Vec<Slot>,
    }

    impl Board {
        fn row(&self, id: &str) -> Option<&Row> {
            self.tickets.iter().find(|row| row.id == id)
        }
        fn account(&self, id: &str) -> &Accounted {
            &self
                .row(id)
                .unwrap_or_else(|| panic!("missing {id}: {self:?}"))
                .accounted
        }
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct ReportFile {
        id: String,
        report: PathBuf,
    }

    #[derive(Debug, Deserialize)]
    struct Attention {
        id: String,
        kind: String,
        terminal: Option<String>,
        reason: Option<String>,
    }

    #[derive(Debug, Deserialize)]
    struct Epic {
        id: String,
        children: usize,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Design {
        id: String,
        why: String,
    }

    #[derive(Debug, Deserialize)]
    struct Row {
        id: String,
        accounted: Accounted,
        send_back: Option<SendBack>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct SendBack {
        question: String,
        reviewed: String,
    }

    #[derive(Debug, Deserialize)]
    struct Accounted {
        kind: String,
        terminal: Option<String>,
        ticket: Option<String>,
        reason: Option<String>,
        id: Option<String>,
        pull: Option<u64>,
        harness: Option<String>,
        detail: Option<String>,
        reset_at: Option<String>,
    }

    #[derive(Debug, Deserialize)]
    struct Capacity {
        running: Option<usize>,
        repo_running: Option<usize>,
        remaining: Option<usize>,
        status: String,
        ids: Option<Vec<String>>,
        next: Vec<String>,
        granted: Vec<Slot>,
        waiting: Vec<Slot>,
    }

    #[derive(Debug, Deserialize)]
    struct Slot {
        ticket: String,
    }

    #[derive(Deserialize)]
    struct Filed {
        id: String,
    }

    fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) {
        fs::File::create(path)
            .unwrap()
            .write_all(bytes.as_ref())
            .unwrap();
    }

    fn cmd(root: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("XDG_DATA_HOME", root)
            .env("HC_TERMINAL_ID", "t42");
        command
    }

    fn run(root: &Path, args: &[&str]) -> Vec<u8> {
        let output = cmd(root).args(args).arg("--json").output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        output.stdout
    }

    fn read<T: DeserializeOwned>(root: &Path, args: &[&str]) -> T {
        serde_json::from_slice(&run(root, args)).unwrap()
    }

    fn human(root: &Path) -> String {
        let mut script = Command::new("script");
        #[cfg(target_os = "macos")]
        script.args(["-q", "/dev/null", env!("CARGO_BIN_EXE_docket"), "stalled"]);
        #[cfg(not(target_os = "macos"))]
        script.args(["-qec", "\"$DOCKET\" stalled", "/dev/null"]);
        let output = script
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("XDG_DATA_HOME", root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("DOCKET", env!("CARGO_BIN_EXE_docket"))
            .env("SHELL", "/bin/sh")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .replace("\r\n", "\n")
    }

    fn stalled(root: &Path) -> Board {
        read(root, &["stalled"])
    }

    fn capacity(root: &Path) -> Capacity {
        read(root, &["capacity"])
    }

    fn ready(root: &Path) -> Vec<String> {
        read::<Vec<Filed>>(root, &["ready"])
            .into_iter()
            .map(|row| row.id)
            .collect()
    }

    fn write_ticket(root: &Path, id: &str, kind: &str, parent: &str, blocker: &str, labels: &str) {
        write(
            root.join(format!("tickets/{id}.md")),
            include_str!("../../docket-core/tests/fixtures/complete.ticket")
                .replace("test-1", id)
                .replace("type: task", &format!("type: {kind}"))
                .replace("parent: null", &format!("parent: {parent}"))
                .replace("blocked_by: []", &format!("blocked_by: [{blocker}]"))
                .replace("labels: []", &format!("labels: [{labels}]")),
        );
    }

    fn schedule(root: &Path, id: &str) {
        move_card(root, id, Actor::Owner, Event::Schedule, Run::Idle);
    }

    fn start(root: &Path, id: &str) {
        move_card(root, id, Actor::Coordinator, Event::PickUp, Run::Running);
    }

    fn review(root: &Path, id: &str) {
        start(root, id);
        move_card(root, id, Actor::Worker, Event::HandOff, Run::HandedOff);
    }

    fn wait(root: &Path, id: &str, reason: &str, target: Option<&str>) {
        let mut args = vec!["column", "wait", id, "--reason", reason];
        if let Some(target) = target {
            args.extend(["--waits-on", target]);
        }
        run(root, &args);
    }

    fn step(root: &Path, id: &str) -> String {
        read::<Filed>(
            root,
            &[
                "step",
                "create",
                "Connect display",
                "--then",
                "Verify",
                "--ticket",
                id,
            ],
        )
        .id
    }

    fn forge_listing(root: &Path, value: &str) {
        write(root.join("listing.json"), value);
    }

    fn pull(branch: &str, title: &str, body: &str, files: &str) -> String {
        format!(
            r#"[{{"number":7,"url":"{PULL}","headRefName":"{branch}","headRefOid":"abcdef1234567890abcdef1234567890abcdef12","baseRefName":"main","title":"{title}","body":"{body}","files":[{files}],"createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[]}}]"#
        )
    }

    fn fixture(root: &Path) {
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        run(root, &["init", "--prefix", "docket"]);
        run(root, &["build-limit", "2", "--owner"]);
        install(
            &root.join("gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\n[ -f listing.json ] || exit 1\ncat listing.json\n",
            0o700,
        );
        install(
            &root.join("hc"),
            r#"#!/bin/sh
[ -f live ] || exit 1
printf '%s\n' "$*" >> calls
case "$1" in
ls) echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
get) echo '{"address":"t8","state":"live","labels":{"ticket":"docket-dnc.37.3"},"status":{"state":"working"}}' ;;
*) exit 1 ;;
esac
"#,
            0o700,
        );
        assert!(
            Command::new("git")
                .args([
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/demo/alpha.git"
                ])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        for (id, blocker) in [
            (ROOT, ""),
            (LONE, ""),
            (NEXT, ROOT),
            ("docket-dnc.40", NEXT),
            ("docket-dnc.41", "docket-dnc.40"),
            ("docket-dnc.42", "docket-dnc.41"),
            ("docket-dnc.43", "docket-dnc.42"),
        ] {
            write_ticket(root, id, "task", "null", blocker, "");
            schedule(root, id);
            if !blocker.is_empty() {
                wait(root, id, "Await dependency", Some(blocker));
            }
        }
    }

    #[test]
    fn unreadable_historical_hold_does_not_hide_a_live_build_or_override_a_saved_wait() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        forge_listing(root, "[]");
        install_turns(root, "");
        assert!(capacity(root).next.iter().any(|id| id == ROOT));
        let path = root.join(".git/docket/hold").join(ROOT);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let unreadable = b"{\"future_field\":true}";
        write(&path, unreadable);
        wait(root, ROOT, "Await another check", None);
        assert_eq!(ready(root), [LONE]);
        let held = stalled(root);
        assert_eq!(
            held.account(ROOT).reason.as_deref(),
            Some("Await another check")
        );
        assert_eq!(held.account(ROOT).kind, "held");
        assert!(!human(root).contains(ROOT));
        assert_eq!(capacity(root).next, [LONE]);
        install_turns(root, "working");
        let working = capacity(root);
        assert_eq!(working.running, Some(1));
        assert_eq!(working.ids.unwrap(), [ROOT]);
        assert_eq!(fs::read(path).unwrap(), unreadable);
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
            write_ticket(root, id, kind, parent, "", "");
        }
        for id in ["docket-y", "docket-z"] {
            schedule(root, id);
        }
        install(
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
*) exit 1 ;;
esac
"#,
            0o700,
        );
        forge_listing(root, "[]");
    }

    #[test]
    fn children_keep_saved_ready_and_slots_after_their_task_parent_closes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        install_turns(root, "");
        forge_listing(root, "[]");
        run(root, &["build-limit", "5", "--owner"]);
        let parent = "docket-parent";
        let children = ["docket-parent.1", "docket-parent.2"];
        write_ticket(root, parent, "task", "null", "", "");
        schedule(root, parent);
        for child in children {
            write_ticket(root, child, "task", parent, "", "");
            schedule(root, child);
        }
        run(root, &["close", parent, "--reason", "Parent work finished"]);
        let saved_ready = ready(root);
        assert!(
            children
                .iter()
                .all(|child| saved_ready.iter().any(|id| id == child))
        );
        let granted = capacity(root);
        assert!(
            children
                .iter()
                .all(|child| granted.next.iter().any(|id| id == child))
        );
        wait(root, children[0], "Pause for check", None);
        move_card(root, children[1], Actor::Owner, Event::PutAside, Run::Idle);
        let after = capacity(root);
        assert!(
            children
                .iter()
                .all(|child| after.next.iter().all(|id| id != child))
        );
    }

    #[test]
    fn scoped_conflict_returns_only_that_initiative_to_repo() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        scoped_fixture(root);
        write(root.join("conflict"), "");
        let scoped: Vec<Filed> = read(root, &["ready", "--scope", "repo"]);
        assert!(scoped.iter().any(|entry| entry.id == ROOT));
        assert!(scoped.iter().all(|entry| entry.id != LONE));
        start(root, ROOT);
        start(root, LONE);
        let board: Board = read(root, &["stalled", "--scope", "repo"]);
        assert_eq!(board.account(ROOT).kind, "stalled");
        assert!(board.row(LONE).is_none());
    }

    #[test]
    fn scoped_queues_share_one_observation_and_keep_repo_slot_order() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        scoped_fixture(root);
        let scopes = [
            ("docket-a", vec![ROOT]),
            ("docket-b", vec![LONE]),
            ("repo", vec!["docket-y", "docket-z"]),
        ];
        let mut calls = String::new();
        for (scope, expected) in &scopes {
            let rows: Vec<Filed> = read(root, &["ready", "--scope", scope]);
            assert!(
                rows.iter()
                    .map(|entry| entry.id.as_str())
                    .eq(expected.iter().copied()),
                "{scope}"
            );
            calls.push_str("ls\n");
            assert_eq!(fs::read_to_string(root.join("calls")).unwrap(), calls);
        }
        run(root, &["build-limit", "1", "--owner"]);
        let machine = capacity(root);
        assert_eq!(machine.granted.len(), 1);
        assert_eq!(machine.waiting.len(), 3);
        // The scoped diagnostics filter the existing line; they do not allocate slots.
        for (scope, belongs) in scopes {
            let board: Board = read(root, &["stalled", "--scope", scope]);
            let mut expected: Vec<_> = machine
                .waiting
                .iter()
                .filter(|entry| belongs.contains(&entry.ticket.as_str()))
                .map(|entry| entry.ticket.as_str())
                .collect();
            let mut observed: Vec<_> = board
                .slot_waits
                .iter()
                .map(|entry| entry.ticket.as_str())
                .collect();
            expected.sort_unstable();
            observed.sort_unstable();
            assert_eq!(observed, expected, "{scope}");
        }
        for invalid in ["docket-a.1", ROOT, "docket-missing", "bad scope"] {
            let result = cmd(root)
                .args(["ready", "--scope", invalid])
                .output()
                .unwrap();
            assert!(!result.status.success(), "{invalid}: {result:?}");
        }
    }

    #[test]
    fn board_distinguishes_finished_epics_design_and_accounted_dependencies() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let epic = "docket-abc";
        let parent = "docket-abc.1";
        let child = "docket-abc.1.1";
        write_ticket(root, epic, "epic", "null", "", "");
        write_ticket(root, parent, "task", epic, "", "");
        write_ticket(root, child, "task", parent, "", "");
        run(root, &["close", parent, "--reason", "Done"]);
        write_ticket(root, ROOT, "task", "null", child, "");
        wait(root, ROOT, "Await the child card", Some(child));
        write_ticket(root, LONE, "task", "null", "", "design");
        let result = stalled(root);
        assert!(result.finished_epics.is_empty());
        assert_eq!(result.availability, "work");
        assert_eq!(
            result.needs_design,
            [Design {
                id: LONE.into(),
                why: "missing".into()
            }]
        );
        assert_eq!(result.account(ROOT).ticket.as_deref(), Some(child));
        assert_eq!(result.account(ROOT).kind, "blocked_by");
        run(root, &["close", child, "--reason", "Done"]);
        run(root, &["column", "clear", ROOT]);
        let finished = stalled(root);
        assert_eq!(finished.finished_epics[0].id, epic);
        assert_eq!(finished.finished_epics[0].children, 1);
        let scoped: Board = read(root, &["stalled", "--scope", epic]);
        assert_eq!(scoped.finished_epics[0].id, epic);
        assert_eq!(scoped.needs_design, []);
        assert!(scoped.tickets.is_empty());
    }

    fn report_file(root: &Path, name: &str, branch: &str, terminal: &str) -> PathBuf {
        let folder = root.canonicalize().unwrap().join("builds").join(ROOT);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join(name);
        write(
            folder.join("loop.md"),
            format!(
                "- Branch: {branch}\n- Terminal: {terminal}\n- Report: {}\n",
                path.display()
            ),
        );
        path
    }

    #[test]
    fn scoped_report_reminder_has_one_owner() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        scoped_fixture(root);
        start(root, ROOT);
        let report = report_file(root, "report.md", "feat/unpublished", "t8");
        write(report, "# Report");
        for scope in ["docket-a", "docket-b", "repo"] {
            let board: Board = read(root, &["stalled", "--scope", scope]);
            let expected = (scope == "docket-a").then_some(ROOT);
            assert!(
                board
                    .unreported
                    .unwrap()
                    .iter()
                    .map(|entry| entry.id.as_str())
                    .eq(expected),
                "{scope}"
            );
        }
    }

    const STOPPED: &str = r#"#!/bin/sh
case "$2" in
--json) echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
--all) echo '{"terminals":[{"address":"t8","state":"finished"},{"address":"peer/t8","state":"live","status":"idle"}]}' ;;
t8) echo '{"address":"t8","state":"live","labels":{"ticket":"docket-dnc.37.3"},"status":{"state":"done"}}' ;;
esac
"#;

    #[test]
    fn reports_require_a_stopped_terminal_and_an_unpublished_current_round() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        start(root, ROOT);
        let absent = stalled(root);
        assert!(absent.unreported.is_none());
        assert_eq!(
            absent.unreported_reason.as_deref(),
            Some("Terminals were not read.")
        );
        let report = report_file(root, "report-r2.md", "feat/unpublished", "t8");
        write(report.with_file_name("report.md"), "Old round");
        install(&root.join("hc"), STOPPED, 0o700);
        let failed = stalled(root);
        assert!(failed.needs_attention.is_empty());
        assert_eq!(
            failed.skipped_builds[0].reason.as_deref(),
            Some("Pull request read skipped.")
        );
        forge_listing(root, "[]");
        let ready = stalled(root);
        assert_eq!(ready.unreported.unwrap(), []);
        assert!(ready.skipped_builds.is_empty());
        let stop = &ready.needs_attention[0];
        assert_eq!(stop.id, ROOT);
        assert_eq!(stop.kind, "turn_ended");
        assert_eq!(stop.terminal.as_deref(), Some("t8"));
        write(&report, "Current round");
        assert_eq!(
            stalled(root).unreported.unwrap(),
            [ReportFile {
                id: ROOT.into(),
                report: report.clone()
            }]
        );
        fs::remove_file(&report).unwrap();
        std::os::unix::fs::symlink(report.with_file_name("report.md"), &report).unwrap();
        assert_eq!(stalled(root).unreported.unwrap(), []);
        fs::remove_file(&report).unwrap();
        write(&report, "Current round");
        report_file(root, "report-r2.md", "feat/unpublished", "peer/t8");
        assert_eq!(stalled(root).unreported.unwrap(), []);
        report_file(root, "report-r2.md", "feat/published", "t8");
        forge_listing(root, &pull("feat/published", "Report", "", ""));
        assert_eq!(stalled(root).unreported.unwrap(), []);
    }

    #[test]
    fn research_send_back_accounts_for_the_reviewed_report() {
        use docket_core::question::{
            Action, Questions,
            review::{Comment, Decision, Verdict},
        };
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        write_ticket(root, ROOT, "task", "null", "", "wayfinder:research");
        start(root, ROOT);
        install(&root.join("hc"), STOPPED, 0o700);
        forge_listing(root, "[]");
        let report = report_file(root, "report.md", "feat/unpublished", "t8");
        let relative = format!("builds/{ROOT}/report.md");
        write(&report, "# Findings");
        let note = "notes/research/details.md";
        fs::create_dir_all(root.join("notes/research")).unwrap();
        write(root.join(note), "# Details");
        let before = stalled(root);
        assert!(before.row(ROOT).unwrap().send_back.is_none());
        assert_eq!(
            before.unreported.unwrap(),
            [ReportFile {
                id: ROOT.into(),
                report
            }]
        );
        let filed: Filed = read(
            root,
            &[
                "review", "report", ROOT, "--note", note, "--note", &relative,
            ],
        );
        let store = Questions::open(root).unwrap();
        store
            .respond(
                &store.show(&filed.id).unwrap(),
                Action::Review(Verdict {
                    decision: Decision::SendBack,
                    next: None,
                    comments: vec![Comment {
                        note: relative.clone(),
                        section: String::new(),
                        text: "Check the sample.".into(),
                    }],
                }),
            )
            .unwrap();
        let after = stalled(root);
        assert_eq!(after.needs_attention[0].id, ROOT);
        assert_eq!(after.needs_attention[0].kind, "turn_ended");
        assert_eq!(
            after.row(ROOT).unwrap().send_back.as_ref(),
            Some(&SendBack {
                question: filed.id,
                reviewed: relative
            })
        );
        assert_eq!(after.unreported.unwrap(), []);
        assert!(ready(root).iter().all(|id| id != ROOT));
        let revised = report_file(root, "report-r2.md", "feat/unpublished", "t8");
        write(&revised, "# Updated findings");
        assert_eq!(
            stalled(root).unreported.unwrap(),
            [ReportFile {
                id: ROOT.into(),
                report: revised
            }]
        );
    }

    #[test]
    fn absent_herdr_does_not_reoffer_claims_as_board_work() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        for id in [ROOT, LONE] {
            start(root, id);
        }
        assert_eq!(ready(root), Vec::<String>::new());
        assert_eq!(stalled(root).availability, "empty");
        fs::remove_file(root.join("hc")).unwrap();
        let capacity = capacity(root);
        assert_eq!(
            (capacity.running, capacity.repo_running, capacity.remaining),
            (None, None, None)
        );
        assert_eq!(capacity.status, "running count unknown");
    }

    #[test]
    fn stripped_path_finds_the_user_client_on_linux_and_mac() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let bin = root.join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::rename(root.join("hc"), bin.join("hc")).unwrap();
        write(root.join("live"), "");
        let capacity = capacity(root);
        if cfg!(any(target_os = "linux", target_os = "macos")) {
            assert_eq!(capacity.running, Some(1));
            assert_eq!(capacity.ids.unwrap(), [ROOT]);
        } else {
            assert_eq!(capacity.status, "running count unknown");
        }
    }

    fn install_turns(root: &Path, states: &str) {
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
            replies.push(format!(r#"t{i}) echo '{{"address":"t{i}","state":"{life}","labels":{{"ticket":"{ROOT}","scratch":"{scratch}","role":"{role}"}},"status":{native}}}' ;;"#));
        }
        let script = format!(
            "#!/bin/sh\ncase \"$2\" in\n--json) echo '{{\"terminals\":[{}]}}' ;;\n{}\nesac\n",
            entries.join(","),
            replies.join("\n")
        );
        install(&root.join("hc"), &script, 0o700);
    }

    #[test]
    fn review_without_a_terminal_is_not_reoffered_when_forge_evidence_changes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        install_turns(root, "");
        review(root, ROOT);
        let path = root.join(format!("tickets/{ROOT}.column.json"));
        let saved = fs::read(&path).unwrap();
        for (listing, reviewing, readable) in [
            (
                pull("feat/docket-dnc.37.3-index", "Review", "", ""),
                true,
                true,
            ),
            ("[]".into(), false, true),
            (
                pull("feat/unrelated", "Other work", "See docket-dnc.37.3.", ""),
                false,
                true,
            ),
            ("invalid".into(), false, false),
        ] {
            forge_listing(root, &listing);
            let board = stalled(root);
            assert_eq!(board.row(ROOT).is_some(), reviewing);
            if reviewing {
                assert_eq!(board.account(ROOT).kind, "in_review");
            }
            assert_eq!(board.skipped.is_empty(), readable);
            assert_eq!(ready(root), [LONE]);
            assert_eq!(fs::read(&path).unwrap(), saved);
        }
    }

    #[test]
    fn review_frees_the_first_slot_for_the_next_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        install_turns(root, "");
        forge_listing(root, "[]");
        run(root, &["build-limit", "1", "--owner"]);
        run(root, &["update", ROOT, "--priority", "0"]);
        assert_eq!(capacity(root).next, [ROOT]);
        review(root, ROOT);
        forge_listing(root, &pull("feat/docket-dnc.37.3-index", "Review", "", ""));
        assert_eq!(stalled(root).account(ROOT).kind, "in_review");
        assert_eq!(ready(root), [LONE]);
        assert_eq!(capacity(root).next, [LONE]);
    }

    #[test]
    fn build_turns_agree_across_commands() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        start(root, ROOT);
        forge_listing(root, "[]");
        for (states, kind, running) in [
            ("done", "turn_ended", 0),
            ("idle", "turn_ended", 0),
            ("blocked", "build_blocked", 0),
            ("error", "build_error", 0),
            ("working", "building", 1),
            ("none", "building", 1),
            ("finished", "stalled", 0),
            ("scratch", "stalled", 0),
            ("chat", "stalled", 0),
            ("chat working", "building", 1),
            ("done scratch", "turn_ended", 0),
            ("done working", "building", 1),
            ("working working", "building", 1),
        ] {
            install_turns(root, states);
            let board = stalled(root);
            assert_eq!(board.account(ROOT).kind, kind, "{states}: {board:?}");
            assert_eq!(ready(root), [LONE], "{states}");
            let capacity = capacity(root);
            assert_eq!(
                (capacity.running, capacity.repo_running),
                (Some(running), Some(running)),
                "{states}: {capacity:?}"
            );
            assert!(capacity.next.iter().all(|id| id != ROOT));
        }
    }

    #[test]
    fn explicit_waits_account_for_stopped_turns_but_do_not_hide_live_builds() {
        for kind in ["question", "step", "wait", "pull"] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            fixture(root);
            forge_listing(root, "[]");
            let expected = match kind {
                "question" => {
                    let asked: Filed = read(
                        root,
                        &[
                            "question", "new", "--ticket", ROOT, "--title", "Ship?", "--kind",
                            "confirm", "--ask", "Ready?",
                        ],
                    );
                    wait(root, ROOT, "Await answer", Some(&asked.id));
                    "asked"
                }
                "step" => {
                    wait(root, ROOT, "Try the layout", Some(&step(root, ROOT)));
                    "asked"
                }
                "wait" => {
                    wait(root, ROOT, "Wait for integration", None);
                    "held"
                }
                _ => {
                    review(root, ROOT);
                    forge_listing(root, &pull("feat/docket-dnc.37.3-index", "Review", "", ""));
                    "in_review"
                }
            };
            for state in ["done", "blocked", "error"] {
                install_turns(root, state);
                assert_eq!(stalled(root).account(ROOT).kind, expected, "{kind} {state}");
            }
            install_turns(root, "working");
            assert_eq!(stalled(root).account(ROOT).kind, "building", "{kind}");
            assert_eq!(capacity(root).running, Some(1));
        }
    }

    #[test]
    fn trial_is_waiting_not_an_idle_claim() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        install_turns(root, "");
        start(root, LONE);
        let id = step(root, LONE);
        wait(root, LONE, "Try the layout", Some(&id));
        let diagnostics = stalled(root);
        assert_eq!(diagnostics.account(LONE).kind, "asked");
        assert_eq!(diagnostics.account(LONE).id.as_deref(), Some(id.as_str()));
        assert_eq!(ready(root), [ROOT]);
    }

    #[test]
    fn december_chain_and_lone_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        let cold = stalled(root);
        assert_eq!(cold.skipped.len(), 2);
        assert!(cold.row(ROOT).is_none());
        assert!(cold.row(LONE).is_none());
        assert_eq!(cold.account(NEXT).ticket.as_deref(), Some(ROOT));
        assert_eq!(cold.account("docket-dnc.40").ticket.as_deref(), Some(NEXT));
        let text = human(root);
        assert!(text.contains("Terminals were not read."));
        assert!(text.ends_with("0 stuck\n"));
        assert_eq!(
            cmd(root)
                .args(["stalled", "extra"])
                .output()
                .unwrap()
                .status
                .code(),
            Some(2)
        );
        wait(root, ROOT, "Wait for integration", None);
        assert_eq!(stalled(root).account(ROOT).kind, "held");
        run(root, &["column", "clear", ROOT]);
        let asked: Filed = read(
            root,
            &[
                "question", "new", "--ticket", ROOT, "--title", "Ship?", "--kind", "confirm",
                "--ask", "Ready?",
            ],
        );
        assert_eq!(
            stalled(root).account(ROOT).id.as_deref(),
            Some(asked.id.as_str())
        );
        write(root.join("live"), "");
        assert_eq!(stalled(root).account(ROOT).terminal.as_deref(), Some("t8"));
        assert!(
            fs::read_to_string(root.join("calls"))
                .unwrap()
                .contains("get t8 --json")
        );
    }

    #[test]
    fn step_precedes_saved_wait_and_reads_do_not_change_the_record() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        review(root, ROOT);
        forge_listing(root, &pull("feat/docket-dnc.37.3-index", "Review", "", ""));
        assert_eq!(stalled(root).account(ROOT).kind, "in_review");
        wait(root, ROOT, "Check layout", None);
        assert_eq!(stalled(root).account(ROOT).kind, "held");
        let id = step(root, ROOT);
        let path = root.join(format!("tickets/{ROOT}.column.json"));
        let before = fs::read(&path).unwrap();
        assert_eq!(stalled(root).account(ROOT).id.as_deref(), Some(id.as_str()));
        assert_eq!(fs::read(path).unwrap(), before);
    }

    #[test]
    fn fixture_pull_accounts_for_a_saved_review_and_its_waiting_chain() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        review(root, ROOT);
        forge_listing(
            root,
            &pull(
                "feat/docket-dnc.37.3-index",
                "Review",
                "See docket-dnc.380.",
                "",
            ),
        );
        let board = stalled(root);
        assert_eq!(board.skipped.len(), 1);
        assert_eq!(board.account(ROOT).pull, Some(7));
        assert_eq!(board.account(NEXT).ticket.as_deref(), Some(ROOT));
        assert_eq!(board.account("docket-dnc.40").ticket.as_deref(), Some(NEXT));
        assert!(board.row("docket-dnc.380").is_none());
    }

    #[test]
    fn pull_reviews_a_ticket_only_through_branch_or_tickets_line() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        review(root, ROOT);
        for (listing, matches) in [
            (pull("feat/docket-dnc.37.3-index", "Review", "", ""), true),
            (
                pull("feat/other", "Unrelated", "Tickets: docket-dnc.37.3.", ""),
                true,
            ),
            (
                pull("feat/other", "Unrelated", "See docket-dnc.37.3.", ""),
                false,
            ),
            (pull("feat/other", "Ship docket-dnc.37.3", "", ""), false),
            (
                pull(
                    "feat/other",
                    "Docs",
                    "",
                    r#"{"path":"tickets/docket-dnc.37.3.md"}"#,
                ),
                false,
            ),
            (
                pull("feat/docket-dnc.37.31-index", "Unrelated", "", ""),
                false,
            ),
        ] {
            forge_listing(root, &listing);
            let board = stalled(root);
            assert_eq!(
                board.row(ROOT).map(|row| row.accounted.kind.as_str()),
                matches.then_some("in_review"),
                "{listing}: {board:?}"
            );
            assert_eq!(ready(root), [LONE]);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn fresh_flock_waiter_stays_building_until_gate_limit_and_works_without_lock() {
        use std::{
            io::{BufRead, BufReader},
            process::Stdio,
        };
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        start(root, ROOT);
        let lock = root.join("gate.lock");
        let mut holder = Command::new("flock")
            .arg(&lock)
            .args(["sh", "-c", "echo acquired; read -r stop"])
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut acquired = String::new();
        BufReader::new(holder.stdout.take().unwrap())
            .read_line(&mut acquired)
            .unwrap();
        assert_eq!(acquired.trim(), "acquired");
        let mut waiter = Command::new("flock")
            .arg(&lock)
            .arg("true")
            .current_dir(root)
            .spawn()
            .unwrap();
        let hc = format!(
            "#!/bin/sh\ncase \"$1\" in\nls) echo '{{\"terminals\":[{{\"address\":\"t8\",\"state\":\"live\"}}]}}' ;;\nget) echo '{{\"address\":\"t8\",\"state\":\"live\",\"pid\":{},\"labels\":{{\"ticket\":\"{ROOT}\"}},\"status\":{{\"state\":\"working\"}}}}' ;;\n*) exit 1 ;;\nesac\n",
            waiter.id()
        );
        install(&root.join("hc"), &hc, 0o700);
        let during = stalled(root);
        writeln!(holder.stdin.take().unwrap(), "release").unwrap();
        assert!(holder.wait().unwrap().success());
        assert!(waiter.wait().unwrap().success());
        fs::remove_file(lock).unwrap();
        assert_eq!(during.account(ROOT).kind, "building");
        assert_eq!(stalled(root).account(ROOT).kind, "building");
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
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> usage-calls\ncase \"$1\" in\nls)\n  for a in \"$@\"; do\n    if [ \"$a\" = \"--all\" ]; then\n      printf '%s\\n' '{all_list}'\n      exit 0\n    fi\n  done\n  printf '%s\\n' '{live_list}'\n  ;;\nget)\n  printf '%s\\n' '{get_json}'\n  ;;\nread)\n  printf '%s\\n' '{read_json}'\n  ;;\n*) exit 1 ;;\nesac\n"
        );
        install(&root.join("hc"), &script, 0o700);
    }

    #[test]
    fn stalled_reports_usage_limit_stops_for_pi_agy_and_codex() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        start(root, ROOT);
        for (finished, terminal, harness, screen, needle, reset_at) in [
            (
                false,
                "t8",
                "pi",
                "Working on ticket...\nError: HTTP 429 Too Many Requests: monthly allowance exceeded. Resets at 2026-12-19T00:00:00Z\nIf this looks like a pi bug, use /bug to report it.\n────────\n────────\n(google-ai-ultra) gemini-4-neon • high\n",
                "429",
                "2026-12-19T00:00:00Z",
            ),
            (
                true,
                "t9",
                "agy",
                "Individual quota reached\nResets at 2026-12-18T22:00:00Z\n> Upgrade\n  Buy top-up credits\n  Not now\n────────\n────────\nauto · Gemini 4 Neon · high\n",
                "Individual quota reached",
                "2026-12-18T22:00:00Z",
            ),
            (
                true,
                "t10",
                "codex",
                "You have hit your usage limit. Try again at 2026-12-18T23:00:00Z.\n",
                "usage limit",
                "2026-12-18T23:00:00Z",
            ),
        ] {
            let state = if finished { "finished" } else { "live" };
            let all = format!(r#"{{"terminals":[{{"address":"{terminal}","state":"{state}"}}]}}"#);
            let live = if finished {
                r#"{"terminals":[]}"#
            } else {
                &all
            };
            let get = format!(
                r#"{{"address":"{terminal}","state":"{state}","finished_ms":1797600000000,"labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"{harness}"}}}}"#
            );
            install_usage_hc(root, live, &all, &get, screen);
            let diagnostics = stalled(root);
            assert_eq!(diagnostics.availability, "work");
            let stopped = diagnostics.account(ROOT);
            assert_eq!(
                stopped.kind,
                "usage_limit",
                "{harness}: {}",
                fs::read_to_string(root.join("usage-calls")).unwrap()
            );
            assert_eq!(stopped.terminal.as_deref(), Some(terminal));
            assert_eq!(stopped.harness.as_deref(), Some(harness));
            assert!(stopped.detail.as_deref().unwrap().contains(needle));
            assert_eq!(stopped.reset_at.as_deref(), Some(reset_at));
            assert!(
                diagnostics
                    .needs_attention
                    .iter()
                    .any(|item| item.id == ROOT && item.kind == "usage_limit")
            );
        }
    }

    #[test]
    fn stalled_keeps_unknown_terminal_screens_and_saved_quota_waits_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fixture(root);
        start(root, ROOT);
        install_usage_hc(
            root,
            r#"{"terminals":[{"address":"t11","state":"live"}]}"#,
            r#"{"terminals":[{"address":"t11","state":"live"}]}"#,
            &format!(
                r#"{{"address":"t11","state":"live","labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"pi"}}}}"#
            ),
            "Tests failed: 2 assertions did not match.\n",
        );
        assert_eq!(stalled(root).account(ROOT).kind, "build_error");
        install_usage_hc(
            root,
            r#"{"terminals":[]}"#,
            r#"{"terminals":[{"address":"t12","state":"finished"}]}"#,
            &format!(
                r#"{{"address":"t12","state":"finished","finished_ms":1797600010000,"labels":{{"ticket":"{ROOT}"}},"status":{{"state":"done","app":"pi"}}}}"#
            ),
            "Done.\n",
        );
        assert_eq!(stalled(root).account(ROOT).kind, "stalled");
        install_usage_hc(
            root,
            r#"{"terminals":[]}"#,
            r#"{"terminals":[{"address":"t9","state":"finished"}]}"#,
            &format!(
                r#"{{"address":"t9","state":"finished","finished_ms":1797600000000,"labels":{{"ticket":"{ROOT}"}},"status":{{"state":"error","app":"agy"}}}}"#
            ),
            "Individual quota reached\nResets at 2099-01-01T00:00:00Z\n",
        );
        wait(root, ROOT, "Waiting for quota reset", None);
        let board = stalled(root);
        assert_eq!(
            board.account(ROOT).reason.as_deref(),
            Some("Waiting for quota reset")
        );
        assert_eq!(board.account(ROOT).kind, "held");
    }
}
