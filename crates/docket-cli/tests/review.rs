mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use docket_core::question::review::{Comment, Decision, Verdict};
    use docket_core::question::{Action, Questions};
    use std::{
        fs,
        path::PathBuf,
        process::{Command, Output},
    };
    use tempfile::TempDir;

    const NOTE: &str = "notes/research/live-delays.md";

    struct Repo {
        _dir: TempDir,
        cwd: PathBuf,
    }

    fn put(path: &std::path::Path, text: &str) {
        use std::io::Write as _;
        fs::File::create(path)
            .expect("file")
            .write_all(text.as_bytes())
            .expect("write");
    }

    #[derive(serde::Deserialize)]
    struct Shown {
        id: String,
        answer: Option<Action>,
    }

    fn utf8(bytes: &[u8]) -> String {
        String::from_utf8(bytes.to_vec()).expect("utf8")
    }

    fn ticket(id: &str, parent: &str, labels: &str, status: &str) -> String {
        format!(
            "---\nid: {id}\ntitle: \"Research: live delays\"\ntype: task\nstatus: {status}\npriority: 2\nparent: {parent}\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: [{labels}]\ncreated: 2026-12-12\nclosed: null\nclose_reason: null\n---\n\n{}",
            super::fixtures::proposal()
        )
    }

    impl Repo {
        /// test-1 is research with a child test-1.1; test-2 is ordinary work.
        fn new() -> Self {
            let dir = tempfile::tempdir().expect("scratch");
            let cwd = dir.path().to_owned();
            let repo = Self { _dir: dir, cwd };
            repo.git(&["init", "-q"]);
            fs::create_dir_all(repo.cwd.join("tickets")).expect("tickets");
            fs::create_dir_all(repo.cwd.join("notes/research")).expect("notes");
            let write = |name: &str, text: String| put(&repo.cwd.join("tickets").join(name), &text);
            write(
                "test-1.md",
                ticket("test-1", "null", "wayfinder:research", "in_progress"),
            );
            write("test-1.1.md", ticket("test-1.1", "test-1", "", "open"));
            write("test-2.md", ticket("test-2", "null", "", "open"));
            put(
                &repo.cwd.join(NOTE),
                "# Live delays\n\n## Summary\n\nText.\n",
            );
            put(&repo.cwd.join("docket.toml"), "prefix = 'test'\n");
            repo
        }

        fn git(&self, args: &[&str]) {
            assert!(
                Command::new("git")
                    .current_dir(&self.cwd)
                    .args(args)
                    .status()
                    .expect("git")
                    .success()
            );
        }

        fn docket(&self, args: &[&str]) -> Output {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&self.cwd)
                .env("HOME", &self.cwd)
                .env_remove("HC_TERMINAL_ID")
                .envs(super::support::sandbox(&self.cwd))
                .args(args)
                .output()
                .expect("docket")
        }

        fn refused(&self, args: &[&str], words: &str) {
            let before = self.records();
            let out = self.docket(args);
            assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
            let err = utf8(&out.stderr);
            assert!(err.contains(words), "{args:?}: {err}");
            assert_eq!(self.records(), before, "{args:?} wrote a record");
        }

        fn ok(&self, args: &[&str]) -> String {
            let out = self.docket(args);
            assert!(out.status.success(), "{args:?}: {out:?}");
            utf8(&out.stdout)
        }

        fn records(&self) -> Vec<(String, String)> {
            let mut all = Vec::new();
            for dir in ["tickets", "questions"] {
                let Ok(entries) = fs::read_dir(self.cwd.join(dir)) else {
                    continue;
                };
                for entry in entries {
                    let path = entry.expect("entry").path();
                    all.push((
                        path.display().to_string(),
                        fs::read_to_string(&path).expect("record"),
                    ));
                }
            }
            all.sort();
            all
        }

        fn report(&self) -> String {
            let out = self.ok(&["review", "report", "test-1", "--note", NOTE, "--json"]);
            let q: Shown = serde_json::from_str(&out).expect("json");
            q.id
        }

        fn finish(&self, id: &str, decision: Decision) {
            let store = Questions::open(&self.cwd).expect("store");
            let card = store.show(id).expect("card");
            let comments = vec![Comment {
                note: NOTE.into(),
                section: "Summary".into(),
                text: "Split ferries out of this table".into(),
            }];
            store
                .respond(
                    &card,
                    Action::Review(Verdict {
                        decision,
                        next: None,
                        comments,
                    }),
                )
                .expect("owner finishes the review");
        }
    }

    fn new_from(source: &str) -> Vec<String> {
        [
            "new",
            "Show the delay cause",
            "--discovered-from",
            source,
            "--body",
            super::fixtures::proposal(),
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn strs(v: &[String]) -> Vec<&str> {
        v.iter().map(String::as_str).collect()
    }

    #[test]
    fn report_asks_the_owner_and_refuses_a_second_report() {
        let repo = Repo::new();
        let id = repo.report();
        let show = repo.ok(&["question", "show", &id]);
        assert!(show.contains(NOTE), "{show}");
        repo.refused(
            &["review", "report", "test-1", "--note", NOTE],
            "already has results waiting",
        );
        repo.refused(
            &["review", "report", "test-2", "--note", NOTE],
            "is not research",
        );
        repo.refused(
            &["review", "report", "test-1", "--note", "../escape.md"],
            "expected --note",
        );
    }

    #[test]
    fn follow_up_waits_for_accept_and_only_for_research() {
        let repo = Repo::new();
        let follow = new_from("test-1");
        repo.refused(&strs(&follow), "not accepted yet");
        repo.ok(&strs(&new_from("test-2")));
        let id = repo.report();
        repo.refused(&strs(&follow), "results waiting for the owner's review");
        repo.finish(&id, Decision::SendBack);
        repo.refused(&strs(&follow), "was sent back");
        let second = repo.report();
        repo.finish(&second, Decision::Accept);
        repo.ok(&strs(&follow));
    }

    #[test]
    fn questions_wait_only_while_results_are_under_review() {
        let repo = Repo::new();
        let ask = [
            "question",
            "new",
            "--ticket",
            "test-1",
            "--title",
            "Which gaps?",
            "--kind",
            "confirm",
            "--ask",
            "File them?",
        ];
        repo.ok(&ask);
        let id = repo.report();
        repo.refused(&ask, "do not ask a second one");
        repo.finish(&id, Decision::SendBack);
        repo.refused(&ask, "do not ask a second one");
        repo.refused(
            &[
                "question", "new", "--ticket", "test-1", "--title", "Review", "--kind", "review",
                "--ask", "Read",
            ],
            "expected confirm",
        );
    }

    #[test]
    fn children_wait_for_the_parent_review() {
        let repo = Repo::new();
        repo.refused(
            &["doc", "path", "brief", "test-1.1", "--next"],
            "test-1.1 waits for its parent test-1's review",
        );
        repo.refused(
            &["doc", "path", "plan", "test-1.1"],
            "waits for its parent test-1's review",
        );
        repo.refused(
            &["update", "test-1.1", "--status", "in_progress"],
            "Builds for a research ticket's children",
        );
        repo.ok(&["doc", "path", "brief", "test-1", "--next"]);
        repo.ok(&["doc", "path", "report", "test-1.1"]);
        repo.ok(&["doc", "path", "brief", "test-2", "--next"]);
        let id = repo.report();
        repo.finish(&id, Decision::Accept);
        repo.ok(&["doc", "path", "brief", "test-1.1", "--next"]);
        repo.ok(&["update", "test-1.1", "--status", "in_progress"]);
    }

    #[test]
    fn research_closes_only_through_accept() {
        let repo = Repo::new();
        repo.refused(
            &["close", "test-1", "--reason", "done"],
            "it closes when the owner accepts",
        );
        let id = repo.report();
        repo.refused(
            &["close", "test-1", "--reason", "done"],
            "it closes when the owner accepts",
        );
        repo.finish(&id, Decision::Accept);
        repo.ok(&["close", "test-1", "--reason", "Results accepted"]);
        repo.ok(&["close", "test-2", "--reason", "done"]);
    }

    #[test]
    fn a_build_reads_its_send_back_comments() {
        let repo = Repo::new();
        let id = repo.report();
        repo.finish(&id, Decision::SendBack);
        let show: Shown = serde_json::from_str(&repo.ok(&["question", "show", &id])).expect("json");
        let Some(Action::Review(verdict)) = show.answer else {
            panic!("expected a review verdict");
        };
        assert_eq!(verdict.decision, Decision::SendBack);
        assert_eq!(
            verdict.comments,
            [Comment {
                note: NOTE.into(),
                section: "Summary".into(),
                text: "Split ferries out of this table".into(),
            }]
        );
    }

    #[test]
    fn agents_cannot_finish_a_review_from_the_cli() {
        let repo = Repo::new();
        let id = repo.report();
        let before = repo.records();
        for args in [
            vec!["question", "answer", id.as_str(), "--accept"],
            vec!["question", "withdraw", id.as_str()],
        ] {
            let out = repo.docket(&args);
            assert!(!out.status.success(), "{args:?}: {out:?}");
        }
        assert_eq!(repo.records(), before);
    }
}
