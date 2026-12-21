//! Executable formal model for linked-repo merge rules 1–5 and unlinked parity.
//!
//! Rules checked here:
//! 1. Only the exact approved commit merges (exact head receipt + pinned merge).
//! 2. Only the permitted target (`work_branch` from committed `HEAD:docket.toml`).
//! 3. Only recorded pull requests (build branch naming an existing ticket or committed
//!    `HEAD:recorded-pulls.txt`).
//! 4. A stacked pull request is not approvable or mergeable before its parent merges
//!    and the pull request retargets `work_branch`.
//! 5. A merge needs passing GitHub checks at that exact head (`statusCheckRollup`
//!    non-empty and all `SUCCESS`) and a base containing the latest `origin` work
//!    branch tip, both read fresh at merge time.
//!
//! Unlinked projects whose work branch is not their default branch (set in the cached
//! default branch's `docket.toml` or registered with `docket work-branch`) follow
//! Rules 1–4 without Rule 5: the lifecycle below with `ChecksAndBaseFresh` always
//! holding. An unresolved work branch refuses every approval. Unlinked projects whose
//! work branch is their default branch keep today's rules (any target, any head
//! branch, no Rule 5).

#[cfg(test)]
mod lifecycle {
    use std::collections::{BTreeMap, BTreeSet, VecDeque};

    docket_fsm::machine! {
        states {
            Unrecorded,
            Stacked,
            OtherTarget,
            Eligible,
            ApprovedStale,
            ReadyToMerge,
            Merged,
        }
        events {
            RecordOnTarget,
            RecordStacked,
            RecordOtherTarget,
            ParentMergedRetarget,
            RetargetToWork,
            RetargetOffWork,
            RetargetToParent,
            PushNewHead,
            Approve,
            ChecksAndBaseFresh,
            ChecksFailOrPending,
            WorkBranchAdvanced,
            MergePinned,
            MergeWrongPin,
            Close,
        }
        effects { PublishReceipt, PinnedMerge }
        refusals {
            UnrecordedPull,
            StackedPull,
            WrongTarget,
            NotApproved,
            ChecksOrBaseNotFresh,
            WrongPin,
            AlreadyApproved,
            AlreadyRecorded,
            AlreadyClosed,
            NotApplicable,
        }
        transitions {
            Unrecorded + RecordOnTarget => Eligible / [];
            Unrecorded + RecordStacked => Stacked / [];
            Unrecorded + RecordOtherTarget => OtherTarget / [];
            Stacked + ParentMergedRetarget => Eligible / [];
            OtherTarget + RetargetToWork => Eligible / [];
            Eligible | ApprovedStale | ReadyToMerge + RetargetOffWork => OtherTarget / [];
            Eligible | ApprovedStale | ReadyToMerge + RetargetToParent => Stacked / [];
            Unrecorded + PushNewHead => Unrecorded / [];
            Stacked + PushNewHead => Stacked / [];
            OtherTarget + PushNewHead => OtherTarget / [];
            Eligible | ApprovedStale | ReadyToMerge + PushNewHead => Eligible / [];
            Eligible + Approve => ApprovedStale / [PublishReceipt];
            ApprovedStale | ReadyToMerge + ChecksAndBaseFresh => ReadyToMerge / [];
            ApprovedStale | ReadyToMerge + ChecksFailOrPending => ApprovedStale / [];
            ApprovedStale | ReadyToMerge + WorkBranchAdvanced => ApprovedStale / [];
            ReadyToMerge + MergePinned => Merged / [PinnedMerge];
            Unrecorded | Stacked | OtherTarget | Eligible | ApprovedStale | ReadyToMerge + Close => Merged / [];
        }
        refuse {
            Stacked | OtherTarget | Eligible | ApprovedStale | ReadyToMerge + RecordOnTarget => AlreadyRecorded;
            Stacked | OtherTarget | Eligible | ApprovedStale | ReadyToMerge + RecordStacked => AlreadyRecorded;
            Stacked | OtherTarget | Eligible | ApprovedStale | ReadyToMerge + RecordOtherTarget => AlreadyRecorded;
            Unrecorded | OtherTarget | Eligible | ApprovedStale | ReadyToMerge + ParentMergedRetarget => NotApplicable;
            Unrecorded | Stacked | Eligible | ApprovedStale | ReadyToMerge + RetargetToWork => NotApplicable;
            Unrecorded | Stacked | OtherTarget + RetargetOffWork => NotApplicable;
            Unrecorded | Stacked | OtherTarget + RetargetToParent => NotApplicable;
            Unrecorded | Stacked | OtherTarget | Eligible + ChecksAndBaseFresh => NotApproved;
            Unrecorded | Stacked | OtherTarget | Eligible + ChecksFailOrPending => NotApplicable;
            Unrecorded | Stacked | OtherTarget | Eligible + WorkBranchAdvanced => NotApplicable;

            Unrecorded + Approve => UnrecordedPull;
            Stacked + Approve => StackedPull;
            OtherTarget + Approve => WrongTarget;
            ApprovedStale | ReadyToMerge + Approve => AlreadyApproved;

            Unrecorded + MergePinned => UnrecordedPull;
            Stacked + MergePinned => StackedPull;
            OtherTarget + MergePinned => WrongTarget;
            Eligible + MergePinned => NotApproved;
            ApprovedStale + MergePinned => ChecksOrBaseNotFresh;

            Unrecorded | Stacked | OtherTarget | Eligible | ApprovedStale | ReadyToMerge | Merged + MergeWrongPin => WrongPin;

            Merged + RecordOnTarget => AlreadyClosed;
            Merged + RecordStacked => AlreadyClosed;
            Merged + RecordOtherTarget => AlreadyClosed;
            Merged + ParentMergedRetarget => AlreadyClosed;
            Merged + RetargetToWork => AlreadyClosed;
            Merged + RetargetOffWork => AlreadyClosed;
            Merged + RetargetToParent => AlreadyClosed;
            Merged + PushNewHead => AlreadyClosed;
            Merged + Approve => AlreadyClosed;
            Merged + ChecksAndBaseFresh => AlreadyClosed;
            Merged + ChecksFailOrPending => AlreadyClosed;
            Merged + WorkBranchAdvanced => AlreadyClosed;
            Merged + MergePinned => AlreadyClosed;
            Merged + Close => AlreadyClosed;
        }
    }

