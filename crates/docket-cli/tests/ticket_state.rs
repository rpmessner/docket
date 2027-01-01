mod board_fixture;
mod executable;
mod support;

#[cfg(test)]
mod tests {
    use super::{executable, support};
    use docket_core::slots::history::{Event as SlotEvent, WaitLine};
    use serde::Deserialize;
    use std::{fs, io::Write, path::Path, process::Command};

    #[derive(Debug, Deserialize)]
    struct Report {
        herdr: Observation,
        projects: Vec<Project>,
    }

    #[derive(Debug, Deserialize)]
    struct TicketRef {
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

    fn read_json<T: serde::de::DeserializeOwned>(home: &Path, root: &Path, args: &[&str]) -> T {
        let out = docket(home, root).args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    #[test]
    fn migration_ignores_settled_pauses_and_does_not_schedule_deferred_work() {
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
        let report = state(root, &a, false);
        let rows: Vec<_> = report.projects[0]
            .tickets
            .iter()
            .map(|r| (r.id.as_str(), r.column.as_str()))
            .collect();
        assert_eq!(
            rows,
            [
                ("alpha-1", "backlog"),
                ("alpha-2", "backlog"),
                ("alpha-3", "done")
            ]
        );
        assert_eq!(fs::read_to_string(pause).unwrap(), record);
        assert!(read_json::<Vec<TicketRef>>(root, &a, &["ready", "--json"]).is_empty());
    }

    fn experimentally_ready(root: &Path, id: &str) {
        write(
            &root.join(format!("tickets/{id}.column.json")),
            r#"{"from":"backlog","column":"ready","cause":"schedule","actor":"owner","at":"2026-12-29T00:00:00Z"}"#,
        );
    }

    #[test]
    fn lists_saved_cards_in_one_or_all_projects_on_a_cold_herdr_read() {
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
            tickets
                .iter()
                .map(|row| (row.id.as_str(), row.column.as_str(), row.backlog))
                .collect::<Vec<_>>(),
            [
                ("alpha-1", "backlog", true),
                ("alpha-2", "backlog", true),
                ("alpha-3", "done", false)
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

    #[test]
    fn on_deck_previews_grants_in_machine_order_without_making_them() {
        use docket_core::column::{Actor, Event, Run};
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
            super::board_fixture::move_card(
                path,
                &format!("{prefix}-1"),
                Actor::Owner,
                Event::Schedule,
                Run::Idle,
            );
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
            .filter(|line| line.event == SlotEvent::Granted)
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
        assert_eq!(missed.column, "ready");
        assert_ne!(missed.deck, Some(Deck::Starting));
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
    fn first_load_excludes_groupings_and_uses_live_evidence_not_old_waits() {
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
        let report = state(home, &root, false);
        let rows: Vec<_> = report.projects[0]
            .tickets
            .iter()
            .map(|r| (r.id.as_str(), r.column.as_str()))
            .collect();
        assert_eq!(
            rows,
            [
                ("alpha-1", "review"),
                ("alpha-2", "backlog"),
                ("alpha-3", "done"),
                ("alpha-4.1", "backlog"),
                ("alpha-5", "backlog"),
                ("alpha-6", "backlog"),
                ("alpha-7", "in_progress"),
                ("alpha-8", "backlog"),
                ("alpha-9.1", "backlog"),
            ]
        );
        let repo = docket_core::Repository::load(&root).unwrap();
        assert_eq!(repo.get("alpha-8").unwrap().previous_wait(), None);
        assert!(read_json::<Vec<TicketRef>>(home, &root, &["ready", "--json"]).is_empty());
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
        assert_eq!(previously_held.previous_wait(), None);
        assert_eq!(previously_held.column_move(), None);
        let ready: Vec<TicketRef> = read_json(home, &root, &["ready", "--json"]);
        assert!(ready.is_empty(), "{ready:?}");
    }

    #[test]
    fn closing_a_board_card_does_not_modify_the_retired_mark() {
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
    fn saved_cutover_keeps_a_binding_instruction_on_the_blocked_card() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("alpha");
        project(&root, "alpha");
        let path = root.join("tickets/alpha-1.md");
        let mut body = fs::read_to_string(&path).unwrap();
        body.push_str("\n## Notes\n\n- 2026-12-25 owner: [instruction f960114c3a07 stop round 1 terminal t42] Wait here\n");
        fs::remove_file(&path).unwrap();
        write(&path, &body);
        write(
            &root.join("tickets/.board-cutover.json"),
            r#"{"at":"2026-12-26T00:00:00Z","moves":{"alpha-1":{"from":"in_progress","column":"blocked","cause":"wait","actor":"coordinator","at":"2026-12-26T00:00:00Z","public_reason":"Wait here","wait_target":"instruction:f960114c3a07"}},"previous_waits":{"alpha-1":{"reason":"Wait here","waits_on":"instruction:f960114c3a07"}}}"#,
        );
        for _ in 0..2 {
            let repo = docket_core::Repository::load(&root).unwrap();
            let card = repo.get("alpha-1").unwrap();
            assert_eq!(card.column(), docket_core::column::Column::Blocked);
            let saved = card.column_move().unwrap();
            assert_eq!(saved.wait_target(), Some("instruction:f960114c3a07"));
            assert_eq!(saved.public_reason(), Some("Wait here"));
            let history = card.previous_wait().unwrap();
            assert_eq!(history.reason, "Wait here");
            assert_eq!(history.waits_on, "instruction:f960114c3a07");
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
    fn an_imported_owner_step_remains_open_at_its_saved_id() {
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
        let created = "2026-12-26T00:00:00Z";
        let stamp: jiff::Timestamp = created.parse().unwrap();
        let id = format!("alpha-s-hold-alpha-4-{}", stamp.as_nanosecond());
        let instruction = "Pull a boss on three different classes and note the class and spec";
        let saved = root.join(format!(".git/docket/steps/{id}.json"));
        fs::create_dir_all(saved.parent().unwrap()).unwrap();
        write(
            &saved,
            serde_json::to_vec(&serde_json::json!({
                "id": id, "repo": "alpha", "ticket": "alpha-4", "instruction": instruction,
                "then": "Resume alpha-4", "asked_by": "t7", "created": created, "state": "open"
            }))
            .unwrap(),
        );
        write(&root.join("tickets/.board-cutover.json"), serde_json::to_vec(&serde_json::json!({
            "at": created, "moves": { "alpha-4": { "from": "in_progress", "column": "blocked",
                "cause": "wait", "actor": "coordinator", "at": created, "public_reason": "Waiting for the owner step", "wait_target": id } }
        })).unwrap());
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
    fn automatic_board_move_keeps_live_work_and_exact_head_approval() {
        use docket_core::{
            Repository,
            column::{Actor, Change, Event, Run},
            pull::receipt::{Store, Verdict},
        };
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
        let seed = root.join("tickets/.board-cutover.json");
        assert!(!seed.exists());
        let ready: Vec<TicketRef> = read_json(home, &root, &["ready", "--json"]);
        assert!(ready.is_empty(), "no legacy work may start automatically");
        let saved = fs::read(&seed).unwrap();
        let again: Vec<TicketRef> = read_json(home, &root, &["ready", "--json"]);
        assert!(again.is_empty());
        assert_eq!(fs::read(seed).unwrap(), saved);
        assert_eq!(receipt.check(&head), Verdict::OwnerApproved);
        assert_ne!(receipt.check(&"b".repeat(40)), Verdict::OwnerApproved);
        Repository::move_column(
            &root,
            "alpha-7",
            None,
            Change {
                actor: Actor::Owner,
                cause: Event::Schedule,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
        assert_saved_board(home, &root, url);
    }

    fn assert_saved_board(home: &Path, root: &Path, url: &str) {
        use docket_core::{Repository, column::Column};
        #[derive(Deserialize)]
        struct Capacity {
            next: Vec<String>,
        }
        let repo = Repository::load(root).unwrap();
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
        let beta: Vec<TicketRef> = read_json(home, &other, &["ready", "--json"]);
        assert!(beta.is_empty());
        assert!(other.join("tickets/.board-cutover.json").is_file());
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
    fn pull_observations_do_not_reschedule_a_review_or_its_dependent() {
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

        let report = state(home, &root, false);
        let row = |id| {
            report.projects[0]
                .tickets
                .iter()
                .find(|row| row.id == id)
                .unwrap()
        };
        for (id, url) in [("alpha-1", approved), ("alpha-5", review)] {
            let review = row(id);
            assert_eq!(review.column, "review");
            assert_eq!(review.cause, Some(Cause::Pull { url: url.into() }));
        }
        assert_eq!(row("alpha-4").column, "backlog");
        assert_eq!(
            fs::read_to_string(home.join("forge-reads")).unwrap(),
            "list\nlist\n"
        );
        assert!(read_json::<Vec<TicketRef>>(home, &root, &["ready", "--json"]).is_empty());
    }

    #[test]
    fn a_changed_or_unavailable_pull_head_does_not_change_the_saved_review_card() {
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
        let head = "a".repeat(40);
        list_head(&head);
        let original = row();
        assert_eq!(original.column, "review");
        assert_eq!(original.cause, Some(Cause::Pull { url: url.into() }));
        let board_path = root.join("tickets/.board-cutover.json");
        let saved = fs::read(&board_path).unwrap();
        let store = Store::local(url, &root, false).unwrap();
        store.publish(&head).unwrap();
        let approved = store.approved_at(&head).unwrap();
        assert_eq!(row().started_at, original.started_at);
        let changed = "b".repeat(40);
        list_head(&changed);
        assert_eq!(row().column, "review");
        assert_eq!(row().cause, original.cause);
        assert!(store.approved_at(&changed).is_err());
        assert_eq!(store.approved_at(&head).unwrap(), approved);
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
        assert_eq!(fs::read(board_path).unwrap(), saved);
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
        let read_loop = || docket_core::doc::read_loop_in(&root, "alpha-1").unwrap();
        assert_eq!(read_loop().stage_in_round_at(), None);
        assert_eq!(read_loop().round_brief_at(&root), None);

        let brief_time: jiff::Timestamp = "2026-12-27T11:00:00Z".parse().unwrap();
        fs::File::create(&brief)
            .unwrap()
            .set_modified(brief_time.into())
            .unwrap();
        assert_eq!(read_loop().round_brief_at(&root), Some(brief_time));

        write(
            &loop_file,
            format!(
                "{record}- Stage log: {{\"at\":\"2026-12-27T12:00:00Z\",\"kind\":\"stage\",\"from\":\"correct\",\"to\":\"correct\",\"graph\":\"allowed\"}}\n"
            ),
        );
        assert_eq!(
            read_loop().stage_in_round_at(),
            Some("2026-12-27T12:00:00Z".parse().unwrap())
        );
    }

    #[test]
    fn review_gate_start_stays_pending_until_a_result_for_its_head() {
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
        let read_loop = || docket_core::doc::read_loop_in(&root, "alpha-1").unwrap();
        write(&log, &legacy);
        assert_eq!(read_loop().pending_gate_at(), None);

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
        assert_eq!(read_loop().pending_gate_at(), Some(started));

        for verdict in ["pass", "fail"] {
            write(&log, format!("{running}{}", result("gate", &head, verdict)));
            assert_eq!(read_loop().pending_gate_at(), None);
        }
    }

    #[test]
    fn repeated_reads_leave_slot_files_and_coordinator_untouched() {
        use docket_core::column::{Actor, Event as MoveEvent, Run};
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let a = root.join("alpha");
        project(&a, "alpha");
        super::board_fixture::move_card(
            &a,
            "alpha-1",
            Actor::Owner,
            MoveEvent::Schedule,
            Run::Idle,
        );
        let started = super::board_fixture::move_card(
            &a,
            "alpha-1",
            Actor::Coordinator,
            MoveEvent::PickUp,
            Run::Running,
        );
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
  'ls --all') printf '%s\n' '{"terminals":[]}' ;;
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
            assert_eq!(row.column, "in_progress");
            assert_eq!(
                row.started_at.as_deref(),
                Some(started.at().to_string().as_str())
            );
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
            "Pull request read skipped.\nalpha-1 alpha-1 — Claimed, nothing running\n1 stuck\n"
        );
        assert_eq!(fs::read(&history).unwrap(), original);
        assert!(!root.join("unexpected-hc").exists());
    }
}
