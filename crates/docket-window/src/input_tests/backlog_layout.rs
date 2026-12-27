use super::{COMPLETE, Model, Session};
use docket_core::Repository;
use docket_platform::Appearance::{self, Dark, Light};
use gpui::px;
use std::{fs, io::Write, path::Path};

struct RowSeed {
    id: &'static str,
    title: &'static str,
    parent: Option<&'static str>,
    date: &'static str,
    reason: &'static str,
}

fn put(path: impl AsRef<Path>, text: &str) {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn init_repo(root: &Path, prefix: &str) {
    fs::create_dir_all(root.join("tickets")).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    put(root.join("docket.toml"), &format!("prefix='{prefix}'\n"));
}

fn seed_kept_repo(
    root: &Path,
    prefix: &str,
    epic_id: &str,
    epic_title: &str,
    rows: &[RowSeed],
) -> Repository {
    init_repo(root, prefix);
    let tickets = root.join("tickets");
    let epic = COMPLETE
        .replace("test-1", epic_id)
        .replace("Read me", epic_title)
        .replace("type: task", "type: epic");
    put(tickets.join(format!("{epic_id}.md")), &epic);

    for row in rows {
        let mut text = COMPLETE
            .replace("test-1", row.id)
            .replace("Read me", row.title)
            .replace("status: open", "status: deferred");
        if let Some(parent) = row.parent {
            text = text.replace("parent: null", &format!("parent: {parent}"));
        }
        let body = format!(
            "{text}\n## Notes\n- {} owner: Backlog: {}\n",
            row.date, row.reason
        );
        put(tickets.join(format!("{}.md", row.id)), &body);
    }

    let go = root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    put(
        go.join(epic_id),
        r#"{"by":"owner","at":"2026-12-10T12:00:00Z"}"#,
    );

    Repository::load(root).unwrap()
}

fn harbour_and_lantern(base: &Path, appearance: Appearance) -> Model {
    let harbour_root = base.join("harbour");
    let lantern_root = base.join("lantern");
    let harbour = seed_kept_repo(
        &harbour_root,
        "harbour",
        "harbour-1",
        "Night ferry schedule",
        &[
            RowSeed {
                id: "harbour-12",
                title: "Add tide table caching for offline crossings",
                parent: None,
                date: "2026-12-10",
                reason: "Wait for the winter timetable feed.",
            },
            RowSeed {
                id: "harbour-1.4",
                title: "Warn when departure crosses midnight",
                parent: Some("harbour-1"),
                date: "2026-12-11",
                reason: "Check with the dock master on late sailings.",
            },
        ],
    );
    let lantern = seed_kept_repo(
        &lantern_root,
        "lantern",
        "lantern-2",
        "Offline field notes",
        &[
            RowSeed {
                id: "lantern-4",
                title: "Export compass bearings as GPX tracks",
                parent: None,
                date: "2026-12-12",
                reason: "Needs field check on the north ridge.",
            },
            RowSeed {
                id: "lantern-2.1",
                title: "Sync voice memos after signal returns",
                parent: Some("lantern-2"),
                date: "2026-12-13",
                reason: "Parked until storage quota is settled.",
            },
        ],
    );

    let mut model = Model::default();
    model.add_repo(harbour);
    model.add_repo(lantern);
    model.routing.repos.push(harbour_root);
    model.routing.repos.push(lantern_root);
    model.theme = crate::theme::Theme::default()
        .resolve(Some(appearance))
        .pinned();
    model
}

fn open_backlog(width: f32, appearance: Appearance, all_projects: bool) -> Session {
    let mut s = Session::sized(width, 1500.);
    let model = harbour_and_lantern(s.dir.path(), appearance);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model = Some(model);
        shell.scale = 1.;
        cx.notify();
    });
    s.app.run_until_parked();
    s.draw();

    if all_projects {
        s.hit("Project picker");
        s.hit("All projects");
    }
    if width < 800. {
        s.hit("Tickets");
    }
    s.hit("Backlog tab");
    s.draw();
    s
}

