use super::*;
use docket_core::Repository;

const DATA: [(&str, &str, &str, [&str; 5]); 6] = [
    (
        "dnc.37",
        "Keep decision history in sync across worktrees when reviewers reopen my project on handoff",
        "brwrd",
        [
            "Restore the selected review after reconnecting to a remote workspace",
            "Keep comments with their original revision",
            "Rebuild the activity index",
            "List the changes that need a second reviewer before the release branch can be merged and keep that list current when a reviewer returns a patch for another pass",
            "Preserve unread markers",
        ],
    ),
    (
        "q4a",
        "Make offline search work across archived projects",
        "wrbdr",
        [
            "Index project notes in the background",
            "Restore saved filters",
            "Include archived replies in search results",
            "Record query timings",
            "Highlight matching words in long titles",
        ],
    ),
    (
        "k6f",
        "Recover interrupted imports without duplicating attachments",
        "brbdd",
        [
            "Retry uploads after a dropped connection",
            "Report partial imports",
            "Skip duplicate files on retry",
            "Store file hashes",
            "Verify download size",
        ],
    ),
    (
        "v2z",
        "Review notifications and quiet hours",
        "rrrdd",
        [
            "Mute alerts during a presentation",
            "Group reminders by project",
            "Preview notification text",
            "Set default hours",
            "Remember time zones",
        ],
    ),
    (
        "m8p",
        "Move release checks into the desktop app",
        "wrrrb",
        [
            "Collect failed checks",
            "Link to the build log",
            "Compare the release with the last tag",
            "Retry cancelled jobs",
            "Refresh the release summary",
        ],
    ),
    (
        "h3j",
        "Keyboard navigation in the project switcher",
        "ddddd",
        [
            "Open search with a shortcut",
            "Cycle through recent projects",
            "Return to the previous tab",
            "Keep focus after closing search",
            "Test keyboard navigation",
        ],
    ),
];
mod breadcrumb;
mod finished_sections;
mod initline;
mod standalone;

fn fixture(width: f32, rows: bool) -> Session {
    sample(width, rows, &DATA, if width > 800. { 987. } else { 894. })
}

