use super::{COMPLETE, Model, Session, Write, fs};
use docket_core::{Repository, Role};
use gpui::{MouseMoveEvent, PlatformInput, px};

const CHILD: &str = "docket-dnc.37.17";
const PARENT: &str = "docket-dnc.37";
const TITLE: &str = "Restore the previously selected ticket when reopening a project from a search result on a second display after the original project window has been closed again";
const EPIC: &str =
    "Keep project settings in sync across laptops and shared workstations in different offices.";

pub(super) fn fixture(width: f32) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    for (id, title, priority) in [
        (CHILD, TITLE, 0),
        (PARENT, EPIC, 1),
        ("docket-other", "Other", 3),
        ("docket-last", "Last", 4),
    ] {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("priority: 2", &format!("priority: {priority}"));
        if id == CHILD {
            text = text
                .replace("parent: null", &format!("parent: {PARENT}"))
                .replace("status: open", "status: in_progress");
        } else if id == PARENT {
            text = text.replace("type: task", "type: epic");
        }
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let mut repo = Repository::load(&root).unwrap();
    repo.edit_go(PARENT, true, Some(Role::Owner)).unwrap();
    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    let dates = &mut model.timelines.get_mut(&root).unwrap().dates;
    dates.insert(CHILD.into(), (26, 12));
    dates.insert(PARENT.into(), (12, 2));
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, width, 900.);
    if s.visible("Hide decisions") {
        s.hit("Hide decisions");
    } else if s.visible("Tickets") {
        s.hit("Tickets");
    }
    s.hit("List");
    s
}

#[test]
fn list_sign_geometry() {
    for (width, slot) in [(548., 255.), (658., 365.), (1198., 905.)] {
        let mut s = fixture(width);
        let layouts = s
            .shell
            .update(&mut s.app, |shell, _| shell.selection.list_layouts());
        assert_eq!(layouts.len(), 36);
        let slot = px(slot) - px(7.);
        let priority_x = slot + px(111.);
        let dates_x = slot + px(141.);
        let end = px(width) - px(31.);
        let mut previous = None;
        for (id, cells) in [
            CHILD,
            PARENT,
            "test-1",
            "test-1.1",
            "docket-other",
            "docket-last",
        ]
        .into_iter()
        .zip(layouts.as_chunks::<6>().0)
        {
            let [title, meta, state, priority, age, changed] = cells;
            let row = s.bounds(id);
            assert_eq!(row.size.height, px(44.));
            if let Some(bottom) = previous {
                assert_eq!(row.top(), bottom);
            }
            previous = Some(row.bottom());
            for (cell, edge) in [
                (title, slot),
                (meta, slot),
                (state, priority_x),
                (priority, dates_x),
                (age, end),
                (changed, end),
            ] {
                let rect = cell.bounds();
                assert!(
                    rect.top() >= row.top() && rect.bottom() <= row.bottom(),
                    "{}: {rect:?} outside {row:?}",
                    cell.text()
                );
                let lines = cell.line_layouts();
                let [line] = lines.as_slice() else {
                    panic!("{}", cell.text())
                };
                assert_eq!(line.wrap_boundaries(), []);
                assert!(
                    rect.left() + line.width() + px(8.) <= edge,
                    "{}: {rect:?} vs {edge}",
                    cell.text()
                );
            }
            assert!(title.bounds().bottom() <= meta.bounds().top());
            assert!(age.bounds().bottom() <= changed.bounds().top());
            assert_eq!(title.bounds().left(), px(57.));
            assert_eq!(meta.bounds().left(), px(57.));
            assert_eq!(state.bounds().left(), slot + px(27.));
            assert_eq!(priority.bounds().left(), priority_x);
            assert_eq!(age.bounds().left(), dates_x);
            assert_eq!(changed.bounds().left(), age.bounds().left());
            if id == CHILD {
                assert!(title.text().ends_with('…'));
                assert_eq!(meta.text().ends_with('…'), width < 1198.);
                assert_eq!(state.text(), "Building");
                assert_eq!(changed.text(), "Changed 12d ago");
                assert_eq!(s.bounds(&format!("List sign {id}")).left(), slot);
                check_reveal(&mut s, title, meta, slot, width);
            }
        }
        s.copy_number(PARENT);
    }
}

