//! Hover- and focus-revealed controls must not change any element's bounds.
use super::*;
use crate::input_tests::pane_pulls::timeline;
use docket_core::{Repository, Role, status::Event};
use std::collections::BTreeMap;

const TITLE: &str = "Second look pass: icon controls, Board, Timeline and Graph controls";

fn reload(s: &mut Session, appearance: Option<docket_platform::Appearance>) {
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        if let Some(appearance) = appearance {
            model.theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
        }
        model.add_repo(Repository::load(&root).expect("repo"));
        assert!(shell.install(model, std::time::Instant::now(), cx));
    });
    s.draw();
}

// A Finished epic with a title long enough to wrap beside its revealed ID.
fn finished_board(width: f32, appearance: Option<docket_platform::Appearance>) -> Session {
    let mut s = Session::sized(width, 689.);
    let root = s.dir.path().join("alpha");
    Repository::load(&root)
        .unwrap()
        .edit_go("test-1", true, Some(Role::Owner))
        .unwrap();
    Repository::write(&root, |repo| {
        let mut epic = repo.get("test-1").unwrap().clone();
        epic.title = TITLE.into();
        Ok(epic)
    })
    .unwrap();
    for index in 0..2 {
        Repository::write(&root, |repo| {
            let mut ticket = if index == 0 {
                repo.get("test-1.1").unwrap().clone()
            } else {
                proposed_task(repo, "Print the legend".into(), Some("test-1".into()))?
            };
            ticket.transition(Event::Close, "2026-12-14");
            ticket.close_reason = Some("Verified".into());
            Ok(ticket)
        })
        .unwrap();
    }
    reload(&mut s, appearance);
    if width < 800. {
        s.hit("Tickets");
    }
    s.hit("Board");
    s.draw();
    s
}

type Snapshot = BTreeMap<String, gpui::Bounds<gpui::Pixels>>;

fn snapshot(s: &mut Session) -> Snapshot {
    s.app.update(|cx| cx.global::<Targets>().0.clone())
}

fn hover(s: &mut Session, label: &str) {
    let position = s.bounds(label).center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
}

// Every labelled element present at rest must keep its bounds while `label` is hovered.
fn assert_still_under_hover(s: &mut Session, label: &str, case: &str) {
    let rest = snapshot(s);
    assert!(rest.contains_key(label), "{case}: missing {label}");
    hover(s, label);
    let hovered = snapshot(s);
    hover(s, "");
    let moved: Vec<_> = rest
        .iter()
        .filter_map(|(name, before)| {
            let after = hovered.get(name)?;
            (before != after).then(|| format!("{name}: {before:?} -> {after:?}"))
        })
        .collect();
    assert!(
        moved.is_empty(),
        "{case} hover {label} moved:\n{}",
        moved.join("\n")
    );
}

fn pointer_away(s: &mut Session) {
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(1.), px(1.)),
        ..Default::default()
    }));
    s.draw();
}

#[test]
fn finished_board_card_keeps_title_on_hover() {
    for width in [1198., 658.] {
        let mut s = finished_board(width, None);
        assert_still_under_hover(&mut s, "tile-test-1", &format!("board finished {width}"));
        pointer_away(&mut s);
    }
}

#[test]
fn list_rows_keep_bounds_on_hover() {
    for width in [1198., 658.] {
        let mut s = list_sign::fixture(width);
        assert_still_under_hover(&mut s, "docket-dnc.37.17", &format!("list {width}"));
        pointer_away(&mut s);
    }
}

#[test]
fn timeline_rows_keep_bounds_on_hover() {
    for width in [1198., 658.] {
        let mut s = timeline::chart(width, 907., false);
        assert_still_under_hover(&mut s, "docket-dnc.37", &format!("timeline {width}"));
        pointer_away(&mut s);
    }
}

#[test]
fn reader_header_keeps_bounds_on_hover() {
    for width in [1198., 658.] {
        let mut s = reader_park::fixture_for_reveal(width);
        assert_still_under_hover(&mut s, "Close", &format!("reader {width}"));
        pointer_away(&mut s);
    }
}

// Rest captures of the Finished card for the report. The offscreen shot opens a fresh window,
// so it cannot show the hovered state; hover is asserted by the bounds tests above.
#[test]
fn finished_board_captures() {
    let Some(dir) = std::env::var_os("DOCKET_REVEAL_SHOTS") else {
        return;
    };
    fs::create_dir_all(&dir).unwrap();
    for (appearance, tone) in [
        (docket_platform::Appearance::Dark, "dark"),
        (docket_platform::Appearance::Light, "light"),
    ] {
        for width in [1198., 658.] {
            let mut s = finished_board(width, Some(appearance));
            s.save_offscreen_fixture(&dir, &format!("{tone}-{width}"));
        }
    }
}
