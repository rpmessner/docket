mod support;

#[cfg(test)]
mod tests {
    use docket_core::question::{Action, Kind, Question, Questions, State};
    use serde::{Deserialize, de::DeserializeOwned};
    use std::{
        fs,
        io::Write,
        path::{Path, PathBuf},
        process::{Command, Output},
    };
    use tempfile::TempDir;

    const TICKET: &str = "test-1";
    const REASON: &str = "Scope changed: \"leave it alone\".\nDo not retire its replacement.";

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Filed {
        id: String,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(deny_unknown_fields)]
    struct Build {
        brief: PathBuf,
        terminal: String,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(deny_unknown_fields)]
    struct Instruction {
        id: String,
        kind: String,
        ticket: String,
        build: Build,
        reason: String,
        acceptance: String,
        state: String,
    }

    fn run(root: &Path, args: &[&str]) -> Output {
        run_with(Path::new(env!("CARGO_BIN_EXE_docket")), root, args)
    }

    fn run_with(binary: &Path, root: &Path, args: &[&str]) -> Output {
        Command::new(binary)
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env_remove("HC_TERMINAL_ID")
            .args(args)
            .output()
            .expect("docket")
    }

    fn json<T: DeserializeOwned>(out: &Output) -> T {
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn write(path: &Path, text: &str) {
        fs::File::create(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }

    fn scratch() -> TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        assert!(run(root, &["init", "--prefix", "test"]).status.success());
        write(
            &root.join("tickets/test-1.md"),
            include_str!("../../docket-core/tests/fixtures/complete.ticket"),
        );
        dir
    }

    fn refusal(out: Output, reason: &str) {
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains(reason), "{stderr}");
    }

    fn build(root: &Path, brief: &str, terminal: &str) {
        let dir = root.join("builds/test-1");
        fs::create_dir_all(&dir).unwrap();
        let brief = dir.join(brief);
        write(&brief, "# Test build\n");
        write(
            &dir.join("loop.md"),
            &format!(
                "# Loop: test-1\n\n\
                 - Build name: example\n- Tickets: test-1\n- Worktree: /tmp/example\n\
                 - Branch: feat/example\n- Base SHA: 1111111111111111111111111111111111111111\n\
                 - Coordinator: t1\n- Model: pi/test\n- Brief: {}\n- Report: /tmp/report.md\n\
                 - Fix rounds: 0\n- Launch: attempted\n- Terminal: {terminal}\n",
                brief.display()
            ),
        );
    }

    fn ask(root: &Path) -> Output {
        run(
            root,
            &[
                "instruction",
                "abandon",
                TICKET,
                "--reason",
                REASON,
                "--json",
            ],
        )
    }

    fn request(root: &Path) -> String {
        json::<Filed>(&ask(root)).id
    }

    fn listed(root: &Path) -> Vec<Instruction> {
        json(&run(root, &["instruction", "list", TICKET, "--json"]))
    }

    fn respond(root: &Path, id: &str, action: Action) {
        let store = Questions::open(root).unwrap();
        let card = store.show(id).unwrap();
        store.respond(&card, action).unwrap();
    }

    fn outcome(root: &Path, id: &str, acceptance: &str) -> Output {
        run(
            root,
            &[
                "instruction",
                "outcome",
                id,
                "--acceptance",
                acceptance,
                "--detail",
                "Retirement confirmed",
                "--json",
            ],
        )
    }