fn check_reveal(
    s: &mut Session,
    title: &gpui::TextLayout,
    meta: &gpui::TextLayout,
    slot: gpui::Pixels,
    width: f32,
) {
    let reveal = format!("Number area {PARENT}");
    for position in [
        title.bounds().center(),
        gpui::point(
            meta.position_for_index(2).unwrap().x,
            meta.bounds().center().y,
        ),
    ] {
        hover(s, position);
        assert!(!s.visible(&reveal));
    }
    let epic_start = meta
        .position_for_index(format!("{CHILD} · ").len())
        .unwrap()
        .x;
    hover(
        s,
        gpui::point(
            meta.position_for_index(format!("{CHILD} · K").len())
                .unwrap()
                .x,
            meta.bounds().center().y,
        ),
    );
    let overlay = s.bounds(&reveal);
    assert_eq!(overlay.top(), meta.bounds().top());
    assert_eq!(overlay.bottom(), meta.bounds().bottom());
    let button = s.bounds(&format!("Copy number {PARENT}"));
    assert!(button.top() >= overlay.top() && button.bottom() <= overlay.bottom());
    assert!(u32::from(button.right()).saturating_add(8) <= u32::from(slot));
    let parent = s.bounds(&format!("Parent ID {PARENT}"));
    assert!(parent.left() >= overlay.left() && parent.right() <= button.left());
    if width < 600. {
        assert_eq!(overlay.left(), meta.bounds().left());
        assert!(button.size.width < px(30.));
        hover(s, button.center());
        assert!(s.visible("Tooltip Copy number"));
    } else if width < 700. {
        assert!(overlay.left() >= epic_start);
        assert!(button.size.width < px(30.));
        hover(s, button.center());
        assert!(s.visible("Tooltip Copy number"));
    } else {
        assert!(overlay.left() >= epic_start);
        assert!(button.size.width > px(70.));
    }
}

#[test]
fn epic_keyboard_reveal_and_compact_copy() {
    for width in [548., 590., 658., 1198.] {
        let mut s = fixture(width);
        let reveal = format!("Number area {PARENT}");
        for _ in 0..20 {
            s.app
                .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
                .unwrap();
            s.draw();
            if s.visible(&reveal) {
                break;
            }
        }
        let area = s.bounds(&reveal);
        let button = s.bounds(&format!("Copy number {PARENT}"));
        assert_eq!(button.size.width < px(30.), width < 700.);
        assert_eq!(area.left() == px(57.), width < 600.);
        s.list_key("enter");
        assert_eq!(s.clipboard().as_deref(), Some(PARENT));
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.focus_next(cx))
            .unwrap();
        s.draw();
        assert!(!s.visible(&reveal));
    }
}

fn hover(s: &mut Session, position: gpui::Point<gpui::Pixels>) {
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
    s.wait(800);
    s.draw();
}

#[test]
fn list_sign_hover_and_navigation() {
    for width in [548., 658., 1198.] {
        for (id, label) in [(CHILD, "Approved via docket-dnc.37"), (PARENT, "Approved")] {
            let mut s = fixture(width);
            let count = s.bounds("List count");
            let legend = s.bounds("List Approved");
            assert!(legend.left() > count.right() && legend.center().y == count.center().y);
            for other in ["test-1", "test-1.1", "docket-other", "docket-last"] {
                assert!(!s.visible(&format!("List sign {other}")));
            }
            let row = s.bounds(id);
            let sign = s.bounds(&format!("List sign {id}"));
            assert_eq!(sign.size.width, px(15.));
            assert_eq!(sign.center().y, row.center().y);
            let tip = format!("Tooltip {label}");
            assert!(!s.visible(&tip));
            hover(&mut s, sign.center());
            assert!(!s.visible(&format!("Number area {PARENT}")));
            let tooltip = s.bounds(&tip);
            assert!(
                tooltip.right() <= sign.left() && tooltip.left() >= row.left(),
                "{tooltip:?} vs {sign:?}"
            );
            assert!((tooltip.center().y - row.center().y).abs() <= px(1.));
            let layouts = s
                .shell
                .update(&mut s.app, |shell, _| shell.selection.list_layouts());
            for [_, _, state, priority, age, changed] in layouts.as_chunks::<6>().0 {
                for cell in [state, priority, age, changed] {
                    assert!(!cell.bounds().intersects(&tooltip));
                }
            }
            assert_eq!(s.bounds(id), row);
            s.hit(&format!("List sign {id}"));
            assert_eq!(
                s.shell
                    .update(&mut s.app, |shell, _| shell.selected.clone())
                    .as_deref(),
                Some(id)
            );
        }
        let mut s = fixture(width);
        s.hit("Building");
        assert!(!s.visible(CHILD));
        s.hit("Building");
        s.hit("Last change");
        assert!(s.bounds(CHILD).top() > s.bounds(PARENT).top());
    }
}
