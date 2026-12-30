mod executable;
mod support;

#[cfg(test)]
mod tests {
    use super::{executable, support};
    use docket_core::slots::history::{Event, WaitLine};
    use serde::Deserialize;
    use std::{fs, io::Write, path::Path, process::Command};

    #[derive(Debug, Deserialize)]
    struct Report {
        herdr: Observation,
        projects: Vec<Project>,
        blocked: Blocked,
    }

    #[derive(Debug, Deserialize)]
    struct Blocked {
        count: usize,
        causes: Vec<Group>,
    }

    #[derive(Debug, Deserialize)]
    struct Group {
        kind: String,
        category: String,
        url: Option<String>,
        project: Option<std::path::PathBuf>,
        state: Option<String>,
        label: String,
        backlog: bool,
        holds_up: usize,
        tickets: Vec<TicketRef>,
        ticket: Option<TicketRef>,
        #[serde(default)]
        cycle_members: Vec<TicketRef>,
    }

    #[derive(Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
    struct TicketRef {
        project: Option<std::path::PathBuf>,
        id: String,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Observation {
        status: String,
        last_observed_at: Option<String>,
        age_seconds: Option<u64>,
    }

    #[derive(Debug, Deserialize)]
    struct Project {
        tickets: Vec<Row>,
        github: Observation,
        error: Option<String>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Row {
        id: String,
        backlog: bool,
        column: String,
        state: Option<String>,
        reason: Option<String>,
        cause: Option<Cause>,
        started_at: Option<String>,
        age_seconds: Option<u64>,
        round: Option<u64>,
        deck: Option<Deck>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    enum Cause {
        Owner,
        Pull {
            url: String,
        },
        Ticket {
            id: String,
        },
        #[serde(other)]
        Other,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    enum Deck {
        Starting,
        Queued { place: usize },
        Unranked,
    }

    fn ticket(report: Report, id: &str) -> Row {
        report
            .projects
            .into_iter()
            .flat_map(|p| p.tickets)
            .find(|row| row.id == id)
            .unwrap()
    }

    fn write(path: &Path, bytes: impl AsRef<[u8]>) {
        fs::File::create(path)
            .unwrap()
            .write_all(bytes.as_ref())
            .unwrap();
    }

    fn project(root: &Path, name: &str) {
        fs::create_dir_all(root.join("tickets")).unwrap();
        let init = Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap();
        assert!(init.success());
        write(&root.join("docket.toml"), format!("prefix = {name:?}\n"));
        for (n, status) in [(1, "open"), (2, "deferred"), (3, "closed")] {
            let id = format!("{name}-{n}");
            let closed = if status == "closed" {
                "2026-12-25"
            } else {
                "null"
            };
            write(
                &root.join("tickets").join(format!("{id}.md")),
                format!(
                    "---\nid: {id}\ntitle: {id}\nstatus: {status}\ntype: task\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-25\nclosed: {closed}\nclose_reason: null\n---\n\nFixture.\n"
                ),
            );
        }
    }

    fn docket(root: &Path, cwd: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .current_dir(cwd)
            .envs(support::sandbox(root))
            .env("HC_SOCKET", root.join("no-herdr.sock"))
            .env(
                "PATH",
                std::env::join_paths([root, Path::new("/usr/bin"), Path::new("/bin")]).unwrap(),
            );
        command
    }

    fn state(root: &Path, cwd: &Path, all: bool) -> Report {
        let mut command = docket(root, cwd);
        command.args(["ticket-state", "--json"]);
        if all {
            command.arg("--all-projects");
        }
        let out = command.output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let report: Report = serde_json::from_slice(&out.stdout).unwrap();
        for project in &report.projects {
            assert!(project.error.is_none(), "{project:?}");
        }
        report
    }

    #[derive(Deserialize)]
    struct Preview {
        tickets: Vec<PreviewRow>,
        uncertain: Vec<PreviewUncertain>,
    }

    #[derive(Deserialize)]
    struct PreviewRow {
        id: String,
        column: String,
    }

    #[derive(Deserialize)]
    struct PreviewUncertain {
        id: String,
    }

    fn read_json<T: serde::de::DeserializeOwned>(home: &Path, root: &Path, args: &[&str]) -> T {
        let out = docket(home, root).args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    impl Preview {
        fn rows(&self) -> Vec<(&str, &str)> {
            self.tickets
                .iter()
                .map(|r| (r.id.as_str(), r.column.as_str()))
                .collect()
        }
    }

    #[test]
    fn previews_closed_and_deferred_work_without_settling_pauses() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let a = root.join("alpha");
        project(&a, "alpha");
        extra_ticket(&a, "alpha-1", "task", "null", "", "");
        let pause = a.join(".git/docket/pause/alpha-1");
        fs::create_dir_all(pause.parent().unwrap()).unwrap();
        let record =
            r#"{"ticket":"alpha-1","until":"alpha-3","by":"owner","at":"2026-12-25T00:00:00Z"}"#;
        write(&pause, record);
        write(
            &a.join(".git/docket/go/alpha-2"),
            r#"{"at":"2026-12-25T00:00:00Z","by":"owner"}"#,
        );
        experimentally_ready(&a, "alpha-2");
        let report: Preview = read_json(root, &a, &["column", "preview", "--json"]);
        assert_eq!(
            report.rows(),
            [
                ("alpha-1", "ready"),
                ("alpha-2", "backlog"),
                ("alpha-3", "done")
            ]
        );
        assert_eq!(fs::read_to_string(pause).unwrap(), record);
        assert_eq!(fs::read_dir(a.join("tickets")).unwrap().count(), 4);
    }

    fn experimentally_ready(root: &Path, id: &str) {
        write(
            &root.join(format!("tickets/{id}.column.json")),
            r#"{"from":"backlog","column":"ready","cause":"schedule","actor":"owner","at":"2026-12-29T00:00:00Z"}"#,
        );
    }

    #[test]
    fn lists_each_open_ticket_in_one_or_all_projects_on_a_cold_herdr_read() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let a = root.join("alpha");
        let b = root.join("beta");
        project(&a, "alpha");
        project(&b, "beta");
        fs::create_dir(root.join("docket")).unwrap();
        write(
            &root.join("docket/config.toml"),
            format!("repos = [{a:?}, {b:?}]\n"),
        );
        let one = state(root, &a, false);
        assert_eq!(
            one.herdr,
            Observation {
                status: "unavailable".into(),
                last_observed_at: None,
                age_seconds: None
            }
        );
        assert_eq!(one.projects.len(), 1);
        let tickets = &one.projects.first().unwrap().tickets;
        assert_eq!(
            tickets,
            &[
                Row {
                    id: "alpha-1".into(),
                    backlog: false,
                    column: "backlog".into(),
                    state: Some("needs_approval".into()),
                    reason: None,
                    cause: Some(Cause::Owner),
                    started_at: None,
                    age_seconds: None,
                    round: None,
                    deck: None,
                },
                Row {
                    id: "alpha-2".into(),
                    backlog: true,
                    column: "backlog".into(),
                    state: None,
                    reason: None,
                    cause: None,
                    started_at: None,
                    age_seconds: None,
                    round: None,
                    deck: None,
                },
            ]
        );
        let all = state(root, root, true);
        let mut projects = all.projects.iter();
        assert_eq!(tickets, &projects.next().unwrap().tickets);
        assert_eq!(
            projects.next().unwrap().tickets.first().unwrap().id,
            "beta-1"
        );
        assert!(projects.next().is_none());
    }

    fn extra_ticket(root: &Path, id: &str, kind: &str, parent: &str, blockers: &str, labels: &str) {
        write(
            &root.join("tickets").join(format!("{id}.md")),
            format!(
                "---\nid: {id}\ntitle: {id}\nstatus: open\ntype: {kind}\npriority: 2\nparent: {parent}\nblocked_by: [{blockers}]\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: [{labels}]\ncreated: 2026-12-25\nclosed: null\nclose_reason: null\n---\n\nFixture.\n"
            ),
        );
        let go = root.join(".git/docket/go");
        fs::create_dir_all(&go).unwrap();
        write(
            &go.join(id),
            r#"{"at":"2026-12-25T00:00:00Z","by":"owner"}"#,
        );
    }

    #[cfg(unix)]
    #[test]
    fn holds_group_by_known_machine_without_changing_tracked_files() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let checkout = root.join("demo-public-project");
        project(&checkout, "demo");
        for n in 4..=6 {
            extra_ticket(&checkout, &format!("demo-{n}"), "task", "null", "", "");
        }
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .current_dir(&checkout)
                .envs(support::sandbox(root))
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
            out.stdout
        };
        git(&["add", "docket.toml", "tickets"]);
        git(&[
            "-c",
            "user.name=Demo",
            "-c",
            "user.email=demo@example.invalid",
            "commit",
            "-qm",
            "Public tickets",
        ]);
        executable::install(
            &root.join("hc"),
            r#"#!/bin/sh
if [ "$*" = 'machine ls --json' ]; then
    printf '%s\n' '{"machines":[{"name":"demo_mac","id":"mac-id","state":"disconnected"}]}'
    exit 0
fi
exit 1
"#,
            0o700,
        );
        let hold = |id, reason, target| {
            let mut command = docket(root, &checkout);
            command
                .env("HC_TERMINAL_ID", "t42")
                .args(["hold", id, "--reason", reason]);
            if let Some(target) = target {
                command.args(["--waits-on", target]);
            }
            command.output().unwrap()
        };
        let unknown = hold("demo-4", "Run the checks", Some("machine:unknown"));
        assert_eq!(unknown.status.code(), Some(2));
        assert!(!checkout.join(".git/docket/hold/demo-4").exists());
        let created = hold("demo-4", "Run the checks", Some("machine:demo_mac"));
        assert!(created.status.success(), "{created:?}");
        let stored: docket_core::pickup::Hold =
            serde_json::from_slice(&fs::read(checkout.join(".git/docket/hold/demo-4")).unwrap())
                .unwrap();
        assert_eq!(stored.waits_on, "rescope");
        assert_eq!(stored.reason, "Run the checks");
        assert!(
            hold("demo-5", "Check the export", Some("machine:demo_mac"))
                .status
                .success()
        );
        assert!(hold("demo-6", "Confirm the layout", None).status.success());
        let page = state(root, &checkout, false).blocked;
        let groups: Vec<_> = page
            .causes
            .iter()
            .map(|g| (g.category.as_str(), g.label.as_str(), g.holds_up))
            .collect();
        assert_eq!(
            groups,
            [
                ("dates_and_machines", "demo_mac", 2),
                ("other_reasons", "Confirm the layout", 1)
            ]
        );
        assert_eq!(git(&["status", "--porcelain"]), b"");
        assert!(
            docket(root, &checkout)
                .args(["release", "demo-4"])
                .output()
                .unwrap()
                .status
                .success()
        );
        assert_eq!(git(&["status", "--porcelain"]), b"");
        assert!(hold("demo-4", "Wait for a draft", None).status.success());
        assert!(
            state(root, &checkout, false)
                .blocked
                .causes
                .iter()
                .any(|g| g.category == "other_reasons" && g.label == "Wait for a draft")
        );
    }

