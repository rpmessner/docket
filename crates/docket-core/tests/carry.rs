//! docket-p9m.8: the merge verdict carries the owner's Approve across clean tip merges, checked
//! against the real `Store::merge_verdict` in temporary repositories: one per row of the
//! merge-strategy spec's "A pull request after main moves" table and each "No carry" case.
#[cfg(test)]
mod carry {
    use docket_core::pull::{
        carry::{GitGraph, NoCarry, carry},
        receipt::{Allowed, LiveCheck, PullHead, Store, Verdict},
        records::FileList,
    };
    use std::{
        fs,
        io::Write as _,
        path::{Path, PathBuf},
        process::Command,
    };

    const URL: &str = "https://github.com/example/project/pull/42";
    const AT: &str = "2026-12-18T12:00:00Z";
    /// Ticket test-1 reads `Visual change: No`; test-2 reads `Yes`.
    const PLAIN: &str = "feat/test-1-work";
    const VISUAL: &str = "feat/test-2-work";

    fn ticket(id: &str, visual: &str) -> String {
        format!(
            "---\nid: {id}\ntitle: \"Work\"\ntype: task\nstatus: open\npriority: 2\nparent: null\n\
             blocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\n\
             created: 2026-12-12\nclosed: null\nclose_reason: null\n---\n\n## For you\nA thing\n\
             ## How to check\nLook\n## Visual change\n{visual}\n"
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

    struct Repo {
        _dir: tempfile::TempDir,
        root: PathBuf,
        /// Where the pull request's commits live: the root, or a linked code checkout.
        code: PathBuf,
    }

    impl Repo {
        fn git_in(dir: &Path, args: &[&str]) -> (bool, String) {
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
            (
                out.status.success(),
                String::from_utf8(out.stdout)
                    .expect("utf8")
                    .trim()
                    .to_owned(),
            )
        }

        /// Run git in the code checkout and require success.
        fn git(&self, args: &[&str]) -> String {
            let (ok, out) = Self::git_in(&self.code, args);
            assert!(ok, "{args:?}: {out}");
            out
        }

        fn head(&self) -> String {
            self.git(&["rev-parse", "HEAD"])
        }

        fn write(&self, path: &str, text: &str) {
            put(&self.code.join(path), text);
        }

        fn commit(&self, message: &str) -> String {
            self.git(&["add", "-A"]);
            self.git(&["commit", "-qm", message]);
            self.head()
        }

        /// Fixture: main with `a.txt`, `b.txt` and `c.txt` cached as `origin/main`; the pull
        /// request branch `pr` changes `a.txt` and is approved at A.
        fn new(linked: bool) -> (Self, String) {
            let dir = tempfile::tempdir().expect("temp");
            let root = dir.path().join("tickets-repo");
            fs::create_dir_all(&root).expect("root");
            assert!(Self::git_in(&root, &["init", "-q", "-b", "main"]).0);
            put(&root.join("tickets/test-1.md"), &ticket("test-1", "No"));
            put(&root.join("tickets/test-2.md"), &ticket("test-2", "Yes"));
            let code = if linked {
                put(&root.join(".gitignore"), "code/\n");
                put(
                    &root.join("docket.toml"),
                    "prefix = 'test'\ncode_repo = './code'\nwork_branch = 'main'\n",
                );
                let code = root.join("code");
                fs::create_dir_all(&code).expect("code");
                assert!(Self::git_in(&code, &["init", "-q", "-b", "main"]).0);
                code
            } else {
                put(&root.join("docket.toml"), "prefix = 'test'\n");
                root.clone()
            };
            let repo = Self {
                _dir: dir,
                root: root.clone(),
                code,
            };
            if linked {
                assert!(Self::git_in(&root, &["add", "-A"]).0);
                assert!(Self::git_in(&root, &["commit", "-qm", "tickets"]).0);
            }
            repo.git(&[
                "remote",
                "add",
                "origin",
                "https://github.com/example/project.git",
            ]);
            repo.write("a.txt", "a1\na2\na3\na4\na5\n");
            repo.write("b.txt", "b1\n");
            repo.write("c.txt", "c1\n");
            repo.commit("seed");
            repo.publish_main();
            repo.git(&[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ]);
            repo.git(&["checkout", "-q", "-b", "pr"]);
            repo.write("a.txt", "a1 pr\na2\na3\na4\na5\n");
            let approved = repo.commit("pull request");
            repo.approve(&approved);
            (repo, approved)
        }

        /// Cache `main` as `origin/main`, as a fetch does.
        fn publish_main(&self) {
            self.git(&["update-ref", "refs/remotes/origin/main", "main"]);
        }

        /// Advance main with one commit writing `path`, leaving `pr` checked out.
        fn main_moves(&self, path: &str, text: &str) -> String {
            self.git(&["checkout", "-q", "main"]);
            self.write(path, text);
            let tip = self.commit("main moves");
            self.publish_main();
            self.git(&["checkout", "-q", "pr"]);
            tip
        }

        /// The coordinator's tip merge: `git merge --no-ff` of the cached base, no edits.
        fn tip_merge(&self) -> (bool, String) {
            let (ok, _) = Self::git_in(
                &self.code,
                &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
            );
            (ok, self.head())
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

        fn store(&self) -> Store<'static> {
            Store::local(URL, &self.root, false).expect("store")
        }

        fn verdict(&self, head: &str, branch: &str) -> Result<Allowed, Verdict> {
            self.store()
                .merge_verdict(
                    PullHead::new(head, branch, "main"),
                    || LiveCheck::PASSING,
                    || Some(self.git(&["rev-parse", "main"])),
                    &[],
                    || FileList::Unreadable,
                )
                .map_err(|refused| refused.reason())
        }

        fn why(&self, head: &str, branch: &str) -> Result<String, NoCarry> {
            // As `Store::carried`: a graph that cannot open carries nothing.
            let Ok(mut graph) = GitGraph::open(&self.code, "main", head) else {
                return Err(NoCarry::Unreadable);
            };
            let approved = |oid: &str| {
                self.root
                    .join(format!(
                        ".git/docket/approvals/example/project/42/{oid}.json"
                    ))
                    .exists()
            };
            carry(&mut graph, head, approved, || branch == VISUAL)
                .map(|candidate| candidate.approved_head)
        }
    }

    fn carried(approved: &str) -> Allowed {
        Allowed::Carried {
            head: approved.into(),
            at: AT.parse().expect("time"),
        }
    }

    #[test]
    fn mergeable_behind_keeps_the_approval_at_its_head() {
        let (repo, approved) = Repo::new(false);
        repo.main_moves("b.txt", "b2\n");
        assert_eq!(
            repo.verdict(&approved, PLAIN),
            Ok(Allowed::Owner(AT.parse().expect("time")))
        );
    }

    #[test]
    fn a_clean_tip_merge_carries_the_epic_closing_approval() {
        let (repo, approved) = Repo::new(false);
        repo.main_moves(
            "docket.toml",
            "prefix = 'test'\nwork_branch = 'feat/test-1-work'\n",
        );
        repo.git(&[
            "update-ref",
            "refs/remotes/origin/feat/test-1-work",
            &approved,
        ]);
        let (clean, head) = repo.tip_merge();
        assert!(clean);
        assert_eq!(repo.verdict(&head, PLAIN), Ok(carried(&approved)));
    }

    #[test]
    fn a_clean_tip_merge_carries_the_approval() {
        let (repo, approved) = Repo::new(false);
        repo.main_moves("b.txt", "b2\n");
        let (clean, head) = repo.tip_merge();
        assert!(clean);
        assert_eq!(repo.verdict(&head, PLAIN), Ok(carried(&approved)));
        // No visual overlap: the merge touched only main's own file.
        assert_eq!(repo.verdict(&head, VISUAL), Ok(carried(&approved)));
        // Before the change the same head read stale.
        assert_eq!(
            Store::local(URL, &repo.root, false)
                .expect("store")
                .check_pull(&head, PLAIN, "main", LiveCheck::PASSING),
            Verdict::Stale
        );
    }

    #[test]
    fn a_chain_of_clean_tip_merges_carries_the_nearest_approval() {
        let (repo, approved) = Repo::new(false);
        repo.main_moves("b.txt", "b2\n");
        let (_, first) = repo.tip_merge();
        repo.main_moves("c.txt", "c2\n");
        let (clean, second) = repo.tip_merge();
        assert!(clean);
        assert_eq!(repo.verdict(&second, PLAIN), Ok(carried(&approved)));
        repo.approve(&first);
        assert_eq!(repo.verdict(&second, PLAIN), Ok(carried(&first)));
    }

    #[test]
    fn a_visual_ticket_whose_merge_touched_its_own_file_is_stale() {
        let (repo, approved) = Repo::new(false);
        // Main edits a.txt away from the pull request's line: git merges it cleanly.
        repo.main_moves("a.txt", "a1\na2\na3\na4\na5 main\n");
        let (clean, head) = repo.tip_merge();
        assert!(clean);
        assert_eq!(repo.verdict(&head, VISUAL), Err(Verdict::Stale));
        assert_eq!(
            repo.why(&head, VISUAL),
            Err(NoCarry::Pictures(vec!["a.txt".into()]))
        );
        // The same merge carries for a ticket without a visual change.
        assert_eq!(repo.verdict(&head, PLAIN), Ok(carried(&approved)));
        // A branch that names no ticket is not visual.
        assert_eq!(repo.verdict(&head, "chore/tidy"), Ok(carried(&approved)));
    }

    #[test]
    fn a_hand_resolved_conflict_is_stale() {
        let (repo, _) = Repo::new(false);
        repo.main_moves("a.txt", "a1 main\na2\na3\na4\na5\n");
        let (clean, _) = repo.tip_merge();
        assert!(!clean);
        repo.write("a.txt", "a1 both\na2\na3\na4\na5\n");
        let head = repo.commit("resolve");
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::Conflict(head)));
    }

