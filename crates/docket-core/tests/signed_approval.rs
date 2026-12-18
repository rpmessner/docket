#[cfg(test)]
mod tests {
    use docket_core::{
        pull::{
            receipt::{Provenance, Store, Verdict},
            signed::{
                ApprovalJournal, ChallengeTarget, DeploymentGate, Direction, JournalEntryState,
                MemoryKeyProvider, PairTranscript, PairingRecord, SignedApproveRequest,
                SignedChallenge, TrustStore,
                pair::{build_record, new_contribution},
            },
        },
        remote::{Args, Book, Outcome, Request, SignedApproveContext, random_id},
    };
    use std::{
        path::Path,
        time::{Duration, Instant},
    };

    const URL: &str = "https://github.com/demo/docket/pull/77";
    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn init_repo(path: &Path) {
        std::fs::create_dir_all(path).unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["remote", "add", "origin", "https://github.com/demo/docket"],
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

    fn setup_pair(
        trust: &TrustStore,
        store_id: &str,
        app_keys: &MemoryKeyProvider,
        rec_keys: &MemoryKeyProvider,
        now: jiff::Timestamp,
    ) -> (PairingRecord, PairingRecord) {
        let app_c = new_contribution(
            Direction::Approving,
            "my_mac",
            "ep-my-mac",
            "k-app",
            store_id,
            vec!["docket".into(), "skills".into(), "dotfiles".into()],
            app_keys,
        )
        .unwrap();
        let rec_c = new_contribution(
            Direction::Recording,
            "desktop",
            "ep-desktop",
            "k-rec",
            store_id,
            vec!["docket".into(), "skills".into(), "dotfiles".into()],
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

    fn make_signed_request(
        app_pair: &PairingRecord,
        rec_pair: &PairingRecord,
        app_keys: &MemoryKeyProvider,
        rec_keys: &MemoryKeyProvider,
        journal: &ApprovalJournal,
        now: jiff::Timestamp,
        mono: Instant,
    ) -> Request {
        let id = random_id().unwrap();
        let challenge = SignedChallenge::issue(
            rec_pair,
            ChallengeTarget {
                project: "docket".into(),
                target: URL.into(),
                version: "review-digest-1".into(),
                id: id.clone(),
                head: HEAD.into(),
            },
            now,
            rec_keys,
        )
        .unwrap();
        journal
            .record_issued_challenge(challenge.clone(), mono)
            .unwrap();
        let signed = SignedApproveRequest::sign_click(app_pair, challenge, app_keys).unwrap();
        Request {
            v: 1,
            store: rec_pair.store.clone(),
            id,
            project: "docket".into(),
            target: URL.into(),
            version: "review-digest-1".into(),
            op: "approve_pull".into(),
            args: Args::ApprovePull(Box::new(signed.into_args())),
        }
    }

    #[test]
    fn unsigned_and_default_gated_requests_are_refused_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        init_repo(&repo);
        let mut book = Book::open(&dir.path().join("remote")).unwrap();
        let trust_root = dir.path().join("trust");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root);
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let mono = Instant::now();
        let (app_pair, rec_pair) = setup_pair(&trust, &book.store, &app_keys, &rec_keys, now);

        // 1. Default Book::act fails closed (Rule 1 gate off by default).
        let signed_req = make_signed_request(
            &app_pair, &rec_pair, &app_keys, &rec_keys, &journal, now, mono,
        );
        let receipt = book.act(&signed_req).unwrap();
        assert!(matches!(receipt.outcome, Outcome::Refused { .. }));

        // 2. Even with gate enabled, unsigned act is refused.
        let gate = DeploymentGate::verified_for_provider("test-provider");
        let ctx = SignedApproveContext {
            gate: &gate,
            trust: &trust,
            journal: &journal,
            provider: &rec_keys,
            tracked_checkout: Some(&repo),
            now,
            now_mono: mono,
        };
        let unsigned = Request {
            v: 1,
            store: book.store.clone(),
            id: random_id().unwrap(),
            project: "docket".into(),
            target: URL.into(),
            version: "review-digest-1".into(),
            op: "approve_pull".into(),
            args: Args::Empty {},
        };
        let r = book
            .act_signed_approve(&unsigned, &ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(r.outcome, Outcome::Refused { .. }));

        let store = Store::local(URL, &repo, false)
            .unwrap()
            .with_trust_root(trust.root().to_path_buf());
        assert_eq!(store.check(HEAD), Verdict::Missing);
    }

    #[test]
    fn signed_approve_commits_once_refuses_replay_mutation_expiry_and_revocation() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        init_repo(&repo);
        let book = Book::open(&dir.path().join("remote")).unwrap();
        let trust_root = dir.path().join("trust");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root);
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let mono = Instant::now();
        let (app_pair, rec_pair) = setup_pair(&trust, &book.store, &app_keys, &rec_keys, now);
        let gate = DeploymentGate::verified_for_provider("test-provider");