fn assert_fill(session: &mut Session, name: &str, frame: &image::RgbaImage, color: u32) {
    let bounds = session.bounds(name);
    let width = session
        .shell
        .update(&mut session.app, |shell, _| u32::from(shell.size.width));
    let px_coord = |p: gpui::Pixels| {
        u32::from(p)
            .saturating_mul(frame.width())
            .checked_div(width)
            .unwrap()
    };
    let inset = px_coord(px(8.));
    let px_x = px_coord(bounds.left()).saturating_add(inset);
    let px_y = px_coord(bounds.top()).saturating_add(inset);
    let [_, r, g, b] = color.to_be_bytes();
    assert_eq!(
        frame.get_pixel(px_x, px_y).0[..3],
        [r, g, b],
        "{name} interior fill at ({px_x}, {px_y}) expected {r:02x}{g:02x}{b:02x}"
    );
}

#[test]
fn quiet_close_aligns_standalone_and_epic_child_rows() {
    for width in [658., 1198.] {
        for appearance in [Dark, Light] {
            for all_projects in [false, true] {
                let mut s = open_backlog(width, appearance, all_projects);
                let theme = s.window_theme();
                let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
                let frame = image::load_from_memory(&png).unwrap().into_rgba8();

                let rows: &[(&str, bool)] = if all_projects {
                    &[
                        ("harbour-12", false),
                        ("harbour-1.4", true),
                        ("lantern-4", false),
                        ("lantern-2.1", true),
                    ]
                } else {
                    &[("harbour-12", false), ("harbour-1.4", true)]
                };

                let mut rail = None;
                for &(id, is_child) in rows {
                    let meta = s.bounds(&format!("backlog meta {id}"));
                    let title = s.bounds(&format!("read backlog {id}"));
                    let approve_name = format!("backlog Approve {id}");
                    let close_name = format!("backlog Close as stale {id}");
                    let approve = s.bounds(&approve_name);
                    let close = s.bounds(&close_name);

                    // `hit!` measures inside the border: keys are 156×32 with a 3px bottom;
                    // the quiet close link still has a 1px border on each side.
                    let top_action = if is_child {
                        let epic_name = format!("backlog Use epic approval {id}");
                        let epic = s.bounds(&epic_name);
                        assert_eq!(epic.size.width, px(154.), "{id} epic width");
                        assert_eq!(epic.size.height, px(28.), "{id} epic interior height");
                        assert_eq!(approve.size.width, px(154.), "{id} approve width");
                        assert_eq!(approve.size.height, px(28.), "{id} approve interior height");
                        assert_eq!(epic.left(), approve.left(), "{id} epic/approve left");
                        assert_eq!(
                            epic.bottom() + px(10.),
                            approve.top(),
                            "{id} epic/approve gap"
                        );
                        assert_fill(&mut s, &epic_name, &frame, theme.accent);
                        assert_fill(&mut s, &approve_name, &frame, theme.surface);
                        s.assert_frame_no_ink(&approve_name, &frame, theme.accent);
                        epic
                    } else {
                        assert_eq!(approve.size.width, px(154.), "{id} approve width");
                        assert_eq!(approve.size.height, px(28.), "{id} approve interior height");
                        assert_fill(&mut s, &approve_name, &frame, theme.accent);
                        approve
                    };

                    // Top-aligned right-hand column across every row.
                    assert_eq!(
                        top_action.top(),
                        meta.top() + px(1.),
                        "{id} top-aligned with meta"
                    );
                    assert!(title.right() + px(16.) <= top_action.left(), "{id} gutter");
                    assert!(top_action.right() < px(width), "{id} fits width");
                    let (rail_left, rail_right) =
                        *rail.get_or_insert((top_action.left(), top_action.right()));
                    assert_eq!(top_action.left(), rail_left, "{id} shared left rail");
                    assert_eq!(top_action.right(), rail_right, "{id} shared right rail");

                    // Close as stale sits below approvals as a quiet underlined link.
                    assert_eq!(close.left(), top_action.left(), "{id} close left");
                    assert_eq!(close.size.width, px(154.), "{id} close width");
                    assert_eq!(close.size.height, px(24.), "{id} close height");
                    assert_eq!(approve.bottom() + px(12.), close.top(), "{id} close gap");
                    assert_fill(&mut s, &close_name, &frame, theme.background);
                    s.assert_frame_no_ink(&close_name, &frame, theme.accent);
                    s.assert_frame_ink(&close_name, &frame, theme.muted);
                }
            }
        }
    }
}