    const ALL_EVENTS: [Event; 15] = [
        Event::RecordOnTarget,
        Event::RecordStacked,
        Event::RecordOtherTarget,
        Event::ParentMergedRetarget,
        Event::RetargetToWork,
        Event::RetargetOffWork,
        Event::RetargetToParent,
        Event::PushNewHead,
        Event::Approve,
        Event::ChecksAndBaseFresh,
        Event::ChecksFailOrPending,
        Event::WorkBranchAdvanced,
        Event::MergePinned,
        Event::MergeWrongPin,
        Event::Close,
    ];

    const fn state_key(state: State) -> u8 {
        match state {
            State::Unrecorded => 0,
            State::Stacked => 1,
            State::OtherTarget => 2,
            State::Eligible => 3,
            State::ApprovedStale => 4,
            State::ReadyToMerge => 5,
            State::Merged => 6,
        }
    }

    fn reachable_without(start: State, blocked: &[Event]) -> BTreeSet<u8> {
        let mut seen = BTreeSet::from([state_key(start)]);
        let mut queue = VecDeque::from([start]);
        while let Some(state) = queue.pop_front() {
            for event in ALL_EVENTS {
                if blocked.contains(&event) {
                    continue;
                }
                if let Ok(next) = step(state, event)
                    && seen.insert(state_key(next.to))
                {
                    queue.push_back(next.to);
                }
            }
        }
        seen
    }

    fn assert_all_states_reachable(start: State) {
        let mut distance = BTreeMap::new();
        distance.insert(state_key(start), 0_usize);
        let mut queue = VecDeque::from([start]);
        while let Some(state) = queue.pop_front() {
            let depth = distance[&state_key(state)];
            for event in ALL_EVENTS {
                if let Ok(next) = step(state, event) {
                    let key = state_key(next.to);
                    if let std::collections::btree_map::Entry::Vacant(slot) = distance.entry(key) {
                        slot.insert(depth.saturating_add(1));
                        queue.push_back(next.to);
                    }
                }
            }
        }
        assert_eq!(
            distance.len(),
            7,
            "all 7 lifecycle states must be reachable"
        );
    }

