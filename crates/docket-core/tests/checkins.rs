#[cfg(test)]
mod tests {
    use docket_core::checkins::{
        CheckinReport, Effect, EffectiveStatus, ErrorCode, Event, InstallReceipt, Outcome,
        REGISTRY_FILE, Registry, Stage, State, TABLE, format_age, step,
    };
    use jiff::Timestamp;
    use std::{fs, io::Write, os::unix::fs::PermissionsExt};

    const OLD: &str = "8f3c2a1000000000000000000000000000000001";
    const NEW: &str = "c7e4a92000000000000000000000000000000002";
    const ENROLL_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const ENROLL_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn report(
        alias: &str,
        attempt_id: &str,
        generation: u64,
        stage: Stage,
        error_code: Option<ErrorCode>,
        observed_at: &str,
    ) -> CheckinReport {
        CheckinReport {
            version: 1,
            alias: alias.into(),
            enrollment_id: ENROLL_A.into(),
            attempt_id: attempt_id.into(),
            generation,
            target_sha: NEW.into(),
            running_sha: Some(if stage == Stage::Current {
                NEW.into()
            } else {
                OLD.into()
            }),
            observed_at: observed_at.into(),
            window_open: true,
            stage,
            error_code,
        }
    }

    #[test]
    fn fsm_covers_every_pair_and_delayed_failure_never_replaces_current() {
        let mut pairs = 0_usize;
        for row in TABLE {
            for &from in row.from {
                pairs += 1;
                let res = step(from, row.event);
                assert_eq!(res, row.result);
                if from == State::Current && row.event == Event::DelayedFailure {
                    let next = res.expect("delayed failure allowed from Current");
                    assert_eq!(next.to, State::Current);
                    assert_eq!(next.effects, [Effect::RecordLateFailureNote]);
                }
                if from != State::NoneEnrolled && row.event == Event::CheckinTimeout {
                    let next = res.expect("timeout allowed for enrolled machine");
                    assert_eq!(next.to, State::Stale);
                    assert_eq!(next.effects, [Effect::MarkStale]);
                }
            }
        }
        assert_eq!(pairs, 40);
    }

    #[test]
    fn delayed_failure_after_newer_success_keeps_current_and_records_note() {
        let mut reg = Registry::default();
        let (outcome, saved) = reg
            .apply(&report(
                "birch-mac",
                "attempt-b",
                15,
                Stage::Current,
                None,
                "2026-12-17T20:00:00Z",
            ))
            .expect("accept gen 15 current");
        assert_eq!(outcome, Outcome::Accepted);
        assert_eq!(saved.stage, Stage::Current);
        assert_eq!(saved.accepted_success_generation, Some(15));

        let (late_outcome, kept) = reg
            .apply(&report(
                "birch-mac",
                "attempt-a",
                14,
                Stage::Failed,
                Some(ErrorCode::Build),
                "2026-12-17T20:01:00Z",
            ))
            .expect("handle delayed gen 14 failure");
        assert_eq!(late_outcome, Outcome::DelayedFailureIgnored);
        assert_eq!(kept.stage, Stage::Current);
        assert_eq!(kept.generation, 15);
        assert_eq!(kept.running_sha.as_deref(), Some(NEW));
        let now: Timestamp = "2026-12-17T20:02:00Z".parse().expect("ts");
        assert_eq!(kept.effective_status(now), EffectiveStatus::Current);
        assert_eq!(
            kept.late_failure_note(now).as_deref(),
            Some("Ignored late gen 14 build failure (1m ago); gen 15 is current.")
        );

        // Heartbeat on same gen refreshes observed_at and keeps the late failure note;
        // moving to gen 16 clears the old late failure note.
        let mut hb = report(
            "birch-mac",
            "attempt-c",
            15,
            Stage::Current,
            None,
            "2026-12-17T20:05:00Z",
        );
        hb.window_open = false;
        let (hb_out, hb_saved) = reg.apply(&hb).expect("heartbeat");
        assert_eq!(hb_out, Outcome::Accepted);
        assert!(!hb_saved.window_open);
        assert!(hb_saved.ignored_late_failure.is_some());

        let (next_out, next_saved) = reg
            .apply(&report(
                "birch-mac",
                "attempt-d",
                16,
                Stage::Current,
                None,
                "2026-12-17T20:10:00Z",
            ))
            .expect("gen 16");
        assert_eq!(next_out, Outcome::Accepted);
        assert_eq!(next_saved.generation, 16);
        assert_eq!(next_saved.ignored_late_failure, None);
    }

