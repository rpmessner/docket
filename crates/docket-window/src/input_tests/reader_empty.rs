use super::{COMPLETE, Model, Request, Session};
use crate::theme::Theme;
use docket_core::{Repository, Role::Owner};
use docket_platform::Appearance::{self, Dark, Light};
use std::{fs, io::Write, path::Path};

fn write(path: &Path, text: &str) {
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn overwrite(path: &Path, text: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

struct ChildSpec {
    id: &'static str,
    title: &'static str,
    status: &'static str,
    blocked_by: &'static [&'static str],
}

const CHILDREN: &[ChildSpec] = &[
    ChildSpec {
        id: "harbor-4k2.1",
        title: "Shift weekday early ferry to 06:15",
        status: "closed",
        blocked_by: &[],
    },
    ChildSpec {
        id: "harbor-4k2.2",
        title: "Update north pier departure board feed",
        status: "closed",
        blocked_by: &[],
    },
    ChildSpec {
        id: "harbor-4k2.3",
        title: "Sync kiosk cache after schedule publish",
        status: "in_progress",
        blocked_by: &[],
    },
    ChildSpec {
        id: "harbor-4k2.4",
        title: "Add holiday service banner for May long weekend",
        status: "open",
        blocked_by: &["harbor-4k2.3"],
    },
    ChildSpec {
        id: "harbor-4k2.5",
        title: "Verify island berth audio announcements",
        status: "open",
        blocked_by: &[],
    },
];

fn harbor_repo(root: &Path) -> Repository {
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["remote", "add", "origin", "git@github.com:demo/harbor.git"],
    ] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
    }
    write(&root.join("docket.toml"), "prefix='harbor'\n");

    let epic = COMPLETE
        .replace("test-1", "harbor-4k2")
        .replace("Read me", "Summer ferry timetable refresh")
        .replace("type: task", "type: epic")
        .replace("labels: []", "labels: [ferry, timetable]");
    write(&tickets.join("harbor-4k2.md"), &epic);

    for child in CHILDREN {
        let blocked = if child.blocked_by.is_empty() {
            "[]".to_owned()
        } else {
            format!("[{}]", child.blocked_by.join(", "))
        };
        let mut text = COMPLETE
            .replace("test-1", child.id)
            .replace("Read me", child.title)
            .replace("parent: null", "parent: harbor-4k2")
            .replace("status: open", &format!("status: {}", child.status))
            .replace("blocked_by: []", &format!("blocked_by: {blocked}"));
        if child.status == "closed" {
            text = text
                .replace("closed: null", "closed: 2026-12-14")
                .replace("close_reason: null", "close_reason: done");
        }
        write(&tickets.join(format!("{}.md", child.id)), &text);
    }

    let docs = root.join("builds/harbor-4k2");
    fs::create_dir_all(&docs).unwrap();
    write(
        &docs.join("brief.md"),
        "# Brief\n\nRefresh summer timetable.\n",
    );
    write(&docs.join("plan.md"), "# Plan\n\nRoll out pier updates.\n");

    let mut repo = Repository::load(root).unwrap();
    repo.edit_go("harbor-4k2", true, Some(Owner)).unwrap();
    Repository::load(root).unwrap()
}

fn harbor_session(width: f32, appearance: Appearance) -> Session {
    let mut s = Session::sized(width, 720.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let root = s.dir.path().join("harbor");
    let repo = harbor_repo(&root);
    let mut model = Model::default();
    model.limits.global = Some(8);
    model.theme = Theme::default().resolve(Some(appearance)).pinned();
    model.add_repo(repo);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
        shell.terminals.insert(
            "harbor-4k2.3".into(),
            docket_core::herdr::Build {
                terminal: "t5".into(),
                turn: docket_core::herdr::Turn::Error,
                gate: None,
                usage_limit: None,
            },
        );
        cx.notify();
    });
    s.app.run_until_parked();
    s.draw();
    s.hit("List");
    s.draw();
    s.hit("harbor-4k2");
    s.draw();
    s
}

