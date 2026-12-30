#![cfg(test)]
use docket_core::{
    Repository,
    herdr::{Build, Turn},
    stalled::{
        Accounted, Evidence, GATE_STALL_LIMIT_SECS, GateActivity, GateHolder, GateStallKind,
    },
};
use jiff::{SignedDuration, Timestamp};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
};

fn write(root: &Path, id: &str, text: &str) {
    fs::File::create_new(root.join(format!("tickets/{id}.md")))
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

#[test]
fn foreign_blocker_evidence_distinguishes_failed_reads_from_open_work() {
    let local = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    for root in [local.path(), other.path()] {
        fs::create_dir(root.join("tickets")).unwrap();
    }
    let base = include_str!("fixtures/canonical.ticket");
    write(
        local.path(),
        "test-1",
        &base.replace("blocked_by: []", "blocked_by: [other-1]"),
    );
    write(other.path(), "other-1", &base.replace("test-1", "other-1"));
    let read = |roots: &[_]| {
        let repo = Repository::load_with(local.path(), Some(roots)).unwrap();
        repo.get("test-1").unwrap().foreign_blockers["other-1"].clone()
    };
    let missing = read(&[]);
    assert!(missing.error.unwrap().contains("not configured"));
    assert_eq!(missing.status, None);
    let found = read(&[other.path().to_owned()]);
    assert!(found.error.is_none());
    assert_eq!(found.status, Some(docket_core::Status::Open));
    assert_eq!(found.repo.as_deref(), Some(other.path()));
}

#[test]
fn a_dependency_cycle_is_reported_before_accounting() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("tickets")).unwrap();
    for (id, other) in [("test-1", "test-2"), ("test-2", "test-1")] {
        let text = include_str!("fixtures/canonical.ticket")
            .replace("id: test-1", &format!("id: {id}"))
            .replace("blocked_by: []", &format!("blocked_by: [{other}]"));
        write(dir.path(), id, &text);
    }
    let error = Repository::load(dir.path()).unwrap_err();
    assert!(error.to_string().contains("blocked_by cycle"));
}

#[test]
fn live_gate_blocks_and_slow_gate_commands_report_their_holder_only_after_the_limit() {
    let started: Timestamp = "2026-12-18T10:00:00Z".parse().unwrap();
    let at_limit = started
        .checked_add(SignedDuration::from_secs(GATE_STALL_LIMIT_SECS))
        .unwrap();
    let live = BTreeSet::from(["test-1".into()]);
    for (kind, later, elapsed, caption) in [
        (
            GateStallKind::BlockedOnLock,
            SignedDuration::from_mins(1),
            "46m",
            "blocked on gate lock",
        ),
        (
            GateStallKind::RunningGate,
            SignedDuration::from_hours(10),
            "10h 45m",
            "gate command running",
        ),
    ] {
        let evidence = Evidence {
            terminals: Some(BTreeMap::from([(
                "test-1".into(),
                Build {
                    terminal: "t8".into(),
                    turn: Turn::Building,
                    usage_limit: None,
                    gate: Some(GateActivity {
                        kind,
                        started_at_secs: started.as_second(),
                        holder: GateHolder {
                            pid: 98765,
                            command: "docket_window-deadbeef --nocapture".into(),
                            worktree: Some("/home/u/dev/docket-a56".into()),
                        },
                    }),
                },
            )])),
            ..Evidence::default()
        };
        let fresh = evidence.build_observation("test-1", at_limit).unwrap();
        assert!(matches!(fresh, Accounted::Building { .. }));
        assert!(fresh.problem_with_live("test-1", Some(&live)).is_none());
        let past = at_limit.checked_add(later).unwrap();
        let stalled = evidence.build_observation("test-1", past).unwrap();
        assert!(matches!(&stalled, Accounted::GateStalled { stall, .. } if *stall == kind));
        let (root, why) = stalled.problem_with_live("test-1", Some(&live)).unwrap();
        assert_eq!(root, "test-1");
        for needle in [
            "t8",
            elapsed,
            caption,
            "98765",
            "docket_window-deadbeef",
            "/home/u/dev/docket-a56",
        ] {
            assert!(why.contains(needle), "missing {needle} in {why}");
        }
    }
}