        let req = make_signed_request(
            &app_pair, &rec_pair, &app_keys, &rec_keys, &journal, now, mono,
        );
        let ctx = SignedApproveContext {
            gate: &gate,
            trust: &trust,
            journal: &journal,
            provider: &rec_keys,
            tracked_checkout: Some(&repo),
            now,
            now_mono: mono,
        };

        // Mutated request fails authentication BEFORE reserving (cannot burn the live challenge).
        let mut mutated = req.clone();
        mutated.version = "tampered-digest".into();
        let r_mut = book
            .act_signed_approve(&mutated, &ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(r_mut.outcome, Outcome::Refused { .. }));

        // Genuine request succeeds and publishes strict v2 receipt.
        let r_ok = book
            .act_signed_approve(&req, &ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(r_ok.outcome, Outcome::Confirmed { .. }));

        // Replay is REFUSED (never Duplicate!).
        let r_replay = book
            .act_signed_approve(&req, &ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(r_replay.outcome, Outcome::Refused { .. }));

        // Store validates the v2 receipt and exposes verified provenance.
        let store = Store::local(URL, &repo, false)
            .unwrap()
            .with_trust_root(trust.root().to_path_buf());
        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
        assert_eq!(
            store.provenance(HEAD),
            Ok(Provenance::Paired {
                window: "my_mac".into(),
                at: now,
            })
        );

        // Expired request (> 60s) is refused.
        let req2 = make_signed_request(
            &app_pair, &rec_pair, &app_keys, &rec_keys, &journal, now, mono,
        );
        let expired_ctx = SignedApproveContext {
            gate: &gate,
            trust: &trust,
            journal: &journal,
            provider: &rec_keys,
            tracked_checkout: Some(&repo),
            now,
            now_mono: mono.checked_add(Duration::from_secs(61)).unwrap(),
        };
        let r_exp = book
            .act_signed_approve(&req2, &expired_ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(r_exp.outcome, Outcome::Refused { .. }));