    #[test]
    fn a_merge_with_one_extra_edit_is_stale() {
        let (repo, _) = Repo::new(false);
        repo.main_moves("b.txt", "b2\n");
        repo.tip_merge();
        repo.write("c.txt", "c1 sneaked in\n");
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "--amend", "--no-edit"]);
        let head = repo.head();
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::Edited(head)));
    }

    #[test]
    fn an_extra_commit_after_the_merge_is_stale() {
        let (repo, _) = Repo::new(false);
        repo.main_moves("b.txt", "b2\n");
        repo.tip_merge();
        repo.write("c.txt", "c1 later\n");
        let head = repo.commit("more work");
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::NotMerge(head)));
    }

    #[test]
    fn a_rebase_onto_main_is_stale() {
        let (repo, _) = Repo::new(false);
        repo.main_moves("b.txt", "b2\n");
        repo.git(&["rebase", "-q", "origin/main"]);
        let head = repo.head();
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::NotMerge(head)));
    }

    #[test]
    fn a_second_parent_off_mains_first_parent_line_is_stale() {
        let (repo, _) = Repo::new(false);
        // A side branch reaches main only as a merge's second parent.
        repo.git(&["checkout", "-q", "-b", "side", "main"]);
        repo.write("b.txt", "b side\n");
        let side = repo.commit("side");
        repo.git(&["checkout", "-q", "main"]);
        repo.git(&["merge", "--no-ff", "--no-edit", "-q", "side"]);
        repo.publish_main();
        repo.git(&["checkout", "-q", "pr"]);
        repo.git(&["merge", "--no-ff", "--no-edit", "-q", &side]);
        let head = repo.head();
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::OffBase(head)));
    }

    #[test]
    fn a_local_merge_driver_or_attribute_does_not_make_a_conflict_clean() {
        // A committed `merge=union` attribute: git merge succeeds, git's default merge conflicts.
        let (repo, _) = Repo::new(false);
        repo.git(&["checkout", "-q", "main"]);
        repo.write(".gitattributes", "a.txt merge=union\n");
        repo.commit("attributes");
        repo.publish_main();
        repo.git(&["checkout", "-q", "pr"]);
        repo.git(&["merge", "--no-ff", "--no-edit", "-q", "origin/main"]);
        let approved = repo.head();
        repo.approve(&approved);
        repo.main_moves("a.txt", "a1 main\na2\na3\na4\na5\n");
        let (clean, head) = repo.tip_merge();
        assert!(clean, "union resolves the conflict for git merge");
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::Conflict(head)));

        // A configured driver named by a local attribute file.
        let (repo, _) = Repo::new(false);
        repo.git(&["config", "merge.keep.driver", "true"]);
        put(
            &repo.code.join(".git/info/attributes"),
            "a.txt merge=keep\n",
        );
        repo.main_moves("a.txt", "a1 main\na2\na3\na4\na5\n");
        let (clean, head) = repo.tip_merge();
        assert!(clean, "the keep driver resolves the conflict for git merge");
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::Conflict(head)));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_system_attribute_does_not_make_a_default_conflict_carry() {
        const IN_SANDBOX: &str = "DOCKET_TEST_CARRY_SYSTEM_ATTRIBUTES";
        if std::env::var_os(IN_SANDBOX).is_none() {
            // Git resolves its system attributes against its installation prefix, not HOME.
            // Give the child its own /etc without modifying the host or the test process's env.
            let sandbox = tempfile::tempdir().expect("sandbox");
            let root = sandbox.path();
            let etc = root.join("etc");
            put(&etc.join("gitattributes"), "a.txt merge=union\n");
            let result = Command::new("bwrap")
                .args(["--ro-bind", "/", "/", "--dev", "/dev", "--bind"])
                .arg(root)
                .arg(root)
                .arg("--ro-bind")
                .arg(etc)
                .arg("/etc")
                .arg("--")
                .arg(std::env::current_exe().expect("test binary"))
                .args([
                    "--exact",
                    "carry::a_system_attribute_does_not_make_a_default_conflict_carry",
                ])
                .env(IN_SANDBOX, "1")
                .env("HOME", root)
                .env("XDG_CONFIG_HOME", root)
                .env("TMPDIR", root)
                .output();
            let out = match result {
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    writeln!(
                        std::io::stderr().lock(),
                        "skipping the system attributes fixture: bubblewrap is not installed"
                    )
                    .expect("write test diagnostic");
                    return;
                }
                other => other.expect("run test in bubblewrap"),
            };
            assert!(
                out.status.success(),
                "{}{}",
                std::str::from_utf8(&out.stdout).unwrap_or("non-UTF-8 child stdout"),
                std::str::from_utf8(&out.stderr).unwrap_or("non-UTF-8 child stderr")
            );
            return;
        }

        let (repo, _) = Repo::new(false);
        repo.main_moves("a.txt", "a1 main\na2\na3\na4\na5\n");
        let (clean, head) = repo.tip_merge();
        assert!(
            clean,
            "the system attribute resolves the conflict for git merge"
        );
        assert_eq!(repo.verdict(&head, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&head, PLAIN), Err(NoCarry::Conflict(head)));
    }

    #[test]
    fn missing_objects_or_base_ref_carry_nothing() {
        let (repo, _) = Repo::new(false);
        repo.main_moves("b.txt", "b2\n");
        let (_, head) = repo.tip_merge();
        // The cached base ref names the pull request's target; another target has none.
        assert_eq!(
            Store::local(URL, &repo.root, false)
                .expect("store")
                .merge_verdict(
                    PullHead::new(&head, PLAIN, "develop"),
                    || LiveCheck::PASSING,
                    || panic!("no candidate with a missing cached base"),
                    &[],
                    || FileList::Unreadable,
                ),
            Err(Verdict::Stale.into())
        );
        let unknown = "e".repeat(40);
        assert_eq!(repo.verdict(&unknown, PLAIN), Err(Verdict::Stale));
        assert_eq!(repo.why(&unknown, PLAIN), Err(NoCarry::Unreadable));
    }

    #[test]
    fn a_carried_approval_comes_before_records_only() {
        use docket_core::pull::records::ChangedFile;
        let (repo, approved) = Repo::new(false);
        // The work branch develop admits records-only merges.
        repo.main_moves(
            "docket.toml",
            "prefix = 'test'\nwork_branch = 'develop'\nrecords_merge = true\n",
        );
        repo.git(&["update-ref", "refs/remotes/origin/develop", "main"]);
        repo.git(&["merge", "--no-ff", "--no-edit", "-q", "origin/develop"]);
        let head = repo.head();
        let store = Store::local(URL, &repo.root, false).expect("store");
        let records = || {
            FileList::Complete(vec![ChangedFile {
                filename: "tickets/test-1.md".into(),
                previous_filename: None,
                ..Default::default()
            }])
        };
        let mut read = false;
        let verdict = store.merge_verdict(
            PullHead::new(&head, PLAIN, "develop"),
            || LiveCheck::PASSING,
            || Some(repo.git(&["rev-parse", "main"])),
            &[],
            || {
                read = true;
                records()
            },
        );
        assert_eq!(verdict, Ok(carried(&approved)));
        assert!(
            !read,
            "the file list is read only when the approval does not carry"
        );

        // When it does not carry, records only still applies (stale gives way, as before).
        repo.write("c.txt", "c1 later\n");
        let extra = repo.commit("more work");
        let passing = [docket_core::pull::receipt::CheckRollup {
            name: Some("tests".into()),
            status: Some("COMPLETED".into()),
            conclusion: Some("SUCCESS".into()),
            ..Default::default()
        }];
        assert_eq!(
            store.merge_verdict(
                PullHead::new(&extra, PLAIN, "develop"),
                || LiveCheck::PASSING,
                || panic!("not a clean carry"),
                &passing,
                records
            ),
            Ok(Allowed::Records)
        );
    }

    #[test]
    fn a_linked_project_reads_its_code_checkout_and_keeps_rule_five() {
        let (repo, approved) = Repo::new(true);
        repo.main_moves("b.txt", "b2\n");
        let (clean, head) = repo.tip_merge();
        assert!(clean);
        assert_eq!(repo.verdict(&head, PLAIN), Ok(carried(&approved)));
        let store = Store::local(URL, &repo.root, false).expect("store");
        let behind = LiveCheck {
            base: docket_core::pull::receipt::BaseFreshness::Behind,
            ..LiveCheck::PASSING
        };
        assert_eq!(
            store.merge_verdict(
                PullHead::new(&head, PLAIN, "main"),
                || behind,
                || panic!("linked freshness already refused"),
                &[],
                || FileList::Unreadable,
            ),
            Err(Verdict::BaseBehind.into())
        );
    }
}