    #[test]
    fn stale_generation_update_never_regresses_accepted_success() {
        let mut reg = Registry::default();
        reg.apply(&report(
            "birch-mac",
            "att-1",
            15,
            Stage::Current,
            None,
            "2026-12-17T20:00:00Z",
        ))
        .expect("current");
        let (out, kept) = reg
            .apply(&report(
                "birch-mac",
                "att-2",
                15,
                Stage::Building,
                None,
                "2026-12-17T20:01:00Z",
            ))
            .expect("stale building");
        assert_eq!(out, Outcome::StaleGenerationIgnored);
        assert_eq!(kept.stage, Stage::Current);
    }

    #[test]
    fn deduplicates_by_enrollment_and_attempt_and_bounds_history() {
        let mut reg = Registry::default();
        let first = report(
            "cedar-mac",
            "att-1",
            15,
            Stage::Failed,
            Some(ErrorCode::Build),
            "2026-12-17T20:00:00Z",
        );
        assert_eq!(reg.apply(&first).expect("first").0, Outcome::Accepted);
        assert_eq!(reg.apply(&first).expect("dup").0, Outcome::Duplicate);

        // Different enrollment_id with same attempt_id is distinct.
        let mut other = report(
            "cedar-mac",
            "att-1",
            15,
            Stage::Current,
            None,
            "2026-12-17T20:01:00Z",
        );
        other.enrollment_id = ENROLL_B.into();
        assert_eq!(reg.apply(&other).expect("re-enrolled").0, Outcome::Accepted);

        for i in 0_u32..70 {
            let r = report(
                "cedar-mac",
                &format!("hb-{i}"),
                15,
                Stage::Current,
                None,
                "2026-12-17T20:02:00Z",
            );
            reg.apply(&r).expect("hb");
        }
        assert_eq!(reg.machines["cedar-mac"].seen_attempts.len(), 64);
    }

    #[test]
    fn missed_checkin_marks_stale_and_formats_copy() {
        let mut reg = Registry::default();
        let (_, saved) = reg
            .apply(&report(
                "birch-mac",
                "att-1",
                15,
                Stage::Current,
                None,
                "2026-12-17T20:00:00Z",
            ))
            .expect("accept");
        let fresh: Timestamp = "2026-12-17T20:15:00Z".parse().expect("ts");
        let stale: Timestamp = "2026-12-17T20:47:00Z".parse().expect("ts");
        assert_eq!(saved.effective_status(fresh), EffectiveStatus::Current);
        assert_eq!(saved.detail_message(fresh), None);
        assert_eq!(saved.effective_status(stale), EffectiveStatus::Stale);
        assert_eq!(format_age(&saved.observed_at, stale), "47m ago");
        assert_eq!(
            saved.detail_message(stale).as_deref(),
            Some("Missed check-in (expected every 5m). Marked stale, not current.")
        );
    }

    #[test]
    fn failure_building_and_ready_copy_match_design_pack() {
        let mut reg = Registry::default();
        let now: Timestamp = "2026-12-17T20:02:00Z".parse().expect("ts");

        let (_, failed) = reg
            .apply(&report(
                "birch-mac",
                "att-fail",
                15,
                Stage::Failed,
                Some(ErrorCode::Build),
                "2026-12-17T20:01:00Z",
            ))
            .expect("fail");
        assert_eq!(failed.effective_status(now), EffectiveStatus::Failed);
        assert_eq!(
            failed.detail_message(now).as_deref(),
            Some("Update failed: build. Still on 8f3c2a1. Retrying.")
        );

        let (_, building) = reg
            .apply(&report(
                "cedar-mac",
                "att-build",
                15,
                Stage::Building,
                None,
                "2026-12-17T20:01:00Z",
            ))
            .expect("building");
        assert_eq!(building.effective_status(now), EffectiveStatus::Building);
        assert_eq!(
            building.detail_message(now).as_deref(),
            Some("Building c7e4a92 in background.")
        );

        let (_, ready) = reg
            .apply(&report(
                "birch-mac",
                "att-ready",
                15,
                Stage::Ready,
                None,
                "2026-12-17T19:59:00Z",
            ))
            .expect("ready");
        assert_eq!(ready.effective_status(now), EffectiveStatus::Ready);
        assert_eq!(
            ready.detail_message(now).as_deref(),
            Some("Update verified. Waiting for relaunch click on birch-mac.")
        );
    }