    #[test]
    fn linked_lifecycle_closure() {
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                assert_eq!(result, row.result);

                let publishes = result.is_ok_and(|s| s.effects.contains(&Effect::PublishReceipt));
                assert_eq!(
                    publishes,
                    from == State::Eligible && row.event == Event::Approve,
                    "PublishReceipt must fire only on Eligible + Approve ({from:?}, {:?})",
                    row.event
                );

                let merges = result.is_ok_and(|s| s.effects.contains(&Effect::PinnedMerge));
                assert_eq!(
                    merges,
                    from == State::ReadyToMerge && row.event == Event::MergePinned,
                    "PinnedMerge must fire only on ReadyToMerge + MergePinned ({from:?}, {:?})",
                    row.event
                );
            }
        }

        // Rule 1: Pushing a new head or using a wrong pin never permits merge.
        assert_eq!(
            step(State::ReadyToMerge, Event::PushNewHead)
                .expect("push invalidates approval")
                .to,
            State::Eligible
        );
        assert!(step(State::Eligible, Event::MergePinned).is_err());
        assert_eq!(
            step(State::ReadyToMerge, Event::MergeWrongPin),
            Err(Refused::WrongPin)
        );

        // Rule 2: Retargeting off work_branch revokes approval and blocks merge.
        assert_eq!(
            step(State::ReadyToMerge, Event::RetargetOffWork)
                .expect("retarget off work")
                .to,
            State::OtherTarget
        );
        let without_retarget_to_work =
            reachable_without(State::OtherTarget, &[Event::RetargetToWork]);
        assert!(!without_retarget_to_work.contains(&state_key(State::ApprovedStale)));
        assert!(!without_retarget_to_work.contains(&state_key(State::ReadyToMerge)));

        // Rule 3: Unrecorded pulls cannot become Eligible, Approved or ReadyToMerge without recording.
        let without_recording = reachable_without(
            State::Unrecorded,
            &[
                Event::RecordOnTarget,
                Event::RecordStacked,
                Event::RecordOtherTarget,
            ],
        );
        assert!(!without_recording.contains(&state_key(State::Eligible)));
        assert!(!without_recording.contains(&state_key(State::ApprovedStale)));
        assert!(!without_recording.contains(&state_key(State::ReadyToMerge)));

        // Rule 4: Stacked pulls cannot become Eligible, Approved or ReadyToMerge before parent merges.
        assert_eq!(
            step(State::ReadyToMerge, Event::RetargetToParent)
                .expect("retarget onto parent")
                .to,
            State::Stacked
        );
        let without_parent_merge =
            reachable_without(State::Stacked, &[Event::ParentMergedRetarget]);
        assert!(!without_parent_merge.contains(&state_key(State::Eligible)));
        assert!(!without_parent_merge.contains(&state_key(State::ApprovedStale)));
        assert!(!without_parent_merge.contains(&state_key(State::ReadyToMerge)));

        // Rule 5: Approved pulls cannot merge until fresh checks pass and base contains latest work branch.
        assert_eq!(
            step(State::ApprovedStale, Event::MergePinned),
            Err(Refused::ChecksOrBaseNotFresh)
        );
        for invalidate in [Event::ChecksFailOrPending, Event::WorkBranchAdvanced] {
            let demoted = step(State::ReadyToMerge, invalidate)
                .expect("freshness invalidation")
                .to;
            assert_eq!(demoted, State::ApprovedStale);
            assert_eq!(
                step(demoted, Event::MergePinned),
                Err(Refused::ChecksOrBaseNotFresh)
            );
        }
        let without_fresh = reachable_without(State::ApprovedStale, &[Event::ChecksAndBaseFresh]);
        assert!(!without_fresh.contains(&state_key(State::ReadyToMerge)));

        assert_all_states_reachable(State::Unrecorded);
        let diagram = mermaid();
        assert!(diagram.starts_with("stateDiagram-v2\n"));
        assert!(diagram.contains("PublishReceipt"));
        assert!(diagram.contains("PinnedMerge"));
    }
}

#[cfg(test)]
mod store_model {
    use docket_core::{
        coordinator::Config,
        pull::{
            receipt::{BaseFreshness, CheckStatus, LiveCheck, Store, Verdict},
            recorded::{FILE as RECORDED_FILE, record_pull},
        },
    };
    use std::{fs, io::Write as _, os::unix::fs::symlink, path::Path, process::Command};

