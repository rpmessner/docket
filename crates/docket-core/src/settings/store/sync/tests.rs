use super::super::super::{Edit, Reading, Saved};
use super::{Choice, Store, SyncStatus};
use crate::rules::{Risk, When};
use jiff::Timestamp;
use std::{fs, path::Path, process::Command, sync::Barrier, thread};

struct Pair {
    dir: tempfile::TempDir,
    remote: String,
    a: Store,
    b: Store,
}

impl Pair {
    fn new() -> Self {
        let dir = tempfile::tempdir_in("/var/tmp").unwrap();
        let remote = dir.path().join("private.git");
        let result = Command::new("git")
            .args(["init", "--bare", "--quiet"])
            .arg(&remote)
            .status()
            .unwrap();
        assert!(result.success());
        let mut a = Store::at(&dir.path().join("a"), "sample").unwrap();
        let mut b = Store::at(&dir.path().join("b"), "sample").unwrap();
        a.shared = true;
        b.shared = true;
        let remote = remote.to_str().unwrap().to_owned();
        a.configure_sync(&remote, "studio").unwrap();
        b.configure_sync(&remote, "laptop").unwrap();
        Self { dir, remote, a, b }
    }
}

fn now() -> Timestamp {
    "2026-12-25T12:00:00Z".parse().unwrap()
}

fn stage(store: &Store, edit: &str) {
    store.change(&[Edit::parse(edit).unwrap()], now()).unwrap();
    store.preview(now()).unwrap();
}

fn save(store: &Store, edit: &str) {
    stage(store, edit);
    assert!(matches!(
        store.save(None, now()).unwrap(),
        Saved::Written { .. }
    ));
}

fn save_here(store: &Store, edit: &str) {
    stage(store, edit);
    assert!(matches!(
        store.save_local(None, now()).unwrap(),
        Saved::Written { .. }
    ));
}

fn values(store: &Store) -> super::super::Values {
    let Reading::Readable { document, .. } = store.read(now()) else {
        panic!("settings not readable");
    };
    document.values().unwrap()
}

#[test]
fn another_machine_receives_a_saved_setting() {
    let pair = Pair::new();
    assert!(Path::new(&pair.remote).starts_with(pair.dir.path()));
    save(&pair.a, "approve=never");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    assert_eq!(values(&pair.b).approve, When::Never);
}

#[test]
fn concurrent_saves_to_different_settings_reach_both_machines() {
    let pair = Pair::new();
    save(&pair.a, "approve=never");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    save_here(&pair.b, "review=never");
    save(&pair.a, "approve=risky");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    assert_eq!(pair.a.sync(now()), SyncStatus::Synced);
    for store in [&pair.a, &pair.b] {
        assert_eq!(values(store).approve, When::Risky);
        assert_eq!(values(store).review, When::Never);
    }
}

#[test]
fn an_install_change_survives_another_machines_review_change() {
    let pair = Pair::new();
    save(&pair.a, "approve=risky");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    save_here(&pair.b, "review=never");
    save(&pair.a, "install=never");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    assert_eq!(pair.a.sync(now()), SyncStatus::Synced);
    for store in [&pair.a, &pair.b] {
        assert_eq!(values(store).install, When::Never);
        assert_eq!(values(store).review, When::Never);
    }
}

#[test]
fn a_replacement_install_command_survives_another_machines_review_change() {
    use crate::settings::format::{CustomStep, StepPoint};

    let pair = Pair::new();
    save(&pair.a, "approve=risky");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    save_here(&pair.b, "review=never");
    let install = CustomStep {
        name: "Install".into(),
        point: StepPoint::AfterMerge,
        command: "./scripts/install".into(),
        limit_seconds: 300,
    };
    pair.a
        .change(
            &[Edit::ReplaceInstall {
                from: None,
                step: install.clone(),
            }],
            now(),
        )
        .unwrap();
    pair.a.preview(now()).unwrap();
    assert!(matches!(
        pair.a.save(None, now()).unwrap(),
        Saved::Written { .. }
    ));
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    assert_eq!(pair.a.sync(now()), SyncStatus::Synced);
    for store in [&pair.a, &pair.b] {
        let Reading::Readable { document, .. } = store.read(now()) else {
            panic!("settings not readable");
        };
        assert_eq!(document.install_step.as_ref(), Some(&install));
        assert_eq!(document.values().unwrap().review, When::Never);
    }
}