fn open_variant_backlog() -> Session {
    let mut s = Session::sized(1198., 1100.);
    let base = s.dir.path().to_owned();
    let root = base.join("harbour");
    drop(seed_kept_repo(
        &root,
        "harbour",
        "harbour-1",
        "Night ferry schedule",
        &[RowSeed {
            id: "harbour-12",
            title: "Add tide table caching for offline crossings",
            parent: None,
            date: "2026-12-10",
            reason: "Wait for the winter timetable feed.",
        }],
    ));
    let tickets = root.join("tickets");
    let incomplete = COMPLETE
        .replace("test-1", "harbour-1.5")
        .replace("Read me", "Check ramp clearance at low tide")
        .replace("status: open", "status: deferred")
        .replace("parent: null", "parent: harbour-1")
        .replace("## For you", "Summary");
    put(
        tickets.join("harbour-1.5.md"),
        &format!("{incomplete}\n## Notes\n- 2026-12-11 owner: Backlog: Needs survey.\n"),
    );
    let fresh = COMPLETE
        .replace("test-1", "harbour-13")
        .replace("Read me", "Show ferry dock number on tickets")
        .replace("status: open", "status: deferred");
    put(tickets.join("harbour-13.md"), &fresh);
    let new_epic = COMPLETE
        .replace("test-1", "harbour-3")
        .replace("Read me", "Harbour radio alerts")
        .replace("type: task", "type: epic")
        .replace("status: open", "status: deferred");
    put(tickets.join("harbour-3.md"), &new_epic);
    let new_child = COMPLETE
        .replace("test-1", "harbour-3.1")
        .replace("Read me", "Relay gale warnings to skippers")
        .replace("parent: null", "parent: harbour-3")
        .replace("status: open", "status: deferred");
    put(tickets.join("harbour-3.1.md"), &new_child);

    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    model.routing.repos.push(root);
    model.theme = crate::theme::Theme::default().resolve(Some(Dark)).pinned();
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model = Some(model);
        shell.scale = 1.;
        cx.notify();
    });
    s.app.run_until_parked();
    s.draw();
    s.hit("Backlog tab");
    s.draw();
    s
}

