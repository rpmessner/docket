#![cfg(unix)]
mod board_fixture;
mod executable;
mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use docket_core::column::{Actor, Event, Run};
    use serde::Deserialize;
    use std::io::Write;

    #[derive(Deserialize)]
    struct Graph {
        epics: Vec<Epic>,
    }
    #[derive(Deserialize)]
    struct Epic {
        id: String,
        nodes: Vec<Node>,
        edges: Vec<Edge>,
    }
    #[derive(Deserialize)]
    struct Node {
        id: String,
        state: String,
        docs: Vec<String>,
        unblocks: usize,
        layer: usize,
        row: usize,
    }
    #[derive(Deserialize)]
    struct Edge {
        from: String,
        to: String,
        waypoints: Vec<usize>,
        tracks: Vec<Option<usize>>,
    }
    use std::{fs, os::unix::fs::symlink, path::PathBuf, process::Command};

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("cleanup");
        }
    }
    impl Fixture {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("graph-{name}-{}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let repo = Self(root);
            assert!(
                Command::new("git")
                    .args(["init", "-q"])
                    .arg(&repo.0)
                    .status()
                    .unwrap()
                    .success()
            );
            let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
                .map(|p| p.join("git"))
                .find(|p| p.is_file())
                .unwrap();
            symlink(git.canonicalize().unwrap(), repo.0.join("git")).unwrap();
            fs::create_dir(repo.0.join("tickets")).unwrap();
            for (id, kind, parent, status, dependencies) in [
                ("x-a", "epic", "null", "open", ""),
                ("x-a.1", "task", "x-a", "in_progress", ""),
                ("x-a.2", "task", "x-a", "open", "x-a.1"),
                ("x-a.10", "task", "x-a", "open", "x-a.1, x-a.2"),
                ("x-b", "epic", "null", "open", ""),
                ("x-b.1", "task", "x-b", "open", "x-a.1"),
            ] {
                let mut file = fs::File::create(repo.0.join(format!("tickets/{id}.md"))).unwrap();
                write!(file,"---\nid: {id}\ntitle: Test\ntype: {kind}\nstatus: {status}\npriority: 2\nparent: {parent}\nblocked_by: [{dependencies}]\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-12\nclosed: null\nclose_reason: null\n---\n\nText.\n{}", super::fixtures::proposal()).unwrap();
            }
            let docs = repo.0.join("builds/x-a.1");
            fs::create_dir_all(docs.join("evidence")).unwrap();
            for name in ["report.md", "brief.md"] {
                fs::File::create(docs.join(name)).unwrap();
            }
            repo
        }
        fn run(&self, args: &[&str]) -> Vec<u8> {
            let out = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&self.0)
                .envs(super::support::sandbox(&self.0))
                .env("PATH", &self.0)
                .env("XDG_STATE_HOME", &self.0)
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{args:?}: {}",
                String::from_utf8(out.stderr).unwrap()
            );
            out.stdout
        }
        fn run_as(&self, terminal: Option<&str>, args: &[&str]) -> std::process::Output {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_docket"));
            cmd.current_dir(&self.0)
                .envs(super::support::sandbox(&self.0))
                .env("PATH", &self.0)
                .env("XDG_STATE_HOME", &self.0)
                .env_remove("HC_TERMINAL_ID")
                .args(args);
            if let Some(terminal) = terminal {
                cmd.env("HC_TERMINAL_ID", terminal);
            }
            cmd.output().unwrap()
        }
        fn graph(&self, args: &[&str]) -> Graph {
            serde_json::from_slice(&self.run(args)).unwrap()
        }

        fn start(&self, id: &str) {
            super::board_fixture::move_card(&self.0, id, Actor::Owner, Event::Schedule, Run::Idle);
            super::board_fixture::move_card(
                &self.0,
                id,
                Actor::Coordinator,
                Event::PickUp,
                Run::Running,
            );
        }

        fn stalled(&self, id: &str) -> Option<Accounted> {
            let report: StalledReport =
                serde_json::from_slice(&self.run(&["stalled", "--json"])).unwrap();
            report
                .tickets
                .into_iter()
                .find(|row| row.id == id)
                .map(|row| row.accounted)
        }

        fn fake_hc(&self, script: &str) {
            crate::executable::install(
                &self.0.join("hc"),
                &format!("#!/bin/sh\n{script}\n"),
                0o700,
            );
        }
    }

    #[derive(Deserialize)]
    struct StalledReport {
        tickets: Vec<StalledRow>,
    }
    #[derive(Deserialize)]
    struct StalledRow {
        id: String,
        accounted: Accounted,
    }
    #[derive(Deserialize, Debug, Eq, PartialEq)]
    struct Accounted {
        kind: String,
        terminal: Option<String>,
    }

    #[test]
    fn issue_chat_does_not_make_a_saved_in_progress_card_a_live_build() {
        let repo = Fixture::new("claim");
        repo.fake_hc(
            r#"case "$1" in
ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
get) echo '{"state":"live","labels":{"ticket":"x-a.1","role":"issue-chat"}}' ;;
esac"#,
        );
        assert_eq!(repo.run(&["ready", "--json"]), b"[]\n");
        repo.start("x-a.1");
        assert_eq!(repo.stalled("x-a.1").unwrap().kind, "stalled");
        assert_eq!(repo.run(&["ready", "--json"]), b"[]\n");
        repo.fake_hc("exit 1");
        assert_eq!(repo.stalled("x-a.1"), None);
        assert_eq!(repo.run(&["ready", "--json"]), b"[]\n");
    }

    #[test]
    fn coordinator_self_build_is_building_until_coordinator_is_gone() {
        let repo = Fixture::new("self-build");
        repo.start("x-a.1");
        repo.run(&["build-limit", "1", "--owner"]);
        fs::File::create(repo.0.join("builds/x-a.1/loop.md"))
            .unwrap()
            .write_all(
                b"# Loop: x-a.1\n\n- Build name: x-self\n- Tickets: x-a.1\n- Worktree: /work/x-self\n- Branch: feat/x-a.1\n- Base SHA: 866e108aaea2865ea736562e48ab9b2b19b5f1df\n- Coordinator: t2j6\n- Author: coordinator\n",
            )
            .unwrap();
        // Live coordinator terminal (idle, no ticket= label).
        repo.fake_hc(
            r#"case "$1" in
ls) echo '{"terminals":[{"address":"t2j6","state":"live"}]}' ;;
get) echo '{"address":"t2j6","state":"live","labels":{"role":"coordinator"},"status":{"state":"idle","app":"claude-code"}}' ;;
esac"#,
        );
        assert_eq!(repo.run(&["ready", "--json"]), b"[]\n");
        assert_eq!(repo.graph(&["graph"]).epics[0].nodes[0].state, "building");
        assert_eq!(
            repo.stalled("x-a.1").unwrap(),
            Accounted {
                kind: "building".into(),
                terminal: Some("t2j6".into()),
            }
        );

        // A confirmed absence changes the diagnostic, not the card's saved column.
        repo.fake_hc(r#"echo '{"terminals":[]}'"#);
        let stopped = repo.stalled("x-a.1").unwrap();
        assert_eq!(stopped.kind, "stalled");
        assert_eq!(stopped.terminal, None);
        assert_eq!(repo.run(&["ready", "--json"]), b"[]\n");

        repo.fake_hc("exit 1");
        assert_eq!(repo.stalled("x-a.1"), None);
        assert_eq!(repo.run(&["ready", "--json"]), b"[]\n");
    }

    #[test]
    fn doc_takeover_writes_the_line_only_from_a_live_coordinator() {
        #[derive(Deserialize)]
        struct Shown {
            takeover: Option<Taken>,
        }
        #[derive(Deserialize)]
        struct Taken {
            coordinator: String,
        }
        let repo = Fixture::new("takeover-cli");
        let loop_path = repo.0.join("builds/x-a.1/loop.md");
        fs::File::create(&loop_path)
            .unwrap()
            .write_all(
                b"# Loop: x-a.1\n\n- Build name: x-build\n- Tickets: x-a.1\n- Worktree: /work/x-build\n- Branch: feat/x-a.1\n- Base SHA: 866e108aaea2865ea736562e48ab9b2b19b5f1df\n- Coordinator: t2j6\n- Model: m\n- Brief: /b\n- Report: /r\n- Fix rounds: 0\n- Terminal: t9\n",
            )
            .unwrap();
        repo.fake_hc(
            r#"case "$1" in
ls) echo '{"terminals":[{"address":"t2j6","state":"live"},{"address":"t3","state":"live"}]}' ;;
get) case "$2" in
  t2j6) echo '{"address":"t2j6","state":"live","labels":{"role":"coordinator"}}' ;;
  t3) echo '{"address":"t3","state":"live","labels":{"ticket":"x-a.2"}}' ;;
