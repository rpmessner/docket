mod executable;
mod support;

#[cfg(test)]
mod tests {
    use super::{executable, support};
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
        label: String,
        backlog: bool,
        holds_up: usize,
        tickets: Vec<TicketRef>,
        ticket: Option<TicketRef>,
        map: Option<TicketRef>,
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
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Cause {
        kind: String,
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

    fn state(root: &Path, cwd: &Path, all: bool) -> Report {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .current_dir(cwd)
            .envs(support::sandbox(root))
            .env("HC_SOCKET", root.join("no-herdr.sock"))
            .env(
                "PATH",
                std::env::join_paths([root, Path::new("/usr/bin"), Path::new("/bin")]).unwrap(),
            )
            .args(["ticket-state", "--json"]);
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
                    cause: Some(Cause {
                        kind: "owner".into()
                    }),
                    started_at: None,
                    age_seconds: None,
                    round: None
                },
                Row {
                    id: "alpha-2".into(),
                    backlog: true,
                    state: None,
                    reason: None,
                    cause: None,
                    started_at: None,
                    age_seconds: None,
                    round: None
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

    #[test]
    fn blocked_json_groups_loaded_foreign_chains_cycles_planning_and_dates() {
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
        assert_eq!(all.blocked.count, 7);
        let observed: Vec<_> = all
            .blocked
            .causes
            .iter()
            .map(|g| (g.kind.as_str(), g.holds_up))
            .collect();
        assert_eq!(
            observed,
            [("planning", 2), ("ticket", 2), ("cycle", 2), ("date", 1)]
        );
        assert!(all.blocked.causes.iter().any(|g| {
            g.map.as_ref().is_some_and(|map| {
                map.id == "alpha-4" && map.project.as_deref() == Some(a.as_path())
            })
        }));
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
        assert_eq!(one.count, 5);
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
    }
}