#[test]
fn reader_empty_captures() {
    let Some(dir) = std::env::var_os("DOCKET_READER_EMPTY_SHOTS") else {
        return;
    };
    let prefix = std::env::var("DOCKET_READER_EMPTY_PREFIX").unwrap_or_else(|_| "after".into());
    let dir = std::path::PathBuf::from(dir);
    fs::create_dir_all(&dir).unwrap();
    for (name, width, appearance) in [
        ("1198-dark", 1198., Dark),
        ("1198-light", 1198., Light),
        ("658-dark", 658., Dark),
        ("658-light", 658., Light),
    ] {
        let mut s = harbor_session(width, appearance);
        let bytes = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(Request::Shot);
            shell.graph.capture_motion = None;
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        let path = dir.join(format!("{prefix}-{name}.png"));
        drop(fs::remove_file(&path));
        docket_platform::save_capture(&path, &bytes).unwrap();
    }
}

#[test]
fn empty_blockers_replace_none_sections_with_no_blockers_line() {
    let mut s = harbor_session(1198., Dark);
    let texts = s.app.update(|cx| {
        cx.global::<super::TextTargets>()
            .0
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
    });
    assert!(
        texts.contains("No blockers"),
        "expected muted No blockers line, got {texts:?}"
    );
    assert!(
        texts.contains("Children (5)"),
        "expected Children (5) heading, got {texts:?}"
    );
    assert!(
        texts.contains("Documents (2)"),
        "expected Documents (2) heading, got {texts:?}"
    );
    for omitted in ["Waiting on", "Unblocks", "None"] {
        assert!(
            !texts.contains(omitted),
            "unexpected empty section text {omitted:?} in {texts:?}"
        );
    }
    let viewport = s.bounds("reader viewport");
    let brief = s.bounds("brief.md");
    assert!(
        brief.bottom() <= viewport.bottom(),
        "brief.md {brief:?} should be above the fold in {viewport:?}"
    );
}

fn assert_row_hairlines(s: &mut Session, width: f32, ordered: &[(&str, &str)], sample_x: u32) {
    let png = s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    let theme = s.window_theme();
    let [_, br, bg, bb] = theme.border.to_be_bytes();
    let [_, cr, cg, cb] = theme.chrome.to_be_bytes();
    let blend_45 = |border: u8, chrome: u8| {
        u8::try_from(
            (u32::from(border)
                .saturating_mul(45)
                .saturating_add(u32::from(chrome).saturating_mul(55)))
                / 100,
        )
        .unwrap()
    };
    let expected_divider = [blend_45(br, cr), blend_45(bg, cg), blend_45(bb, cb)];
    for (i, (id, _)) in ordered.iter().enumerate() {
        let row_bounds = s.bounds(&format!("Children {id}"));
        let y = u32::from(row_bounds.bottom().round());
        let px_rgb = frame.get_pixel(sample_x, y).0;
        let matches_divider = px_rgb
            .iter()
            .zip(expected_divider)
            .all(|(&actual, expected)| actual.abs_diff(expected) <= 2);
        if i < ordered.len().saturating_sub(1) {
            assert!(
                matches_divider,
                "width={width}: expected hairline below row {i} ({id}) at ({sample_x},{y}), got {px_rgb:?} vs {expected_divider:?}"
            );
        } else {
            assert!(
                !matches_divider,
                "width={width}: unexpected hairline below last row {i} ({id}) at ({sample_x},{y})"
            );
        }
    }
}

