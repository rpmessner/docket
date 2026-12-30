use super::{Session, board_fixture, isolated_case};
use crate::input_tests::{list_sign, messages};
use crate::view::messages::Folder;
use gpui::{MouseMoveEvent, PlatformInput, px};

fn approvals(width: f32) -> Session {
    let mut s = board_fixture(width, 5);
    if s.visible("Decisions") {
        s.hit("Decisions");
    }
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s
}

fn pointer(s: &mut Session, position: gpui::Point<gpui::Pixels>) {
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
}

fn mail_reflow(width: f32, folder: Folder, index: usize) {
    let (mut shell, dir) = messages::fixture();
    shell.desk.layout = if width < 800. {
        crate::desk::State::NarrowDecisions
    } else {
        crate::desk::State::SplitDecisions
    };
    let rows = &shell
        .model
        .as_ref()
        .unwrap()
        .messages
        .values()
        .next()
        .unwrap()
        .rows;
    let title = rows[index].content.title.clone();
    let row = format!("mail {title}");
    let below = format!("mail {}", rows[index.saturating_add(1)].content.title);
    let mut s = Session::with_shell(shell, dir, width, 960.);
    s.hit("Inbox");
    if folder != Folder::Inbox {
        s.hit("Saved");
    }
    if folder == Folder::Dismissed {
        for name in [&row, &below] {
            s.hit(name);
            s.hit("Dismiss");
        }
        s.hit("Dismissed");
    }
    let measure = |s: &mut Session| {
        let origin = s.bounds("review desk queue").origin;
        let mut bounds = |name: &str| {
            let mut rect = s.bounds(name);
            rect.origin = rect.origin.relative_to(&origin);
            rect
        };
        (
            bounds(&row),
            bounds(&below).origin,
            ["title", "project"].map(|cell| bounds(&format!("decision {cell} {title}"))),
        )
    };
    let rest = measure(&mut s);
    assert!(rest.0.bottom() <= rest.1.y);
    for cell in ["title", "project"] {
        let position = s.bounds(&format!("decision {cell} {title}")).center();
        pointer(&mut s, position);
        assert_eq!(rest, measure(&mut s), "hover {row} at {width}");
    }
    s.hit(&row);
    s.bounds("message heading");
    assert!(!s.visible(&below));
    s.hit("Back to list");
    assert_eq!(rest, measure(&mut s), "return to {row} at {width}");
}

fn proposal_reflow(width: f32) {
    let mut s = crate::input_tests::new_decisions::proposal::morning(width);
    let focused = |s: &mut Session, key: &str| {
        s.app
            .update_window(s.handle.into(), |_, w, _| {
                w.context_stack().iter().any(|c| c.contains(key))
            })
            .unwrap()
    };
    for _ in 0..40 {
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
            .unwrap();
        s.draw();
        if focused(&mut s, "ProposalTitle") {
            break;
        }
    }
    assert!(focused(&mut s, "ProposalTitle"));
    for (label, key) in [("Show", "enter"), ("Hide", "space")] {
        let measure = |s: &mut Session| {
            ["ledger row docket-dnc.37.17", "ledger row docket-dnc.37.18"].map(|id| s.bounds(id))
        };
        let rest = measure(&mut s);
        let target = s
            .bounds(&format!("{label} proposal docket-dnc.37.17"))
            .center();
        pointer(&mut s, target);
        assert_eq!(rest, measure(&mut s));
        pointer(&mut s, gpui::point(px(1.), px(1.)));
        if label == "Show" {
            s.list_key("tab");
        }
        assert!(focused(&mut s, "ProposalToggle"));
        assert_eq!(rest, measure(&mut s));
        s.list_key(key);
        assert_eq!(s.visible("Hide proposal docket-dnc.37.17"), label == "Show");
    }
    s.list_key("tab");
    assert!(focused(&mut s, "NewApprove"));
    s.list_key("tab");
    assert!(focused(&mut s, "RowMoreActions"));
}

#[test]
fn row_reflow() {
    if !isolated_case("row_reflow", "input_tests::wake::reflow::row_reflow") {
        return;
    }
    let approvals: fn(f32) -> Session = approvals;
    #[rustfmt::skip]
    let cases = [
        // Fixture, measured row, next row, hover target, revealed ticket number.
        (approvals, "approval row test-1.1", "approval row test-5.1", "rail test-1.1", "test-1"),
        (list_sign::fixture, "docket-dnc.37.17", "docket-dnc.37", "Epic name docket-dnc.37", "docket-dnc.37"),
    ];
    let inbox_rows = [
        (Folder::Inbox, 0),
        (Folder::Inbox, 1),
        (Folder::Saved, 6),
        (Folder::Dismissed, 6),
    ];
    for width in [1198., 658.] {
        proposal_reflow(width);
        crate::input_tests::machines::studio::row_reflow(width);
        for (folder, index) in inbox_rows {
            mail_reflow(width, folder, index);
        }
        // Message rows keep their number visible. Exercise both the short and
        // wrapping rows, skipping the locked button in between in Tab order.
        for (id, next) in [(14, 15), (16, 17)] {
            let mut s = crate::input_tests::requests::open(width, true);
            let row = format!("request row docket-dnc.37.{id}");
            let below = format!("request row docket-dnc.37.{next}");
            let measure = |s: &mut Session| (s.bounds(&row), s.bounds(&below).origin);
            let rest = measure(&mut s);
            let position = s.bounds(&format!("Undo docket-dnc.37.{id}")).center();
            pointer(&mut s, position);
            assert_eq!(rest, measure(&mut s), "hover {row}");
            pointer(&mut s, gpui::point(px(1.), px(1.)));
            s.press(position.x.into(), position.y.into());
            s.release(1., 1.);
            s.draw();
            assert_eq!(rest, measure(&mut s), "focus {row}");
            s.list_key("enter");
            s.bounds(&format!("Moved docket-dnc.37.{id} to Backlog."));
        }
        for (open, row, next, target, copy) in cases {
            let mut s = open(width);
            let measure = |s: &mut Session| (s.bounds(row), s.bounds(next).origin);
            // Reveal is opacity only, so the area's presence is the same at rest and hovered; the
            // bounds checks below are what proves no reflow.
            let rest = measure(&mut s);
            assert!(rest.0.bottom() <= rest.1.y, "{rest:?}");
            let position = s.bounds(target).center();
            pointer(&mut s, position);
            assert_eq!(rest, measure(&mut s), "hover {row} at {width}");
            let button = s.bounds(&format!("Copy number {copy}"));
            pointer(&mut s, button.center());
            assert_eq!(rest, measure(&mut s), "copy {row} at {width}");
            pointer(&mut s, gpui::point(px(1.), px(1.)));
            for _ in 0..60 {
                s.app
                    .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
                    .unwrap();
                s.draw();
                assert_eq!(rest, measure(&mut s), "focus step {row} at {width}");
            }
            assert_eq!(rest, measure(&mut s), "focus {row} at {width}");
        }
    }
}