    #[test]
    fn blocked_json_groups_chains_cycles_and_dates_without_a_planning_state() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let a = root.join("alpha");
        let b = root.join("beta");
        project(&a, "alpha");
        project(&b, "beta");
        fs::create_dir(root.join("docket")).unwrap();
        write(
            &root.join("docket/config.toml"),
            format!("repos = [{a:?}, {b:?}]\n"),
        );
        extra_ticket(&a, "alpha-4", "epic", "null", "", "wayfinder:map");
        extra_ticket(&a, "alpha-5", "task", "alpha-4", "", "wayfinder:task");
        extra_ticket(&a, "alpha-6", "task", "null", "beta-6, alpha-3", "");
        extra_ticket(&b, "beta-6", "task", "null", "beta-2", "");
        extra_ticket(&a, "alpha-7", "task", "null", "", "");
        extra_ticket(&a, "alpha-9", "task", "null", "beta-9", "");
        extra_ticket(&b, "beta-9", "task", "null", "alpha-9", "");
        let holds = a.join(".git/docket/hold");
        fs::create_dir_all(&holds).unwrap();
        let expired = holds.join("alpha-7");
        let hold = r#"{"at":"2026-12-26T00:00:00Z","approved_at":"2026-12-25T00:00:00Z","by":"coordinator","reason":"Wait until the window opens","waits_on":"until:2020-12-27T00:00:00Z","recheck":{"reset_at":"2020-12-27T00:00:00Z"}}"#;
        write(&expired, hold);
        let all = state(root, root, true);
        assert_eq!(all.blocked.count, 5);
        let observed: Vec<_> = all
            .blocked
            .causes
            .iter()
            .map(|g| (g.kind.as_str(), g.holds_up))
            .collect();
        assert_eq!(observed, [("ticket", 2), ("cycle", 2), ("date", 1)]);
        assert!(
            all.blocked
                .causes
                .iter()
                .any(|g| g.label == "Was due 27 December")
        );
        write(
            &root.join("docket/config.toml"),
            format!("repos = [{b:?}]\n"),
        );
        let one = state(root, &a, false).blocked;
        assert_eq!(one.count, 3);
        let circle = one
            .causes
            .iter()
            .find(|group| group.kind == "cycle")
            .expect("circle crosses back to the current unregistered checkout");
        assert_eq!(
            circle
                .cycle_members
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["alpha-9", "beta-9"]
        );
        assert_eq!(circle.holds_up, 1);
        assert!(one.causes.iter().any(|g| {
            g.ticket
                .as_ref()
                .is_some_and(|t| t.project.as_deref() == Some(b.as_path()) && t.id == "beta-2")
                && g.backlog
                && g.holds_up == 1
        }));
        for lane in [all.blocked, one] {
            let mut assigned = std::collections::BTreeSet::new();
            for group in lane.causes {
                assert_eq!(group.holds_up, group.tickets.len());
                for ticket in group.tickets {
                    assert!(assigned.insert(ticket));
                }
            }
            assert_eq!(lane.count, assigned.len());
        }
        assert_eq!(fs::read_to_string(expired).unwrap(), hold);
    }