type Epic<'a> = (&'a str, &'a str, &'a str, [&'a str; 5]);
fn sample(width: f32, rows: bool, data: &[Epic<'_>], height: f32) -> Session {
    sample_with(width, rows, data, height, |_, text| text)
}

fn sample_with(
    width: f32,
    rows: bool,
    data: &[Epic<'_>],
    height: f32,
    proposal: impl Fn(&str, String) -> String,
) -> Session {
    sample_seeded(width, rows, data, height, proposal, |_| {})
}

fn sample_seeded(
    width: f32,
    rows: bool,
    data: &[Epic<'_>],
    height: f32,
    proposal: impl Fn(&str, String) -> String,
    seed: impl FnOnce(&std::path::Path),
) -> Session {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path().join("docket");
    seed_board(&root, data, proposal, seed);
    session(sandbox, width, height, rows)
}

pub(super) fn albums(root: &std::path::Path) {
    let mut data = DATA;
    data[1].1 = "Make offline search work across archived projects even when a shared drive is unavailable.";
    data[0].2 = "rrwbd";
    data[0].3 = [
        "Restore the selected album",
        "Keep the toolbar on screen",
        "Follow the active display",
        "Restore the zoom level",
        "Save the library layout",
    ];
    seed_board(root, &data, |_, text| text, |_| {});
}

fn seed_board(
    root: &std::path::Path,
    data: &[Epic<'_>],
    proposal: impl Fn(&str, String) -> String,
    seed: impl FnOnce(&std::path::Path),
) {
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    seed(&tickets);
    for (i, (key, title, states, names)) in data.iter().enumerate() {
        let epic = format!("docket-{key}");
        for (j, name) in std::iter::once(title).chain(names).enumerate() {
            let n = j.saturating_add(16);
            let id = if j == 0 {
                epic.clone()
            } else {
                format!("{epic}.{n}")
            };
            let state = states.chars().nth(j.wrapping_sub(1)).unwrap_or('e');
            let mut text = include_str!("../../../docket-core/tests/fixtures/complete.ticket")
                .replace("test-1", &id)
                .replace("Read me", name)
                .replace("2026-12-12", &format!("2026-12-{:02}", i.saturating_add(1)));
            text = proposal(&id, text);
            if j == 0 {
                text = text.replace("type: task", "type: epic");
            } else {
                text = text.replace("parent: null", &format!("parent: {epic}"));
            }
            if state == 'b' {
                text = text.replace("blocked_by: []", &format!("blocked_by: [{epic}.18]"));
            }
            if state == 'w' {
                text = text.replace("status: open", "status: in_progress");
            }
            if state == 'd' {
                text = text
                    .replace("status: open", "status: closed")
                    .replace("closed: null", "closed: 2026-12-10")
                    .replace("close_reason: null", "close_reason: Verified");
            }
            if matches!(state, 'b' | 'w') || (state == 'r' && j % 2 == 0) {
                text = text.replace(
                    "close_reason: null",
                    "close_reason: null\ngo: {by: owner, at: '2026-12-11T01:02:03Z'}",
                );
            }
            fs::File::create_new(tickets.join(format!("{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
    }
}
fn session(sandbox: tempfile::TempDir, width: f32, height: f32, rows: bool) -> Session {
    let root = sandbox.path().join("docket");
    let mut shell = Shell::empty(None);
    let mut model = Model::default();
    let repo = Repository::load(&root).unwrap();
    shell.live = Some(
        repo.list(Some("in_progress"), None)
            .iter()
            .map(|ticket| ticket.id.clone())
            .collect(),
    );
    model.add_repo(repo);
    shell.model = Some(model);
    shell.desk.layout = if width > 800. {
        crate::desk::State::Focused
    } else {
        crate::desk::State::NarrowTickets
    };
    if rows {
        // Compare all six epics without changing the normal map entry rule.
        shell.graph.map.load(2);
    }
    Session::with_shell(shell, sandbox, width, height)
}

#[test]
fn tab_to_next_card() {
    let mut s = fixture(658., true);
    s.list_key("tab");
    s.list_key("tab");
    s.list_key("enter");
    assert_eq!(s.state().selection.as_deref(), Some("docket-q4a.19"));
}

#[test]
fn card_geometry() {
    let [(.., titles), ..] = DATA;
    let [first, _, _, long, _] = titles;
    assert_eq!(long.len(), 160);
    for width in [480., 548., 658., 1198.] {
        let mut s = fixture(width, true);
        for done in [false, true] {
            if done {
                s.hit("Show Done");
            }
            let blocked = s.bounds("docket-dnc.37.17");
            let ready = s.bounds("docket-dnc.37.20");
            assert!(blocked.right() < ready.left());
            for (card, text) in [
                (blocked, "docket-dnc.37.17"),
                (blocked, first),
                (blocked, "Waiting for docket-dnc.37.18"),
                (ready, long),
            ] {
                let layout = s
                    .app
                    .update(|cx| cx.global::<TextTargets>().0.get(text).unwrap().clone());
                for index in 0..=text.len() {
                    let p = layout.position_for_index(index).unwrap();
                    assert!(
                        card.contains(&p),
                        "{width} {text} {index}: {p:?} outside {card:?}"
                    );
                }
                assert!(layout.bounds().bottom() <= card.bottom());
            }
        }
    }
}

fn check_cards(s: &mut Session, done: bool) {
    let mut visible = 0_usize;
    for (key, _, states, _) in DATA {
        for (index, state) in states.chars().enumerate() {
            let id = format!("docket-{key}.{}", index.saturating_add(17));
            if state == 'd' && (!done || (key == "h3j" && index >= 3)) {
                assert!(!s.visible(&id));
                continue;
            }
            let lane = match state {
                'b' => "Blocked (9)",
                'r' if index % 2 == 0 => "Blocked (9)",
                'r' => "Ready (7)",
                'w' => "Building (3)",
                _ => "Done (11)",
            };
            let bounds = s.bounds(&id);
            let header = s.bounds(lane);
            assert!(
                bounds.left() >= header.left() && bounds.right() <= header.right(),
                "{id} {bounds:?} {header:?}"
            );
            visible = visible.saturating_add(1);
        }
    }
    // Core shows only three recent closures per epic, plus View all.
    assert_eq!(visible, if done { 28 } else { 19 });
    assert_eq!(s.visible("View all"), done);
}

#[test]
fn board_filter_checks_match_visible_lanes() {
    use docket_platform::Appearance::{Dark, Light};
    for appearance in [Dark, Light] {
        let mut s = fixture(1198., true);
        s.shell.update(&mut s.app, |shell, _| {
            shell.model.as_mut().unwrap().theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
        });
        s.hit("Show Done");
        assert!(
            !s.visible("Hide Done"),
            "Done is showing, but the button says Hide Done"
        );
        s.bounds("Done (11)");
        s.bounds("docket-dnc.37.21");
        assert_filter_check(&mut s, "Show Done", true);
        assert_filter_check(&mut s, "Blocked only", false);

        s.hit("Show Done");
        s.bounds("Done count (11)");
        assert!(!s.visible("docket-dnc.37.21"));
        assert_filter_check(&mut s, "Show Done", false);
        assert_filter_check(&mut s, "Blocked only", false);

        s.hit("Blocked only");
        s.bounds("Done count (11)");
        s.bounds("docket-dnc.37.17");
        assert!(!s.visible("docket-dnc.37.18"));
        assert!(!s.visible("docket-dnc.37.21"));
        assert_filter_check(&mut s, "Show Done", false);
        assert_filter_check(&mut s, "Blocked only", true);

        s.hit("Blocked only");
        s.bounds("docket-dnc.37.18");
        assert_filter_check(&mut s, "Blocked only", false);
    }
}

fn assert_filter_check(s: &mut Session, label: &str, checked: bool) {
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(5.), px(5.)),
        ..Default::default()
    }));
    s.draw();
    let check = format!("{label} check");
    assert_eq!(s.visible(&check), checked, "{label} checkmark");
    if checked {
        s.assert_ink(&check, |theme| theme.accent);
    } else {
        s.assert_ink(label, crate::theme::Theme::control_border);
    }
}

#[test]
fn board_lanes() {
    for width in [658., 1198.] {
        let mut map = fixture(width, false);
        let mut s = fixture(width, true);
        if let Some(dir) = std::env::var_os("DOCKET_BOARD_SHOTS") {
            map.save_offscreen_fixture(&dir, &format!("map-{width}"));
            s.save_offscreen_fixture(&dir, &format!("rows-{width}"));
        }
        let a = map.bounds("tile-docket-dnc.37");
        let b = map.bounds("tile-docket-q4a");
        assert!(a.bottom() <= b.top(), "{a:?} {b:?}");
        for (key, _, _, _) in DATA {
            map.bounds(&format!("tile-docket-{key}"));
        }
        map.copy_number("docket-dnc.37");
        map.bounds("tile-docket-dnc.37");
        map.hit("Graph");
        map.hit("Epic map");
        assert_eq!(
            map.bounds("tile-docket-dnc.37").top(),
            map.bounds("tile-docket-k6f").top()
        );
        for label in ["Blocked (9)", "Ready (7)", "Building (3)"] {
            s.bounds(label);
        }
        check_cards(&mut s, false);
        s.hit("Blocked only");
        assert!(!s.visible("docket-dnc.37.18"));
        s.bounds("docket-m8p.21");
        s.hit("Blocked only");
        s.hit("Show Done");
        check_cards(&mut s, true);
        s.hit("Show Done");
        s.hit("Epic map");
        s.hit("tile-docket-dnc.37");
        if let Some(dir) = std::env::var_os("DOCKET_BOARD_SHOTS") {
            s.save_offscreen_fixture(dir, &format!("focus-{width}"));
        }
        s.hit("docket-dnc.37.17");
        assert_eq!(s.state().selection.as_deref(), Some("docket-dnc.37.17"));
    }
}