#[test]
fn a_fetched_save_rebases_the_shown_preview_before_it_can_publish() {
    use crate::settings::{Effective, Keep};

    let pair = Pair::new();
    save(&pair.a, "approve=risky");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    stage(&pair.b, "approve=always");
    let shown = pair.b.preview(now()).unwrap();
    save(&pair.a, "approve=never");

    let fetched = pair.b.refresh_for_merge(now());
    let Some((_, Effective::Current(rules))) = pair.b.effective_reading(fetched) else {
        panic!("fetched settings should be readable");
    };
    assert_eq!(rules.approve, When::Always);
    let Saved::Changed(updated) = pair.b.save_shown(&shown, None, now()).unwrap() else {
        panic!("the stale preview must not save");
    };
    assert_eq!(updated.conflicts[0].setting, "approve");
    assert_eq!(values(&pair.b).approve, When::Never);

    let resolved = pair.b.resolve("approve", Keep::Mine, now()).unwrap();
    assert!(matches!(
        pair.b.save_shown(&resolved, None, now()).unwrap(),
        Saved::Written { .. }
    ));
    assert_eq!(pair.a.refresh_sync(now()), SyncStatus::Synced);
    assert_eq!(values(&pair.a).approve, When::Never);
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    assert_eq!(pair.a.refresh_sync(now()), SyncStatus::Synced);
    assert_eq!(values(&pair.a).approve, When::Always);
}

#[test]
fn a_concurrent_change_cannot_replace_the_stricter_value() {
    let pair = Pair::new();
    save(&pair.a, "approve=risky");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    save_here(&pair.b, "approve=never");
    save(&pair.a, "approve=always");
    let SyncStatus::Disagree { version, settings } = pair.b.sync(now()) else {
        panic!("expected a decision");
    };
    assert_eq!(values(&pair.b).approve, When::Always);
    let [question] = settings.as_slice() else {
        panic!("expected just Approve: {settings:?}");
    };
    assert_eq!(
        (question.key.as_str(), question.applies.as_str()),
        ("approve", "Always")
    );
    assert_eq!(
        (
            question.first_machine.as_str(),
            question.first_value.as_str()
        ),
        ("laptop", "Never")
    );
    assert_eq!(
        (
            question.second_machine.as_str(),
            question.second_value.as_str()
        ),
        ("studio", "Always")
    );
    assert!(matches!(
        pair.a.refresh_sync(now()),
        SyncStatus::Disagree { .. }
    ));
    stage(&pair.b, "try_it=never");
    assert_eq!(
        pair.b
            .resolve_sync(version, "approve", Choice::First, now())
            .unwrap(),
        SyncStatus::Synced
    );
    assert!(
        pair.b
            .resolve_sync(version, "approve", Choice::Second, now())
            .is_err()
    );
    assert_eq!(pair.a.refresh_sync(now()), SyncStatus::Synced);
    assert_eq!(values(&pair.a).approve, When::Never);
    assert_eq!(
        pair.b.unsaved().unwrap().values().unwrap().try_it,
        When::Never
    );
}

#[test]
fn an_approve_disagreement_keeps_nevers_unconditional_protections() {
    let pair = Pair::new();
    save(&pair.a, "checklist=none");
    assert_eq!(pair.b.refresh_sync(now()), SyncStatus::Synced);
    save_here(&pair.b, "approve=risky");
    save(&pair.a, "approve=never");
    let SyncStatus::Disagree { version, .. } = pair.b.sync(now()) else {
        panic!("expected an Approve question");
    };
    let Reading::Readable { document, .. } = pair.b.read_for_rules(now()) else {
        panic!("expected readable rules");
    };
    let effective = document.values().unwrap();
    assert_eq!(effective.approve, When::Risky);
    assert_eq!(
        effective.checklist.ticked,
        [Risk::HardToUndo, Risk::NamedFolders].into_iter().collect()
    );
    assert_eq!(
        pair.b
            .resolve_sync(version, "approve", Choice::First, now())
            .unwrap(),
        SyncStatus::Synced
    );
    assert_eq!(
        values(&pair.b).checklist.ticked,
        std::collections::BTreeSet::new()
    );
}

