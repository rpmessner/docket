//! docket-0my: records-only merges into the work branch, checked exhaustively against the
//! real `Store::merge_verdict` over a finite domain, plus trust-boundary controls.
#[cfg(test)]
mod model {
    use docket_core::pull::{
        receipt::{Allowed, CheckRollup, LiveCheck, PullHead, Store, Verdict},
        records::{ChangedFile, FileList},
    };
    use std::{fs, io::Write as _, path::Path, process::Command};

    const URL: &str = "https://github.com/example/project/pull/42";
    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const OLD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const AT: &str = "2026-12-18T12:00:00Z";

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Repo {
        /// Work branch is the default branch, setting on.
        OpenOn,
        /// `work_branch = 'develop'` without the setting.
        WorkOff,
        /// `work_branch = 'develop'` and `records_merge = true` on cached `origin/main`.
        WorkOn,
        /// Registered work branch; the setting on cached `origin/main`.
        RegisteredOn,
        /// Setting off on cached `origin/main`, on only in the working tree.
        WorkLocalOnly,
        /// Linked project with the setting committed: ignored.
        LinkedOn,
        /// Setting on, no cached `origin/HEAD`.
        UnresolvedOn,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Recording {
        Build,
        Unrecorded,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Target {
        Work,
        Default,
        Other,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Receipt {
        Exact,
        Stale,
        Missing,
        NotOwner,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Files {
        Tickets,
        Builds,
        TicketsAndBuilds,
        BuildsPlusOther,
        RenameInTickets,
        RenameFromCode,
        Mixed,
        Empty,
        Unreadable,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Checks {
        Passed,
        AdvisoryFailed,
        RequiredFailed,
        Pending,
        None,
        OnlyAdvisory,
    }

    const REPOS: [Repo; 7] = [
        Repo::OpenOn,
        Repo::WorkOff,
        Repo::WorkOn,
        Repo::RegisteredOn,
        Repo::WorkLocalOnly,
        Repo::LinkedOn,
        Repo::UnresolvedOn,
    ];
    const RECORDINGS: [Recording; 2] = [Recording::Build, Recording::Unrecorded];
    const TARGETS: [Target; 3] = [Target::Work, Target::Default, Target::Other];
    const RECEIPTS: [Receipt; 4] = [
        Receipt::Exact,
        Receipt::Stale,
        Receipt::Missing,
        Receipt::NotOwner,
    ];
    const FILES: [Files; 9] = [
        Files::Tickets,
        Files::Builds,
        Files::TicketsAndBuilds,
        Files::BuildsPlusOther,
        Files::RenameInTickets,
        Files::RenameFromCode,
        Files::Mixed,
        Files::Empty,
        Files::Unreadable,
    ];
    const CHECKS: [Checks; 6] = [
        Checks::Passed,
        Checks::AdvisoryFailed,
        Checks::RequiredFailed,
        Checks::Pending,
        Checks::None,
        Checks::OnlyAdvisory,
    ];

    const fn head_ref(recording: Recording) -> &'static str {
        match recording {
            Recording::Build => "feat/test-1-work",
            Recording::Unrecorded => "chore/records-batch",
        }
    }

    const fn base_ref(repo: Repo, target: Target) -> &'static str {
        match (repo, target) {
            (Repo::OpenOn, Target::Work | Target::Default) | (_, Target::Default) => "main",
            (_, Target::Work) => "develop",
            (_, Target::Other) => "feat/test-2-parent",
        }
    }

    fn file(name: &str, previous: Option<&str>) -> ChangedFile {
        ChangedFile {
            filename: name.into(),
            previous_filename: previous.map(Into::into),
            ..Default::default()
        }
    }

    fn files(kind: Files) -> FileList {
        FileList::Complete(match kind {
            Files::Tickets => vec![
                file("tickets/test-1.md", None),
                file("tickets/test-3.md", None),
            ],
            Files::Builds => vec![file("builds/test-1/report.md", None)],
            Files::TicketsAndBuilds => vec![
                file("tickets/test-1.md", None),
                file("builds/test-1/pr.md", Some("builds/test-1/brief.md")),
            ],
            Files::BuildsPlusOther => vec![
                file("tickets/test-1.md", None),
                file("builds/test-1/report.md", None),
                file("README.md", None),
            ],
            Files::RenameInTickets => vec![file("tickets/test-3.md", Some("tickets/test-2.md"))],
            Files::RenameFromCode => vec![file("tickets/test-3.md", Some("src/main.rs"))],
            Files::Mixed => vec![file("tickets/test-1.md", None), file("docket.toml", None)],
            Files::Empty => Vec::new(),
            Files::Unreadable => return FileList::Unreadable,
        })
    }

    fn run(name: &str, conclusion: &str) -> CheckRollup {
        CheckRollup {
            name: Some(name.into()),
            status: Some("COMPLETED".into()),
            conclusion: Some(conclusion.into()),
            ..CheckRollup::default()
        }
    }

    fn checks(kind: Checks) -> Vec<CheckRollup> {
        let tests = run("tests", "SUCCESS");
        match kind {
            Checks::Passed => vec![tests],
            Checks::AdvisoryFailed => vec![tests, run("mac", "FAILURE")],
            Checks::RequiredFailed => vec![run("tests", "FAILURE"), run("mac", "SUCCESS")],
            Checks::Pending => vec![CheckRollup {
                name: Some("tests".into()),
                status: Some("IN_PROGRESS".into()),
                ..CheckRollup::default()
            }],
            Checks::None => Vec::new(),
            Checks::OnlyAdvisory => vec![run("mac", "SUCCESS")],
        }
    }

    /// The owner path for these fixtures: unlinked work-branch rules 1-4, linked with Rule 5 passing.
    const fn owner(repo: Repo, recording: Recording, target: Target, receipt: Receipt) -> Verdict {
        if matches!(repo, Repo::UnresolvedOn) {
            return Verdict::WorkBranchUnresolved;
        }
        if !matches!(repo, Repo::OpenOn) {
            if matches!(recording, Recording::Unrecorded) {
                return Verdict::Unrecorded;
            }
            if !matches!(target, Target::Work) {
                return Verdict::WrongTarget;
            }
        }
        match receipt {
            Receipt::Exact => Verdict::OwnerApproved,
            Receipt::Stale => Verdict::Stale,
            Receipt::Missing => Verdict::Missing,
            Receipt::NotOwner => Verdict::NotOwner,
        }
    }

    /// Independent statement of docket-0my, and whether the file list must be read.
    const fn expected(
        repo: Repo,
        recording: Recording,
        target: Target,
        receipt: Receipt,
        listed: Files,
        status: Checks,
    ) -> (Verdict, bool) {
        let refused = owner(repo, recording, target, receipt);
        let records_target = match repo {
            Repo::OpenOn => matches!(target, Target::Work | Target::Default),
            Repo::WorkOn | Repo::RegisteredOn => matches!(target, Target::Work),
            Repo::WorkOff | Repo::WorkLocalOnly | Repo::LinkedOn | Repo::UnresolvedOn => false,
        };
        let considered = records_target
            && matches!(
                refused,
                Verdict::Missing | Verdict::Stale | Verdict::Unrecorded
            );
        if !considered {
            return (refused, false);
        }
        let verdict = match listed {
            Files::Unreadable => Verdict::Unavailable,
            Files::Mixed | Files::BuildsPlusOther | Files::RenameFromCode | Files::Empty => refused,
            Files::Tickets | Files::Builds | Files::TicketsAndBuilds | Files::RenameInTickets => {
                match status {
                    Checks::Passed | Checks::AdvisoryFailed => Verdict::RecordsOnly,
                    Checks::RequiredFailed => Verdict::ChecksFailed,
                    Checks::Pending => Verdict::ChecksPending,
                    Checks::None | Checks::OnlyAdvisory => Verdict::ChecksMissing,
                }
            }
        };
        (verdict, true)
    }

    fn git(root: &Path, args: &[&str]) {
        let out = Command::new("git")
            .current_dir(root)
            .env_clear()
            .env("HOME", root)
            .env("PATH", "/usr/bin:/bin")
            .args(args)
            .output()
            .expect("git");
        assert!(out.status.success(), "{args:?}: {out:?}");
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

    const ON: &str = "records_merge = true\nadvisory_checks = ['mac']\n";

    fn make_repo(root: &Path, repo: Repo) {
        fs::create_dir_all(root).expect("root");
        git(root, &["init", "-q"]);
        // Valid tickets: the merge verdict reads the head branch's ticket for blockers.
        let ticket = include_str!("fixtures/canonical.ticket");
        put(&root.join("tickets/test-1.md"), ticket);
        put(
            &root.join("tickets/test-2.md"),
            &ticket.replace("test-1", "test-2"),
        );
        let config = match repo {
            Repo::OpenOn | Repo::RegisteredOn | Repo::UnresolvedOn => {
                format!("prefix = 'test'\n{ON}")
            }
            Repo::WorkOff | Repo::WorkLocalOnly => {
                "prefix = 'test'\nwork_branch = 'develop'\n".into()
            }
            Repo::WorkOn => format!("prefix = 'test'\nwork_branch = 'develop'\n{ON}"),
            Repo::LinkedOn => {
                put(&root.join(".gitignore"), "code/\n");
                format!("prefix = 'test'\ncode_repo = './code'\nwork_branch = 'develop'\n{ON}")
            }
        };
        put(&root.join("docket.toml"), &config);
        git(root, &["add", "."]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "seed",
            ],
        );
        git(
            root,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/example/project.git",
            ],
        );
        if !matches!(repo, Repo::LinkedOn | Repo::UnresolvedOn) {
            git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
            git(
                root,
                &[
                    "symbolic-ref",
                    "refs/remotes/origin/HEAD",
                    "refs/remotes/origin/main",
                ],
            );
            git(root, &["update-ref", "refs/remotes/origin/develop", "HEAD"]);
        }
        match repo {
            Repo::RegisteredOn => put(&root.join(".git/docket/work-branch"), "develop\n"),
            Repo::WorkLocalOnly => put(
                &root.join("docket.toml"),
                &format!("prefix = 'test'\nwork_branch = 'develop'\n{ON}"),
            ),
            Repo::LinkedOn => {
                let code = root.join("code");
                fs::create_dir_all(&code).expect("code");
                git(&code, &["init", "-q"]);
            }
            Repo::OpenOn | Repo::WorkOff | Repo::WorkOn | Repo::UnresolvedOn => {}
        }
    }

    fn set_receipt(root: &Path, receipt: Receipt) {
        let dir = root.join(".git/docket/approvals/example/project/42");
        if dir.exists() {
            fs::remove_dir_all(&dir).expect("clear");
        }
        let (key, by) = match receipt {
            Receipt::Missing => return,
            Receipt::Exact => (HEAD, "owner"),
            Receipt::Stale => (OLD, "owner"),
            Receipt::NotOwner => (HEAD, "agent"),
        };
        put(
            &dir.join(format!("{key}.json")),
            &format!(
                r#"{{"version":1,"pull":"{URL}","head":"{key}","by":"{by}","source":"window","at":"{AT}"}}"#
            ),
        );
    }

    fn verdict(
        store: &Store<'_>,
        head_ref_name: &str,
        base_ref_name: &str,
        status: &[CheckRollup],
        listed: Files,
        read: &mut bool,
    ) -> Verdict {
        match store.merge_verdict(
            PullHead::new(HEAD, head_ref_name, base_ref_name),
            || LiveCheck::PASSING,
            || panic!("records-only and exact-head verdicts need no live carry evidence"),
            status,
            || {
                *read = true;
                files(listed)
            },
        ) {
            Ok(Allowed::Owner(_)) => Verdict::OwnerApproved,
            Ok(Allowed::Carried { .. }) => Verdict::ApprovalCarried,
            Ok(Allowed::Records) => Verdict::RecordsOnly,
            Ok(Allowed::Personal) => Verdict::TypePersonal,
            Ok(Allowed::Prototyping) => Verdict::TypePrototyping,
            Ok(Allowed::Settings(_)) => Verdict::SettingsAllowed,
            Err(why) => why.reason(),
        }
    }

    #[test]
    fn records_merge_exhausts_the_rule() {
        let dir = tempfile::tempdir().expect("temp");
        let (mut checked, mut records, mut owner_approved) = (0_usize, 0_usize, 0_usize);
        for repo in REPOS {
            let root = dir.path().join(format!("{repo:?}"));
            make_repo(&root, repo);
            let store = Store::local(URL, &root, false).expect("store");
            for receipt in RECEIPTS {
                set_receipt(&root, receipt);
                for recording in RECORDINGS {
                    for target in TARGETS {
                        for listed in FILES {
                            for status in CHECKS {
                                let mut read = false;
                                let actual = verdict(
                                    &store,
                                    head_ref(recording),
                                    base_ref(repo, target),
                                    &checks(status),
                                    listed,
                                    &mut read,
                                );
                                let (want, reads) =
                                    expected(repo, recording, target, receipt, listed, status);
                                let case = (repo, recording, target, receipt, listed, status);
                                assert_eq!(actual, want, "{case:?}");
                                assert_eq!(read, reads, "file list read for {case:?}");
                                records += usize::from(actual == Verdict::RecordsOnly);
                                owner_approved += usize::from(actual == Verdict::OwnerApproved);
                                checked += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(checked, 9072);
        // WorkOn and RegisteredOn: 6 (recording, receipt) pairs reach the rule (an unrecorded pull
        // with any receipt, a build pull with a stale or missing one) x 4 file kinds x 2 check kinds.
        // OpenOn adds 64: 2 head kinds x 2 receipts x 2 main target cases x 4 files x 2 checks.
        assert_eq!(records, 160);
        writeln!(
            std::io::stdout(),
            "records-model {checked} {records} {owner_approved}"
        )
        .expect("stdout");
    }

    #[test]
    fn only_the_cached_default_branch_configures_records_merge() {
        let dir = tempfile::tempdir().expect("temp");
        let status = checks(Checks::Passed);
        let mut read = false;

        // Turning the setting on in the working tree changes nothing.
        let local = dir.path().join("local");
        make_repo(&local, Repo::WorkLocalOnly);
        let store = Store::local(URL, &local, false).expect("store");
        assert!(store.rules().records_merge().is_none());
        assert_eq!(
            verdict(
                &store,
                "chore/records",
                "develop",
                &status,
                Files::Tickets,
                &mut read
            ),
            Verdict::Unrecorded
        );
        assert!(!read);

        // Nor does an advisory list added only in the working tree.
        let advisory = dir.path().join("advisory");
        make_repo(&advisory, Repo::WorkOn);
        put(
            &advisory.join("docket.toml"),
            "prefix = 'test'\nwork_branch = 'develop'\nrecords_merge = true\nadvisory_checks = ['mac', 'tests']\n",
        );
        let store = Store::local(URL, &advisory, false).expect("store");
        let failing = [run("tests", "FAILURE")];
        assert_eq!(
            verdict(
                &store,
                "chore/records",
                "develop",
                &failing,
                Files::Tickets,
                &mut read
            ),
            Verdict::ChecksFailed
        );
    }

    #[test]
    fn a_malformed_committed_setting_refuses_only_where_it_applies() {
        let dir = tempfile::tempdir().expect("temp");
        let status = checks(Checks::Passed);
        let mut read = false;

        // A malformed advisory list matters only with the setting on.
        for (setting, expected) in [
            ("", Verdict::Unrecorded),
            ("records_merge = true\n", Verdict::WorkBranchUnresolved),
        ] {
            let root = dir.path().join(format!("advisory-{}", setting.len()));
            make_repo(&root, Repo::WorkOff);
            put(
                &root.join("docket.toml"),
                &format!(
                    "prefix = 'test'\nwork_branch = 'develop'\n{setting}advisory_checks = 'mac'\n"
                ),
            );
            git(
                &root,
                &[
                    "-c",
                    "user.name=T",
                    "-c",
                    "user.email=t@e.org",
                    "commit",
                    "-qam",
                    "advisory",
                ],
            );
            git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
            // The working tree's own config must stay readable for the ticket listing.
            put(
                &root.join("docket.toml"),
                "prefix = 'test'\nwork_branch = 'develop'\n",
            );
            let store = Store::local(URL, &root, false).expect("store");
            assert_eq!(
                verdict(
                    &store,
                    "chore/records",
                    "develop",
                    &status,
                    Files::Tickets,
                    &mut read
                ),
                expected
            );
        }

        // A committed setting that is not a boolean leaves the work branch unresolved.
        let invalid = dir.path().join("invalid");
        make_repo(&invalid, Repo::WorkOff);
        put(
            &invalid.join("docket.toml"),
            "prefix = 'test'\nwork_branch = 'develop'\nrecords_merge = 'yes'\n",
        );
        git(
            &invalid,
            &[
                "-c",
                "user.name=T",
                "-c",
                "user.email=t@e.org",
                "commit",
                "-qam",
                "bad",
            ],
        );
        git(
            &invalid,
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
        );
        let store = Store::local(URL, &invalid, false).expect("store");
        assert_eq!(
            verdict(
                &store,
                "chore/records",
                "develop",
                &status,
                Files::Tickets,
                &mut read
            ),
            Verdict::WorkBranchUnresolved
        );
    }
}