#[test]
fn new_locked_and_confirming_rows_share_the_backlog_right_column() {
    let mut s = open_variant_backlog();
    let theme = s.window_theme();
    let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
    let frame = image::load_from_memory(&png).unwrap().into_rgba8();

    let kept_approve = s.bounds("backlog Approve harbour-12");
    let rail_left = kept_approve.left();
    let rail_right = kept_approve.right();

    // New, not decided standalone row shares the exact right rail with primary Approve + secondary Keep in Backlog.
    let new_approve = s.bounds("Approve harbour-13");
    let new_keep = s.bounds("Keep in Backlog harbour-13");
    assert_eq!(new_approve.left(), rail_left, "new approve rail left");
    assert_eq!(new_approve.right(), rail_right, "new approve rail right");
    assert_eq!(new_approve.size.width, px(154.), "new approve width");
    assert_eq!(
        new_approve.size.height,
        px(28.),
        "new approve interior height"
    );
    assert_eq!(new_keep.left(), rail_left, "new keep rail left");
    assert_eq!(new_keep.size.width, px(154.), "new keep width");
    assert_eq!(new_keep.size.height, px(28.), "new keep interior height");
    assert_eq!(
        new_approve.bottom() + px(10.),
        new_keep.top(),
        "new approve/keep vertical gap"
    );
    assert_fill(&mut s, "Approve harbour-13", &frame, theme.accent);
    assert_fill(&mut s, "Keep in Backlog harbour-13", &frame, theme.surface);
    s.assert_frame_no_ink("Keep in Backlog harbour-13", &frame, theme.accent);

    // New, not decided epic row shares the exact right rail.
    let epic_approve = s.bounds("Approve epic + 1 harbour-3");
    let epic_keep = s.bounds("Keep in Backlog harbour-3");
    assert_eq!(epic_approve.left(), rail_left, "new epic rail left");
    assert_eq!(epic_approve.size.width, px(154.), "new epic width");
    assert_eq!(epic_keep.left(), rail_left, "new epic keep left");
    assert_eq!(epic_keep.size.width, px(154.), "new epic keep width");
    assert_eq!(
        epic_approve.bottom() + px(10.),
        epic_keep.top(),
        "new epic vertical gap"
    );

    // Incomplete proposal locked row shares the exact right rail with locked controls above quiet Close as stale.
    let locked_epic = s.bounds("backlog Use epic approval harbour-1.5");
    let locked_approve = s.bounds("backlog Approve harbour-1.5");
    let locked_close = s.bounds("backlog Close as stale harbour-1.5");
    assert_eq!(locked_epic.left(), rail_left, "locked epic rail left");
    assert_eq!(locked_epic.size.width, px(154.), "locked epic width");
    assert_eq!(
        locked_epic.size.height,
        px(28.),
        "locked epic interior height"
    );
    assert_eq!(locked_approve.left(), rail_left, "locked approve rail left");
    assert_eq!(locked_approve.size.width, px(154.), "locked approve width");
    assert_eq!(
        locked_approve.size.height,
        px(28.),
        "locked approve interior height"
    );
    assert_eq!(
        locked_epic.bottom() + px(10.),
        locked_approve.top(),
        "locked epic/approve gap"
    );
    assert_eq!(locked_close.left(), rail_left, "locked close rail left");
    assert_eq!(locked_close.size.width, px(154.), "locked close width");
    assert_eq!(locked_close.size.height, px(24.), "locked close height");
    assert_eq!(
        locked_approve.bottom() + px(12.),
        locked_close.top(),
        "locked approve/close gap"
    );
    s.assert_frame_ink(
        "backlog Use epic approval harbour-1.5",
        &frame,
        theme.needs_you,
    );
    s.assert_frame_no_ink(
        "backlog Use epic approval harbour-1.5",
        &frame,
        theme.accent,
    );

    // Confirming close keeps Cancel and Confirm close inside the same right rail.
    s.hit("backlog Close as stale harbour-12");
    s.draw();
    let cancel = s.bounds("backlog Cancel harbour-12");
    let confirm = s.bounds("backlog Confirm close harbour-12");
    assert_eq!(cancel.left(), rail_left, "cancel rail left");
    assert_eq!(cancel.size.width, px(154.), "cancel width");
    assert_eq!(cancel.size.height, px(28.), "cancel interior height");
    assert_eq!(confirm.left(), rail_left, "confirm rail left");
    assert_eq!(confirm.size.width, px(154.), "confirm width");
    assert_eq!(confirm.size.height, px(28.), "confirm interior height");
    assert_eq!(
        cancel.bottom() + px(10.),
        confirm.top(),
        "cancel/confirm gap"
    );
    s.hit("backlog Cancel harbour-12");
    s.draw();
    assert!(s.visible("backlog Approve harbour-12"));
}

#[test]
fn backlog_quiet_close_captures() {
    let Some(dir) = std::env::var_os("DOCKET_BACKLOG_SHOTS") else {
        return;
    };
    let suffix = std::env::var("DOCKET_BACKLOG_SHOT_SUFFIX").unwrap_or_else(|_| "after".to_owned());
    let root = std::path::PathBuf::from(dir);
    fs::create_dir_all(&root).unwrap();

    for width in [1198., 658.] {
        for (theme_name, appearance) in [("dark", Dark), ("light", Light)] {
            let mut s = open_backlog(width, appearance, true);
            assert!(s.visible("backlog Approve harbour-12"));
            assert!(s.visible("backlog Use epic approval harbour-1.4"));
            assert!(s.visible("backlog Approve lantern-4"));
            assert!(s.visible("backlog Use epic approval lantern-2.1"));

            let bytes = s.shell.update(&mut s.app, |shell, cx| {
                shell.scale = 1.;
                shell.graph.capture_motion = Some(cx.reduce_motion());
                let (reply, bytes) = shell.request(docket_wire::Request::Shot);
                shell.graph.capture_motion = None;
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            let file = format!("{width:.0}-{theme_name}-{suffix}.png");
            docket_platform::save_capture(&root.join(file), &bytes).unwrap();
        }
    }
}
