use super::{Session, buttons, fixture, linked, project, show};
use crate::input_tests::kit::key;
use gpui::{MouseMoveEvent, PlatformInput, point, px};

const TICKET: &str = "docket-dnc.37.17";
const OTHER_TICKET: &str = "photo-kit.37.17";

#[test]
fn pull_card_ends_one_padding_below_its_content() {
    for width in [658, 1198] {
        let mut s = fixture(width, 980.);
        for all in [false, true] {
            if all {
                select_all(&mut s);
            }
            for (state, last_content) in [
                ("ready", "Send back is available only for blockers"),
                ("sent", "sent-back buttons"),
            ] {
                show(&mut s, &[state], false);
                let card = s.bounds("pull row");
                let content = s.bounds(last_content);
                assert_eq!(
                    card.bottom() - content.bottom(),
                    px(12.),
                    "{width} all={all} {state}: space below {last_content}"
                );
            }
        }
    }
}

fn select_all(s: &mut Session) {
    s.hit("Project picker");
    s.hit("All projects");
    if !s.visible("Review desk") && s.visible("Decisions") {
        s.hit("Decisions");
    }
    s.hit("Pull requests");
    s.draw();
}

#[test]
fn compact_card_starts_with_one_padding_and_reveals_copy_beside_status() {
    for width in [658, 1198] {
        let mut s = linked_fixture(width);
        select_all(&mut s);
        show_other_target(&mut s);
        let card = s.bounds("Pull alpha #11");
        let status = s.bounds("Pull alpha #11 Other target branch");
        let copy = s.bounds(&format!("Number area {OTHER_TICKET}"));
        assert_eq!(status.top() - card.top(), px(12.), "{width}");
        assert!(s.bounds("pull source #11").right() <= copy.left());
        assert!(copy.right() <= status.left());
        check_reveal(&mut s, OTHER_TICKET, "Pull alpha #11", "pull title #11");
    }
}

fn linked_fixture(width: u16) -> Session {
    project(width, 980., "photo-kit", |root| {
        linked::setup(root, "working");
    })
}

fn show_other_target(s: &mut Session) {
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::fitted_other_target(&mut shell.pulls, &root, cx.background_executor().now());
    });
    s.draw();
}

#[test]
fn other_target_cards_end_after_their_explanation() {
    for width in [658, 1198] {
        let mut s = linked_fixture(width);
        for all in [false, true] {
            if all {
                select_all(&mut s);
            }
            show_other_target(&mut s);
            let card = s.bounds("Pull alpha #11");
            let explanation = s.bounds("You merge and deploy this one yourself.");
            assert_eq!(
                card.bottom() - explanation.bottom(),
                px(12.),
                "{width} all={all}"
            );
        }
    }
}

#[test]
fn copy_and_pictures_fit_beside_the_project_label() {
    for width in [658, 1198] {
        let mut s = fixture(width, 980.);
        show(&mut s, &["loading"], true);
        let copy = s.bounds("Number area docket-dnc.37.17");
        assert!(s.bounds("Local · alpha").right() <= copy.left(), "{width}");
        assert!(
            copy.right() <= s.bounds("Loading 2 pictures…").left(),
            "{width}"
        );
    }
}

#[test]
fn copy_switches_to_an_icon_only_when_the_header_runs_out_of_space() {
    let mut s = fixture(1198, 980.);
    for (split, icon) in [(65, false), (90, true), (65, false)] {
        s.shell.update(&mut s.app, |shell, _| {
            shell.set_split(Some(split)).unwrap();
        });
        show(&mut s, &["loading"], true);
        let button = s.bounds(&format!("Copy number {TICKET}"));
        let pictures = s.bounds("Loading 2 pictures…");
        let source = s.bounds("Local · alpha");
        assert_eq!(
            button.size.width < px(30.),
            icon,
            "split {split}: {button:?}"
        );
        assert!(source.size.width > px(24.), "split {split}: {source:?}");
        assert!(source.right() <= button.left() && button.right() <= pictures.left());
        assert_eq!(s.bounds("pull row").right() - pictures.right(), px(17.));
    }
}

#[test]
fn compact_copy_reveals_on_focus_and_both_keys_copy_without_opening_the_card() {
    for activation in ["enter", "space"] {
        let mut s = fixture(1198, 980.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.set_split(Some(90)).unwrap();
        });
        show(&mut s, &["loading"], true);
        let label = format!("Copy number {TICKET}");
        assert!(s.bounds(&label).size.width < px(30.));
        assert!(!copy_is_painted(&mut s, TICKET));
        for _ in 0..32 {
            key(&mut s, "tab");
            if copy_is_painted(&mut s, TICKET) {
                break;
            }
        }
        assert!(copy_is_painted(&mut s, TICKET));
        key(&mut s, activation);
        assert_eq!(s.clipboard().as_deref(), Some(TICKET));
        assert_eq!(s.state().decisions, "Pulls");
    }
}

fn copy_is_painted(s: &mut Session, ticket: &str) -> bool {
    let button = s.bounds(&format!("Copy number {ticket}"));
    s.app
        .update_window(s.handle.into(), |_, w, _| {
            let inner = button.scale(w.scale_factor());
            let outer = button.dilate(px(1.)).scale(w.scale_factor());
            w.painted_quads().iter().any(|quad| {
                quad.bounds.contains(&inner.center())
                    && quad.bounds.size.width > inner.size.width
                    && quad.bounds.size.width <= outer.size.width
                    && quad.border_color.a > 0.
                    && quad.border_widths.top > px(0.).scale(w.scale_factor())
            })
        })
        .unwrap()
}

#[test]
fn copy_reveals_in_the_header_without_moving_or_covering_the_title() {
    for width in [658, 1198] {
        for all in [false, true] {
            let mut s = fixture(width, 980.);
            if all {
                select_all(&mut s);
            }
            show(&mut s, &["ready"], true);
            let copy = s.bounds(&format!("Number area {TICKET}"));
            let source = s.bounds("Local · alpha");
            assert!(source.right() <= copy.left(), "{width} all={all}");
            assert_eq!(source.top() - s.bounds("Pull alpha #7").top(), px(12.));
            check_reveal(&mut s, TICKET, "Pull alpha #7", "pull title slot");
        }
    }
}

fn check_reveal(s: &mut Session, ticket: &str, row: &str, title: &str) {
    let title_at_rest = s.bounds(title);
    let card = s.bounds(row);
    let copy = s.bounds(&format!("Number area {ticket}"));
    assert!(
        copy.bottom() <= title_at_rest.top(),
        "{row} title clearance"
    );
    assert!(!copy_is_painted(s, ticket), "{row} at rest");
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: title_at_rest.center(),
        ..Default::default()
    }));
    s.draw();
    assert!(copy_is_painted(s, ticket), "{row} on hover");
    assert_eq!(s.bounds(title), title_at_rest);
    assert_eq!(s.bounds(row), card);
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(1.), px(1.)),
        ..Default::default()
    }));
    s.draw();
    assert!(!copy_is_painted(s, ticket), "{row} after pointer leave");
    for _ in 0..32 {
        key(s, "tab");
        if copy_is_painted(s, ticket) {
            break;
        }
    }
    assert!(copy_is_painted(s, ticket), "{row} on focus");
    assert_eq!(s.bounds(title), title_at_rest);
    assert_eq!(s.bounds(row), card);
    key(s, "enter");
    assert_eq!(s.clipboard().as_deref(), Some(ticket));
    assert_eq!(s.state().decisions, "Pulls");
}
