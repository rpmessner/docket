//! The far tab's running-revision line: behaviour at the window seam, and captures for review.
use super::studio::{self, fixture};
use crate::input_tests::Session;
use docket_core::remote::{PeerRevision, Updater};
use docket_platform::Appearance::{Dark, Light};
use std::{fs, path::PathBuf, time::Duration};

const HERE: &str = "c7e4a920b14d9f6e208a31c74e55f0921a8b0002";
const OLD: &str = "8f3c2a109e4b7c12d83f6a0512c9e74a3b9c0001";
const NEW: &str = "c7e4a920b14d9f6e208a31c74e55f0921a8b0002";

fn peer(running: Option<&str>, installed: Option<&str>, updater: Updater) -> PeerRevision {
    PeerRevision {
        running_sha: running.map(str::to_owned),
        window_open: running.is_some(),
        installed_sha: installed.map(str::to_owned),
        updater,
        failure_stage: None,
    }
}

fn far(
    s: &mut Session,
    name: &str,
    peer: Option<&PeerRevision>,
    lost: bool,
    details: bool,
    age: Duration,
) {
    fixture(s, "board");
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .machines
            .revision_fixture(name, Some(HERE), peer, lost, details, age);
    });
    s.draw();
}

fn light_or_dark(s: &mut Session, appearance: docket_platform::Appearance) {
    s.shell.update(&mut s.app, |shell, _| {
        if let Some(model) = shell.model.as_mut() {
            model.theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
        }
    });
}

#[test]
fn revision_line_is_absent_when_the_revisions_agree() {
    let mut s = Session::sized(658., 810.);
    let agreed = peer(Some(HERE), Some(HERE), Updater::Current);
    far(
        &mut s,
        "cedar_mac",
        Some(&agreed),
        false,
        false,
        Duration::ZERO,
    );
    assert!(!s.visible("revision line"));
}

#[test]
fn revision_line_shows_the_pinned_phrase_and_short_revisions() {
    let mut s = Session::sized(1198., 810.);
    let waiting = peer(Some(OLD), Some(OLD), Updater::WaitingHook);
    far(
        &mut s,
        "maple_mac",
        Some(&waiting),
        false,
        false,
        Duration::ZERO,
    );
    assert!(s.visible("revision line"));
    assert!(s.visible("Waiting for hook update"));
    assert!(s.visible("maple_mac 8f3c2a1"));
    assert!(!s.visible("Here (running window)"));
}

#[test]
fn details_expands_the_full_revisions_in_place() {
    let mut s = Session::sized(1198., 810.);
    let updating = peer(Some(OLD), Some(OLD), Updater::Updating);
    far(
        &mut s,
        "cedar_mac",
        Some(&updating),
        false,
        false,
        Duration::ZERO,
    );
    assert!(!s.visible("Here (running window)"));
    s.hit("revision details");
    s.draw();
    assert!(s.visible("Here (running window)"));
    assert!(s.visible("cedar_mac (running window)"));
    assert!(s.visible(HERE));
    assert!(s.visible(OLD));
}

#[test]
fn closed_window_is_labelled_as_its_installed_cli() {
    let mut s = Session::sized(1198., 810.);
    let retry = PeerRevision {
        failure_stage: Some("build".into()),
        ..peer(None, Some(OLD), Updater::Retrying)
    };
    far(
        &mut s,
        "cedar_mac",
        Some(&retry),
        false,
        true,
        Duration::ZERO,
    );
    assert!(s.visible("cedar_mac CLI 8f3c2a1"));
    assert!(s.visible("Retrying: build"));
    assert!(s.visible("cedar_mac (installed CLI · window closed)"));
}

#[test]
fn offline_peer_keeps_last_known_revision_and_waits_for_reconnect() {
    let mut s = Session::sized(658., 810.);
    let updating = peer(Some(OLD), Some(OLD), Updater::Updating);
    far(
        &mut s,
        "cedar_mac",
        Some(&updating),
        true,
        false,
        Duration::from_secs(14 * 60),
    );
    assert!(s.visible("Waiting for reconnect"));
    assert!(s.visible("cedar_mac 8f3c2a1 (last known 14m ago)"));
}

#[test]
fn unreported_peer_is_version_unknown() {
    let mut s = Session::sized(658., 810.);
    far(&mut s, "cedar_mac", None, true, true, Duration::ZERO);
    assert!(s.visible("Version unknown"));
    assert!(s.visible("No revision reported yet"));
}

#[test]
fn updater_not_enabled_is_muted_copy() {
    let mut s = Session::sized(658., 810.);
    let off = peer(Some(OLD), Some(OLD), Updater::NotEnabled);
    far(
        &mut s,
        "maple_mac",
        Some(&off),
        false,
        false,
        Duration::ZERO,
    );
    assert!(s.visible("Automatic updates not enabled"));
}