    #[test]
    fn only_accepting_the_build_card_exposes_a_pending_instruction() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let id = request(root);
        let card: Question = json(&run(root, &["question", "show", &id, "--json"]));
        assert_eq!(card.header.kind, Kind::Confirm);
        assert_eq!(card.header.ticket.as_deref(), Some(TICKET));
        assert!(card.ask.contains("t2"));
        assert_eq!(listed(root), Vec::<Instruction>::new());
        respond(root, &id, Action::Accept);
        let rows = listed(root);
        let accepted: Question = json(&run(root, &["question", "show", &id, "--json"]));
        let acceptance = format!("{}#1", accepted.header.answered.unwrap());
        assert_eq!(
            rows,
            [Instruction {
                id,
                kind: "abandon".into(),
                ticket: TICKET.into(),
                build: Build {
                    brief: root.join("builds/test-1/brief.md"),
                    terminal: "t2".into(),
                },
                reason: REASON.into(),
                acceptance,
                state: "pending".into(),
            }]
        );
    }

    #[test]
    fn a_later_build_using_the_same_branch_and_terminal_is_stale() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let id = request(root);
        respond(root, &id, Action::Accept);
        build(root, "brief-r2.md", "t2");
        let rows = listed(root);
        assert_eq!(rows[0].state, "stale");
        assert_eq!(rows[0].build.brief, root.join("builds/test-1/brief.md"));
    }

    #[test]
    fn a_restart_changes_the_build_binding_without_changing_its_brief() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let id = request(root);
        respond(root, &id, Action::Accept);
        let path = root.join("builds/test-1/loop.md");
        let original = fs::read_to_string(&path).unwrap();
        let restarting = format!(
            "{original}- Restart: 2026-12-21T20:00:00Z previous terminal t2, reason terminal gone\n"
        );
        write(&path, &restarting);
        assert_eq!(listed(root)[0].state, "stale");
        refusal(ask(root), "no build recorded");
        write(&path, &format!("{restarting}- Restart terminal: t3\n"));
        let next = request(root);
        respond(root, &next, Action::Accept);
        let rows = listed(root);
        assert!(
            rows.iter().any(|row| {
                row.id == next && row.build.terminal == "t3" && row.state == "pending"
            })
        );
        assert!(rows.iter().any(|row| row.id == id && row.state == "stale"));
    }

    #[test]
    fn an_ordinary_confirmation_cannot_authorize_abandonment() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let q: Question = json(&run(
            root,
            &[
                "question",
                "new",
                "--ticket",
                TICKET,
                "--kind",
                "confirm",
                "--title",
                "Abandon this build?",
                "--ask",
                "Abandon the build for test-1 on terminal t2?",
                "--json",
            ],
        ));
        respond(root, &q.header.id, Action::Accept);
        assert_eq!(listed(root), Vec::<Instruction>::new());
    }

    #[test]
    fn a_retirement_receipt_never_authorizes_abandonment() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let path = root.join("builds/test-1/loop.md");
        let launched = fs::read_to_string(&path).unwrap();
        let receipt = r#"{"at":"2026-12-21T20:00:00Z","kind":"stage","to":"end","reason":"retired without a pull request","evidence":"retire --abandon"}"#;
        write(&path, &format!("{launched}- Stage log: {receipt}\n"));
        assert_eq!(listed(root), Vec::<Instruction>::new());
        refusal(ask(root), "no build recorded");
    }

    #[test]
    fn a_ticket_without_a_launched_build_is_refused() {
        let dir = scratch();
        refusal(ask(dir.path()), "no build recorded");
    }

    #[test]
    fn only_a_response_to_the_displayed_card_can_accept_it() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let id = request(root);
        refusal(
            run(root, &["question", "answer", &id, "--accept"]),
            "only the owner",
        );
        refusal(
            run(root, &["question", "answer", &id, "--owner", "--accept"]),
            "displayed question card",
        );
        respond(root, &id, Action::Write("yes".into()));
        assert_eq!(listed(root), Vec::<Instruction>::new());
    }

    #[test]
    fn the_same_build_cannot_get_a_second_unresolved_abandonment_question() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        request(root);
        refusal(ask(root), "already has an abandonment question");
        let rows: Vec<Question> = json(&run(root, &["question", "ls", "--json"]));
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn an_outcome_can_be_recorded_once_after_retirement() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let id = request(root);
        respond(root, &id, Action::Accept);
        let mut expected = listed(root).pop().unwrap();
        fs::remove_file(root.join("builds/test-1/loop.md")).unwrap();
        expected.state = "handled".into();
        assert_eq!(
            json::<Instruction>(&outcome(root, &id, &expected.acceptance)),
            expected
        );
        refusal(outcome(root, &id, &expected.acceptance), "already handled");
        assert_eq!(listed(root), [expected]);
    }

    #[test]
    fn reopening_revokes_the_old_acceptance() {
        let dir = scratch();
        let root = dir.path();
        build(root, "brief.md", "t2");
        let id = request(root);
        respond(root, &id, Action::Accept);
        let old = listed(root).pop().unwrap().acceptance;
        respond(root, &id, Action::Reopen);
        assert_eq!(listed(root), Vec::<Instruction>::new());
        respond(root, &id, Action::Accept);
        assert_ne!(old, listed(root)[0].acceptance);
        refusal(outcome(root, &id, &old), "acceptance changed");
    }

    #[test]
    fn question_reader_ignores_abandonment_sidecar() {
        #[derive(Deserialize)]
        struct Identity {
            revision: String,
        }
        let dir = scratch();
        let root = dir.path();
        let previous = std::env::var_os("DOCKET_COMPAT_READER");
        let binary = if let Some(reader) = &previous {
            let binary = Path::new(reader);
            let identity: Identity =
                json(&run_with(binary, root, &["updater", "identity", "--json"]));
            assert_eq!(
                identity.revision,
                "55b1b39a69c76835d2183edd9acc6d1a406de80d"
            );
            binary
        } else {
            Path::new(env!("CARGO_BIN_EXE_docket"))
        };
        build(root, "brief.md", "t2");
        let id = request(root);
        let sidecar = root.join(format!(".git/docket/questions/{id}.abandonment.json"));
        assert!(sidecar.is_file());
        let read_previous = || run_with(binary, root, &["question", "ls", "--json"]);
        let [open]: [Question; 1] = json(&read_previous());
        assert_eq!(open.header.kind, Kind::Confirm);
        assert_eq!(open.header.status, State::Open);
        assert_eq!(open.header.id, id);
        respond(root, &id, Action::Accept);
        let current = listed(root);
        let handled: Instruction = json(&outcome(root, &id, &current[0].acceptance));
        assert_eq!(handled.state, "handled");
        let old = read_previous();
        let [answered]: [Question; 1] = json(&old);
        assert_eq!(answered.header.answer, Some(Action::Accept));
        assert_eq!(old.stdout, run(root, &["question", "ls", "--json"]).stdout);
    }
}
