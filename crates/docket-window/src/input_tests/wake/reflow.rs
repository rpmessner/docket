use super::{Session, board_fixture, fs, isolated_case, reload_override};
use crate::input_tests::{list_sign, messages, pane_pulls::timeline};
use crate::view::messages::Folder;
use gpui::{MouseMoveEvent, PlatformInput, px};
use std::io::Write;

fn add_ticket(path: std::path::PathBuf, text: &str) {
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn active(width: f32) -> Session {
    let mut s = board_fixture(width, 5);
    s.hit("Active");
    s
}

fn pair(width: f32, source: &str, tab: &str) -> Session {
    let mut s = board_fixture(width, 4);
    let tickets = s.dir.path().join("alpha/tickets");
    for suffix in ["", ".1"] {
        let text = fs::read_to_string(tickets.join(format!("{source}{suffix}.md"))).unwrap();
        add_ticket(
            tickets.join(format!("test-5{suffix}.md")),
            &text.replace(source, "test-5"),
        );
    }
    reload_override(&mut s);
    s.hit(tab);
    s
}

fn finished(width: f32) -> Session {
    pair(width, "test-4", "Finished")
}

fn backlog(width: f32) -> Session {
    pair(width, "test-3", "Backlog tab")
}

fn cards(width: f32) -> Session {
    let mut s = board_fixture(width, 4);
    let tickets = s.dir.path().join("alpha/tickets");
    let task = fs::read_to_string(tickets.join("test-1.1.md")).unwrap();
    for id in ["test-dnc.37.17.1", "test-dnc.37.17.2"] {
        add_ticket(
            tickets.join(format!("{id}.md")),
            &task.replace("test-1.1", id),
        );
    }
    // A closed dependent puts the measured card in review, with a copy control.
    let closed = fs::read_to_string(tickets.join("test-4.1.md")).unwrap();
    add_ticket(
        tickets.join("test-4.2.md"),
        &closed
            .replace("test-4.1", "test-4.2")
            .replace("blocked_by: []", "blocked_by: [test-dnc.37.17.1]"),
    );
    reload_override(&mut s);
    s.hit("tile-test-1");
    s
}

fn approvals(width: f32) -> Session {
    let mut s = board_fixture(width, 5);
    if s.visible("Decisions") {
        s.hit("Decisions");
    }
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s
}

fn timeline(width: f32) -> Session {
    let mut s = timeline::chart(width, 907., false);
    // Timeline acquires its keyboard focus handle in the narrow desk.
    let layout = s.shell.update(&mut s.app, |shell, _| {
        std::mem::replace(&mut shell.desk.layout, crate::desk::State::NarrowTickets)
    });
    s.app
        .update_window(s.handle.into(), |_, w, cx| w.blur(cx))
        .unwrap();
    s.draw();
    s.shell
        .update(&mut s.app, |shell, _| shell.desk.layout = layout);
    s.draw();
    s
}

fn pointer(s: &mut Session, position: gpui::Point<gpui::Pixels>) {
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
}

// Inbox uses an arrow-key cursor rather than a hover-revealed Copy number.
fn mail_reflow(width: f32, folder: Folder, index: usize, down_presses: usize) {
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
    let id = rows[index].id.clone();
    let row = format!("mail {}", rows[index].content.title);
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
        (
            s.bounds(&row),
            s.bounds(&below).origin,
            ["sender", "subject", "time"].map(|cell| s.bounds(&format!("{cell} {id}"))),
        )
    };
    let rest = measure(&mut s);
    assert!(rest.0.bottom() <= rest.1.y);
    for cell in rest.2 {
        pointer(&mut s, cell.center());
        assert_eq!(rest, measure(&mut s), "hover {row} at {width}");
    }
    s.hit(&row);
    assert_eq!(rest, measure(&mut s), "open {row} at {width}");
    pointer(&mut s, gpui::point(px(1.), px(1.)));
    for _ in 0..down_presses {
        s.list_key("down");
    }
    assert_eq!(s.bounds("message cursor"), rest.0);
    assert_eq!(rest, measure(&mut s), "focus {row} at {width}");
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
    assert!(focused(&mut s, "NewKeep"));
}

