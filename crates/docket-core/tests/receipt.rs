#[cfg(test)]
mod tests {
    use docket_core::pull::receipt::{Verdict, validate};

    const URL: &str = "https://github.com/demo/app/pull/42";
    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const RECORD: &str = r#"{"version":1,"pull":"https://github.com/demo/app/pull/42","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","by":"owner","source":"window","at":"2026-12-14T00:00:00Z"}"#;

    #[test]
    fn concurrent_clicks_publish_once() {
        let dir = tempfile::tempdir().unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["remote", "add", "origin", "https://github.com/demo/app"],
        ] {
            assert!(
                std::process::Command::new("git")
                    .args(args)
                    .current_dir(dir.path())
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let store = docket_core::pull::receipt::Store::local(URL, dir.path(), false).unwrap();
        let start = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            let clicks: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        store.publish(HEAD).is_ok()
                    })
                })
                .collect();
            assert_eq!(
                clicks
                    .into_iter()
                    .map(|t| t.join().unwrap())
                    .filter(|ok| *ok)
                    .count(),
                1
            );
        });
        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
        assert!(store.publish(HEAD).is_err());
    }

    #[test]
    fn exact_owner_receipt() {
        assert_eq!(
            validate(URL, Some(HEAD), RECORD.as_bytes()),
            Verdict::OwnerApproved
        );
    }

    #[test]
    fn malformed_or_ambiguous_json() {
        for bad in [
            "{".into(),
            RECORD.replace("2026-12-14", "2026-02-30"),
            RECORD.replace(HEAD, "abcd"),
            RECORD.replace(HEAD, &HEAD.to_uppercase()),
            RECORD.replace('{', r#"{"extra":true,"#),
            RECORD.replace('{', r#"{"by":"agent","#),
            RECORD.replace(r#""by":"owner","#, ""),
            format!(r#"[1,"{URL}","{HEAD}","owner","window","2026-12-14T00:00:00Z"]"#),
        ] {
            assert_eq!(
                validate(URL, Some(HEAD), bad.as_bytes()),
                Verdict::Malformed,
                "{bad}"
            );
        }
    }

    #[test]
    fn old_or_future_version() {
        for version in [0, 2] {
            let record = RECORD.replacen(":1", &format!(":{version}"), 1);
            assert_eq!(
                validate(URL, Some(HEAD), record.as_bytes()),
                Verdict::UnsupportedVersion
            );
        }
    }

    #[test]
    fn stale_head() {
        assert_eq!(
            validate(URL, Some(&"b".repeat(40)), RECORD.as_bytes()),
            Verdict::Stale
        );
    }

    #[test]
    fn unavailable_head() {
        for live in [None, Some(""), Some("abcd")] {
            assert_eq!(validate(URL, live, RECORD.as_bytes()), Verdict::Unavailable);
        }
    }

    #[test]
    fn exact_pull_and_owner_action_only() {
        for (from, to, reason) in [
            ("owner", "agent", Verdict::NotOwner),
            ("window", "cli", Verdict::NotWindow),
            ("42", "420", Verdict::WrongPull),
        ] {
            assert_eq!(
                validate(URL, Some(HEAD), RECORD.replace(from, to).as_bytes()),
                reason
            );
        }
        let alias = format!("{URL}/");
        assert_eq!(
            validate(&alias, Some(HEAD), RECORD.replace(URL, &alias).as_bytes()),
            Verdict::WrongPull
        );
    }

    fn init_repo(path: &std::path::Path) {
        std::fs::create_dir_all(path).unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["remote", "add", "origin", "https://github.com/demo/app"],
        ] {
            assert!(
                std::process::Command::new("git")
                    .args(args)
                    .current_dir(path)
                    .status()
                    .unwrap()
                    .success()
            );
        }
    }

    #[test]
    fn retired_receipts_never_authorize_or_block_a_local_approval() {
        use docket_core::pull::receipt::Store;
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_repo(root);
        let approvals = root.join(".git/docket/approvals/demo/app/42");
        std::fs::create_dir_all(&approvals).unwrap();
        let legacy = approvals.join(format!("{HEAD}.json"));
        let bytes = br#"{"version":2,"source":"paired_window","by":"owner"}"#;
        std::fs::File::create_new(&legacy)
            .unwrap()
            .write_all(bytes)
            .unwrap();
        let store = Store::local(URL, root, false).unwrap();
        assert_eq!(store.check(HEAD), Verdict::Missing);
        store.publish(HEAD).unwrap();
        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
        let newer = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        assert_eq!(store.check(newer), Verdict::Stale);
        assert_eq!(std::fs::read(&legacy).unwrap(), bytes);
        assert!(store.publish(HEAD).is_err());
    }

    #[test]
    fn evaluate_checks_requires_non_empty_all_success() {
        use docket_core::pull::receipt::{CheckRollup, CheckStatus, evaluate_checks};

        let check_run = |status: &str, conclusion: Option<&str>| CheckRollup {
            status: Some(status.into()),
            conclusion: conclusion.map(Into::into),
            ..CheckRollup::default()
        };
        let status_ctx = |state: &str| CheckRollup {
            state: Some(state.into()),
            ..CheckRollup::default()
        };

        assert_eq!(evaluate_checks(&[]), CheckStatus::Missing);
        assert_eq!(
            evaluate_checks(&[
                check_run("COMPLETED", Some("SUCCESS")),
                status_ctx("SUCCESS"),
            ]),
            CheckStatus::Passed
        );
        for pending in [
            check_run("IN_PROGRESS", None),
            check_run("QUEUED", None),
            check_run("COMPLETED", None),
            check_run("COMPLETED", Some("")),
            status_ctx("PENDING"),
            status_ctx("EXPECTED"),
        ] {
            assert_eq!(
                evaluate_checks(&[check_run("COMPLETED", Some("SUCCESS")), pending]),
                CheckStatus::Pending
            );
        }
        for failing in [
            check_run("COMPLETED", Some("FAILURE")),
            check_run("COMPLETED", Some("ERROR")),
            check_run("COMPLETED", Some("TIMED_OUT")),
            check_run("COMPLETED", Some("CANCELLED")),
            check_run("COMPLETED", Some("NEUTRAL")),
            check_run("COMPLETED", Some("SKIPPED")),
            status_ctx("FAILURE"),
            status_ctx("ERROR"),
        ] {
            assert_eq!(
                evaluate_checks(&[
                    check_run("COMPLETED", Some("SUCCESS")),
                    check_run("IN_PROGRESS", None),
                    failing,
                ]),
                CheckStatus::Failed
            );
        }
    }

    #[test]
    fn evaluate_base_comparison_requires_latest_work_branch_ancestry() {
        use docket_core::pull::receipt::{BaseFreshness, evaluate_base_comparison};

        let base = "1111111111111111111111111111111111111111";
        let older = "2222222222222222222222222222222222222222";

        assert_eq!(
            evaluate_base_comparison("ahead", 0, base, base),
            BaseFreshness::ContainsLatest
        );
        assert_eq!(
            evaluate_base_comparison("identical", 0, base, base),
            BaseFreshness::ContainsLatest
        );
        assert_eq!(
            evaluate_base_comparison("behind", 1, base, older),
            BaseFreshness::Behind
        );
        assert_eq!(
            evaluate_base_comparison("diverged", 3, base, older),
            BaseFreshness::Behind
        );
        for bad in [
            ("ahead", 1, base, older),
            ("ahead", 0, base, older),
            ("behind", 0, base, base),
            ("diverged", 0, base, base),
            ("ahead", 0, "short", base),
            ("ahead", 0, &HEAD.to_uppercase(), HEAD),
            ("unknown", 0, base, base),
        ] {
            assert_eq!(
                evaluate_base_comparison(bad.0, bad.1, bad.2, bad.3),
                BaseFreshness::Unavailable,
                "{bad:?}"
            );
        }
    }

    #[test]
    fn compare_endpoint_encodes_work_branch_and_rejects_invalid_inputs() {
        use docket_core::forge::compare_endpoint;

        assert_eq!(
            compare_endpoint("demo/app", "develop", HEAD).as_deref(),
            Some("repos/demo/app/compare/develop...aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert_eq!(
            compare_endpoint("demo/app", "feat/docket-dnc.37.3-split-desk", HEAD).as_deref(),
            Some(
                "repos/demo/app/compare/feat%2Fdocket-dnc.37.3-split-desk...aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            )
        );
        for (slug, branch, head) in [
            ("bad", "develop", HEAD),
            ("demo/app", "", HEAD),
            ("demo/app", "bad branch", HEAD),
            ("demo/app", "a..b", HEAD),
            ("demo/app", "develop", "short"),
            ("demo/app", "develop", &HEAD.to_uppercase()),
        ] {
            assert_eq!(
                compare_endpoint(slug, branch, head),
                None,
                "({slug}, {branch}, {head})"
            );
        }
    }
}
