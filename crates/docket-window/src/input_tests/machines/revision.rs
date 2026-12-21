//! The far tab's running-revision line: behaviour at the window seam, and captures for review.
use super::studio::{self, fixture};
use crate::input_tests::Session;
use docket_core::remote::{PeerRevision, Updater};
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
fn revision_dot_overlaps_the_local_tab_corner_with_remote_tabs() {
    use gpui::{px, size};

    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.strip_fixture(&["studio", "travel-mac"]);
            shell.revision.relation = Some(docket_wire::Relation::Different);
        });
        s.draw();

        let local = s.bounds("Local machine");
        let dot = s.bounds("Revision mismatch");
        assert_eq!(dot.size, size(px(8.), px(8.)));
        assert!(
            (px(0.)..=px(12.)).contains(&(local.right() - dot.right())),
            "at width {width}, dot {dot:?} does not sit at the right edge of Local {local:?}"
        );
        assert!(
            dot.top() < local.top() && dot.bottom() > local.top(),
            "at width {width}, dot {dot:?} does not overlap the top edge of Local {local:?}"
        );
    }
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
    assert!(s.visible("revision status Waiting for hook update"));
    assert!(s.visible("revision peer maple_mac 8f3c2a1"));
    assert!(!s.visible("revision row Here (running window)"));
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
    assert!(!s.visible("revision row Here (running window)"));
    s.hit("revision details");
    s.draw();
    assert!(s.visible("revision row Here (running window)"));
    assert!(s.visible("revision row cedar_mac (running window)"));
    assert!(s.visible(&format!("revision sha {HERE}")));
    assert!(s.visible(&format!("revision sha {OLD}")));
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
    assert!(s.visible("revision peer cedar_mac CLI 8f3c2a1"));
    assert!(s.visible("revision status Retrying: build"));
    assert!(s.visible("revision row cedar_mac (installed CLI · window closed)"));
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
        Duration::from_mins(14),
    );
    assert!(s.visible("revision status Waiting for reconnect"));
    assert!(s.visible("revision peer cedar_mac 8f3c2a1 (last known 14m ago)"));
}

#[test]
fn unreported_peer_is_version_unknown() {
    let mut s = Session::sized(658., 810.);
    far(&mut s, "cedar_mac", None, true, true, Duration::ZERO);
    assert!(s.visible("revision status Version unknown"));
    assert!(s.visible("revision sha missing"));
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
    assert!(s.visible("revision status Automatic updates not enabled"));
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
    assert!(s.visible("revision status Ready to relaunch"));
    assert!(s.visible("revision row cedar_mac (installed CLI)"));
}

fn capture(s: &mut Session, path: &std::path::Path) {
    // `save_capture` refuses to overwrite, so a re-run replaces the previous image.
    if path.exists() {
        fs::remove_file(path).unwrap();
    }
    studio::capture(s, path);
}

/// One far-tab view to capture: a made-up peer in one width, theme and state.
struct Shot {
    name: &'static str,
    width: f32,
    appearance: docket_platform::Appearance,
    machine: &'static str,
    peer: Option<PeerRevision>,
    lost: bool,
    details: bool,
    age: Duration,
}

fn shot(
    name: &'static str,
    width: f32,
    appearance: docket_platform::Appearance,
    machine: &'static str,
    peer: Option<PeerRevision>,
) -> Shot {
    Shot {
        name,
        width,
        appearance,
        machine,
        peer,
        lost: false,
        details: false,
        age: Duration::ZERO,
    }
}

/// The seven approved views, named as the pictures on docket-2ht.7.
fn pictured() -> Vec<Shot> {
    use docket_platform::Appearance::{Dark, Light};
    vec![
        Shot {
            details: true,
            ..shot(
                "updating-details-1198-dark",
                1198.,
                Dark,
                "cedar_mac",
                Some(peer(Some(OLD), Some(OLD), Updater::Updating)),
            )
        },
        shot(
            "ready-658-light",
            658.,
            Light,
            "cedar_mac",
            Some(peer(Some(OLD), Some(OLD), Updater::Ready)),
        ),
        Shot {
            details: true,
            ..shot(
                "retrying-cli-1198-light",
                1198.,
                Light,
                "cedar_mac",
                Some(PeerRevision {
                    failure_stage: Some("build".into()),
                    ..peer(None, Some(OLD), Updater::Retrying)
                }),
            )
        },
        shot(
            "waiting-hook-1198-dark",
            1198.,
            Dark,
            "maple_mac",
            Some(peer(Some(OLD), Some(OLD), Updater::WaitingHook)),
        ),
        shot(
            "not-enabled-658-light",
            658.,
            Light,
            "maple_mac",
            Some(peer(Some(OLD), Some(OLD), Updater::NotEnabled)),
        ),
        Shot {
            lost: true,
            details: true,
            ..shot("version-unknown-658-dark", 658., Dark, "cedar_mac", None)
        },
        Shot {
            lost: true,
            age: Duration::from_mins(14),
            ..shot(
                "waiting-reconnect-658-dark",
                658.,
                Dark,
                "cedar_mac",
                Some(peer(Some(OLD), Some(OLD), Updater::Updating)),
            )
        },
    ]
}

/// States the coordinator chose to follow the pick, plus the agreement case.
fn not_pictured() -> Vec<Shot> {
    use docket_platform::Appearance::{Dark, Light};
    vec![
        Shot {
            details: true,
            ..shot(
                "ready-older-window-1198-dark",
                1198.,
                Dark,
                "cedar_mac",
                Some(peer(Some(OLD), Some(NEW), Updater::Current)),
            )
        },
        Shot {
            details: true,
            ..shot(
                "closed-current-1198-light",
                1198.,
                Light,
                "cedar_mac",
                Some(peer(None, Some(OLD), Updater::Current)),
            )
        },
        shot(
            "offline-updater-658-dark",
            658.,
            Dark,
            "cedar_mac",
            Some(peer(Some(OLD), Some(OLD), Updater::Offline)),
        ),
        Shot {
            details: true,
            ..shot(
                "unverified-658-light",
                658.,
                Light,
                "cedar_mac",
                Some(peer(Some(OLD), Some(OLD), Updater::Unverified)),
            )
        },
        shot(
            "retrying-no-stage-658-dark",
            658.,
            Dark,
            "cedar_mac",
            Some(peer(None, Some(OLD), Updater::Retrying)),
        ),
        shot(
            "agree-1198-dark",
            1198.,
            Dark,
            "cedar_mac",
            Some(peer(Some(HERE), Some(HERE), Updater::Current)),
        ),
    ]
}

fn render(dir: &std::path::Path, list: Vec<Shot>) {
    for item in list {
        let mut s = Session::sized(item.width, 810.);
        far(
            &mut s,
            item.machine,
            item.peer.as_ref(),
            item.lost,
            item.details,
            item.age,
        );
        light_or_dark(&mut s, item.appearance);
        s.draw();
        capture(&mut s, &dir.join(format!("{}.png", item.name)));
    }
}

/// Real whole-window captures of the far revision line. Set `DOCKET_REVISION_SHOTS` to a folder.
#[test]
fn far_revision_captures() {
    let Some(dir) = std::env::var_os("DOCKET_REVISION_SHOTS").map(PathBuf::from) else {
        return;
    };
    fs::create_dir_all(dir.join("not-pictured")).unwrap();
    render(&dir, pictured());
    render(&dir.join("not-pictured"), not_pictured());
}