#[test]
fn row_reflow() {
    if !isolated_case("row_reflow", "input_tests::wake::reflow::row_reflow") {
        return;
    }
    let active: fn(f32) -> Session = active;
    #[rustfmt::skip]
    let cases = [
        // Fixture, measured row, next row, hover target, revealed ticket number.
        (active, "tile-test-1", "tile-test-5", "Reveal number test-1", "test-1"),
        (finished, "tile-test-4", "tile-test-5", "Reveal number test-4", "test-4"),
        (cards, "test-dnc.37.17.1", "test-dnc.37.17.2", "test-dnc.37.17.1", "test-dnc.37.17.1"),
        (approvals, "approval row test-1.1", "approval row test-5.1", "rail test-1.1", "test-1"),
        (backlog, "backlog row test-3.1", "backlog row test-5.1", "rail test-3.1", "test-3"),
        (timeline, "docket-dnc.37", "docket-r8b", "docket-dnc.37", "docket-dnc.37"),
        (list_sign::fixture, "docket-dnc.37.17", "docket-dnc.37", "Epic name docket-dnc.37", "docket-dnc.37"),
    ];
    // Folder, fixture message index, Down presses to focus that row.
    let inbox_rows = [
        (Folder::Inbox, 0, 1), // unread
        (Folder::Inbox, 1, 2), // read
        (Folder::Saved, 6, 1),
        (Folder::Dismissed, 6, 1),
    ];
    for width in [1198., 658.] {
        proposal_reflow(width);
        crate::input_tests::machines::studio::row_reflow(width);
        for (folder, index, presses) in inbox_rows {
            mail_reflow(width, folder, index, presses);
        }
        // Message rows keep their number visible. Exercise both the short and
        // wrapping rows, skipping the locked button in between in Tab order.
        for (id, next, tabs) in [(14, 15, 1), (16, 17, 2)] {
            let mut s = crate::input_tests::requests::open(width, true);
            let row = format!("request row docket-dnc.37.{id}");
            let below = format!("request row docket-dnc.37.{next}");
            let measure = |s: &mut Session| (s.bounds(&row), s.bounds(&below).origin);
            let rest = measure(&mut s);
            let position = s.bounds(&format!("Undo docket-dnc.37.{id}")).center();
            pointer(&mut s, position);
            assert_eq!(rest, measure(&mut s), "hover {row}");
            pointer(&mut s, gpui::point(px(1.), px(1.)));
            for _ in 0..20 {
                s.app
                    .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
                    .unwrap();
                s.draw();
                if s.app
                    .update_window(s.handle.into(), |_, w, _| {
                        w.context_stack().iter().any(|c| c.contains("RequestUndo"))
                    })
                    .unwrap()
                {
                    break;
                }
            }
            if tabs == 2 {
                s.list_key("tab");
            }
            assert_eq!(rest, measure(&mut s), "focus {row}");
            s.list_key("enter");
            s.bounds(&format!("Moved docket-dnc.37.{id} to Backlog."));
        }
        for (open, row, next, target, copy) in cases {
            let mut s = open(width);
            let measure = |s: &mut Session| (s.bounds(row), s.bounds(next).origin);
            let area = format!("Number area {copy}");
            let shown = |s: &mut Session| s.visible(&area) && s.bounds(&area).size.width > px(0.);
            let rest = measure(&mut s);
            assert!(rest.0.bottom() <= rest.1.y, "{rest:?}");
            assert!(!shown(&mut s));
            let position = s.bounds(target).center();
            pointer(&mut s, position);
            assert!(shown(&mut s), "hover {area}");
            assert_eq!(rest, measure(&mut s), "hover {row} at {width}");
            let button = s.bounds(&format!("Copy number {copy}"));
            pointer(&mut s, button.center());
            assert!(shown(&mut s), "copy {row} at {width}");
            assert_eq!(rest, measure(&mut s), "copy {row} at {width}");
            pointer(&mut s, gpui::point(px(1.), px(1.)));
            assert!(!shown(&mut s));
            for _ in 0..60 {
                s.app
                    .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
                    .unwrap();
                s.draw();
                if shown(&mut s) {
                    break;
                }
            }
            assert!(shown(&mut s), "focus {area}");
            assert_eq!(rest, measure(&mut s), "focus {row} at {width}");
        }
    }
}
