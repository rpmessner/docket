use super::{Session, buttons, fixture, linked, project, show};
use crate::input_tests::kit::key;
use gpui::{MouseMoveEvent, PlatformInput, point, px};

const COPY: &str = "Copy number docket-dnc.37.17";

#[test]
fn pull_card_ends_one_padding_below_its_content() {
    for width in [658, 1198] {
        let mut s = fixture(width, 980.);
        for (state, last_line) in [
            ("ready", "Send back is available only for blockers"),
            ("sent", "pull reason"),
        ] {
            show(&mut s, &[state], false);
            let card = s.bounds("pull row");
            let content = s.bounds(last_line);
            assert_eq!(
                card.bottom() - content.bottom(),
                px(12.),
                "{width} {state}: space below {last_line}"
            );
        }
    }
}

fn select_all(s: &mut Session) {
    s.hit("Project picker");
    s.hit("All projects");
    if !s.visible("Pull requests") && !s.visible("›") {
        s.hit("Decisions");
    }
    s.hit("Pull requests");
    s.draw();
}

#[test]
fn combined_cards_start_and_end_one_padding_from_content() {
    for width in [658, 1198] {
        let mut s = fixture(width, 980.);
        select_all(&mut s);
        for state in ["ready", "sent"] {
            show(&mut s, &[state], false);
            let card = s.bounds("Pull alpha #7");
            assert_eq!(
                s.bounds("pull status #7").top() - card.top(),
                px(12.),
                "{width} {state}"
            );
            assert_eq!(
                card.bottom() - s.bounds("evidence panel").bottom(),
                px(12.),
                "{width} {state}"
            );
        }
    }
}

#[test]
fn other_target_cards_end_after_their_explanation() {
    for width in [658, 1198] {
        let mut s = project(width, 980., "photo-kit", |root| {
            linked::setup(root, "working");
        });
        for all in [false, true] {
            if all {
                select_all(&mut s);
            }
            let root = s.dir.path().join("alpha");
            s.shell.update(&mut s.app, |shell, cx| {
                buttons::linked_target_branch(
                    &mut shell.pulls,
                    &root,
                    cx.background_executor().now(),
                );
            });
            s.draw();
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

fn copy_is_painted(s: &mut Session) -> bool {
    let button = s.bounds(COPY);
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
            let (source, title) = if all {
                ("pull source #7", "pull title #7")
            } else {
                ("Local · alpha", "pull title slot")
            };
            let title_at_rest = s.bounds(title);
            let card = s.bounds("Pull alpha #7");
            let copy = s.bounds("Number area docket-dnc.37.17");
            assert!(s.bounds(source).right() <= copy.left(), "{width} all={all}");
            assert!(copy.bottom() <= title_at_rest.top(), "{width} all={all}");
            if all {
                assert!(copy.right() <= s.bounds("pull status #7").left());
            }
            assert!(!copy_is_painted(&mut s), "rest {width} all={all}");
            s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
                position: title_at_rest.center(),
                ..Default::default()
            }));
            s.draw();
            assert!(copy_is_painted(&mut s), "hover {width} all={all}");
            assert_eq!(s.bounds(title), title_at_rest);
            assert_eq!(s.bounds("Pull alpha #7"), card);
            s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
                position: point(px(1.), px(1.)),
                ..Default::default()
            }));
            s.draw();
            assert!(!copy_is_painted(&mut s), "pointer left {width} all={all}");
            for _ in 0..32 {
                key(&mut s, "tab");
                if copy_is_painted(&mut s) {
                    break;
                }
            }
            assert!(copy_is_painted(&mut s), "focus {width} all={all}");
            assert_eq!(s.bounds(title), title_at_rest);
            assert_eq!(s.bounds("Pull alpha #7"), card);
            key(&mut s, "enter");
            assert_eq!(s.clipboard().as_deref(), Some("docket-dnc.37.17"));
            assert_eq!(s.state().decisions, "Pulls");
        }
    }
}