#[test]
fn offline_save_is_still_saved_and_reaches_the_other_machine_on_retry() {
    let pair = Pair::new();
    save(&pair.a, "approve=risky");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    let parked = pair.dir.path().join("disconnected.git");
    fs::rename(&pair.remote, &parked).unwrap();
    save(&pair.a, "approve=never");
    assert_eq!(values(&pair.a).approve, When::Never);
    assert_eq!(pair.a.sync_status(), SyncStatus::Offline);
    let later = "2026-12-25T13:00:00Z".parse().unwrap();
    let Reading::Unreadable {
        last_good: Some(good),
        ..
    } = pair.b.refresh_for_merge(later)
    else {
        panic!("a failed fetch must use last good");
    };
    assert_eq!(good.age_seconds, 3600);
    assert_eq!(good.document.values().unwrap().approve, When::Risky);
    let mut fresh = Store::at(&pair.dir.path().join("fresh"), "sample").unwrap();
    fresh.shared = true;
    fresh.configure_sync(&pair.remote, "tablet").unwrap();
    assert!(fresh.refresh_for_merge(later).effective().is_none());
    fs::rename(&parked, &pair.remote).unwrap();
    assert_eq!(pair.a.sync(later), SyncStatus::Synced);
    assert_eq!(pair.b.refresh_sync(later), SyncStatus::Synced);
    assert_eq!(values(&pair.b).approve, When::Never);
}

#[test]
fn machine_exceptions_change_the_rules_without_leaving_this_machine() {
    let pair = Pair::new();
    save(&pair.a, "approve=never");
    let preview = pair
        .a
        .preview_machine_exceptions(&["approve=always"], now())
        .unwrap();
    assert_eq!(preview.stricter.first().unwrap().setting, "approve");
    pair.a.save_machine_exceptions(now()).unwrap();
    let Reading::Readable { document, .. } = pair.a.read_for_rules(now()) else {
        panic!("exception not readable");
    };
    assert_eq!(document.values().unwrap().approve, When::Always);
    save(&pair.a, "review=never");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    assert_eq!(values(&pair.b).approve, When::Never);
    assert_eq!(values(&pair.b).review, When::Never);
    assert!(pair.b.machine_exceptions().unwrap().is_empty());
    pair.a
        .preview_machine_exceptions(&["approve=shared"], now())
        .unwrap();
    pair.a.save_machine_exceptions(now()).unwrap();
    assert!(pair.a.machine_exceptions().unwrap().is_empty());
}

#[test]
fn local_project_never_gets_a_remote_branch() {
    let pair = Pair::new();
    let data = pair.dir.path().join("a");
    let local = Store::at(&data, "local").unwrap();
    save(&local, "approve=never");
    assert_eq!(local.sync(now()), SyncStatus::LocalOnly);
    let refs = Command::new("git")
        .args(["-C", &pair.remote, "for-each-ref"])
        .output()
        .unwrap();
    assert!(refs.status.success());
    assert_eq!(refs.stdout.as_slice(), b"");
}

#[test]
fn racing_fast_forward_pushes_leave_both_changes_recoverable() {
    let pair = Pair::new();
    save(&pair.a, "approve=never");
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    save_here(&pair.a, "review=never");
    save_here(&pair.b, "try_it=never");
    let barrier = Barrier::new(2);
    thread::scope(|scope| {
        for store in [&pair.a, &pair.b] {
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                let _status = store.sync(now());
            });
        }
    });
    assert_eq!(pair.a.sync(now()), SyncStatus::Synced);
    assert_eq!(pair.b.sync(now()), SyncStatus::Synced);
    assert_eq!(pair.a.refresh_sync(now()), SyncStatus::Synced);
    for store in [&pair.a, &pair.b] {
        assert_eq!(values(store).review, When::Never);
        assert_eq!(values(store).try_it, When::Never);
    }
}
