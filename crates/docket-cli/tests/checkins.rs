#[cfg(test)]
mod tests {
    use docket_core::checkins::{
        CheckinReport, EffectiveStatus, ErrorCode, Outcome, Snapshot, Stage,
    };
    use serde::Deserialize;
    use std::{
        fs,
        io::Write,
        os::unix::fs::PermissionsExt,
        path::Path,
        process::{Command, Output, Stdio},
    };

    const OLD: &str = "8f3c2a1000000000000000000000000000000001";
    const NEW: &str = "c7e4a92000000000000000000000000000000002";
    const ENROLL: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[derive(Deserialize)]
    struct Ack {
        version: u8,
        outcome: Outcome,
        alias: String,
        generation: u64,
        stage: Stage,
    }

    fn run(home: &Path, args: &[&str], stdin_bytes: Option<&[u8]>) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_docket"));
        cmd.current_dir(home)
            .env_clear()
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if stdin_bytes.is_some() {
            cmd.stdin(Stdio::piped());
        } else {
            cmd.stdin(Stdio::null());
        }
        let mut child = cmd.spawn().expect("spawn docket");
        if let Some(bytes) = stdin_bytes {
            child
                .stdin
                .as_mut()
                .expect("stdin")
                .write_all(bytes)
                .expect("write stdin");
        }
        child.wait_with_output().expect("wait")
    }

    fn payload(
        alias: &str,
        attempt: &str,
        generation: u64,
        stage: Stage,
        error_code: Option<ErrorCode>,
        observed_at: &str,
    ) -> Vec<u8> {
        serde_json::to_vec(&CheckinReport {
            version: 1,
            alias: alias.into(),
            enrollment_id: ENROLL.into(),
            attempt_id: attempt.into(),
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
        })
        .expect("serialize")
    }

    #[test]
    fn records_deduplicates_guards_delayed_failures_and_lists_checkins() {
        let dir = tempfile::tempdir().expect("home");
        let home = dir.path();

        let empty_out = run(home, &["updater", "check-ins", "--json"], None);
        assert!(empty_out.status.success(), "{empty_out:?}");
        let empty: Snapshot = serde_json::from_slice(&empty_out.stdout).expect("empty snapshot");
        assert_eq!(empty.version, 1);
        assert_eq!(empty.machines.len(), 0);

        // Write desktop install receipt so list includes desktop generation.
        fs::create_dir_all(home.join("data/docket")).expect("data dir");
        fs::File::create(home.join("data/docket/install-receipt.json"))
            .expect("receipt")
            .write_all(
                format!(r#"{{"version":1,"generation":15,"source_sha":"{NEW}"}}"#).as_bytes(),
            )
            .expect("write receipt");

        let current_bytes = payload(
            "birch-mac",
            "att-b",
            15,
            Stage::Current,
            None,
            "2099-01-01T00:00:00Z",
        );
        let first = run(
            home,
            &["updater", "check-in", "--json"],
            Some(&current_bytes),
        );
        assert!(first.status.success(), "{first:?}");
        let ack: Ack = serde_json::from_slice(&first.stdout).expect("ack");
        assert_eq!(ack.version, 1);
        assert_eq!(ack.outcome, Outcome::Accepted);
        assert_eq!(ack.alias, "birch-mac");
        assert_eq!(ack.generation, 15);
        assert_eq!(ack.stage, Stage::Current);

        let registry_path = home.join("data/docket/checkins.json");
        assert_eq!(
            fs::metadata(&registry_path)
                .expect("meta")
                .permissions()
                .mode()
                & 0o777,
            0o600
        );

        // Duplicate attempt is deduplicated.
        let dup = run(
            home,
            &["updater", "check-in", "--json"],
            Some(&current_bytes),
        );
        assert!(dup.status.success(), "{dup:?}");
        let dup_ack: Ack = serde_json::from_slice(&dup.stdout).expect("dup ack");
        assert_eq!(dup_ack.outcome, Outcome::Duplicate);

        // Delayed failure for gen 14 never replaces gen 15 Current.
        let late = payload(
            "birch-mac",
            "att-a",
            14,
            Stage::Failed,
            Some(ErrorCode::Build),
            "2026-12-17T20:00:00Z",
        );
        let late_out = run(home, &["updater", "check-in", "--json"], Some(&late));
        assert!(late_out.status.success(), "{late_out:?}");
        let late_ack: Ack = serde_json::from_slice(&late_out.stdout).expect("late ack");
        assert_eq!(late_ack.outcome, Outcome::DelayedFailureIgnored);
        assert_eq!(late_ack.stage, Stage::Current);
        assert_eq!(late_ack.generation, 15);

        // Add an old machine check-in that evaluates to Stale.
        let stale = payload(
            "cedar-mac",
            "att-stale",
            15,
            Stage::Current,
            None,
            "2020-01-01T00:00:00Z",
        );
        assert!(
            run(home, &["updater", "check-in", "--json"], Some(&stale))
                .status
                .success()
        );

        let listed = run(home, &["updater", "check-ins", "--json"], None);
        assert!(listed.status.success(), "{listed:?}");
        let snap: Snapshot = serde_json::from_slice(&listed.stdout).expect("snapshot");
        assert_eq!(snap.desktop.expect("desktop").generation, 15);
        assert_eq!(snap.machines.len(), 2);
        assert_eq!(snap.machines[0].alias, "birch-mac");
        assert_eq!(snap.machines[0].status, EffectiveStatus::Current);
        assert!(snap.machines[0].late_failure_note.is_some());
        assert_eq!(snap.machines[1].alias, "cedar-mac");
        assert_eq!(snap.machines[1].status, EffectiveStatus::Stale);
    }

    #[test]
    fn rejects_malformed_unknown_or_oversized_checkins() {
        let dir = tempfile::tempdir().expect("home");
        let home = dir.path();

        for bad in [
            b"{".to_vec(),
            br#"{"version":1,"alias":"a","extra":"nope"}"#.to_vec(),
            vec![b' '; 17_000],
        ] {
            let out = run(home, &["updater", "check-in", "--json"], Some(&bad));
            assert!(!out.status.success(), "{out:?}");
        }
        assert!(!home.join("data/docket/checkins.json").exists());
    }

    #[test]
    fn exports_checkin_fsm_table() {
        let dir = tempfile::tempdir().expect("home");
        let out = run(dir.path(), &["updater", "check-in-table", "--json"], None);
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).expect("utf8");
        assert!(text.contains(r#""Current.DelayedFailure":["Current",["RecordLateFailureNote"]]"#));
        assert!(text.contains(r#""Current.CheckinTimeout":["Stale",["MarkStale"]]"#));
    }

    #[test]
    fn concurrent_checkins_preserve_every_machine_without_corruption() {
        let dir = tempfile::tempdir().expect("home");
        let home = dir.path().to_path_buf();
        let handles: Vec<_> = (1_u8..=6)
            .map(|i| {
                let home = home.clone();
                std::thread::spawn(move || {
                    let body = payload(
                        &format!("mac-{i:02}"),
                        &format!("att-{i}"),
                        15,
                        Stage::Current,
                        None,
                        "2099-01-01T00:00:00Z",
                    );
                    let out = run(&home, &["updater", "check-in", "--json"], Some(&body));
                    assert!(out.status.success(), "{out:?}");
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("worker");
        }
        let listed = run(&home, &["updater", "check-ins", "--json"], None);
        assert!(listed.status.success(), "{listed:?}");
        let snap: Snapshot = serde_json::from_slice(&listed.stdout).expect("snapshot");
        let aliases: Vec<_> = snap.machines.iter().map(|m| m.alias.as_str()).collect();
        assert_eq!(
            aliases,
            ["mac-01", "mac-02", "mac-03", "mac-04", "mac-05", "mac-06"]
        );
    }

    #[test]
    fn forget_removes_stale_machine_and_refuses_fresh_or_unknown() {
        let dir = tempfile::tempdir().expect("home");
        let home = dir.path();
        let stale = payload(
            "old-mac",
            "att-1",
            15,
            Stage::Current,
            None,
            "2020-01-01T00:00:00Z",
        );
        let fresh = payload(
            "live-mac",
            "att-2",
            15,
            Stage::Current,
            None,
            "2099-01-01T00:00:00Z",
        );
        for body in [&stale, &fresh] {
            assert!(
                run(home, &["updater", "check-in", "--json"], Some(body))
                    .status
                    .success()
            );
        }
        let forget = |name: &str| run(home, &["updater", "check-in-forget", name, "--json"], None);
        let out = forget("old-mac");
        assert!(out.status.success(), "{out:?}");
        assert!(
            String::from_utf8(out.stdout.clone())
                .expect("utf8")
                .contains("returns at its next check-in")
        );
        for (name, want) in [
            ("live-mac", "stale limit"),
            ("old-mac", "no enrolled machine"),
            ("OLD-MAC", "no enrolled machine"),
        ] {
            let out = forget(name);
            assert!(!out.status.success(), "{out:?}");
            assert!(
                String::from_utf8(out.stderr.clone())
                    .expect("utf8")
                    .contains(want),
                "{out:?}"
            );
        }
        let listed = run(home, &["updater", "check-ins", "--json"], None);
        let snap: Snapshot = serde_json::from_slice(&listed.stdout).expect("snapshot");
        assert_eq!(snap.machines.len(), 1);
        assert_eq!(snap.machines[0].alias, "live-mac");
    }
}
