use super::{Session, isolated_case, reload, start_card};
use crate::input_tests::messages;
use crate::view::messages::Folder;
use gpui::{MouseMoveEvent, PlatformInput, px};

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

fn list(width: f32) -> Session {
    let mut s = Session::sized(width, 900.);
    let root = s.dir.path().join("alpha");
    docket_core::Repository::write(&root, |repo| {
        let mut child = repo.get("test-1.1").unwrap().clone();
        child.priority = 0;
        child.title = "Restore a project from a search result on a second display".into();
        Ok(child)
    })
    .unwrap();
    start_card(&root, "test-1.1");
    reload(&mut s, None);
    s.hit("List");
    s
}

#[test]
fn row_reflow() {
    if !isolated_case("row_reflow", "input_tests::wake::reflow::row_reflow") {
        return;
    }

    let inbox_rows = [
        (Folder::Inbox, 0),
        (Folder::Inbox, 1),
        (Folder::Saved, 6),
        (Folder::Dismissed, 6),
    ];
    for width in [1198., 658.] {
        for (folder, index) in inbox_rows {
            mail_reflow(width, folder, index);
        }
        let mut s = list(width);
        let row = "test-1.1";
        let measure = |s: &mut Session| (s.bounds(row), s.bounds("test-1").origin);
        // Revealing the number on hover or focus should not move either row.
        let rest = measure(&mut s);
        assert!(rest.0.bottom() <= rest.1.y, "{rest:?}");
        let position = s.bounds("Epic name test-1").center();
        pointer(&mut s, position);
        assert_eq!(rest, measure(&mut s), "hover {row} at {width}");
        let button = s.bounds("Copy number test-1");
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
    }
}