esac ;;
esac"#,
        );
        let before = fs::read(&loop_path).unwrap();
        for terminal in [None, Some("t3")] {
            let out = repo.run_as(terminal, &["doc", "takeover", "x-a.1"]);
            assert!(!out.status.success(), "{terminal:?}");
            assert_eq!(fs::read(&loop_path).unwrap(), before);
        }
        let out = repo.run_as(Some("t2j6"), &["doc", "takeover", "x-a.2"]);
        assert!(!out.status.success(), "open ticket must be refused");
        let out = repo.run_as(Some("t2j6"), &["doc", "takeover", "x-a.1"]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8(out.stderr).unwrap()
        );
        let text = fs::read_to_string(&loop_path).unwrap();
        assert!(
            text.lines()
                .last()
                .is_some_and(|line| line.starts_with("- Taken over: ")
                    && line.ends_with(" by coordinator t2j6")),
            "{text}"
        );
        let out = repo.run_as(Some("t2j6"), &["doc", "takeover", "x-a.1"]);
        assert!(!out.status.success(), "second takeover must be refused");
        let shown: Shown =
            serde_json::from_slice(&repo.run(&["doc", "show", "loop", "x-a.1"])).unwrap();
        assert_eq!(shown.takeover.unwrap().coordinator, "t2j6");
        let check = String::from_utf8(repo.run(&["check", "--json"])).unwrap();
        assert!(!check.contains("claimed, nothing running"), "{check}");
    }

    #[test]
    fn coordinator_takeover_is_building_while_coordinator_is_live() {
        let repo = Fixture::new("takeover");
        repo.start("x-a.1");
        // A build wrote this loop; its terminal t9 is gone.
        fs::File::create(repo.0.join("builds/x-a.1/loop.md"))
            .unwrap()
            .write_all(
                b"# Loop: x-a.1\n\n- Build name: x-build\n- Tickets: x-a.1\n- Worktree: /work/x-build\n- Branch: feat/x-a.1\n- Base SHA: 866e108aaea2865ea736562e48ab9b2b19b5f1df\n- Coordinator: t2j6\n- Model: m\n- Brief: /b\n- Report: /r\n- Fix rounds: 0\n- Terminal: t9\n",
            )
            .unwrap();
        repo.fake_hc(
            r#"case "$1" in
ls) echo '{"terminals":[{"address":"t2j6","state":"live"}]}' ;;
get) echo '{"address":"t2j6","state":"live","labels":{"role":"coordinator"},"status":{"state":"idle","app":"claude-code"}}' ;;
esac"#,
        );
        assert_eq!(repo.stalled("x-a.1").unwrap().kind, "stalled");

        // The coordinator takes over: the latest loop record names it.
        let mut loop_file = fs::OpenOptions::new()
            .append(true)
            .open(repo.0.join("builds/x-a.1/loop.md"))
            .unwrap();
        loop_file
            .write_all(b"- Taken over: 2026-12-18T10:00:00Z by coordinator t2j6\n")
            .unwrap();
        drop(loop_file);
        assert_eq!(repo.run(&["ready", "--json"]), b"[]\n");
        assert_eq!(repo.graph(&["graph"]).epics[0].nodes[0].state, "building");
        let row = repo.stalled("x-a.1").unwrap();
        assert_eq!(row.kind, "building");
        assert_eq!(row.terminal.as_deref(), Some("t2j6"));

        // Once the coordinator is gone the takeover no longer counts.
        repo.fake_hc(r#"echo '{"terminals":[]}'"#);
        assert_eq!(repo.stalled("x-a.1").unwrap().kind, "stalled");
    }

    #[test]
    fn one_terminal_can_build_multiple_tickets() {
        #[derive(Deserialize)]
        struct Capacity {
            running: usize,
            repo_running: usize,
            ids: Vec<String>,
            next: Vec<String>,
        }
        let repo = Fixture::new("multi");
        repo.fake_hc(r#"echo '{"terminals":[]}'"#);
        repo.start("x-a.1");
        for (label, primary, count) in [
            ("x-a.1", "x-a.1", 1),
            ("x-a.2,x-a.1", "x-a.2", 2),
            ("x-a.2,x-a.1,x-a.10", "x-a.2", 3),
            (" other-a , x-a.1 , x-a.2 , x-missing ", "other-a", 2),
        ] {
            repo.fake_hc(&format!(
                r#"echo "$*" >> calls
case "$1" in
ls) echo '{{"terminals":[{{"address":"t1","state":"live"}}]}}' ;;
get) echo '{{"state":"live","labels":{{"ticket":"{label}"}}}}' ;;
*) exit 1 ;;
esac"#
            ));
            assert_eq!(repo.run(&["ready", "--json"]), b"[]\n", "{label}");
            let graph = repo.graph(&["graph"]);
            for (index, node) in graph.epics[0].nodes.iter().enumerate() {
                assert_eq!(node.state == "building", index < count, "{label}");
            }
            let capacity: Capacity =
                serde_json::from_slice(&repo.run(&["capacity", "--json"])).unwrap();
            assert_eq!((capacity.running, capacity.repo_running), (1, 1));
            assert_eq!(capacity.ids, [primary]);
            assert_eq!(capacity.next, Vec::<String>::new());
        }
    }

    #[test]
    fn labels_override_status_only_for_live_terminals() {
        let repo = Fixture::new("live");
        repo.fake_hc(r#"case "$1 $2" in
        'ls --json') echo '{"terminals":[{"address":"t1","state":"live"},{"address":"t2","state":"live"}]}' ;;
        'get t1') echo '{"state":"live","labels":{"ticket":"x-a.2"}}' ;;
        'get t2') echo '{"state":"finished","labels":{"ticket":"x-a.1"}}' ;;
        *) exit 1 ;;
        esac"#);
        let graph = repo.graph(&["graph"]);
        assert_eq!(graph.epics[0].nodes[0].state, "ready");
        assert_eq!(graph.epics[0].nodes[1].state, "building");
    }

    #[test]
    fn unavailable_herdr_falls_back_within_one_budget() {
        let repo = Fixture::new("unavailable");
        for script in [
            "exit 1",
            "echo garbage",
            r#"echo '{"terminals":[{"address":"t1","state":"invalid"}]}'"#,
            "exec /bin/sleep 5",
        ] {
            repo.fake_hc(script);
            let start = std::time::Instant::now();
            let graph = repo.graph(&["graph"]);
            assert_eq!(graph.epics[0].nodes[0].state, "building");
            assert!(start.elapsed() < std::time::Duration::from_secs(2));
        }
    }

    #[test]
    fn graph_without_hc() {
        let repo = Fixture::new("absent");
        let epics = repo.graph(&["graph", "--json", "x-a"]).epics;
        assert_eq!(epics.len(), 1);
        let epic = &epics[0];
        assert_eq!(epic.id, "x-a");
        let nodes = &epic.nodes;
        assert_eq!(nodes[0].state, "building");
        assert_eq!(nodes[0].docs, ["brief.md", "evidence", "report.md"]);
        assert_eq!(nodes[0].unblocks, 3);
        assert_eq!(nodes[1].state, "blocked");
        assert_eq!(nodes[2].layer, 2);
        assert_eq!(nodes[2].id, "x-a.10");
        let edge = &epic.edges[1];
        assert_eq!(edge.from, "x-a.1");
        assert_eq!(edge.to, "x-a.10");
        assert_eq!(edge.waypoints.len(), 1);
        assert_ne!(edge.waypoints[0], nodes[1].row);
        assert_eq!(edge.tracks.len(), 2);
        let all = repo.graph(&["graph"]);
        assert_eq!(all.epics[1].nodes[0].state, "blocked");
        assert!(all.epics[1].edges.is_empty());
        for args in [&["ls"][..], &["ready"], &["tree"], &["show", "x-a"]] {
            assert_ne!(repo.run(args), Vec::<u8>::new());
        }
    }
}
