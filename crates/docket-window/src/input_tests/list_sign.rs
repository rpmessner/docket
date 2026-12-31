use super::{COMPLETE, Model, Request, Session, Write, fs};
use crate::theme::Theme;
use docket_core::Repository;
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
    super::start_card(&root, CHILD);
    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    let dates = model.list_dates.get_mut(&root).unwrap();
    dates.insert(CHILD.into(), (26, 12));
    dates.insert(PARENT.into(), (12, 2));
    shell.model = Some(model);
    shell.live = Some([CHILD.to_owned()].into());
    let mut s = Session::with_shell(shell, dir, width, 900.).on_list();
    if s.visible("Hide decisions") {
        s.hit("Hide decisions");
    } else if s.visible("Tickets") {
        s.hit("Tickets");
    }
    s
}

#[test]
fn list_status_geometry() {
    for width in [548., 658., 1198.] {
        let mut s = fixture(width);
        let layouts = s
            .shell
            .update(&mut s.app, |shell, _| shell.selection.list_layouts());
        let title = layouts
            .iter()
            .find(|cell| {
                cell.text().ends_with('…') && TITLE.starts_with(cell.text().trim_end_matches('…'))
            })
            .unwrap();
        let meta = layouts
            .iter()
            .find(|cell| cell.text().starts_with(&format!("{CHILD} ·")))
            .unwrap();
        let priority = layouts.iter().find(|cell| cell.text() == "P0").unwrap();
        let row = s.bounds(CHILD);
        let state = s.bounds(&format!("List {CHILD} In progress"));
        assert!(title.bounds().bottom() <= meta.bounds().top());
        assert!(row.contains(&state.center()));
        assert!(state.right() <= priority.bounds().left());
        if width >= 1198. {
            assert_eq!(row.size.width, px(920.));
            assert_eq!(row.size.height, px(47.));
            assert!((state.center().y - meta.bounds().center().y).abs() <= px(2.));
            assert_eq!(state.left(), s.bounds("List docket-other Backlog").left());
        } else {
            assert_eq!(row.size.height, px(63.));
            assert_eq!(state.left(), title.bounds().left());
            assert!(state.top() >= meta.bounds().bottom());
        }
        assert!(s.visible(&format!("{PARENT} progress meter")));
        check_reveal(&mut s, title, meta, priority.bounds().left());
        s.copy_number(PARENT);
    }
}

fn check_reveal(
    s: &mut Session,
    title: &gpui::TextLayout,
    meta: &gpui::TextLayout,
    right_limit: gpui::Pixels,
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
    assert!(u32::from(button.right()) <= u32::from(right_limit));
    let parent = s.bounds(&format!("Parent ID {PARENT}"));
    assert!(parent.left() >= overlay.left() && parent.right() <= button.left());
    assert!(overlay.left() >= epic_start || overlay.left() == meta.bounds().left());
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
        assert!(button.left() >= area.left() && button.right() <= area.right());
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
fn list_status_filters_and_navigation() {
    for width in [548., 658., 1198.] {
        let mut s = fixture(width);
        s.click_target("List status menu");
        s.click_target("List status In progress");
        assert!(!s.visible(CHILD));
        s.click_target("List status In progress");
        s.list_key("escape");
        assert!(!s.visible("List status In progress"));
        s.hit("Last change");
        assert!(s.bounds(CHILD).top() > s.bounds(PARENT).top());
        s.type_search(CHILD);
        // The row's text is selectable; open the ticket from its right padding.
        let row = s.bounds(CHILD);
        s.click((row.right() - px(2.)).into(), row.center().y.into());
        assert_eq!(
            s.state().ticket_selection.as_deref(),
            Some(CHILD),
            "{width}px"
        );
    }
}

#[test]
fn list_row_drag_selection() {
    let mut s = fixture(1198.);
    s.check_selectable("In progress", "In");
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.selected.clone()),
        None
    );
    let metadata = s
        .shell
        .update(&mut s.app, |shell, _| shell.selection.list_layouts())
        .into_iter()
        .find(|cell| cell.text().starts_with(&format!("{CHILD} ·")))
        .unwrap();
    s.check_selectable(&metadata.text(), CHILD);
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.selected.clone()),
        None
    );
}

fn shot_ticket_md(
    id: &str,
    title: &str,
    kind: &str,
    status: &str,
    priority: u8,
    parent: Option<&str>,
    blocked_by: &[&str],
) -> String {
    let mut text = COMPLETE
        .replace("id: test-1", &format!("id: {id}"))
        .replace(r#"title: "Read me""#, &format!("title: \"{title}\""))
        .replace("type: task", &format!("type: {kind}"))
        .replace("status: open", &format!("status: {status}"))
        .replace("priority: 2", &format!("priority: {priority}"));
    if let Some(p) = parent {
        text = text.replace("parent: null", &format!("parent: {p}"));
    }
    if !blocked_by.is_empty() {
        let list = blocked_by.join(", ");
        text = text.replace("blocked_by: []", &format!("blocked_by: [{list}]"));
    }
    text
}

type ShotSpec = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    u8,
    Option<&'static str>,
    &'static [&'static str],
    (i32, i32),
);