    #[test]
    fn on_deck_previews_grants_in_machine_order_without_making_them() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let a = root.join("alpha");
        let b = root.join("beta");
        for (path, prefix) in [(&a, "alpha"), (&b, "beta")] {
            project(path, prefix);
            assert!(
                Command::new("git")
                    .current_dir(path)
                    .args([
                        "remote",
                        "add",
                        "origin",
                        &format!("https://github.com/example/{prefix}.git")
                    ])
                    .status()
                    .unwrap()
                    .success()
            );
            write(
                &path.join(format!("tickets/{prefix}-1.md")),
                include_str!("../../docket-core/tests/fixtures/complete.ticket")
                    .replace("test-1", &format!("{prefix}-1")),
            );
            // Scratch Go marks predate this read. No owner or coordinator service involved.
            let go = docket(root, path)
                .args(["go", &format!("{prefix}-1"), "--owner"])
                .output()
                .unwrap();
            assert!(go.status.success(), "{go:?}");
        }
        fs::create_dir_all(root.join("docket")).unwrap();
        write(
            &root.join("docket/config.toml"),
            format!(
                "repos = [{a:?}, {b:?}]\nnotifications = false\n[builds]\nglobal = 2\norder = [{b:?}, {a:?}]\n"
            ),
        );
        executable::install(
            &root.join("hc"),
            "#!/bin/sh\n[ \"$*\" = 'ls --json' ] || exit 1\nprintf '%s\\n' '{\"terminals\":[]}'\n",
            0o755,
        );
        executable::install(
            &root.join("gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\nprintf '[]\\n'\n",
            0o755,
        );
        assert_eq!(
            ticket(state(root, &a, false), "alpha-1").deck,
            Some(Deck::Queued { place: 2 })
        );
        assert_eq!(
            ticket(state(root, &b, false), "beta-1").deck,
            Some(Deck::Queued { place: 1 })
        );
        let history = root.join(".local/share/docket/wait-history.jsonl");
        assert!(!history.exists(), "a preview must not grant a slot");
        let granted = docket(root, &a)
            .args(["capacity", "--json"])
            .output()
            .unwrap();
        assert!(granted.status.success(), "{granted:?}");
        let mut lines: Vec<WaitLine> = fs::read_to_string(&history)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let grants: Vec<_> = lines
            .iter()
            .filter(|line| line.event == Event::Granted)
            .map(|line| line.ticket.as_str())
            .collect();
        assert_eq!(grants, ["beta-1", "alpha-1"]);
        assert_eq!(
            ticket(state(root, &a, false), "alpha-1").deck,
            Some(Deck::Starting)
        );
        let mut old = Vec::new();
        for line in &mut lines {
            line.at = "2026-01-01T00:00:00Z".parse().unwrap();
            writeln!(old, "{}", serde_json::to_string(line).unwrap()).unwrap();
        }
        write(&history, &old);
        let missed = ticket(state(root, &a, false), "alpha-1");
        assert_eq!(missed.state.as_deref(), Some("stuck"));
        assert_eq!(
            missed.reason.as_deref(),
            Some("Got a slot but didn't start")
        );
        assert_eq!(missed.deck, None);
        assert_eq!(fs::read(history).unwrap(), old);
    }

    fn setup_forge(home: &Path, root: &Path) {
        project(root, "alpha");
        let git = |args: &[&str]| {
            let result = Command::new("git")
                .current_dir(root)
                .args(args)
                .output()
                .unwrap();
            assert!(result.status.success(), "{result:?}");
        };
        git(&[
            "remote",
            "add",
            "origin",
            "https://github.com/example/alpha.git",
        ]);
        git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "Fixture",
        ]);
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ]);
        fs::create_dir_all(home.join("docket")).unwrap();
        write(
            &home.join("docket/config.toml"),
            format!("repos = [{root:?}]\nnotifications = false\n"),
        );
    }

    #[test]
    fn column_preview_preserves_unmarked_reviews_and_distinguishes_legacy_go_waits() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        setup_forge(home, &root);
        extra_ticket(&root, "alpha-4", "epic", "null", "", "");
        extra_ticket(&root, "alpha-4.1", "task", "alpha-4", "", "");
        fs::remove_file(root.join(".git/docket/go/alpha-4.1")).unwrap();
        extra_ticket(&root, "alpha-5", "task", "null", "alpha-1", "");
        extra_ticket(&root, "alpha-6", "task", "null", "", "");
        extra_ticket(&root, "alpha-7", "task", "null", "", "");
        fs::remove_file(root.join(".git/docket/go/alpha-7")).unwrap();
        extra_ticket(&root, "alpha-8", "task", "null", "", "");
        extra_ticket(&root, "alpha-9", "task", "null", "alpha-1", "wayfinder:map");
        extra_ticket(
            &root,
            "alpha-9.1",
            "task",
            "alpha-9",
            "",
            "wayfinder:research",
        );
        let reopened = root.join("tickets/alpha-9.1.md");
        write(
            &reopened,
            format!(
                "{}\n## Notes\n- 2026-12-24 docket: Backlog: Deferred by request\n",
                fs::read_to_string(&reopened).unwrap()
            ),
        );
        let holds = root.join(".git/docket/hold");
        fs::create_dir(&holds).unwrap();
        write(
            &holds.join("alpha-6"),
            r#"{"at":"2026-12-26T00:00:00Z","approved_at":"2026-12-25T00:00:00Z","by":"coordinator","reason":"Wait for the owner","waits_on":"owner"}"#,
        );
        write(
            &holds.join("alpha-8"),
            r#"{"at":"2026-12-26T00:00:00Z","approved_at":"2026-12-25T00:00:00Z","by":"coordinator","reason":"Confirm the window opened","waits_on":"until:2026-12-26T01:00:00Z","recheck":{"reset_at":"2026-12-26T01:00:00Z"}}"#,
        );
        let pause = root.join(".git/docket/pause");
        fs::create_dir(&pause).unwrap();
        write(
            &pause.join("alpha-4.1"),
            r#"{"ticket":"alpha-4.1","until":null,"by":"owner","at":"2026-12-26T00:00:00Z"}"#,
        );
        executable::install(
            &home.join("hc"),
            r#"#!/bin/sh
case "$*" in
  'ls --json') printf '%s\n' '{"terminals":[{"address":"t7","state":"live"}]}' ;;
  'get t7 --json') printf '%s\n' '{"address":"t7","state":"live","labels":{"ticket":"alpha-7"},"status":{"state":"working"}}' ;;
  'ls --all --json') printf '%s\n' '{"terminals":[]}' ;;
  *) exit 1 ;;