#[test]
fn child_rows_align_titles_with_a_shared_status_column() {
    use gpui::px;

    for width in [1198., 658.] {
        let mut s = harbor_session(width, Dark);
        let texts = s.app.update(|cx| {
            cx.global::<super::TextTargets>()
                .0
                .keys()
                .cloned()
                .collect::<std::collections::BTreeSet<_>>()
        });
        for legacy in ["· in progress ·", "· open ·", "· closed ·"] {
            assert!(
                !texts.contains(legacy),
                "width={width}: legacy inline status {legacy:?} should be replaced by pills"
            );
        }

        let ordered = [
            ("harbor-4k2.3", "Sync kiosk cache after schedule publish"),
            (
                "harbor-4k2.4",
                "Add holiday service banner for May long weekend",
            ),
            ("harbor-4k2.5", "Verify island berth audio announcements"),
            ("harbor-4k2.1", "Shift weekday early ferry to 06:15"),
            ("harbor-4k2.2", "Update north pier departure board feed"),
        ];
        let pills: Vec<_> = ordered
            .iter()
            .map(|(id, _)| s.bounds(&format!("Children {id} status")))
            .collect();
        let badge_axis = pills[0].left();
        for (i, pill) in pills.iter().enumerate() {
            assert!(
                (pill.left() - badge_axis).abs() <= px(1.),
                "width={width}: pill {i} left {:?} drifted from {badge_axis:?}",
                pill.left()
            );
        }

        let heading_left = s.app.update(|cx| {
            cx.global::<super::TextTargets>().0["Children (5)"]
                .bounds()
                .left()
        });
        let title_bounds: Vec<_> = ordered
            .iter()
            .map(|(id, _)| s.bounds(&format!("Children {id} title")))
            .collect();
        let row0 = s.bounds("Children harbor-4k2.3");
        let viewport = s.bounds("reader viewport");
        // Row aligns flush with Children (5) and stays inside the viewport without clipping.
        assert!(
            (row0.left() - heading_left).abs() <= px(1.),
            "width={width}: row left {:?} should align flush with heading {heading_left:?}",
            row0.left()
        );
        assert!(
            row0.left() >= viewport.left() && row0.right() <= viewport.right(),
            "width={width}: row {row0:?} should stay inside viewport {viewport:?}"
        );
        let axis = title_bounds[0].left();
        for (i, title) in title_bounds.iter().enumerate() {
            assert!(
                (title.left() - axis).abs() <= px(1.),
                "width={width}: child {i} title left {:?} drifted from axis {axis:?}",
                title.left()
            );
            assert!(
                title.right() <= pills[i].left(),
                "width={width}: child {i} title {title:?} overlaps pill {:?}",
                pills[i]
            );
        }

        // Hairline dividers (t.border @ 45% over t.chrome) appear between rows, not after the last.
        let sample_x = u32::from(row0.left()).saturating_add(40);
        assert_row_hairlines(&mut s, width, &ordered, sample_x);

        s.assert_ink("Children harbor-4k2.3 Stuck", |t| t.wash(t.needs_you, 15));
        s.assert_ink("Children harbor-4k2.4 Blocked", |t| t.wash(t.colors[2], 15));
        s.assert_ink("Children harbor-4k2.5 On deck", |t| t.wash(t.colors[1], 15));
        s.assert_ink("Children harbor-4k2.1 Done", |t| t.wash(t.closed, 15));

        // Dragging across a child title copies text without navigating away.
        let start = s.text_at("Shift weekday early ferry to 06:15", 0);
        let end = s.text_at("Shift weekday early ferry to 06:15", 5);
        s.select_text(start, end);
        assert_eq!(s.copied().as_deref(), Some("Shift"));
        assert_eq!(s.state().ticket_selection.as_deref(), Some("harbor-4k2"));

        // Clicking a child row opens that child ticket.
        s.hit("Children harbor-4k2.3");
        assert_eq!(s.state().ticket_selection.as_deref(), Some("harbor-4k2.3"));
    }
}

