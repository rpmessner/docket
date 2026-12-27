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
        Pull { url: String },
        Ticket { id: String },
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