esac
"#,
            0o755,
        );
        write(
            &home.join("listing.json"),
            r#"[{"number":1,"title":"Fixture","url":"https://github.com/example/alpha/pull/1","headRefName":"feat/alpha-1-fixture","headRefOid":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","baseRefName":"main","createdAt":"2026-12-26T15:00:00Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[],"body":""}]"#,
        );
        executable::install(
            &home.join("gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\nexec /usr/bin/cat \"$HOME/listing.json\"\n",
            0o755,
        );
        let preview: Preview = read_json(home, &root, &["column", "preview", "--json"]);
        assert_eq!(
            preview.rows(),
            [
                ("alpha-1", "review"),
                ("alpha-2", "backlog"),
                ("alpha-3", "done"),
                ("alpha-4.1", "backlog"),
                ("alpha-5", "blocked"),
                ("alpha-6", "blocked"),
                ("alpha-7", "in_progress"),
                ("alpha-8", "blocked"),
                ("alpha-9.1", "ready"),
            ]
        );
        assert!(
            !preview
                .uncertain
                .iter()
                .any(|row| matches!(row.id.as_str(), "alpha-4" | "alpha-9"))
        );
        for id in ["alpha-1", "alpha-8", "alpha-9.1"] {
            assert!(preview.uncertain.iter().any(|r| r.id == id));
        }
        assert_eq!(
            ticket(state(home, &root, false), "alpha-1").column,
            "backlog",
            "a proposal is not saved"
        );
        experimentally_ready(&root, "alpha-1");
        let saved: Preview = read_json(home, &root, &["column", "preview", "--json"]);
        assert!(saved.rows().contains(&("alpha-1", "ready")));
        assert_eq!(ticket(state(home, &root, false), "alpha-1").column, "ready");
    }

    #[test]
    fn automatic_board_move_preserves_review_but_does_not_schedule_legacy_work() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        setup_forge(home, &root);
        for id in [
            "alpha-4", "alpha-5", "alpha-6", "alpha-7", "alpha-8", "alpha-9",
        ] {
            extra_ticket(&root, id, "task", "null", "", "");
        }
        fs::remove_file(root.join(".git/docket/go/alpha-6")).unwrap();
        let retired = root.join("builds/alpha-8");
        fs::create_dir_all(&retired).unwrap();
        write(
            &retired.join("loop.md"),
            concat!(
                "# Loop: alpha-8 (factory blueprint pilot)\n\n",
                "- Stage log: {\"at\":\"2026-12-26T00:00:00Z\",\"kind\":\"stage\",\"from\":\"close-out\",\"to\":\"end\",\"reason\":\"build retired\",\"evidence\":\"retire --keep\"}\n",
            ),
        );
        executable::install(
            &home.join("hc"),
            concat!(
                "#!/bin/sh\ncase \"$*\" in\n",
                " 'ls --json') echo '{\"terminals\":[{\"address\":\"t7\",\"state\":\"live\"},{\"address\":\"t8\",\"state\":\"live\"}]}' ;;\n",
                " 'get t7 --json') echo '{\"address\":\"t7\",\"state\":\"live\",\"labels\":{\"ticket\":\"alpha-9\"},\"status\":{\"state\":\"working\"}}' ;;\n",
                " 'get t8 --json') echo '{\"address\":\"t8\",\"state\":\"live\",\"labels\":{\"ticket\":\"alpha-8\"},\"status\":{\"state\":\"working\"}}' ;;\n",
                " 'ls --all'*) echo '{\"terminals\":[]}' ;;\n",
                " *) exit 1 ;;\nesac\n",
            ),
            0o755,
        );
        let holds = root.join(".git/docket/hold");
        fs::create_dir(&holds).unwrap();
        write(
            &holds.join("alpha-4"),
            r#"{"at":"2026-12-26T00:00:00Z","approved_at":"2026-12-25T00:00:00Z","by":"coordinator","reason":"Wait for the test machine","waits_on":"rescope"}"#,
        );
        write(
            &holds.join("alpha-7"),
            r#"{"at":"2026-12-26T00:00:00Z","approved_at":"2026-12-25T00:00:00Z","by":"coordinator","reason":"Recheck the agreed scope","waits_on":"rescope"}"#,
        );
        let pauses = root.join(".git/docket/pause");
        fs::create_dir(&pauses).unwrap();
        write(
            &pauses.join("alpha-5"),
            r#"{"ticket":"alpha-5","until":null,"by":"owner","at":"2026-12-26T00:00:00Z"}"#,
        );
        executable::install(
            &home.join("gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\nexec /usr/bin/cat \"$HOME/listing.json\"\n",
            0o755,
        );
        write(
            &home.join("listing.json"),
            r#"[{"number":1,"title":"Fixture","url":"https://github.com/example/alpha/pull/1","headRefName":"feat/alpha-1-fixture","headRefOid":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","baseRefName":"main","createdAt":"2026-12-26T15:00:00Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[],"body":""}]"#,
        );
        let report = state(home, &root, false);
        let rows: std::collections::BTreeMap<_, _> = report
            .projects
            .into_iter()
            .flat_map(|p| p.tickets)
            .map(|row| (row.id, row.column))
            .collect();
        for (id, column) in [
            ("alpha-1", "review"),
            ("alpha-2", "backlog"),
            ("alpha-3", "done"),
            ("alpha-4", "backlog"),
            ("alpha-5", "backlog"),
            ("alpha-6", "backlog"),
            ("alpha-7", "backlog"),
            ("alpha-8", "backlog"),
            ("alpha-9", "in_progress"),
        ] {
            assert_eq!(rows.get(id).map(String::as_str), Some(column), "{id}");
        }
        let migrated = docket_core::Repository::load(&root).unwrap();
        let previously_held = migrated.get("alpha-7").unwrap();
        let previous = previously_held.previous_wait().unwrap();
        assert_eq!(previous.waits_on, "rescope");
        assert_eq!(previous.reason, "Recheck the agreed scope");
        assert_eq!(previously_held.column_move(), None);
        let ready: Vec<TicketRef> = read_json(home, &root, &["ready", "--json"]);
        assert!(ready.is_empty(), "{ready:?}");
    }

    #[test]
    fn closing_a_board_card_leaves_the_legacy_approval_as_migration_input() {
        use docket_core::{Repository, column::Column};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("alpha");
        project(&root, "alpha");
        let path = root.join(".git/docket/go/alpha-1");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mark = r#"{"by":"owner","at":"2026-12-25T12:00:00Z"}"#;
        write(&path, mark);
        let ready: Vec<TicketRef> = read_json(dir.path(), &root, &["ready", "--json"]);
        assert_eq!(ready.len(), 0);
        let closed: TicketRef = read_json(
            dir.path(),
            &root,
            &["close", "alpha-1", "--reason", "No longer needed", "--json"],
        );
        assert_eq!(closed.id, "alpha-1");
        let repo = Repository::load(&root).unwrap();
        assert_eq!(repo.get("alpha-1").unwrap().column(), Column::Done);
        assert_eq!(fs::read_to_string(path).unwrap(), mark);
    }

    #[test]
    fn migration_keeps_a_binding_instruction_on_the_blocked_card() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("alpha");
        project(&root, "alpha");
        let path = root.join("tickets/alpha-1.md");
        let mut body = fs::read_to_string(&path).unwrap();
        body.push_str("\n## Notes\n\n- 2026-12-25 owner: [instruction f960114c3a07 stop round 1 terminal t42] Wait here\n");
        fs::remove_file(&path).unwrap();
        write(&path, &body);
        fs::create_dir_all(root.join(".git/docket/hold")).unwrap();
        write(
            &root.join(".git/docket/hold/alpha-1"),
            r#"{"at":"2026-12-26T00:00:00Z","approved_at":"2026-12-25T00:00:00Z","by":"coordinator","reason":"Wait here","waits_on":"instruction:f960114c3a07"}"#,
        );
        for _ in 0..2 {
            let repo = docket_core::Repository::load(&root).unwrap();
            let card = repo.get("alpha-1").unwrap();
            assert_eq!(card.column(), docket_core::column::Column::Blocked);
            let saved = card.column_move().unwrap();
            assert_eq!(saved.wait_target(), Some("instruction:f960114c3a07"));
            assert_eq!(saved.public_reason(), Some("Wait here"));
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
    }

    #[test]
    fn automatic_board_move_is_saved_once() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        project(&root, "alpha");
        let seed = root.join("tickets/.board-cutover.json");
        drop(state(home, &root, false));
        assert!(seed.is_file(), "opening the project did not save the move");
        let first = fs::read(&seed).unwrap();
        drop(state(home, &root, false));
        assert_eq!(fs::read(&seed).unwrap(), first);
    }

    #[test]
    fn all_projects_saves_columns_for_every_project() {
        #[derive(Deserialize)]
        struct Route {
            source: Option<String>,
        }
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let alpha = home.join("alpha");
        let beta = home.join("beta");
        project(&alpha, "alpha");
        project(&beta, "beta");
        fs::create_dir_all(home.join("docket")).unwrap();
        write(
            &home.join("docket/config.toml"),
            format!("repos = [{alpha:?}, {beta:?}]\nparked = [{beta:?}]\nnotifications = false\n"),
        );
        let report = state(home, &alpha, true);
        assert_eq!(report.projects.len(), 2);
        let routes: std::collections::BTreeMap<std::path::PathBuf, Route> =
            read_json(home, &alpha, &["coordinator", "--json"]);
        assert_ne!(routes[&beta].source.as_deref().unwrap(), "parked");
        for (root, project) in [alpha, beta].iter().zip(report.projects) {
            assert!(
                root.join("tickets/.board-cutover.json").is_file(),
                "{root:?}"
            );
            assert_eq!(project.tickets.len(), 3);
            assert_eq!(
                project
                    .tickets
                    .iter()
                    .filter(|row| row.column == "done")
                    .count(),
                1
            );
        }
    }

    #[test]
    fn migration_keeps_an_open_owner_step_at_its_existing_id() {
        use docket_core::{
            Repository, Role,
            ask::{Outcome, Reuse, Scope},
            question::{Draft, Kind, Questions},
            steps::{Action, Extras, State, Steps},
        };
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        project(&root, "alpha");
        extra_ticket(&root, "alpha-4", "task", "null", "", "");
        let holds = root.join(".git/docket/hold");
        fs::create_dir(&holds).unwrap();
        write(
            &holds.join("alpha-4"),
            r#"{"at":"2026-12-26T00:00:00Z","approved_at":"2026-12-25T00:00:00Z","by":"t7","reason":"Pull a boss on three different classes and note the class and spec","waits_on":"owner"}"#,
        );
        let stamp: jiff::Timestamp = "2026-12-26T00:00:00Z".parse().unwrap();
        let id = format!("alpha-s-hold-alpha-4-{}", stamp.as_nanosecond());
        assert_eq!(
            ticket(state(home, &root, false), "alpha-4").column,
            "blocked"
        );
        let steps = Steps::open(&root).unwrap();
        let copied = steps.show(&id).unwrap();
        assert_eq!(copied.state, State::Open);
        assert_eq!(
            copied.instruction,
            "Pull a boss on three different classes and note the class and spec"
        );
        assert_eq!(copied.then, "Resume alpha-4");
        assert_eq!(copied.asked_by, "t7");
        assert_eq!(copied.created, "2026-12-26T00:00:00Z");
        assert_eq!(copied.ticket.as_deref(), Some("alpha-4"));
        let repo = Repository::load(&root).unwrap();
        assert_eq!(
            repo.get("alpha-4")
                .unwrap()
                .column_move()
                .unwrap()
                .wait_target(),
            Some(id.as_str())
        );
        let saved = root.join(format!(".git/docket/steps/{id}.json"));
        assert!(saved.is_file());
        assert_eq!(
            steps.list().unwrap().as_slice(),
            std::slice::from_ref(&copied)
        );
        let no_forge = || -> Result<Option<String>, String> { panic!("the saved step is the ask") };
        let scope = Scope::One(&no_forge);
        assert!(matches!(steps.file_or_reuse(
            Reuse { ticket: "alpha-4", scope },
            "Open the map", "Check the map", None, "t7", Extras::default(),
        ).unwrap(), Outcome::Conflict { kind: "step", id: waiting } if waiting == id));
        let question = Questions::open(&root)
            .unwrap()
            .file_or_reuse(
                Draft {
                    ticket: Some("alpha-4".into()),
                    pull: None,
                    title: "What did you see?".into(),
                    kind: Kind::Confirm,
                    options: Vec::new(),
                    recommendation: None,
                    asked_by: None,
                    ask: "Describe the starting screen.".into(),
                    evidence: Vec::new(),
                },
                None,
                scope,
            )
            .unwrap();
        assert!(
            matches!(question, Outcome::Conflict { kind: "step", id: waiting } if waiting == id)
        );
        let (answered, _) = steps
            .respond(
                &copied,
                Action::Done(Some("Recorded the results")),
                Role::Owner,
            )
            .unwrap();
        assert_eq!(answered.id, id);
        assert_eq!(steps.show(&id).unwrap().state, State::Done);
    }

    #[test]
    fn decision_bookmarks_cannot_enter_ready_or_get_slots() {
        use docket_core::{
            Repository,
            column::{Actor, Change, Event, Run},
        };
        #[derive(Deserialize, Debug)]
        struct Capacity {
            next: Vec<String>,
            granted: Vec<serde::de::IgnoredAny>,
        }
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        project(&root, "alpha");
        extra_ticket(&root, "alpha-4", "decision", "null", "", "");
        assert_eq!(
            ticket(state(home, &root, false), "alpha-4").column,
            "backlog"
        );
        let entered_ready = Repository::move_column(
            &root,
            "alpha-4",
            None,
            Change {
                cause: Event::Schedule,
                actor: Actor::Owner,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        );
        assert!(entered_ready.is_err(), "a decision card can enter Ready");
        // A saved Ready move from an older window still cannot start a decision.
        experimentally_ready(&root, "alpha-4");
        let ready: Vec<TicketRef> = read_json(home, &root, &["ready", "--json"]);
        assert!(ready.is_empty(), "{ready:?}");
        fs::create_dir_all(home.join("docket")).unwrap();
        write(
            &home.join("docket/config.toml"),
            format!("repos = [{root:?}]\nnotifications = false\n[builds]\nglobal = 1\n"),
        );
        executable::install(
            &home.join("hc"),
            "#!/bin/sh\necho '{\"terminals\":[]}'\n",
            0o755,
        );
        let capacity: Capacity = read_json(home, &root, &["capacity", "--json"]);
        assert_eq!(capacity.next, Vec::<String>::new());
        assert!(capacity.granted.is_empty(), "{capacity:?}");
    }

    #[test]
    fn board_switch_requires_fresh_owner_resolutions_and_keeps_live_work_and_receipts() {
        use docket_core::pull::receipt::Store;
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        setup_forge(home, &root);
        experimentally_ready(&root, "alpha-2");
        extra_ticket(&root, "alpha-4", "task", "null", "", "");
        extra_ticket(&root, "alpha-5", "task", "null", "", "");
        extra_ticket(&root, "alpha-6", "task", "null", "", "");
        extra_ticket(&root, "alpha-7", "task", "null", "", "");
        for id in ["alpha-5", "alpha-6"] {
            let path = root.join(format!("tickets/{id}.md"));
            let text = fs::read_to_string(&path)
                .unwrap()
                .replace("status: open", "status: in_progress");
            write(&path, text);
        }
        executable::install(
            &home.join("hc"),
            r#"#!/bin/sh
case "$*" in
  'ls --json') printf '%s\n' '{"terminals":[{"address":"t7","state":"live"}]}' ;;
  'get t7 --json') printf '%s\n' '{"address":"t7","state":"live","labels":{"ticket":"alpha-4"},"status":{"state":"working"}}' ;;
  'ls --all --json') printf '%s\n' '{"terminals":[]}' ;;
  *) exit 1 ;;