    const URL_A: &str = "https://github.com/example/project/pull/42";
    const URL_B: &str = "https://github.com/example/project/pull/420";
    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const OLD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const AT: &str = "2026-12-17T12:00:00Z";

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum RepoKind {
        Linked,
        /// Work branch is the default branch.
        Unlinked,
        /// `work_branch` in `origin/main:docket.toml`.
        WorkBranch,
        /// The owner's local `docket work-branch` registration.
        Registered,
        /// Origin without a cached `origin/HEAD`.
        Unresolved,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Recording {
        BuildExistingTicket,
        BuildMissingTicket,
        NonBuildUnrecorded,
        NonBuildUncommitted,
        NonBuildCommitted,
        NonBuildOtherUrl,
        MalformedCommitted,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Target {
        Work,
        Default,
        ParentBuild,
        ParentOther,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum ReceiptState {
        ExactHead,
        StaleHead,
        Missing,
        WrongPull,
        NotOwner,
        NotWindow,
    }

    const ALL_REPO_KINDS: [RepoKind; 5] = [
        RepoKind::Linked,
        RepoKind::Unlinked,
        RepoKind::WorkBranch,
        RepoKind::Registered,
        RepoKind::Unresolved,
    ];
    const ALL_RECORDINGS: [Recording; 7] = [
        Recording::BuildExistingTicket,
        Recording::BuildMissingTicket,
        Recording::NonBuildUnrecorded,
        Recording::NonBuildUncommitted,
        Recording::NonBuildCommitted,
        Recording::NonBuildOtherUrl,
        Recording::MalformedCommitted,
    ];
    const ALL_TARGETS: [Target; 4] = [
        Target::Work,
        Target::Default,
        Target::ParentBuild,
        Target::ParentOther,
    ];
    const ALL_RECEIPTS: [ReceiptState; 6] = [
        ReceiptState::ExactHead,
        ReceiptState::StaleHead,
        ReceiptState::Missing,
        ReceiptState::WrongPull,
        ReceiptState::NotOwner,
        ReceiptState::NotWindow,
    ];
    const ALL_CHECKS: [CheckStatus; 4] = [
        CheckStatus::Passed,
        CheckStatus::Missing,
        CheckStatus::Pending,
        CheckStatus::Failed,
    ];
    const ALL_BASES: [BaseFreshness; 3] = [
        BaseFreshness::ContainsLatest,
        BaseFreshness::Behind,
        BaseFreshness::Unavailable,
    ];

    const fn head_ref(recording: Recording) -> &'static str {
        match recording {
            Recording::BuildExistingTicket | Recording::MalformedCommitted => "feat/test-1-work",
            Recording::BuildMissingTicket => "feat/test-999-missing",
            Recording::NonBuildUnrecorded
            | Recording::NonBuildUncommitted
            | Recording::NonBuildCommitted
            | Recording::NonBuildOtherUrl => "deps/decoder-3.2",
        }
    }

    const fn base_ref(target: Target) -> &'static str {
        match target {
            Target::Work => "develop",
            Target::Default => "main",
            Target::ParentBuild => "feat/test-2-parent",
            Target::ParentOther => "deps/parent-1.0",
        }
    }

    /// Rules 1–3 (with 4 as a target refusal), shared by linked and work-branch projects.
    const fn work_branch_verdict(
        recording: Recording,
        target: Target,
        receipt: ReceiptState,
    ) -> Option<Verdict> {
        // Rule 3: recorded pull requests only (fail closed on malformed committed file).
        match recording {
            Recording::MalformedCommitted => return Some(Verdict::Malformed),
            Recording::BuildMissingTicket
            | Recording::NonBuildUnrecorded
            | Recording::NonBuildUncommitted
            | Recording::NonBuildOtherUrl => return Some(Verdict::Unrecorded),
            Recording::BuildExistingTicket | Recording::NonBuildCommitted => {}
        }
        // Rules 2 & 4: permitted target (`work_branch`) only; stacked targets wait for parent.
        match target {
            Target::Work => {}
            Target::Default | Target::ParentBuild | Target::ParentOther => {
                return Some(Verdict::WrongTarget);
            }
        }
        // Rule 1: exact approved commit with valid owner window receipt.
        match receipt {
            ReceiptState::ExactHead => None,
            ReceiptState::StaleHead => Some(Verdict::Stale),
            ReceiptState::Missing => Some(Verdict::Missing),
            ReceiptState::WrongPull => Some(Verdict::WrongPull),
            ReceiptState::NotOwner => Some(Verdict::NotOwner),
            ReceiptState::NotWindow => Some(Verdict::NotWindow),
        }
    }

    /// Independent specification for Rules 1–5 and unlinked parity.
    const fn expected_verdict(
        repo: RepoKind,
        recording: Recording,
        target: Target,
        receipt: ReceiptState,
        live: LiveCheck,
    ) -> Verdict {
        match repo {
            RepoKind::Unlinked => match receipt {
                ReceiptState::ExactHead => Verdict::OwnerApproved,
                ReceiptState::StaleHead => Verdict::Stale,
                ReceiptState::Missing => Verdict::Missing,
                ReceiptState::WrongPull => Verdict::WrongPull,
                ReceiptState::NotOwner => Verdict::NotOwner,
                ReceiptState::NotWindow => Verdict::NotWindow,
            },
            // Fail closed before reading any receipt.
            RepoKind::Unresolved => Verdict::WorkBranchUnresolved,
            RepoKind::WorkBranch | RepoKind::Registered => {
                match work_branch_verdict(recording, target, receipt) {
                    Some(refused) => refused,
                    None => Verdict::OwnerApproved,
                }
            }
            RepoKind::Linked => {
                if let Some(refused) = work_branch_verdict(recording, target, receipt) {
                    return refused;
                }
                // Rule 5: passing GitHub checks at head and base containing latest work branch.
                match live.checks {
                    CheckStatus::Passed => {}
                    CheckStatus::Missing => return Verdict::ChecksMissing,
                    CheckStatus::Pending => return Verdict::ChecksPending,
                    CheckStatus::Failed => return Verdict::ChecksFailed,
                }
                match live.base {
                    BaseFreshness::ContainsLatest => Verdict::OwnerApproved,
                    BaseFreshness::Behind => Verdict::BaseBehind,
                    BaseFreshness::Unavailable => Verdict::Unavailable,
                }
            }
        }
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

    fn commit_all(root: &Path, message: &str) {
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
                message,
            ],
        );
    }