#[test]
fn reader_footer_aligns_actions_right_with_uniform_gap() {
    use gpui::px;

    // A wide single-pane reader fits the actions in one flush-right cluster.
    {
        let mut s = harbor_session(760., Dark);
        let footer = s.bounds("reader footer");
        let status = s.bounds("reader Approved");
        let chat = s.bounds("Chat about this");
        let park = s.bounds("Move to Backlog");
        let menu = s.bounds("Approval");
        let pause = s.bounds("Pause");
        let first = s.bounds("Do first");

        assert!(status.right() < chat.left());
        assert!((chat.center().y - park.center().y).abs() <= px(1.));
        assert!((park.center().y - menu.center().y).abs() <= px(1.));
        // hit! measures inside each button's 1px border, so an 8px gap_2 reads as 10px.
        let gap_chat_park = park.left() - chat.right();
        let gap_park_menu = menu.left() - park.right();
        assert!(
            (gap_chat_park - gap_park_menu).abs() <= px(1.),
            "760px: uneven gaps around Chat ({gap_chat_park:?}) vs Approval ({gap_park_menu:?})"
        );
        assert!(
            (gap_chat_park - px(10.)).abs() <= px(1.),
            "760px: expected 8px gap (+2px borders = 10px), got {gap_chat_park:?}"
        );
        assert!((pause.center().y - menu.center().y).abs() <= px(1.));
        assert!((pause.left() - menu.right() - gap_park_menu).abs() <= px(1.));
        assert!((first.center().y - pause.center().y).abs() <= px(1.));
        assert!((first.left() - pause.right() - gap_park_menu).abs() <= px(1.));
        assert!((footer.right() - first.right() - px(17.)).abs() <= px(1.));
    }

    // 1198px split reader: Do first fits beside Chat without adding a third row.
    {
        let mut s = harbor_session(1198., Dark);
        let footer = s.bounds("reader footer");
        let status = s.bounds("reader Approved");
        let chat = s.bounds("Chat about this");
        let park = s.bounds("Move to Backlog");
        let menu = s.bounds("Approval");
        let pause = s.bounds("Pause");
        let first = s.bounds("Do first");

        assert!(status.right() < chat.left());
        assert!((status.center().y - chat.center().y).abs() <= px(1.));
        assert!(chat.right() <= first.left());
        assert!((chat.center().y - first.center().y).abs() <= px(1.));
        assert!(first.bottom() <= park.top());
        assert!((park.center().y - menu.center().y).abs() <= px(1.));
        assert!((pause.center().y - menu.center().y).abs() <= px(1.));
        assert!(
            (pause.right() - first.right()).abs() <= px(1.),
            "1198px: Pause {pause:?} should share right edge with Do first {first:?}"
        );
        assert!(
            (footer.right() - first.right() - px(11.)).abs() <= px(1.),
            "1198px: Do first {first:?} should align flush right inside footer {footer:?}"
        );
        assert!(
            (menu.left() - park.right() - px(10.)).abs() <= px(1.),
            "1198px: Move to Backlog {park:?} and Approval {menu:?} should have 8px gap (+2px borders)"
        );
        assert!(
            menu.size.width >= px(130.),
            "1198px: Approval should keep standard 132px width, got {:?}",
            menu.size.width
        );
    }
}

#[test]
fn partial_blockers_owner_hold_and_unavailable_foreign_blocker() {
    let mut s = harbor_session(1198., Dark);
    let read_texts = |s: &mut Session| {
        s.app
            .update(|cx| cx.default_global::<super::TextTargets>().0.clear());
        s.draw();
        s.app.update(|cx| {
            cx.global::<super::TextTargets>()
                .0
                .keys()
                .cloned()
                .collect::<std::collections::BTreeSet<_>>()
        })
    };

    // harbor-4k2.4 has Waiting on (harbor-4k2.3) and empty Unblocks.
    s.hit("Children harbor-4k2.4");
    let waiting_only = read_texts(&mut s);
    assert!(waiting_only.contains("Waiting on (1)"), "{waiting_only:?}");
    assert!(!waiting_only.contains("Unblocks"), "{waiting_only:?}");
    assert!(!waiting_only.contains("No blockers"), "{waiting_only:?}");
    assert!(s.visible("Waiting on harbor-4k2.3 status"));

    // Click Waiting on harbor-4k2.3 -> harbor-4k2.3 has Unblocks (harbor-4k2.4) and empty Waiting on.
    s.hit("Waiting on harbor-4k2.3");
    let unblocks_only = read_texts(&mut s);
    assert!(unblocks_only.contains("Unblocks (1)"), "{unblocks_only:?}");
    assert!(!unblocks_only.contains("Waiting on"), "{unblocks_only:?}");
    assert!(!unblocks_only.contains("No blockers"), "{unblocks_only:?}");
    assert!(s.visible("Unblocks harbor-4k2.4 status"));

    // Owner hold on harbor-4k2.5 (no blockers) omits "No blockers".
    let root = s.dir.path().join("harbor");
    let repo = Repository::load(&root).unwrap();
    repo.hold(
        "harbor-4k2.5",
        "Play the boarding chime on Pier 3 and confirm the announcement is audible on the deck.",
        "owner",
        "t99",
        &[],
    )
    .unwrap();
    let held_repo = Repository::load(&root).unwrap();
    assert!(held_repo.owner_hold("harbor-4k2.5", None).is_some());
    s.shell.update(&mut s.app, |shell, cx| {
        if let Some(model) = shell.model.as_mut() {
            model.repos.clear();
            model.add_repo(held_repo);
        }
        shell.refresh_drawer();
        cx.notify();
    });
    s.draw();
    s.hit("harbor-4k2.5");
    let held = read_texts(&mut s);
    assert!(!held.contains("No blockers"), "{held:?}");
    assert!(!held.contains("Waiting on"), "{held:?}");
    assert!(!held.contains("Unblocks"), "{held:?}");

    // Foreign unavailable blocker renders "{label} · unavailable" under Waiting on (1).
    let ticket_path = root.join("tickets/harbor-4k2.5.md");
    let text = fs::read_to_string(&ticket_path)
        .unwrap()
        .replace("blocked_by: []", "blocked_by: [dock-9]");
    overwrite(&ticket_path, &text);
    let reloaded = Repository::load(&root).unwrap();
    s.shell.update(&mut s.app, |shell, cx| {
        if let Some(model) = shell.model.as_mut() {
            model.repos.clear();
            model.add_repo(reloaded);
        }
        shell.refresh_drawer();
        cx.notify();
    });
    s.draw();
    let foreign = read_texts(&mut s);
    assert!(foreign.contains("Waiting on (1)"), "{foreign:?}");
    assert!(
        foreign.contains("unresolved · dock-9 · unavailable"),
        "{foreign:?}"
    );
    assert!(!foreign.contains("No blockers"), "{foreign:?}");

    // Deferred child renders the muted "deferred" pill.
    let deferred_path = root.join("tickets/harbor-4k2.5.md");
    let deferred_text = fs::read_to_string(&deferred_path)
        .unwrap()
        .replace("status: open", "status: deferred");
    overwrite(&deferred_path, &deferred_text);
    let reloaded = Repository::load(&root).unwrap();
    s.shell.update(&mut s.app, |shell, cx| {
        if let Some(model) = shell.model.as_mut() {
            model.repos.clear();
            model.add_repo(reloaded);
        }
        shell.refresh_drawer();
        cx.notify();
    });
    s.draw();
    s.hit("harbor-4k2");
    s.assert_ink("Children harbor-4k2.5 status", |t| t.wash(t.muted, 15));
}