esac
"#,
            0o755,
        );
        executable::install(
            &home.join("gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\nexec /usr/bin/cat \"$HOME/listing.json\"\n",
            0o755,
        );
        let url = "https://github.com/example/alpha/pull/1";
        let head = "a".repeat(40);
        let receipt = Store::local(url, &root, false).unwrap();
        receipt.publish(&head).unwrap();
        let roster = |head: &str| {
            format!(
                r#"[{{"number":1,"title":"Fixture","url":"{url}","headRefName":"feat/alpha-1-fixture","headRefOid":"{head}","baseRefName":"main","createdAt":"2026-12-26T15:00:00Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[],"body":""}}]"#
            )
        };
        let listing = home.join("listing.json");
        write(&listing, roster(&head));
        let preview = docket(home, &root)
            .args(["column", "preview", "--json"])
            .output()
            .unwrap();
        assert!(preview.status.success(), "{preview:?}");
        let preview_path = home.join("preview.json");
        write(&preview_path, String::from_utf8(preview.stdout).unwrap());
        let answers_path = home.join("answers.json");
        write(
            &answers_path,
            r#"{"alpha-1":"review","alpha-5":"backlog","alpha-6":"backlog"}"#,
        );
        let preview_path = preview_path.to_str().unwrap();
        let answers_path = answers_path.to_str().unwrap();
        let switch = |flags: &[&str]| {
            docket(home, &root)
                .args(["column", "switch", preview_path])
                .args(flags)
                .output()
                .unwrap()
        };
        let owner = ["--owner", "--legacy-stopped", "--resolve", answers_path];
        let seed = root.join("tickets/.board-cutover.json");
        for flags in [
            &[][..],
            &["--owner"][..],
            &["--owner", "--legacy-stopped"][..],
        ] {
            assert!(!switch(flags).status.success());
            assert!(!seed.exists());
        }
        write(&listing, roster(&"b".repeat(40)));
        let stale = switch(&owner);
        assert!(!stale.status.success());
        assert!(
            std::str::from_utf8(&stale.stderr)
                .unwrap()
                .contains("preview is stale"),
            "{stale:?}"
        );
        assert!(!seed.exists());
        write(&listing, roster(&head));
        let out = switch(&owner);
        assert!(out.status.success(), "{out:?}");
        assert!(
            !switch(&owner).status.success(),
            "cutover is not repeatable"
        );
        assert_eq!(
            receipt.check(&head),
            docket_core::pull::receipt::Verdict::OwnerApproved
        );
        assert_saved_board(home, &root, url);
    }

    fn assert_saved_board(home: &Path, root: &Path, url: &str) {
        use docket_core::{Repository, column::Column};
        #[derive(Deserialize)]
        struct Capacity {
            next: Vec<String>,
        }
        let repo = Repository::load(root).unwrap();
        assert!(repo.board_active());
        for (id, column) in [
            ("alpha-1", Column::Review),
            ("alpha-2", Column::Backlog),
            ("alpha-4", Column::InProgress),
            ("alpha-5", Column::Backlog),
            ("alpha-6", Column::Backlog),
            ("alpha-7", Column::Ready),
        ] {
            assert_eq!(repo.get(id).unwrap().column(), column, "{id}");
        }
        assert_eq!(
            repo.get("alpha-1").unwrap().column_move().unwrap().pull(),
            Some(url)
        );
        let ready: Vec<TicketRef> = read_json(home, root, &["ready", "--json"]);
        assert_eq!(ready.len(), 1);
        assert_eq!(ready.first().unwrap().id, "alpha-7");
        write(
            &home.join("docket/config.toml"),
            format!("repos = [{root:?}]\nnotifications = false\n[builds]\nglobal = 2\n"),
        );
        let capacity: Capacity = read_json(home, root, &["capacity", "--json"]);
        assert_eq!(capacity.next, ["alpha-7"]);
        let wait = docket(home, root)
            .args([
                "column",
                "wait",
                "alpha-7",
                "--reason",
                "Fixture stops here",
            ])
            .output()
            .unwrap();
        assert!(wait.status.success(), "{wait:?}");
        let capacity: Capacity = read_json(home, root, &["capacity", "--json"]);
        assert_eq!(capacity.next, Vec::<String>::new());
        let clear = docket(home, root)
            .args(["column", "clear", "alpha-7"])
            .output()
            .unwrap();
        assert!(clear.status.success(), "{clear:?}");
        let ready: Vec<TicketRef> = read_json(home, root, &["ready", "--json"]);
        assert_eq!(ready.first().unwrap().id, "alpha-7");
        reopen_on_board(root);
        let capacity: Capacity = read_json(home, root, &["capacity", "--json"]);
        assert_eq!(
            capacity.next,
            ["alpha-3"],
            "a reopened card can start despite the old closed status"
        );
        for verb in ["go", "pause", "hold", "first"] {
            let out = docket(home, root).args([verb, "alpha-7"]).output().unwrap();
            assert!(!out.status.success(), "{verb}");
        }
        let other = home.join("beta");
        project(&other, "beta");
        extra_ticket(&other, "beta-1", "task", "null", "", "");
        assert!(!Repository::load(&other).unwrap().board_active());
        assert_eq!(
            Repository::load(&other).unwrap().ready_go(None, None).len(),
            1
        );
    }

    fn reopen_on_board(root: &Path) {
        use docket_core::{
            Repository,
            column::{Actor, Change, Event, Run},
        };
        let repo = Repository::load(root).unwrap();
        let id = "alpha-3";
        let change = |cause| Change {
            cause,
            actor: Actor::Owner,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        };
        let reopened = Repository::move_column(
            root,
            id,
            repo.get(id).unwrap().column_move(),
            change(Event::Reopen),
        )
        .unwrap();
        Repository::move_column(root, id, Some(&reopened), change(Event::Schedule)).unwrap();
    }

    #[test]
    fn approved_unmerged_work_and_a_pull_waiting_for_review_group_by_their_actual_causes() {
        use docket_core::pull::receipt::Store;
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        setup_forge(home, &root);
        extra_ticket(&root, "alpha-4", "task", "null", "alpha-1", "");
        extra_ticket(&root, "alpha-5", "task", "null", "", "");
        let approved = "https://github.com/example/alpha/pull/1";
        let review = "https://github.com/example/alpha/pull/2";
        let head = "a".repeat(40);
        Store::local(approved, &root, false)
            .unwrap()
            .publish(&head)
            .unwrap();
        let pull = |number, url, id, head| {
            format!(
                r#"{{"number":{number},"title":"Fixture","url":"{url}","headRefName":"feat/{id}-fixture","headRefOid":"{head}","baseRefName":"main","createdAt":"2026-12-26T15:00:00Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[],"body":""}}"#
            )
        };
        let rows = [
            pull(1, approved, "alpha-1", &head),
            pull(2, review, "alpha-5", &"b".repeat(40)),
        ];
        write(
            &home.join("listing.json"),
            format!("[{}]\n", rows.join(",")),
        );
        executable::install(
            &home.join("gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\nprintf 'list\\n' >> \"$HOME/forge-reads\"\nIFS= read -r line < \"$HOME/listing.json\" || exit 1\nprintf '%s\\n' \"$line\"\n",
            0o755,
        );

        let lane = state(home, &root, false).blocked;
        assert_eq!(lane.count, 2);
        let owner = lane.causes.first().unwrap();
        assert_eq!(
            (owner.kind.as_str(), owner.category.as_str()),
            ("pull", "waiting_for_you")
        );
        assert_eq!(owner.url.as_deref(), Some(review));
        assert_eq!(owner.project.as_deref(), Some(root.as_path()));
        let key = |id: &str| TicketRef {
            id: id.into(),
            project: Some(root.clone()),
        };
        assert_eq!(owner.tickets, [key("alpha-5")]);
        let other = lane.causes.get(1).unwrap();
        assert_eq!(
            (other.kind.as_str(), other.category.as_str()),
            ("ticket", "other_work")
        );
        assert_eq!(other.ticket, Some(key("alpha-1")));
        assert_eq!(other.state.as_deref(), Some("finishing_up"));
        assert_eq!(other.tickets, [key("alpha-4")]);
        assert_eq!(
            fs::read_to_string(home.join("forge-reads")).unwrap(),
            "list\n"
        );
    }

    #[test]
    fn listed_head_reads_the_same_owner_verdict_without_releasing_its_hold() {
        use docket_core::pull::receipt::Store;
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let root = home.join("alpha");
        setup_forge(home, &root);
        let ticket_path = root.join("tickets/alpha-1.md");
        let ready = include_str!("../../docket-core/tests/fixtures/complete.ticket")
            .replace("test-1", "alpha-1");
        write(&ticket_path, &ready);
        let url = "https://github.com/example/alpha/pull/1";
        let cli = |args: &[&str]| {
            let out = docket(home, &root).args(args).output().unwrap();
            assert!(out.status.success(), "{out:?}");
            out.stdout
        };
        drop(cli(&["go", "alpha-1", "--owner"]));
        drop(cli(&[
            "hold",
            "alpha-1",
            "--waits-on",
            url,
            "--reason",
            "Review the pull request",
        ]));
        let hold_path = root.join(".git/docket/hold/alpha-1");
        let hold = fs::read(&hold_path).unwrap();
        executable::install(
            &home.join("gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\nIFS= read -r line < \"$HOME/listing.json\" || exit 1\nprintf '%s\\n' \"$line\"\n",
            0o755,
        );
        let list_head = |head: &str| {
            write(
                &home.join("listing.json"),
                format!(
                    r#"[{{"number":1,"title":"Fixture","url":"{url}","headRefName":"feat/alpha-1-fixture","headRefOid":"{head}","baseRefName":"main","createdAt":"2026-12-26T15:00:00Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[],"body":""}}]{}"#,
                    '\n'
                ),
            );
        };
        let row = || ticket(state(home, &root, false), "alpha-1");
        let waiting = Some(Cause::Pull { url: url.into() });
        let head = "a".repeat(40);
        list_head(&head);
        assert_eq!(row().cause, waiting);
        let store = Store::local(url, &root, false).unwrap();
        store.publish(&head).unwrap();
        let approved = row();
        assert_eq!(approved.state.as_deref(), Some("finishing_up"));
        assert_eq!(approved.reason.as_deref(), Some("Approved"));
        assert_eq!(
            approved.started_at,
            Some(store.approved_at(&head).unwrap().to_string())
        );
        write(
            &ticket_path,
            ready.replace("blocked_by: []", "blocked_by: [alpha-2]"),
        );
        assert_eq!(
            row().cause,
            Some(Cause::Ticket {
                id: "alpha-2".into()
            })
        );
        list_head(&"b".repeat(40));
        assert_eq!(row().cause, waiting);
        fs::remove_file(home.join("listing.json")).unwrap();
        let report = state(home, &root, false);
        assert_eq!(
            report.projects.first().unwrap().github,
            Observation {
                status: "unavailable".into(),
                last_observed_at: None,
                age_seconds: None,
            }
        );
        assert_eq!(fs::read(hold_path).unwrap(), hold);
    }

    #[test]
    fn fix_round_does_not_inherit_the_preceding_rounds_stage_time() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let root = home.join("alpha");
        setup_forge(&home, &root);
        executable::install(&home.join("gh"), "#!/bin/sh\nprintf '[]\\n'\n", 0o755);
        executable::install(
            &home.join("hc"),
            r#"#!/bin/sh
case "$1 $2" in
  'ls --json') printf '%s\n' '{"terminals":[{"address":"t1","state":"live"}]}' ;;
  'get t1') printf '%s\n' '{"address":"t1","state":"live","labels":{"ticket":"alpha-1"},"status":{"state":"working"}}' ;;
  *) exit 1 ;;
