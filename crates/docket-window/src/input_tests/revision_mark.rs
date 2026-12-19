//! The Local tab's revision mark: the dot's presence and the card's open state.
use super::*;
use crate::revision::Mark;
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