    fn origin(root: &Path) {
        git(
            root,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/example/project.git",
            ],
        );
    }

    /// Cache `origin/main` (the default) and, for work-branch projects, `origin/develop`.
    fn cache_origin(root: &Path, repo: RepoKind) {
        match repo {
            RepoKind::Linked | RepoKind::Unresolved => return,
            RepoKind::Unlinked | RepoKind::WorkBranch | RepoKind::Registered => {}
        }
        git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(
            root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        if repo != RepoKind::Unlinked {
            git(root, &["update-ref", "refs/remotes/origin/develop", "HEAD"]);
        }
        if repo == RepoKind::Registered {
            put(&root.join(".git/docket/work-branch"), "develop\n");
        }
    }

    fn make_repo(root: &Path, repo: RepoKind, recording: Recording) {
        fs::create_dir_all(root).expect("root");
        git(root, &["init", "-q", "-b", "main"]);
        fs::create_dir_all(root.join("tickets")).expect("tickets");
        put(&root.join("tickets/test-1.md"), "ticket 1\n");
        put(&root.join("tickets/test-2.md"), "ticket 2\n");
        match repo {
            RepoKind::Linked => {
                put(&root.join(".gitignore"), "code/\n");
                put(
                    &root.join("docket.toml"),
                    "prefix = 'test'\ncode_repo = './code'\nwork_branch = 'develop'\n",
                );
            }
            RepoKind::WorkBranch => {
                put(
                    &root.join("docket.toml"),
                    "prefix = 'test'\nwork_branch = 'develop'\n",
                );
                origin(root);
            }
            RepoKind::Unlinked | RepoKind::Registered | RepoKind::Unresolved => {
                put(&root.join("docket.toml"), "prefix = 'test'\n");
                origin(root);
            }
        }
        let committed = match recording {
            Recording::NonBuildCommitted => Some(format!("{URL_A}\n")),
            Recording::NonBuildOtherUrl => Some(format!("{URL_B}\n")),
            Recording::MalformedCommitted => Some("not-a-pull-url\n".to_owned()),
            Recording::BuildExistingTicket
            | Recording::BuildMissingTicket
            | Recording::NonBuildUnrecorded
            | Recording::NonBuildUncommitted => None,
        };
        // A work branch's records are committed on its own ref while the main checkout
        // stays on the default branch, as when another branch is checked out.
        if matches!(repo, RepoKind::WorkBranch | RepoKind::Registered) {
            commit_all(root, "seed");
            git(root, &["branch", "develop"]);
            if let Some(text) = committed {
                git(root, &["checkout", "-q", "develop"]);
                put(&root.join(RECORDED_FILE), &text);
                commit_all(root, "record on develop");
                git(root, &["checkout", "-q", "main"]);
            }
        } else {
            if let Some(text) = committed {
                put(&root.join(RECORDED_FILE), &text);
            }
            commit_all(root, "seed");
        }
        cache_origin(root, repo);
        if recording == Recording::NonBuildUncommitted {
            put(&root.join(RECORDED_FILE), &format!("{URL_A}\n"));
        }
        if repo == RepoKind::Linked {
            let code = root.join("code");
            fs::create_dir_all(&code).expect("code");
            git(&code, &["init", "-q"]);
            git(
                &code,
                &[
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/example/project.git",
                ],
            );
        }
    }

    fn set_receipt(root: &Path, state: ReceiptState) {
        let dir = root.join(".git/docket/approvals/example/project/42");
        if dir.exists() {
            fs::remove_dir_all(&dir).expect("clear approvals");
        }
        let (key, pull, head, by, source) = match state {
            ReceiptState::Missing => return,
            ReceiptState::ExactHead => (HEAD, URL_A, HEAD, "owner", "window"),
            ReceiptState::StaleHead => (OLD, URL_A, OLD, "owner", "window"),
            ReceiptState::WrongPull => (HEAD, URL_B, HEAD, "owner", "window"),
            ReceiptState::NotOwner => (HEAD, URL_A, HEAD, "agent", "window"),
            ReceiptState::NotWindow => (HEAD, URL_A, HEAD, "owner", "cli"),
        };
        put(
            &dir.join(format!("{key}.json")),
            &format!(
                r#"{{"version":1,"pull":"{pull}","head":"{head}","by":"{by}","source":"{source}","at":"{AT}"}}"#
            ),
        );
    }

    #[test]
    fn linked_store_exhausts_rules_and_unlinked_parity() {
        let dir = tempfile::tempdir().expect("temp");
        let mut checked = 0_usize;
        let mut allowed = 0_usize;

        for repo in ALL_REPO_KINDS {
            for recording in ALL_RECORDINGS {
                let root = dir.path().join(format!("{repo:?}-{recording:?}"));
                make_repo(&root, repo, recording);
                let config = Config {
                    repos: vec![root.clone()],
                    ..Config::default()
                };
                let store = Store::resolve(URL_A, &config).expect("resolve configured repo");
                assert_eq!(store.tracked_checkout(), Some(store.checkout()));

                for receipt in ALL_RECEIPTS {
                    set_receipt(&root, receipt);
                    for target in ALL_TARGETS {
                        for checks in ALL_CHECKS {
                            for base in ALL_BASES {
                                let live = LiveCheck { checks, base };
                                let expected =
                                    expected_verdict(repo, recording, target, receipt, live);
                                let actual = store.check_pull(
                                    HEAD,
                                    head_ref(recording),
                                    base_ref(target),
                                    live,
                                );
                                assert_eq!(
                                    actual, expected,
                                    "mismatch for ({repo:?}, {recording:?}, {target:?}, {receipt:?}, {live:?})"
                                );
                                let approved_at = store.approved_at_pull(
                                    HEAD,
                                    head_ref(recording),
                                    base_ref(target),
                                    live,
                                );
                                assert_eq!(
                                    approved_at.is_ok(),
                                    expected == Verdict::OwnerApproved,
                                    "approved_at_pull disagreed for ({repo:?}, {recording:?}, {target:?}, {receipt:?}, {live:?})"
                                );
                                if expected == Verdict::OwnerApproved {
                                    allowed = allowed.saturating_add(1);
                                }
                                checked = checked.saturating_add(1);
                            }
                        }
                    }
                }
            }
        }

        assert_eq!(checked, 10080);
        // 2 linked, 336 unlinked, 24 each for docket.toml and registered work branches.
        assert_eq!(allowed, 386);
        writeln!(std::io::stdout(), "linked-model {checked} {allowed}").expect("stdout");
    }

    #[test]
    fn linked_store_boundary_controls() {
        let dir = tempfile::tempdir().expect("temp");

        // 1. Uncommitted docket.toml work_branch edit cannot weaken Rule 2.
        let uncommitted = dir.path().join("uncommitted-target");
        make_repo(
            &uncommitted,
            RepoKind::Linked,
            Recording::BuildExistingTicket,
        );
        set_receipt(&uncommitted, ReceiptState::ExactHead);
        put(
            &uncommitted.join("docket.toml"),
            "prefix = 'test'\ncode_repo = './code'\nwork_branch = 'main'\n",
        );
        let config = Config {
            repos: vec![uncommitted],
            ..Config::default()
        };
        let store = Store::resolve(URL_A, &config).expect("resolve");
        assert_eq!(
            store.check_pull(HEAD, "feat/test-1-work", "main", LiveCheck::PASSING),
            Verdict::WrongTarget
        );
        assert_eq!(
            store.check_pull(HEAD, "feat/test-1-work", "develop", LiveCheck::PASSING),
            Verdict::OwnerApproved
        );

        // 2. Symlinked ticket does not satisfy build-branch recording (Rule 3).
        let sym_ticket = dir.path().join("symlink-ticket");
        make_repo(
            &sym_ticket,
            RepoKind::Linked,
            Recording::BuildExistingTicket,
        );
        symlink(
            sym_ticket.join("tickets/test-1.md"),
            sym_ticket.join("tickets/test-99.md"),
        )
        .expect("symlink ticket");
        set_receipt(&sym_ticket, ReceiptState::ExactHead);
        let store = Store::local(URL_A, &sym_ticket, false).expect("local");
        assert_eq!(
            store.check_pull(HEAD, "feat/test-99-symlink", "develop", LiveCheck::PASSING),
            Verdict::Unrecorded
        );

        // 3. Symlinked committed recorded-pulls.txt fails closed (Rule 3).
        let sym_recorded = dir.path().join("symlink-recorded");
        make_repo(
            &sym_recorded,
            RepoKind::Linked,
            Recording::BuildExistingTicket,
        );
        symlink("docket.toml", sym_recorded.join(RECORDED_FILE)).expect("symlink recorded");
        commit_all(&sym_recorded, "symlink recorded");
        set_receipt(&sym_recorded, ReceiptState::ExactHead);
        let store = Store::local(URL_A, &sym_recorded, false).expect("local");
        assert_eq!(
            store.check_pull(HEAD, "feat/test-1-work", "develop", LiveCheck::PASSING),
            Verdict::Malformed
        );

        // 4. Broken code_repo never falls back to the ticket repo's own origin.
        let broken = dir.path().join("broken-link");
        make_repo(&broken, RepoKind::Linked, Recording::BuildExistingTicket);
        git(
            &broken,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/example/project.git",
            ],
        );
        fs::remove_dir_all(broken.join("code")).expect("remove code");
        let broken_config = Config {
            repos: vec![broken],
            ..Config::default()
        };
        assert_eq!(
            Store::resolve(URL_A, &broken_config).unwrap_err(),
            Verdict::Unconfigured
        );
    }

    #[test]
    fn work_branch_store_boundary_controls() {
        let dir = tempfile::tempdir().expect("temp");

        // 1. A local docket.toml edit cannot retarget: the cached origin/main copy rules.
        let edited = dir.path().join("edited-target");
        make_repo(
            &edited,
            RepoKind::WorkBranch,
            Recording::BuildExistingTicket,
        );
        set_receipt(&edited, ReceiptState::ExactHead);
        put(
            &edited.join("docket.toml"),
            "prefix = 'test'\nwork_branch = 'main'\n",
        );
        let store = Store::local(URL_A, &edited, false).expect("local");
        assert_eq!(
            store.check_pull(HEAD, "feat/test-1-work", "main", LiveCheck::PASSING),
            Verdict::WrongTarget
        );
        // Rule 5 stays linked-only: failing checks do not refuse.
        let failing = LiveCheck {
            checks: CheckStatus::Failed,
            base: BaseFreshness::Behind,
        };
        assert_eq!(
            store.check_pull(HEAD, "feat/test-1-work", "develop", failing),
            Verdict::OwnerApproved
        );
        assert!(!store.is_linked());
        assert_eq!(store.target_branch(), Some("develop"));

        // 2. A registration that disagrees with docket.toml refuses, naming both.
        let conflict = dir.path().join("conflict");
        make_repo(
            &conflict,
            RepoKind::WorkBranch,
            Recording::BuildExistingTicket,
        );
        set_receipt(&conflict, ReceiptState::ExactHead);
        put(&conflict.join(".git/docket/work-branch"), "main\n");
        let store = Store::local(URL_A, &conflict, false).expect("local");
        assert_eq!(
            store.check_pull(HEAD, "feat/test-1-work", "main", LiveCheck::PASSING),
            Verdict::WorkBranchUnresolved
        );
        let error = store.rules().error().expect("resolution error");
        assert!(
            error.contains("\"main\"") && error.contains("\"develop\""),
            "{error}"
        );

        // 3. A registered branch missing from cached origin refuses; no default fallback.
        let missing = dir.path().join("missing-branch");
        make_repo(
            &missing,
            RepoKind::Registered,
            Recording::BuildExistingTicket,
        );
        set_receipt(&missing, ReceiptState::ExactHead);
        git(
            &missing,
            &["update-ref", "-d", "refs/remotes/origin/develop"],
        );
        let store = Store::local(URL_A, &missing, false).expect("local");
        for base in ["develop", "main"] {
            assert_eq!(
                store.check_pull(HEAD, "feat/test-1-work", base, LiveCheck::PASSING),
                Verdict::WorkBranchUnresolved
            );
        }
        assert!(
            store
                .rules()
                .error()
                .is_some_and(|e| e.contains("missing from the cached branches of origin"))
        );

        // 4. A missing cached origin/HEAD names the fix.
        let headless = dir.path().join("headless");
        make_repo(
            &headless,
            RepoKind::Unresolved,
            Recording::BuildExistingTicket,
        );
        let store = Store::local(URL_A, &headless, false).expect("local");
        assert!(
            store
                .rules()
                .error()
                .is_some_and(|e| e.contains("git remote set-head origin -a"))
        );
    }

    #[test]
    fn work_branch_record_lands_only_on_the_work_branch() {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path().join("record");
        make_repo(&root, RepoKind::Registered, Recording::NonBuildUnrecorded);
        git(&root, &["checkout", "-q", "-B", "main"]);
        set_receipt(&root, ReceiptState::ExactHead);
        let store = Store::local(URL_A, &root, false).expect("local");
        assert_eq!(
            store.check_pull(HEAD, "deps/decoder-3.2", "develop", LiveCheck::PASSING),
            Verdict::Unrecorded
        );
        let before = fs::read(root.join(".git/refs/heads/main")).expect("main ref");

        // The main checkout sits on the default branch: refuse, naming both branches.
        let refused = record_pull(&root, URL_A)
            .expect_err("default branch")
            .to_string();
        assert!(
            refused.contains("\"main\"") && refused.contains("\"develop\""),
            "{refused}"
        );
        assert_eq!(
            fs::read(root.join(".git/refs/heads/main")).expect("main ref"),
            before
        );
        assert!(!root.join(RECORDED_FILE).exists());

        // Detached HEAD is refused too.
        git(&root, &["checkout", "-q", "--detach"]);
        let detached = record_pull(&root, URL_A).expect_err("detached").to_string();
        assert!(detached.contains("detached HEAD"), "{detached}");

        // On the work branch it commits and the pull becomes approvable.
        git(&root, &["checkout", "-q", "-B", "develop"]);
        record_pull(&root, URL_A).expect("record on develop");
        assert_eq!(
            store.check_pull(HEAD, "deps/decoder-3.2", "develop", LiveCheck::PASSING),
            Verdict::OwnerApproved
        );
        assert_eq!(
            fs::read(root.join(".git/refs/heads/main")).expect("main ref"),
            before
        );

        // A project whose work branch is its default branch has nothing to record.
        let open = dir.path().join("open");
        make_repo(&open, RepoKind::Unlinked, Recording::NonBuildUnrecorded);
        let refused = record_pull(&open, URL_A).expect_err("open").to_string();
        assert!(
            refused.contains("other than the default branch"),
            "{refused}"
        );
    }

    #[test]
    fn work_branch_records_are_read_from_the_work_branch_not_the_checkout() {
        let dir = tempfile::tempdir().expect("temp");

        // Recorded on develop while the main checkout sits on the default branch.
        let root = dir.path().join("recorded-on-develop");
        make_repo(&root, RepoKind::Registered, Recording::NonBuildCommitted);
        set_receipt(&root, ReceiptState::ExactHead);
        let store = Store::local(URL_A, &root, false).expect("local");
        assert_eq!(
            store.check_pull(HEAD, "deps/decoder-3.2", "develop", LiveCheck::PASSING),
            Verdict::OwnerApproved
        );

        // A missing local work-branch ref refuses as unrecorded, never reading the checkout.
        let missing = dir.path().join("missing-ref");
        make_repo(&missing, RepoKind::Registered, Recording::NonBuildCommitted);
        set_receipt(&missing, ReceiptState::ExactHead);
        git(&missing, &["update-ref", "-d", "refs/heads/develop"]);
        let store = Store::local(URL_A, &missing, false).expect("local");
        assert_eq!(
            store.check_pull(HEAD, "deps/decoder-3.2", "develop", LiveCheck::PASSING),
            Verdict::Unrecorded
        );
    }

    #[test]
    fn linked_store_stacked_and_freshness_progression() {
        let dir = tempfile::tempdir().expect("temp");
        let stacked = dir.path().join("stacked-lifecycle");
        make_repo(&stacked, RepoKind::Linked, Recording::NonBuildUnrecorded);
        set_receipt(&stacked, ReceiptState::ExactHead);
        let store = Store::local(URL_A, &stacked, false).expect("local");
        assert_eq!(
            store.check_pull(
                HEAD,
                "deps/child-1.0",
                "deps/parent-1.0",
                LiveCheck::PASSING
            ),
            Verdict::Unrecorded
        );
        record_pull(&stacked, URL_A).expect("record pull");
        assert_eq!(
            store.check_pull(
                HEAD,
                "deps/child-1.0",
                "deps/parent-1.0",
                LiveCheck::PASSING
            ),
            Verdict::WrongTarget
        );
        for (checks, base, expected) in [
            (
                CheckStatus::Missing,
                BaseFreshness::ContainsLatest,
                Verdict::ChecksMissing,
            ),
            (
                CheckStatus::Pending,
                BaseFreshness::ContainsLatest,
                Verdict::ChecksPending,
            ),
            (
                CheckStatus::Failed,
                BaseFreshness::ContainsLatest,
                Verdict::ChecksFailed,
            ),
            (
                CheckStatus::Passed,
                BaseFreshness::Behind,
                Verdict::BaseBehind,
            ),
            (
                CheckStatus::Passed,
                BaseFreshness::Unavailable,
                Verdict::Unavailable,
            ),
            (
                CheckStatus::Passed,
                BaseFreshness::ContainsLatest,
                Verdict::OwnerApproved,
            ),
        ] {
            assert_eq!(
                store.check_pull(
                    HEAD,
                    "deps/child-1.0",
                    "develop",
                    LiveCheck { checks, base }
                ),
                expected
            );
        }
        assert_eq!(
            store.check_pull(OLD, "deps/child-1.0", "develop", LiveCheck::PASSING),
            Verdict::Stale
        );
    }
}