esac
"#,
            0o755,
        );
        let dir = root.join("builds/alpha-1");
        fs::create_dir_all(&dir).unwrap();
        let brief = dir.join("brief-r4.md");
        let loop_file = dir.join("loop.md");
        let record = format!(
            "# Loop: alpha-1\n\n- Build name: alpha-1\n- Tickets: alpha-1\n- Worktree: {worktree}\n- Branch: feat/alpha-1\n- Base SHA: abc1234\n- Model: fixture\n- Coordinator: t2\n- Terminal: t1\n- Stage log: {{\"at\":\"2026-12-26T10:00:00Z\",\"kind\":\"stage\",\"from\":\"review\",\"to\":\"correct\",\"graph\":\"allowed\"}}\n- Fix rounds: 3\n- Brief: {brief}\n- Report: {report}\n",
            worktree = root.display(),
            brief = brief.display(),
            report = dir.join("report-r4.md").display(),
        );
        write(&loop_file, &record);
        let row = || ticket(state(&home, &root, false), "alpha-1");
        let without_evidence = row();
        assert_eq!(without_evidence.state.as_deref(), Some("building"));
        assert_eq!(without_evidence.round, Some(4));
        assert_eq!(without_evidence.started_at, None);
        assert_eq!(without_evidence.age_seconds, None);

        let brief_time: jiff::Timestamp = "2026-12-27T11:00:00Z".parse().unwrap();
        fs::File::create(&brief)
            .unwrap()
            .set_modified(brief_time.into())
            .unwrap();
        assert_eq!(row().started_at.as_deref(), Some("2026-12-27T11:00:00Z"));

        write(
            &loop_file,
            format!(
                "{record}- Stage log: {{\"at\":\"2026-12-27T12:00:00Z\",\"kind\":\"stage\",\"from\":\"correct\",\"to\":\"correct\",\"graph\":\"allowed\"}}\n"
            ),
        );
        assert_eq!(row().started_at.as_deref(), Some("2026-12-27T12:00:00Z"));
    }

    #[test]
    fn review_shows_a_gate_pass_until_a_result_for_its_head() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let root = home.join("alpha");
        project(&root, "alpha");
        let dir = root.join("builds/alpha-1");
        fs::create_dir_all(&dir).unwrap();
        let now = jiff::Timestamp::now().round(jiff::Unit::Second).unwrap();
        let started = now
            .checked_sub(jiff::SignedDuration::from_mins(12))
            .unwrap();
        let entered = now
            .checked_sub(jiff::SignedDuration::from_hours(3))
            .unwrap();
        let head = "a".repeat(40);
        let other = "b".repeat(40);
        let log = dir.join("loop.md");
        let legacy = format!(
            "# Loop: alpha-1\n\n- Build name: alpha-1\n- Tickets: alpha-1\n- Worktree: {worktree}\n- Branch: feat/alpha-1\n- Base SHA: {other}\n- Coordinator: t2\n- Model: fixture\n- Terminal: t1\n- Brief: {worktree}/builds/alpha-1/brief.md\n- Report: {worktree}/builds/alpha-1/report.md\n- Fix rounds: 0\n- Stage log: {{\"at\":\"{entered}\",\"kind\":\"stage\",\"from\":\"build\",\"to\":\"review\",\"graph\":\"allowed\"}}\n",
            worktree = root.display(),
        );
        let row = || ticket(state(&home, &root, false), "alpha-1");
        write(&log, &legacy);
        assert_eq!(row().reason.as_deref(), Some("In review"));

        let result = |check, head, result| {
            format!(
                "- Stage log: {{\"at\":\"{now}\",\"kind\":\"check\",\"check\":\"{check}\",\"head\":\"{head}\",\"result\":\"{result}\",\"stage\":\"review\",\"foreman\":\"t2\",\"evidence\":\"gates.json\"}}\n"
            )
        };
        let running = format!(
            "{legacy}{}- Stage log: {{\"at\":\"{started}\",\"kind\":\"event\",\"event\":\"check-start\",\"check\":\"gate\",\"head\":\"{head}\",\"stage\":\"review\",\"foreman\":\"t2\",\"evidence\":\"gate started\"}}\n{}{}{}",
            result("gate", head.as_str(), "pass"),
            result("gate", other.as_str(), "pass"),
            result("review", head.as_str(), "pass"),
            result("gate", head.as_str(), "skip"),
        );
        write(&log, &running);
        let answer = row();
        assert_eq!(answer.state.as_deref(), Some("finishing_up"));
        assert_eq!(answer.reason.as_deref(), Some("Tests running"));
        assert_eq!(answer.started_at, Some(started.to_string()));

        for verdict in ["pass", "fail"] {
            write(&log, format!("{running}{}", result("gate", &head, verdict)));
            assert_eq!(row().reason.as_deref(), Some("In review"));
        }
    }

    #[test]
    fn repeated_reads_leave_slot_files_and_coordinator_untouched() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let a = root.join("alpha");
        project(&a, "alpha");
        fs::create_dir(root.join("docket")).unwrap();
        write(
            &root.join("docket/config.toml"),
            format!("repos = [{a:?}]\n[builds]\nglobal = 2\n"),
        );
        let data = root.join(".local/share/docket");
        fs::create_dir_all(&data).unwrap();
        executable::install(
            &root.join("hc"),
            r#"#!/bin/sh
case "$1 $2" in
  'ls --json') printf '%s\n' '{"terminals":[{"address":"t1","state":"live"}]}' ;;
  'get t1') printf '%s\n' '{"address":"t1","state":"live","labels":{"role":"coordinator"},"status":{"state":"idle"}}' ;;
  *) printf '%s\n' "$*" >> "$HOME/unexpected-hc"; exit 1 ;;
