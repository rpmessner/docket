//! The Local tab's revision mark: the dot's presence and the card's open state.
use super::*;
use crate::revision::{DRAFTS_FAILED, Failure, Mark, START_FAILED};
use docket_wire::{InstalledRevision, Relation};

const INSTALLED: &str = "2222222222222222222222222222222222222222";

fn installed(sha: &str, generation: u64) -> InstalledRevision {
    InstalledRevision {
        generation,
        source_sha: sha.into(),
    }
}

fn set_mark(s: &mut Session, relation: Option<Relation>) {
    s.shell.update(&mut s.app, |shell, _| {
        shell.revision = Mark {
            relation,
            installed: Some(installed(INSTALLED, 2)),
            ..Mark::default()
        };
    });
    s.draw();
}

#[test]
fn card_opens_from_the_marker_and_only_when_marked() {
    let mut s = Session::sized(1200., 800.);
    s.shell.update(&mut s.app, Shell::toggle_revision);
    assert!(!s.shell.read_with(&s.app, |shell, _| shell.revision.open()));

    set_mark(&mut s, Some(Relation::CliNewer));
    s.shell.update(&mut s.app, Shell::toggle_revision);
    assert!(s.shell.read_with(&s.app, |shell, _| shell.revision.open()));
    s.shell.update(&mut s.app, Shell::toggle_revision);
    assert!(!s.shell.read_with(&s.app, |shell, _| shell.revision.open()));
}

#[test]
fn revision_marker_and_card_have_their_own_header_space() {
    for width in [1390., 760.] {
        let mut s = Session::sized(width, 720.);
        set_mark(&mut s, Some(Relation::CliNewer));
        for view in ["Board", "List", "Graph"] {
            s.click_target(view);
            let marker = s.bounds("Revision mismatch");
            assert!(s.bounds("Ticket header").contains(&marker.center()));
            for control in [
                "Board",
                "List",
                "Graph",
                "Open project sidebar",
                "Epic filter",
                "List status menu",
                "Graph zoom",
            ] {
                if s.visible(control) {
                    let button = s.bounds(control);
                    assert!(
                        marker.right() <= button.left() || marker.left() >= button.right(),
                        "{width} {view}: revision marker overlaps {control}"
                    );
                }
            }
            s.click_target("Revision mismatch");
            let card = s
                .shell
                .read_with(&s.app, |shell, _| shell.revision.card_bounds)
                .expect("revision card bounds");
            assert!(card.top() >= s.bounds("Ticket header").bottom());
            assert!(u32::from(marker.left()).abs_diff(u32::from(card.left())) <= 12);
            if view == "Graph"
                && let Some(dir) = std::env::var_os("DOCKET_SIDEBAR_SHOTS")
            {
                s.save_offscreen_fixture(dir, &format!("revision-{width}"));
            }
            s.list_key("escape");
        }
    }
}

#[test]
fn clearing_the_mark_closes_the_card() {
    let mut s = Session::sized(1200., 800.);
    set_mark(&mut s, Some(Relation::WindowNewer));
    s.shell.update(&mut s.app, Shell::toggle_revision);
    // A relaunch lands on the installed revision: the next refresh has no mark.
    set_mark(&mut s, None);
    assert!(!s.shell.read_with(&s.app, |shell, _| shell.revision.open()));
    assert!(
        s.shell
            .read_with(&s.app, |shell, _| shell.revision.relation.is_none())
    );
}

/// Shows `failure`'s copy after a relaunch that left the window open, and
/// returns every painted name.
fn fail_relaunch(failure: Failure, reason: &str) -> (Session, Vec<String>) {
    let mut s = Session::sized(1200., 800.).on_list();
    set_mark(&mut s, Some(Relation::CliNewer));
    s.shell.update(&mut s.app, Shell::toggle_revision);
    s.shell.update(&mut s.app, |shell, _| {
        shell.relaunch_failed(failure, reason.into());
    });
    s.draw();
    let painted = s
        .app
        .update(|cx| cx.global::<Targets>().0.keys().cloned().collect());
    (s, painted)
}

fn logged(s: &mut Session, reason: &str) -> bool {
    s.records()
        .iter()
        .any(|r| matches!(&r.detail, Detail::RelaunchFailed { reason: logged } if logged == reason))
}

/// docket-q-b0a52a002a21cce2: the card never shows the path or the
/// `--version` failure; those go to the window's log.
#[test]
fn failed_relaunch_shows_the_owner_copy_and_logs_the_path() {
    let reason = "/home/viewer/.cargo/bin/docket --version failed";
    let (mut s, painted) = fail_relaunch(Failure::Start, reason);
    assert!(s.visible(START_FAILED));
    assert!(
        painted
            .iter()
            .all(|name| !name.contains("/home/viewer") && !name.contains("--version")),
        "a path reached the card: {painted:?}"
    );
    assert!(logged(&mut s, reason));
}

/// docket-q-72d8b235fb91c7ba: a drafts-save failure shows its own copy; the
/// raw error goes to the window's log only.
#[test]
fn drafts_save_failure_shows_the_owner_copy_and_logs_the_error() {
    let reason = "Cannot save drafts: cannot preserve drafts without state directory";
    let (mut s, painted) = fail_relaunch(Failure::Drafts, reason);
    assert!(s.visible(DRAFTS_FAILED));
    assert!(!s.visible(START_FAILED));
    assert!(
        painted
            .iter()
            .all(|name| !name.contains("Cannot save drafts") && !name.contains("state directory")),
        "the raw error reached the card: {painted:?}"
    );
    assert!(logged(&mut s, reason));
}