        // Revocation stops new approvals while preserving the already-committed v2 receipt.
        let _revoked = trust
            .revoke_recording(
                &rec_pair.transcript_id,
                rec_pair.epoch,
                Direction::Recording,
                now,
            )
            .unwrap();
        journal
            .retire_epoch(&rec_pair.transcript_id, rec_pair.epoch)
            .unwrap();
        let req3 = Request {
            id: random_id().unwrap(),
            ..req
        };
        let r_rev = book
            .act_signed_approve(&req3, &ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(r_rev.outcome, Outcome::Refused { .. }));
        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
    }

    #[test]
    fn crash_recovery_retires_uncommitted_reservations() {
        let dir = tempfile::tempdir().unwrap();
        let book = Book::open(&dir.path().join("remote")).unwrap();
        let trust_root = dir.path().join("trust");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root);
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let mono = Instant::now();
        let (app_pair, rec_pair) = setup_pair(&trust, &book.store, &app_keys, &rec_keys, now);

        let challenge = SignedChallenge::issue(
            &rec_pair,
            ChallengeTarget {
                project: "docket".into(),
                target: URL.into(),
                version: "rev-1".into(),
                id: "act-crash-1".into(),
                head: HEAD.into(),
            },
            now,
            &rec_keys,
        )
        .unwrap();
        journal
            .record_issued_challenge(challenge.clone(), mono)
            .unwrap();
        let signed = SignedApproveRequest::sign_click(&app_pair, challenge, &app_keys).unwrap();
        let _digest = journal.reserve(&signed, mono).unwrap();

        // Simulate crash before receipt commit: recover retires as Refused.
        journal.recover(|_| Ok(None)).unwrap();
        let entry = journal.lookup("act-crash-1").unwrap().unwrap();
        assert!(matches!(entry.state, JournalEntryState::Refused { .. }));

        // Simulate crash AFTER receipt commit: recover finalizes as Committed.
        let ch2 = SignedChallenge::issue(
            &rec_pair,
            ChallengeTarget {
                project: "docket".into(),
                target: URL.into(),
                version: "rev-2".into(),
                id: "act-crash-2".into(),
                head: HEAD.into(),
            },
            now,
            &rec_keys,
        )
        .unwrap();
        journal.record_issued_challenge(ch2.clone(), mono).unwrap();
        let signed2 = SignedApproveRequest::sign_click(&app_pair, ch2, &app_keys).unwrap();
        let _d2 = journal.reserve(&signed2, mono).unwrap();
        journal
            .recover(|entry| {
                assert_eq!(entry.id, "act-crash-2");
                Ok(Some(now.to_string()))
            })
            .unwrap();
        let entry2 = journal.lookup("act-crash-2").unwrap().unwrap();
        assert!(matches!(entry2.state, JournalEntryState::Committed { .. }));
    }

    #[test]
    fn every_signed_field_mutation_fails_closed_without_writing() {
        type Mutator = (&'static str, fn(&mut Request));
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        init_repo(&repo);
        let book = Book::open(&dir.path().join("remote")).unwrap();
        let trust_root = dir.path().join("trust");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root);
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let mono = Instant::now();
        let (app_pair, rec_pair) = setup_pair(&trust, &book.store, &app_keys, &rec_keys, now);
        let gate = DeploymentGate::verified_for_provider("test-provider");
        let ctx = SignedApproveContext {
            gate: &gate,
            trust: &trust,
            journal: &journal,
            provider: &rec_keys,
            tracked_checkout: Some(&repo),
            now,
            now_mono: mono,
        };

        let base_req = make_signed_request(
            &app_pair, &rec_pair, &app_keys, &rec_keys, &journal, now, mono,
        );

        let mutations: &[Mutator] = &[
            ("v", |r| r.v = 2),
            ("store", |r| r.store = "other-store".into()),
            ("project", |r| r.project = "skills".into()),
            ("target", |r| {
                r.target = "https://github.com/demo/docket/pull/78".into();
            }),
            ("version", |r| r.version = "tampered".into()),
            ("id", |r| r.id = "different-id".into()),
            ("op", |r| r.op = "send_back".into()),
            ("head", |r| {
                if let Args::ApprovePull(a) = &mut r.args {
                    a.head = "b".repeat(40);
                }
            }),
            ("challenge.nonce", |r| {
                if let Args::ApprovePull(a) = &mut r.args {
                    a.challenge.challenge.nonce = "A".repeat(43);
                }
            }),
            ("challenge.epoch", |r| {
                if let Args::ApprovePull(a) = &mut r.args {
                    a.challenge.challenge.epoch = 99;
                }
            }),
            ("challenge.recording_signature", |r| {
                if let Args::ApprovePull(a) = &mut r.args {
                    a.challenge.recording_signature = "A".repeat(86);
                }
            }),
            ("signature", |r| {
                if let Args::ApprovePull(a) = &mut r.args {
                    a.signature = "A".repeat(86);
                }
            }),
        ];

        for &(label, mutate) in mutations {
            let mut req = base_req.clone();
            mutate(&mut req);
            let res = book
                .act_signed_approve(&req, &ctx, |_, _, _, _| Ok(()))
                .unwrap();
            assert!(
                matches!(res.outcome, Outcome::Refused { .. }),
                "mutation of {label} must fail closed"
            );
        }

        // Zero approval files written on any refusal.
        let store = Store::local(URL, &repo, false)
            .unwrap()
            .with_trust_root(trust.root().to_path_buf());
        assert_eq!(store.check(HEAD), Verdict::Missing);

        // And the untouched genuine request STILL succeeds at the exact 60s boundary!
        let boundary_ctx = SignedApproveContext {
            now_mono: mono.checked_add(Duration::from_secs(60)).unwrap(),
            ..ctx
        };
        let ok = book
            .act_signed_approve(&base_req, &boundary_ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(ok.outcome, Outcome::Confirmed { .. }));
        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
    }

    #[test]
    fn pairings_are_strictly_one_directional_and_both_directions_are_independent() {
        let dir = tempfile::tempdir().unwrap();
        let trust = TrustStore::new(dir.path().join("trust"));
        let mac_keys = MemoryKeyProvider::new();
        let desk_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();

        // Direction 1: my_mac -> desktop (epoch 1)
        let (mac_app_1, desk_rec_1) = setup_pair(&trust, "store-desk", &mac_keys, &desk_keys, now);
        assert_eq!(mac_app_1.approving_name, "my_mac");
        assert_eq!(mac_app_1.recording_name, "desktop");

        // Direction 2: desktop -> my_mac (epoch 2), completely independent keys & scope
        let desk_c = new_contribution(
            Direction::Approving,
            "desktop",
            "ep-desktop",
            "k-desk-app",
            "store-mac",
            vec!["notes".into()],
            &desk_keys,
        )
        .unwrap();
        let mac_c = new_contribution(
            Direction::Recording,
            "my_mac",
            "ep-my-mac",
            "k-mac-rec",
            "store-mac",
            vec!["notes".into()],
            &mac_keys,
        )
        .unwrap();
        let t2 = PairTranscript::build(
            2,
            desk_c.clone(),
            &desk_c.commitment().unwrap(),
            mac_c.clone(),
            &mac_c.commitment().unwrap(),
            now,
        )
        .unwrap();
        let dc = t2.sign_confirmation(&desk_keys, "k-desk-app").unwrap();
        let mc = t2.sign_confirmation(&mac_keys, "k-mac-rec").unwrap();
        let desk_app_2 = build_record(
            &t2,
            Direction::Approving,
            "k-desk-app",
            dc.clone(),
            mc.clone(),
        )
        .unwrap();
        let mac_rec_2 = build_record(&t2, Direction::Recording, "k-mac-rec", dc, mc).unwrap();
        trust.pin(mac_rec_2.clone()).unwrap();

        // Trying to verify a challenge signed under direction 2 against direction 1 fails closed.
        let ch_dir2 = SignedChallenge::issue(
            &mac_rec_2,
            ChallengeTarget {
                project: "notes".into(),
                target: URL.into(),
                version: "v1".into(),
                id: "act-dir-2".into(),
                head: HEAD.into(),
            },
            now,
            &mac_keys,
        )
        .unwrap();
        assert!(ch_dir2.verify_against_pair(&desk_rec_1).is_err());
        assert!(SignedApproveRequest::sign_click(&mac_app_1, ch_dir2.clone(), &mac_keys).is_err());
        assert!(SignedApproveRequest::sign_click(&desk_app_2, ch_dir2, &desk_keys).is_ok());

        // Revoking direction 1 leaves direction 2 active.
        let _rev = trust
            .revoke_recording(
                &desk_rec_1.transcript_id,
                desk_rec_1.epoch,
                Direction::Recording,
                now,
            )
            .unwrap();
        assert!(
            trust
                .find_active_recording(&desk_rec_1.transcript_id, desk_rec_1.epoch)
                .unwrap()
                .is_none()
        );
        assert!(
            trust
                .find_active_recording(&mac_rec_2.transcript_id, mac_rec_2.epoch)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn live_check_refusal_and_local_approval_race_write_no_extra_receipt() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        init_repo(&repo);
        let book = Book::open(&dir.path().join("remote")).unwrap();
        let trust_root = dir.path().join("trust");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root);
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let mono = Instant::now();
        let (app_pair, rec_pair) = setup_pair(&trust, &book.store, &app_keys, &rec_keys, now);
        let gate = DeploymentGate::verified_for_provider("test-provider");
        let ctx = SignedApproveContext {
            gate: &gate,
            trust: &trust,
            journal: &journal,
            provider: &rec_keys,
            tracked_checkout: Some(&repo),
            now,
            now_mono: mono,
        };

        // 1. Live eligibility failure (e.g. draft/conflicts/stale head) writes zero approval files
        //    and burns the attempt in the journal.
        let req1 = make_signed_request(
            &app_pair, &rec_pair, &app_keys, &rec_keys, &journal, now, mono,
        );
        let r1 = book
            .act_signed_approve(&req1, &ctx, |_, _, _, _| Err("PR is now draft".into()))
            .unwrap();
        assert!(matches!(r1.outcome, Outcome::Refused { .. }));
        let store = Store::local(URL, &repo, false)
            .unwrap()
            .with_trust_root(trust.root().to_path_buf());
        assert_eq!(store.check(HEAD), Verdict::Missing);
        assert!(matches!(
            journal.lookup(&req1.id).unwrap().unwrap().state,
            JournalEntryState::Refused { .. }
        ));

        // 2. Local v1 approval wins first; subsequent signed v2 approval for same head is refused
        //    without overwriting the local v1 receipt.
        store.publish(HEAD).unwrap();
        let req2 = make_signed_request(
            &app_pair, &rec_pair, &app_keys, &rec_keys, &journal, now, mono,
        );
        let r2 = book
            .act_signed_approve(&req2, &ctx, |_, _, _, _| Ok(()))
            .unwrap();
        assert!(matches!(r2.outcome, Outcome::Refused { .. }));
        assert!(matches!(
            store.provenance(HEAD),
            Ok(Provenance::Local { .. })
        ));
    }

    #[test]
    fn signed_status_reply_verifies_every_attempt_field_and_rejects_mismatch() {
        use docket_core::pull::signed::{
            ApproveOutcome, SignedStatusReply, StatusReplyInput, crypto::random_nonce_256,
        };
        let dir = tempfile::tempdir().unwrap();
        let trust = TrustStore::new(dir.path().join("trust"));
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let (app_pair, rec_pair) = setup_pair(&trust, "store-1", &app_keys, &rec_keys, now);
        let nonce = random_nonce_256().unwrap();
        let target = ChallengeTarget {
            project: "docket".into(),
            target: URL.into(),
            version: "rev-digest".into(),
            id: "act-status-1".into(),
            head: HEAD.into(),
        };
        let reply = SignedStatusReply::sign(
            &rec_pair,
            StatusReplyInput {
                project: target.project.clone(),
                target: target.target.clone(),
                head: target.head.clone(),
                version: target.version.clone(),
                id: target.id.clone(),
                request_digest: Some("d".repeat(64)),
                outcome: ApproveOutcome::Committed {
                    at: now.to_string(),
                },
                query_nonce: nonce.clone(),
            },
            &rec_keys,
        )
        .unwrap();
        reply
            .verify_for_attempt(&app_pair, &nonce, &target)
            .unwrap();

        let wrong_nonce = random_nonce_256().unwrap();
        assert!(
            reply
                .verify_for_attempt(&app_pair, &wrong_nonce, &target)
                .is_err()
        );
        let mut wrong_head = target;
        wrong_head.head = "b".repeat(40);
        assert!(
            reply
                .verify_for_attempt(&app_pair, &nonce, &wrong_head)
                .is_err()
        );
    }

    #[test]
    fn concurrent_signed_deliveries_commit_at_most_once() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        init_repo(&repo);
        let trust_root = dir.path().join("trust");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root);
        let book = Book::open(&dir.path().join("remote")).unwrap();
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now = jiff::Timestamp::now();
        let mono = Instant::now();
        let (app_pair, rec_pair) = setup_pair(&trust, &book.store, &app_keys, &rec_keys, now);
        let gate = DeploymentGate::verified_for_provider("test-provider");
        let req = make_signed_request(
            &app_pair, &rec_pair, &app_keys, &rec_keys, &journal, now, mono,
        );

        let outcomes: Vec<Outcome> = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for _ in 0..4 {
                let req_c = req.clone();
                let ctx = SignedApproveContext {
                    gate: &gate,
                    trust: &trust,
                    journal: &journal,
                    provider: &rec_keys,
                    tracked_checkout: Some(&repo),
                    now,
                    now_mono: mono,
                };
                let book_ref = &book;
                handles.push(scope.spawn(move || {
                    book_ref
                        .act_signed_approve(&req_c, &ctx, |_, _, _, _| Ok(()))
                        .unwrap()
                        .outcome
                }));
            }
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let confirmed = outcomes
            .iter()
            .filter(|o| matches!(o, Outcome::Confirmed { .. }))
            .count();
        let refused = outcomes
            .iter()
            .filter(|o| matches!(o, Outcome::Refused { .. }))
            .count();
        assert_eq!(
            confirmed, 1,
            "exactly one delivery may confirm: {outcomes:?}"
        );
        assert_eq!(refused, 3, "replays must be refused, never Duplicate");
    }
}