esac
"#,
            0o755,
        );
        let history = data.join("wait-history.jsonl");
        let lines = [("started", "00:00:00"), ("freed", "00:05:00")];
        let mut original = Vec::new();
        for (event, time) in lines {
            writeln!(original, "{{\"at\":\"2020-01-01T{time}Z\",\"event\":\"{event}\",\"project\":\"alpha\",\"ticket\":\"alpha-1\",\"job\":\"new\"}}").unwrap();
        }
        // An ordinary replay would create a cache for this much history.
        original.extend(format!("{}\n", "x".repeat(8192)).repeat(513).into_bytes());
        write(&history, &original);
        for _ in 0..2 {
            let report = state(root, &a, false);
            assert_eq!(report.herdr.status, "fresh");
            let row = report.projects.first().unwrap().tickets.first().unwrap();
            assert_eq!(row.state.as_deref(), Some("stuck"));
            assert_eq!(row.started_at.as_deref(), Some("2020-01-01T00:05:00Z"));
            assert!(
                !root.join("unexpected-hc").exists(),
                "only Herdr reads allowed"
            );
            assert_eq!(fs::read(&history).unwrap(), original);
            assert_eq!(
                fs::read_dir(&data).unwrap().count(),
                1,
                "no cache or lock file"
            );
        }
        let mut tty = Command::new("script");
        #[cfg(target_os = "macos")]
        tty.args(["-q", "/dev/null", env!("CARGO_BIN_EXE_docket"), "stalled"]);
        #[cfg(not(target_os = "macos"))]
        tty.args(["-qec", "\"$DOCKET\" stalled", "/dev/null"]);
        let stuck = tty
            .current_dir(&a)
            .envs(support::sandbox(root))
            .env("DOCKET", env!("CARGO_BIN_EXE_docket"))
            .env("HC_SOCKET", root.join("no-herdr.sock"))
            .env("SHELL", "/bin/sh")
            .env(
                "PATH",
                std::env::join_paths([root, Path::new("/usr/bin"), Path::new("/bin")]).unwrap(),
            )
            .output()
            .unwrap();
        assert!(stuck.status.success(), "{stuck:?}");
        assert_eq!(
            String::from_utf8(stuck.stdout).unwrap().replace('\r', ""),
            "alpha-1 alpha-1 — Finished, waiting for review\n1 stuck\n"
        );
        assert_eq!(fs::read(&history).unwrap(), original);
        assert!(!root.join("unexpected-hc").exists());
    }
}