const SHOT_SPECS: &[ShotSpec] = &[
    (
        "beacon-a1",
        "Desktop updater and release channel",
        "epic",
        "open",
        1,
        None,
        &[],
        (14, 0),
    ),
    (
        "beacon-a1.3",
        "Updater polls the desktop receipt and checks for newer signed release builds",
        "task",
        "in_progress",
        1,
        Some("beacon-a1"),
        &[],
        (4, 0),
    ),
    (
        "beacon-a1.4",
        "Show staged release notes and checksum summary before installing on restart",
        "task",
        "open",
        1,
        Some("beacon-a1"),
        &[],
        (3, 1),
    ),
    (
        "beacon-a1.5",
        "Verify checksum and rollback cleanly when the archive fails to unpack",
        "task",
        "open",
        2,
        Some("beacon-a1"),
        &["beacon-a1.3"],
        (6, 2),
    ),
    (
        "beacon-b2",
        "Offline cache and sync engine",
        "epic",
        "open",
        2,
        None,
        &[],
        (11, 2),
    ),
    (
        "beacon-b2.1",
        "Compact local index segments after idle threshold expires",
        "task",
        "open",
        2,
        Some("beacon-b2"),
        &[],
        (8, 3),
    ),
    (
        "beacon-b2.2",
        "Replay queued writes in timestamp order after reconnect",
        "task",
        "open",
        2,
        Some("beacon-b2"),
        &["beacon-b2.1"],
        (5, 1),
    ),
    (
        "beacon-c7",
        "Export diagnostic bundle with redacted environment variables",
        "task",
        "open",
        2,
        None,
        &[],
        (2, 0),
    ),
    (
        "beacon-d4",
        "Add keyboard shortcut cheat sheet to the help dialog",
        "task",
        "open",
        3,
        None,
        &[],
        (9, 4),
    ),
];

fn shot_session(width: f32, full_width: bool, theme: Theme) -> Session {
    let dir = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
    let mut shell = crate::Shell::empty(Some(crate::journal::Journal(dir.path().to_owned())));
    shell.pulls.path = Some(dir.path().into());

    let root = dir.path().join("beacon");
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();

    for &(id, title, kind, status, priority, parent, blocked_by, _) in SHOT_SPECS {
        let md = shot_ticket_md(id, title, kind, status, priority, parent, blocked_by);
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .unwrap()
            .write_all(md.as_bytes())
            .unwrap();
    }

    for args in [
        vec!["init", "-q"],
        vec!["remote", "add", "origin", "git@github.com:demo/beacon.git"],
    ] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
    }

    for id in ["beacon-a1", "beacon-b2", "beacon-c7"] {
        super::schedule_card(&root, id);
    }

    let mut model = Model {
        theme,
        ..Model::default()
    };
    model.add_repo(Repository::load(&root).unwrap());
    let dates = model.list_dates.get_mut(&root).unwrap();
    for &(id, _, _, _, _, _, _, pair) in SHOT_SPECS {
        dates.insert(id.into(), pair);
    }
    shell.model = Some(model);

    let mut s = Session::with_shell(shell, dir, width, 860.);
    if full_width && s.visible("Hide decisions") {
        s.hit("Hide decisions");
    } else if !full_width && s.visible("Tickets") {
        s.hit("Tickets");
    }
    s.hit("List");
    s
}

#[test]
fn list_rows_shots() {
    let Some(base_dir) = std::env::var_os("DOCKET_LIST_PILL_SHOTS") else {
        return;
    };
    let stage = std::env::var("DOCKET_LIST_PILL_STAGE").unwrap_or_else(|_| "after".into());
    let dir = std::path::Path::new(&base_dir);
    fs::create_dir_all(dir).unwrap();
    let dark = Theme::default()
        .resolve(Some(docket_platform::Appearance::Dark))
        .pinned();
    let light = Theme::default()
        .resolve(Some(docket_platform::Appearance::Light))
        .pinned();

    let cases = [
        ("1198-dark-split", 1198., false, dark),
        ("1198-dark-full", 1198., true, dark),
        ("1198-light-full", 1198., true, light),
        ("658-light-narrow", 658., false, light),
    ];

    for (name, width, full_width, theme) in cases {
        let mut s = shot_session(width, full_width, theme);
        let bytes = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(Request::Shot);
            shell.graph.capture_motion = None;
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        docket_platform::save_capture(&dir.join(format!("{name}-{stage}.png")), &bytes).unwrap();
    }
}
