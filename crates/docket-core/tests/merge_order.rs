//! docket-p9m.10: the merge verdict waits for every open blocker of the ticket the head branch
//! names, local or in another configured repo, even with the owner's Approve. Checked against
//! the real `Store::merge_verdict` in temporary repositories (merge-strategy decisions 13 to 16).
#[cfg(test)]
mod merge_order {
    use docket_core::pull::{
        receipt::{
            Allowed, BaseFreshness, CheckRollup, LiveCheck, PullHead, Refused, Store, Verdict,
        },
        records::{ChangedFile, FileList},
    };
    use std::{
        fs,
        io::Write as _,
        path::{Path, PathBuf},
        process::Command,
    };

    const URL: &str = "https://github.com/example/project/pull/42";
    const AT: &str = "2026-12-18T12:00:00Z";
    /// The pull request's ticket is test-1.
    const BRANCH: &str = "feat/test-1-work";

    fn ticket(id: &str, status: &str, blocked_by: &[&str]) -> String {
        let closed = if status == "closed" {
            "closed: 2026-12-19\nclose_reason: \"done\""
        } else {
            "closed: null\nclose_reason: null"
        };
        let blocked_by = blocked_by
            .iter()
            .map(|id| format!("\"{id}\""))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "---\nid: {id}\ntitle: \"Work\"\ntype: task\nstatus: {status}\npriority: 2\n\
             parent: null\nblocked_by: [{blocked_by}]\nrelated: []\nsupersedes: []\n\
             discovered_from: null\nlabels: []\ncreated: 2026-12-12\n{closed}\n---\n\nHello.\n"
        )
    }

    fn put(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::File::create(path)
            .expect("create")
            .write_all(text.as_bytes())
            .expect("write");
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(dir)
            .env_clear()
            .env("HOME", dir)
            .env("PATH", "/usr/bin:/bin")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.org")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.org")
            .args(args)
            .output()
            .expect("git");
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout)
            .expect("utf8")
            .trim()
            .to_owned()
    }

    /// A project `test` whose ticket test-1 waits on `blocked_by`, with local ticket test-2 and a
    /// configured foreign project `other` holding ticket other-1. The pull request branch `pr`
    /// starts at the cached `origin/main` of `code`: the project itself, or its linked checkout.
    struct Fixture {
        _dir: tempfile::TempDir,
        root: PathBuf,
        code: PathBuf,
        foreign: PathBuf,
    }

    impl Fixture {
        fn new(blocked_by: &[&str], docket_toml: &str) -> Self {
            let linked = docket_toml.contains("code_repo");
            let dir = tempfile::tempdir().expect("temp");
            let root = dir.path().join("project");
            let foreign = dir.path().join("other");
            fs::create_dir_all(&root).expect("root");
            fs::create_dir_all(&foreign).expect("foreign");

            git(&foreign, &["init", "-q", "-b", "main"]);
            put(&foreign.join("docket.toml"), "prefix = 'other'\n");
            put(
                &foreign.join("tickets/other-1.md"),
                &ticket("other-1", "open", &[]),
            );
            git(&foreign, &["add", "-A"]);
            git(&foreign, &["commit", "-qm", "seed"]);

            git(&root, &["init", "-q", "-b", "main"]);
            put(&root.join("docket.toml"), docket_toml);
            put(
                &root.join("tickets/test-1.md"),
                &ticket("test-1", "in_progress", blocked_by),
            );
            put(
                &root.join("tickets/test-2.md"),
                &ticket("test-2", "open", &[]),
            );
            let code = if linked {
                put(&root.join(".gitignore"), "code/\n");
                git(&root, &["add", "-A"]);
                git(&root, &["commit", "-qm", "tickets"]);
                let code = root.join("code");
                fs::create_dir_all(&code).expect("code");
                git(&code, &["init", "-q", "-b", "main"]);
                code
            } else {
                root.clone()
            };
            put(&code.join("a.txt"), "a\n");
            git(
                &code,
                &[
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/example/project.git",
                ],
            );
            git(&code, &["add", "-A"]);
            git(&code, &["commit", "-qm", "seed"]);
            git(&code, &["update-ref", "refs/remotes/origin/main", "main"]);
            git(
                &code,
                &[
                    "symbolic-ref",
                    "refs/remotes/origin/HEAD",
                    "refs/remotes/origin/main",
                ],
            );
            git(&code, &["checkout", "-q", "-b", "pr"]);
            Self {
                _dir: dir,
                root,
                code,
                foreign,
            }
        }

        fn plain(blocked_by: &[&str]) -> Self {
            Self::new(blocked_by, "prefix = 'test'\n")
        }

        /// Commit one change on `pr` and return the new head.
        fn work(&self, path: &str) -> String {
            put(&self.code.join(path), "work\n");
            git(&self.code, &["add", "-A"]);
            git(&self.code, &["commit", "-qm", "work"]);
            git(&self.code, &["rev-parse", "HEAD"])
        }

        fn approve(&self, head: &str) {
            put(
                &self.root.join(format!(
                    ".git/docket/approvals/example/project/42/{head}.json"
                )),
                &format!(
                    r#"{{"version":1,"pull":"{URL}","head":"{head}","by":"owner","source":"window","at":"{AT}"}}"#
                ),
            );
        }

        /// Rewrite a ticket's status in its own project, as `docket close` would.
        fn set(&self, id: &str, status: &str) {
            let root = if id.starts_with("other-") {
                &self.foreign
            } else {
                &self.root
            };
            let blocked_by: &[&str] = &[];
            put(
                &root.join(format!("tickets/{id}.md")),
                &ticket(id, status, blocked_by),
            );
        }

        fn store(&self) -> Store<'static> {
            Store::local(URL, &self.root, false)
                .expect("store")
                .with_repos(vec![self.foreign.clone()])
        }

        fn verdict(&self, head: &str, branch: &str) -> Result<Allowed, Refused> {
            self.store().merge_verdict(
                PullHead::new(head, branch, "main"),
                || LiveCheck::PASSING,
                || Some(git(&self.code, &["rev-parse", "main"])),
                &[],
                || FileList::Unreadable,
            )
        }
    }

    fn owner() -> Allowed {
        Allowed::Owner(AT.parse().expect("time"))
    }

    fn blocked(ids: &[&str]) -> Result<Allowed, Refused> {
        Err(Refused::Blocked(
            ids.iter().map(|&id| id.to_owned()).collect(),
        ))
    }

    #[test]
    fn an_unapproved_pull_explains_its_open_blocker() {
        let fixture = Fixture::plain(&["test-2"]);
        let head = fixture.work("b.txt");
        assert_eq!(fixture.verdict(&head, BRANCH), Err(Verdict::Missing.into()));
        let store = fixture.store();
        let pull = PullHead::new(&head, BRANCH, "main");
        assert_eq!(
            store.row_explanation(pull).open_blockers,
            Ok(vec!["test-2".into()])
        );
        fixture.set("test-2", "closed");
        assert_eq!(store.row_explanation(pull).open_blockers, Ok(vec![]));
    }

    #[test]
    fn a_release_target_is_explained_even_when_the_verdict_is_wrong_target() {
        let fixture = Fixture::new(
            &[],
            "prefix = 'test'\nwork_branch = 'integration'\nrelease_branches = ['release']\n",
        );
        git(
            &fixture.root,
            &["update-ref", "refs/remotes/origin/integration", "main"],
        );
        let head = fixture.work("b.txt");
        let store = fixture.store();
        let pull = PullHead::new(&head, BRANCH, "release");
        assert_eq!(
            store.merge_verdict(
                pull,
                || LiveCheck::PASSING,
                || None,
                &[],
                || FileList::Unreadable
            ),
            Err(Verdict::WrongTarget.into())
        );
        assert!(store.row_explanation(pull).release_target);
        assert!(
            !store
                .row_explanation(PullHead::new(&head, BRANCH, "integration"))
                .release_target
        );
    }

    #[test]
    fn a_local_open_blocker_blocks_an_approved_head_until_it_closes() {
        let fixture = Fixture::plain(&["test-2"]);
        let head = fixture.work("b.txt");
        fixture.approve(&head);
        assert_eq!(fixture.verdict(&head, BRANCH), blocked(&["test-2"]));
        fixture.set("test-2", "in_progress");
        assert_eq!(fixture.verdict(&head, BRANCH), blocked(&["test-2"]));
        fixture.set("test-2", "closed");
        assert_eq!(fixture.verdict(&head, BRANCH), Ok(owner()));
    }

    #[test]
    fn a_foreign_open_blocker_blocks_until_it_closes_with_no_other_action() {
        let fixture = Fixture::plain(&["other-1"]);
        let head = fixture.work("b.txt");
        fixture.approve(&head);
        assert_eq!(fixture.verdict(&head, BRANCH), blocked(&["other-1"]));
        fixture.set("other-1", "closed");
        assert_eq!(fixture.verdict(&head, BRANCH), Ok(owner()));
    }

    #[test]
    fn every_open_blocker_is_named_and_closed_ones_are_not() {
        let fixture = Fixture::plain(&["test-2", "other-1"]);
        let head = fixture.work("b.txt");
        fixture.approve(&head);
        assert_eq!(
            fixture.verdict(&head, BRANCH),
            blocked(&["other-1", "test-2"])
        );
        fixture.set("test-2", "closed");
        assert_eq!(fixture.verdict(&head, BRANCH), blocked(&["other-1"]));
    }

    #[test]
    fn an_unreadable_foreign_blocker_is_unavailable_never_approved() {
        let fixture = Fixture::plain(&["other-1"]);
        let head = fixture.work("b.txt");
        fixture.approve(&head);
        let unavailable = Err(Refused::Verdict(Verdict::Unavailable));
        // Not configured.
        let store = Store::local(URL, &fixture.root, false)
            .expect("store")
            .with_repos(Vec::new());
        assert_eq!(
            store.merge_verdict(
                PullHead::new(&head, BRANCH, "main"),
                || LiveCheck::PASSING,
                || panic!("no carry to corroborate"),
                &[],
                || FileList::Unreadable,
            ),
            unavailable
        );
        // A writer holds the foreign project past the read bound.
        let writer = fs::File::open(fixture.foreign.join(".git")).expect("open");
        writer.lock().expect("lock");
        assert_eq!(fixture.verdict(&head, BRANCH), unavailable);
        writer.unlock().expect("unlock");
        // The configured project has no such ticket.
        fs::remove_file(fixture.foreign.join("tickets/other-1.md")).expect("remove");
        assert_eq!(fixture.verdict(&head, BRANCH), unavailable);
    }

    #[test]
    fn unreadable_local_tickets_are_unavailable() {
        let fixture = Fixture::plain(&[]);
        let head = fixture.work("b.txt");
        fixture.approve(&head);
        put(&fixture.root.join("tickets/test-3.md"), "not a ticket\n");
        assert_eq!(
            fixture.verdict(&head, BRANCH),
            Err(Refused::Verdict(Verdict::Unavailable))
        );
    }

    #[test]
    fn a_branch_naming_no_ticket_or_a_missing_one_gets_no_blocker_check() {
        let fixture = Fixture::plain(&["test-2"]);
        let head = fixture.work("b.txt");
        fixture.approve(&head);
        assert_eq!(fixture.verdict(&head, "pr"), Ok(owner()));
        assert_eq!(fixture.verdict(&head, "feat/test-9-work"), Ok(owner()));
        // The same head on the blocked ticket's branch waits.
        assert_eq!(fixture.verdict(&head, BRANCH), blocked(&["test-2"]));
    }

    #[test]
    fn without_an_approval_the_refusal_stands_and_blockers_are_not_read() {
        let fixture = Fixture::plain(&["other-1"]);
        let head = fixture.work("b.txt");
        // Unreadable blocker, but no approval: the owner refusal comes first.
        let store = Store::local(URL, &fixture.root, false)
            .expect("store")
            .with_repos(Vec::new());
        assert_eq!(
            store.merge_verdict(
                PullHead::new(&head, BRANCH, "main"),
                || LiveCheck::PASSING,
                || panic!("no carry to corroborate"),
                &[],
                || FileList::Unreadable,
            ),
            Err(Refused::Verdict(Verdict::Missing))
        );
        fixture.approve(&head);
        let next = fixture.work("c.txt");
        assert_eq!(
            fixture.verdict(&next, BRANCH),
            Err(Refused::Verdict(Verdict::Stale))
        );
    }

    #[test]
    fn a_carried_approval_waits_for_an_open_blocker() {
        let fixture = Fixture::plain(&["other-1"]);
        let approved = fixture.work("b.txt");
        fixture.approve(&approved);
        // Main moves and the coordinator merges the cached tip cleanly.
        git(&fixture.root, &["checkout", "-q", "main"]);
        put(&fixture.root.join("main.txt"), "main\n");
        git(&fixture.root, &["add", "-A"]);
        git(&fixture.root, &["commit", "-qm", "main moves"]);
        git(
            &fixture.root,
            &["update-ref", "refs/remotes/origin/main", "main"],
        );
        git(&fixture.root, &["checkout", "-q", "pr"]);
        git(
            &fixture.root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        let head = git(&fixture.root, &["rev-parse", "HEAD"]);
        assert_eq!(fixture.verdict(&head, BRANCH), blocked(&["other-1"]));
        fixture.set("other-1", "closed");
        assert_eq!(
            fixture.verdict(&head, BRANCH),
            Ok(Allowed::Carried {
                head: approved,
                at: AT.parse().expect("time"),
            })
        );
    }

    #[test]
    fn records_only_is_exempt() {
        let fixture = Fixture::new(
            &["other-1"],
            "prefix = 'test'\nwork_branch = 'develop'\nrecords_merge = true\n",
        );
        git(
            &fixture.root,
            &["update-ref", "refs/remotes/origin/develop", "main"],
        );
        let head = fixture.work("tickets/test-1-note.txt");
        let passing = [CheckRollup {
            name: Some("tests".into()),
            status: Some("COMPLETED".into()),
            conclusion: Some("SUCCESS".into()),
            ..Default::default()
        }];
        let records = || {
            FileList::Complete(vec![ChangedFile {
                filename: "tickets/test-1-note.txt".into(),
                previous_filename: None,
                ..Default::default()
            }])
        };
        let store = fixture.store();
        assert_eq!(
            store.merge_verdict(
                PullHead::new(&head, BRANCH, "develop"),
                || LiveCheck::PASSING,
                || panic!("no carry to corroborate"),
                &passing,
                records
            ),
            Ok(Allowed::Records)
        );
        // The owner's Approve at the same head is not exempt.
        fixture.approve(&head);
        assert_eq!(
            store.merge_verdict(
                PullHead::new(&head, BRANCH, "develop"),
                || LiveCheck::PASSING,
                || panic!("no carry to corroborate"),
                &passing,
                records
            ),
            blocked(&["other-1"])
        );
    }

    #[test]
    fn a_linked_project_reads_its_ticket_folder_after_rule_five() {
        let fixture = Fixture::new(
            &["other-1"],
            "prefix = 'test'\ncode_repo = './code'\nwork_branch = 'main'\n",
        );
        let head = fixture.work("b.txt");
        fixture.approve(&head);
        let behind = LiveCheck {
            base: BaseFreshness::Behind,
            ..LiveCheck::PASSING
        };
        // Step 1's live refusal comes before the blocker.
        assert_eq!(
            fixture.store().merge_verdict(
                PullHead::new(&head, BRANCH, "main"),
                || behind,
                || panic!("no carry to corroborate"),
                &[],
                || FileList::Unreadable,
            ),
            Err(Refused::Verdict(Verdict::BaseBehind))
        );
        assert_eq!(fixture.verdict(&head, BRANCH), blocked(&["other-1"]));
        fixture.set("other-1", "closed");
        assert_eq!(fixture.verdict(&head, BRANCH), Ok(owner()));
    }
}