    #[test]
    fn unknown_running_revision_is_accepted_and_never_reads_as_still_on_target() {
        let mut reg = Registry::default();
        let now: Timestamp = "2026-12-17T20:02:00Z".parse().expect("ts");
        let mut unknown = report(
            "birch-mac",
            "att-unknown",
            15,
            Stage::Failed,
            Some(ErrorCode::Build),
            "2026-12-17T20:01:00Z",
        );
        unknown.running_sha = None;
        let (_, entry) = reg.apply(&unknown).expect("null running revision is valid");
        assert_eq!(entry.running_sha, None);
        assert_eq!(
            entry.detail_message(now).as_deref(),
            Some("Update failed: build. Running revision unknown. Retrying.")
        );
        let wire = serde_json::to_string(&unknown).expect("json");
        let older_sender = wire.replace("\"running_sha\":null,", "");
        let older: CheckinReport = serde_json::from_str(&older_sender).expect("field is optional");
        assert_eq!(older.running_sha, None);
        let explicit = wire.replace("\"target_sha\"", "\"running_sha\":null,\"target_sha\"");
        let explicit: CheckinReport = serde_json::from_str(&explicit).expect("null reads");
        assert_eq!(explicit.running_sha, None);
    }

    #[test]
    fn rejects_malformed_payloads() {
        let mut reg = Registry::default();
        let base = report(
            "cedar-mac",
            "att-1",
            15,
            Stage::Current,
            None,
            "2026-12-17T20:00:00Z",
        );

        let mut bad_version = base.clone();
        bad_version.version = 2;
        assert!(reg.apply(&bad_version).is_err());

        let mut bad_sha = base.clone();
        bad_sha.target_sha = "not-a-sha".into();
        assert!(reg.apply(&bad_sha).is_err());

        let mut zero_sha = base.clone();
        zero_sha.running_sha = Some("0".repeat(40));
        assert!(reg.apply(&zero_sha).is_err());

        let mut bad_gen = base.clone();
        bad_gen.generation = 0;
        assert!(reg.apply(&bad_gen).is_err());

        let mut bad_alias = base.clone();
        bad_alias.alias = "../escape".into();
        assert!(reg.apply(&bad_alias).is_err());

        let mut bad_ts = base.clone();
        bad_ts.observed_at = "yesterday".into();
        assert!(reg.apply(&bad_ts).is_err());

        let mut missing_code = base.clone();
        missing_code.stage = Stage::Failed;
        missing_code.error_code = None;
        assert!(reg.apply(&missing_code).is_err());

        let mut extra_code = base;
        extra_code.error_code = Some(ErrorCode::Build);
        assert!(reg.apply(&extra_code).is_err());
    }

    #[test]
    fn persists_private_registry_atomically_and_rejects_symlinks_and_corruption() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join(REGISTRY_FILE);
        assert_eq!(Registry::read(&path).expect("absent"), Registry::default());

        let (outcome, saved) = Registry::record_in(
            dir.path(),
            &report(
                "cedar-mac",
                "att-1",
                15,
                Stage::Current,
                None,
                "2026-12-17T20:00:00Z",
            ),
        )
        .expect("record");
        assert_eq!(outcome, Outcome::Accepted);
        assert_eq!(
            fs::metadata(&path).expect("meta").permissions().mode() & 0o777,
            0o600
        );
        let loaded = Registry::read(&path).expect("read");
        assert_eq!(loaded.machines.get("cedar-mac"), Some(&saved));

        // Corrupt file fails instead of silently claiming 0 enrolled.
        fs::File::create(&path)
            .expect("corrupt")
            .write_all(b"{bad")
            .expect("write");
        assert!(Registry::read(&path).is_err());