#[test]
fn relaunch_pending_shows_ready_to_relaunch_for_an_older_window() {
    let mut s = Session::sized(1198., 810.);
    let stale = peer(Some(OLD), Some(NEW), Updater::Current);
    far(
        &mut s,
        "cedar_mac",
        Some(&stale),
        false,
        true,
        Duration::ZERO,
    );
    assert!(s.visible("Ready to relaunch"));
    assert!(s.visible("cedar_mac (installed CLI)"));
}

fn capture(s: &mut Session, path: &std::path::Path) {
    // `save_capture` refuses to overwrite, so a re-run replaces the previous image.
    let _ = fs::remove_file(path);
    studio::capture(s, path);
}

/// Real whole-window captures of the far revision line. Set `DOCKET_REVISION_SHOTS` to a folder.
#[test]
fn far_revision_captures() {
    let Some(dir) = std::env::var_os("DOCKET_REVISION_SHOTS").map(PathBuf::from) else {
        return;
    };
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(dir.join("not-pictured")).unwrap();
    let shoot = |name: &str,
                 width: f32,
                 appearance: docket_platform::Appearance,
                 machine: &str,
                 peer_state: Option<PeerRevision>,
                 lost: bool,
                 details: bool,
                 age: Duration| {
        let mut s = Session::sized(width, 810.);
        far(&mut s, machine, peer_state.as_ref(), lost, details, age);
        light_or_dark(&mut s, appearance);
        s.draw();
        capture(&mut s, &dir.join(format!("{name}.png")));
    };
    let updating = peer(Some(OLD), Some(OLD), Updater::Updating);
    let ready = peer(Some(OLD), Some(OLD), Updater::Ready);
    let retry = PeerRevision {
        failure_stage: Some("build".into()),
        ..peer(None, Some(OLD), Updater::Retrying)
    };
    let hook = peer(Some(OLD), Some(OLD), Updater::WaitingHook);
    let off = peer(Some(OLD), Some(OLD), Updater::NotEnabled);
    let reject = peer(Some(OLD), Some(OLD), Updater::Unverified);
    let older_window = peer(Some(OLD), Some(NEW), Updater::Current);
    let closed_current = peer(None, Some(OLD), Updater::Current);
    let fourteen = Duration::from_secs(14 * 60);
    shoot(
        "updating-details-1198-dark",
        1198.,
        Dark,
        "cedar_mac",
        Some(updating),
        false,
        true,
        Duration::ZERO,
    );
    shoot(
        "ready-658-light",
        658.,
        Light,
        "cedar_mac",
        Some(ready),
        false,
        false,
        Duration::ZERO,
    );
    shoot(
        "retrying-cli-1198-light",
        1198.,
        Light,
        "cedar_mac",
        Some(retry),
        false,
        true,
        Duration::ZERO,
    );
    shoot(
        "waiting-hook-1198-dark",
        1198.,
        Dark,
        "maple_mac",
        Some(hook),
        false,
        false,
        Duration::ZERO,
    );
    shoot(
        "not-enabled-658-light",
        658.,
        Light,
        "maple_mac",
        Some(off),
        false,
        false,
        Duration::ZERO,
    );
    shoot(
        "version-unknown-658-dark",
        658.,
        Dark,
        "cedar_mac",
        None,
        true,
        true,
        Duration::ZERO,
    );
    shoot(
        "waiting-reconnect-658-dark",
        658.,
        Dark,
        "cedar_mac",
        Some(peer(Some(OLD), Some(OLD), Updater::Updating)),
        true,
        false,
        fourteen,
    );
    shoot(
        "not-pictured/ready-older-window-1198-dark",
        1198.,
        Dark,
        "cedar_mac",
        Some(older_window),
        false,
        true,
        Duration::ZERO,
    );
    shoot(
        "not-pictured/closed-current-1198-light",
        1198.,
        Light,
        "cedar_mac",
        Some(closed_current),
        false,
        true,
        Duration::ZERO,
    );
    shoot(
        "not-pictured/offline-updater-658-dark",
        658.,
        Dark,
        "cedar_mac",
        Some(peer(Some(OLD), Some(OLD), Updater::Offline)),
        false,
        false,
        Duration::ZERO,
    );
    shoot(
        "not-pictured/unverified-658-light",
        658.,
        Light,
        "cedar_mac",
        Some(reject),
        false,
        true,
        Duration::ZERO,
    );
    shoot(
        "not-pictured/retrying-no-stage-658-dark",
        658.,
        Dark,
        "cedar_mac",
        Some(peer(None, Some(OLD), Updater::Retrying)),
        false,
        false,
        Duration::ZERO,
    );
    shoot(
        "not-pictured/agree-1198-dark",
        1198.,
        Dark,
        "cedar_mac",
        Some(peer(Some(HERE), Some(HERE), Updater::Current)),
        false,
        false,
        Duration::ZERO,
    );
}
