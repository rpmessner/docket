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

    fn seed_pair(
        trust: &docket_core::pull::signed::TrustStore,
        app_keys: &docket_core::pull::signed::MemoryKeyProvider,
        rec_keys: &docket_core::pull::signed::MemoryKeyProvider,
        now: jiff::Timestamp,
    ) -> (
        docket_core::pull::signed::PairingRecord,
        docket_core::pull::signed::PairingRecord,
    ) {
        use docket_core::pull::signed::{
            Direction, PairTranscript,
            pair::{build_record, new_contribution},
        };
        let app_c = new_contribution(
            Direction::Approving,
            "my_mac",
            "ep-mac",
            "k-app",
            "store-desktop",
            vec!["app".into()],
            app_keys,
        )
        .unwrap();
        let rec_c = new_contribution(
            Direction::Recording,
            "desktop",
            "ep-desk",
            "k-rec",
            "store-desktop",
            vec!["app".into()],
            rec_keys,
        )
        .unwrap();
        let transcript = PairTranscript::build(
            1,
            app_c.clone(),
            &app_c.commitment().unwrap(),
            rec_c.clone(),
            &rec_c.commitment().unwrap(),
            now,
        )
        .unwrap();
        let app_conf = transcript.sign_confirmation(app_keys, "k-app").unwrap();
        let rec_conf = transcript.sign_confirmation(rec_keys, "k-rec").unwrap();
        let app_pair = build_record(
            &transcript,
            Direction::Approving,
            "k-app",
            app_conf.clone(),
            rec_conf.clone(),
        )
        .unwrap();
        let rec_pair = build_record(
            &transcript,
            Direction::Recording,
            "k-rec",
            app_conf,
            rec_conf,
        )
        .unwrap();
        trust.pin(rec_pair.clone()).unwrap();
        (app_pair, rec_pair)
    }

    #[test]
    fn paired_v2_receipt_validates_survives_revocation_and_rejects_tampering() {
        use docket_core::pull::{
            receipt::{PairedPublish, Provenance, Store},
            signed::{
                ApprovalJournal, ChallengeTarget, Direction, MemoryKeyProvider,
                SignedApproveRequest, SignedChallenge, TrustStore,
            },
        };
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        init_repo(&repo);

        let trust_root = dir.path().join("trust");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root.clone());
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let (app_pair, rec_pair) = seed_pair(&trust, &app_keys, &rec_keys, now);

        let challenge = SignedChallenge::issue(
            &rec_pair,
            ChallengeTarget {
                project: "app".into(),
                target: URL.into(),
                version: "rev-digest-1".into(),
                id: "act-v2-1".into(),
                head: HEAD.into(),
            },
            now,
            &rec_keys,
        )
        .unwrap();
        let mono = std::time::Instant::now();
        journal
            .record_issued_challenge(challenge.clone(), mono)
            .unwrap();
        let click = SignedApproveRequest::sign_click(&app_pair, challenge, &app_keys).unwrap();
        let _digest = journal.reserve(&click, mono).unwrap();

        let store = Store::local(URL, &repo, false)
            .unwrap()
            .with_trust_root(trust_root.clone());
        store
            .publish_paired(
                PairedPublish {
                    head: HEAD,
                    at: now,
                    window: "my_mac".into(),
                    proof: click,
                    key_handle: "k-rec",
                },
                &rec_keys,
                || Ok(()),
            )
            .unwrap();
        journal.mark_committed("act-v2-1", now).unwrap();

        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
        assert_eq!(
            store.provenance(HEAD),
            Ok(Provenance::Paired {
                window: "my_mac".into(),
                at: now,
            })
        );

        // Revoking the pairing after commit keeps the already-saved v2 receipt valid.
        let _revoked = trust
            .revoke_recording(
                &rec_pair.transcript_id,
                rec_pair.epoch,
                Direction::Recording,
                now,
            )
            .unwrap();
        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);

        // A store pointing at an empty trust root fails closed.
        let missing_trust = Store::local(URL, &repo, false)
            .unwrap()
            .with_trust_root(dir.path().join("empty-trust"));
        assert_eq!(missing_trust.check(HEAD), Verdict::NotWindow);

        // Watched-only checkout refuses paired publication.
        let watched = Store::local(URL, &repo, true)
            .unwrap()
            .with_trust_root(trust_root);
        assert!(watched.tracked_checkout().is_none());
    }

    #[test]
    fn evaluate_checks_requires_non_empty_all_success() {
        use docket_core::pull::receipt::{CheckRollup, CheckStatus, evaluate_checks};

        let check_run = |status: &str, conclusion: Option<&str>| CheckRollup {
            status: Some(status.into()),
            conclusion: conclusion.map(Into::into),
            state: None,
        };
        let status_ctx = |state: &str| CheckRollup {
            status: None,
            conclusion: None,
            state: Some(state.into()),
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