        // Symlink is rejected.
        fs::remove_file(&path).expect("rm");
        let target = dir.path().join("other.json");
        fs::File::create(&target).expect("target");
        std::os::unix::fs::symlink(&target, &path).expect("symlink");
        assert!(Registry::read(&path).is_err());
    }

    fn now() -> Timestamp {
        "2026-12-24T12:00:00Z".parse().expect("now")
    }

    fn seed(dir: &std::path::Path, entries: &[(&str, &str)]) {
        for (i, (alias, at)) in entries.iter().enumerate() {
            Registry::record_in(
                dir,
                &report(alias, &format!("att-{i}"), 15, Stage::Current, None, at),
            )
            .expect("seed");
        }
    }

    #[test]
    fn forget_removes_stale_entry_and_leaves_others_byte_identical() {
        let dir = tempfile::tempdir().expect("dir");
        seed(
            dir.path(),
            &[
                ("old-mac", "2026-12-24T10:00:00Z"),
                ("live-mac", "2026-12-24T11:59:00Z"),
            ],
        );
        let before = Registry::read(&dir.path().join(REGISTRY_FILE)).expect("read");
        let removed = Registry::forget_in(dir.path(), "old-mac", now()).expect("forget");
        assert_eq!(removed.alias, "old-mac");
        let after = Registry::read(&dir.path().join(REGISTRY_FILE)).expect("read");
        assert_eq!(after.machines.len(), 1);
        assert_eq!(
            serde_json::to_vec(&after.machines["live-mac"]).expect("json"),
            serde_json::to_vec(&before.machines["live-mac"]).expect("json")
        );
    }

    #[test]
    fn forget_refuses_a_machine_within_the_stale_limit() {
        let dir = tempfile::tempdir().expect("dir");
        seed(dir.path(), &[("live-mac", "2026-12-24T11:50:00Z")]);
        let path = dir.path().join(REGISTRY_FILE);
        let bytes = fs::read(&path).expect("bytes");
        let err = Registry::forget_in(dir.path(), "live-mac", now()).expect_err("refused");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(err.to_string().contains("stale limit"), "{err}");
        assert_eq!(fs::read(&path).expect("bytes"), bytes);
    }

    #[test]
    fn forget_unknown_name_fails_and_case_differs() {
        let dir = tempfile::tempdir().expect("dir");
        seed(dir.path(), &[("Old-Mac", "2026-12-24T10:00:00Z")]);
        let err = Registry::forget_in(dir.path(), "old-mac", now()).expect_err("unknown");
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
        assert!(err.to_string().contains("old-mac"), "{err}");
        let err = Registry::forget_in(dir.path(), "bad name", now()).expect_err("invalid");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        Registry::forget_in(dir.path(), "Old-Mac", now()).expect("exact case");
    }

    #[test]
    fn forget_does_not_lose_concurrent_checkins() {
        let dir = tempfile::tempdir().expect("dir");
        seed(dir.path(), &[("old-mac", "2026-12-24T10:00:00Z")]);
        let path = dir.path().to_path_buf();
        let handles: Vec<_> = (0_u8..6)
            .map(|i| {
                let path = path.clone();
                std::thread::spawn(move || {
                    if i == 3 {
                        Registry::forget_in(&path, "old-mac", now()).expect("forget");
                    } else {
                        Registry::record_in(
                            &path,
                            &report(
                                &format!("mac-{i}"),
                                &format!("att-c{i}"),
                                15,
                                Stage::Current,
                                None,
                                "2026-12-24T11:59:00Z",
                            ),
                        )
                        .expect("record");
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().expect("worker");
        }
        let reg = Registry::read(&path.join(REGISTRY_FILE)).expect("read");
        let names: Vec<_> = reg.machines.keys().map(String::as_str).collect();
        assert_eq!(names, ["mac-0", "mac-1", "mac-2", "mac-4", "mac-5"]);
    }

    #[test]
    fn reads_valid_install_receipt_and_rejects_invalid() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("install-receipt.json");
        assert_eq!(InstallReceipt::read(&path).expect("absent"), None);
        fs::File::create(&path)
            .expect("create")
            .write_all(
                format!(r#"{{"version":1,"generation":15,"source_sha":"{NEW}"}}"#).as_bytes(),
            )
            .expect("write");
        let receipt = InstallReceipt::read(&path).expect("read").expect("some");
        assert_eq!(receipt.generation, 15);
        assert_eq!(receipt.short_sha(), "c7e4a92");
    }
}