#[test]
fn reader_footer_handles_inherited_approval_and_locked_build() {
    use gpui::px;

    // Inherited approval ("Approved through epic harbor-4k2") stays inside footer at 658px and 1198px.
    for width in [658., 1198.] {
        let mut s = harbor_session(width, Dark);
        s.hit("Children harbor-4k2.5");
        let footer = s.bounds("reader footer");
        let receipt = s.bounds("reader Approved through epic harbor-4k2");
        let chat = s.bounds("Chat about this");
        let park = s.bounds("Move to Backlog");
        let menu = s.bounds("Approval");
        let pause = s.bounds("Pause");
        let first = s.bounds("Do first");
        for cell in [receipt, chat, park, menu, pause, first] {
            assert!(
                footer.left() <= cell.left()
                    && cell.right() <= footer.right()
                    && footer.top() <= cell.top()
                    && cell.bottom() <= footer.bottom(),
                "width={width}: {cell:?} escaped footer {footer:?}"
            );
        }
        assert!(park.right() <= menu.left());
        assert!((park.center().y - menu.center().y).abs() <= px(1.));
        assert!(
            (footer.right() - first.right() - px(if width < 800. { 17. } else { 11. })).abs()
                <= px(1.),
            "width={width}: Do first {first:?} not flush right in {footer:?}"
        );
    }

    // Locked during build keeps lock notice and flush-right actions inside footer.
    let mut s = harbor_session(1198., Dark);
    let mut builds = docket_core::herdr::Snapshot::default();
    builds.builds = vec!["harbor-4k2".into()];
    s.shell.update(&mut s.app, |shell, cx| {
        shell.set_builds(Ok(builds));
        cx.notify();
    });
    s.draw();
    let footer = s.bounds("reader footer");
    let lock = s.bounds("Both actions are locked during a build.");
    let first = s.bounds("Do first");
    assert!(footer.left() <= lock.left() && lock.right() <= footer.right());
    assert!(footer.top() <= lock.top() && lock.bottom() <= footer.bottom());
    assert!((footer.right() - first.right() - px(11.)).abs() <= px(1.));
}
