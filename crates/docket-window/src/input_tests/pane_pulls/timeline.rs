use super::*;
use jiff::ToSpan;

const LONG: &str = "Restore the selected ticket and scroll position when reopening a project from a saved search after the original window has been closed on a separate workstation";
const LONG_ID: &str = "docket-dnc.37.17";

fn key(i: usize) -> String {
    let epic = ["dnc.37", "r8b", "v2m", "b73", "k9s", "p5t"]
        .get(i % 6)
        .unwrap();
    if i < 6 {
        format!("docket-{epic}")
    } else if i == 12 {
        LONG_ID.into()
    } else {
        format!("docket-{epic}.{}", i / 6)
    }
}

pub(in crate::input_tests) fn chart(width: f32, height: f32, stress: bool) -> Session {
    chart_mode(width, height, stress, false)
}

fn chart_mode(width: f32, height: f32, stress: bool, sample: bool) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("docket");
    let repo = chart_repo(&root, stress, sample);
    let today = docket_core::status::today();
    let timeline = chart_history(&repo, &today, sample);
    let mut model = Model::default();
    model.add_repo(repo);
    model.timelines.insert(root, timeline);
    shell.model = Some(model);
    show_chart(shell, dir, width, height)
}

fn show_chart(shell: Shell, dir: tempfile::TempDir, width: f32, height: f32) -> Session {
    let mut s = Session::with_shell(shell, dir, width, height);
    if s.visible("Hide decisions") {
        s.hit("Hide decisions");
    } else if s.visible("Tickets") {
        s.hit("Tickets");
    }
    s.hit("Timeline");
    s.draw();
    s
}

fn chart_repo(root: &std::path::Path, stress: bool, sample: bool) -> docket_core::Repository {
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    if sample {
        assert!(
            std::process::Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
    }
    let titles = [
        "Keep project settings in sync across laptops and shared workstations in different offices.",
        "Review changes without leaving the desk",
        "Find work across projects",
        "Readable build reports",
        "Keyboard navigation",
        "Reliable previews",
        "Keep the active project after a restart",
        "Show the changed files before approval",
        "Search archived notes by author",
        "Wrap long paths in build reports",
        "Return focus to the last row",
        "Reuse a preview after a rebuild",
        LONG,
        "Distinguish draft reviews from approvals",
        "Keep filters when switching branches",
        "Link failed checks to the build log",
        "Move between panes with Tab",
        "Stop unused preview servers",
        "Remember the sidebar width per project",
        "Open the diff at the first change",
        "Match ticket numbers without a prefix",
        "Group repeated test failures",
        "Skip hidden rows with arrow keys",
        "List previews by workspace",
        "Preserve pinned projects on reconnect",
        "Flag reviews that need a second look",
        "Sort results by recent activity",
        "Show elapsed time for each build step",
        "Restore focus after closing a dialog",
        "Show which branch owns the preview",
        "Keep the last working layout offline",
        "Open changed files in the editor",
        "Clear the search with Escape",
        "Copy a link to the failing step",
        "Add shortcuts to the project picker",
        "Retry a preview on a free port",
    ];
    for (i, title) in titles.into_iter().enumerate() {
        if matches!(i, 6 | 18) || i == if stress || sample { 19 } else { 12 } {
            continue;
        }
        let id = key(i);
        let mut text = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", if stress { LONG } else { title });
        if i < 6 {
            text = text.replace("type: task", "type: epic");
        } else {
            text = text.replace("parent: null", &format!("parent: {}", key(i % 6)));
        }
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    docket_core::Repository::load(root).unwrap()
}

fn chart_history(
    repo: &docket_core::Repository,
    today: &str,
    sample: bool,
) -> crate::timeline::Timeline {
    let date: jiff::civil::Date = today.parse().unwrap();
    let dates: Vec<_> = (0_i32..14)
        .map(|n| date.checked_sub(n.days()).unwrap().to_string())
        .collect();
    let day = |n: i32| dates.get(usize::try_from(n).unwrap()).unwrap().as_str();
    let mut ages = repo.ages(today, None, None).unwrap();
    assert_eq!(ages.len(), 33);
    for a in &mut ages {
        let i = (0..36).find(|i| key(*i) == a.ticket.id).unwrap();
        let age = 13_i32.saturating_sub(i32::try_from(i / 3).unwrap());
        let idle = age
            .saturating_sub(2)
            .saturating_sub(i32::try_from(i % 8).unwrap())
            .max(0);
        let (age, idle) = if sample && i == 12 {
            (13, 10)
        } else {
            (age, idle)
        };
        a.age_days = age;
        a.idle_days = Some(idle);
        a.effective_idle_days = Some(idle);
        a.last_commit = Some(day(idle).into());
        a.last_note = (i % 2 == 0).then(|| day(idle.saturating_add(1).min(age)));
        a.status_since =
            (i % 3 != 0 && age.saturating_sub(idle) > 2).then(|| day(age.saturating_sub(1)).into());
    }
    crate::timeline::Timeline::fixture(today, ages)
}

fn quiet_chart(width: f32) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("quiet");
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    for (id, title, kind, parent, approved) in [
        ("test-2ht", "Export reports", "epic", "null", true),
        ("test-2ht.1", "Keep headings", "task", "test-2ht", false),
        ("test-7kv", "Preserve filters", "task", "null", true),
        ("test-8kp", "Print reports", "task", "null", false),
    ] {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("type: task", &format!("type: {kind}"))
            .replace("parent: null", &format!("parent: {parent}"));
        if approved {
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
    let repo = docket_core::Repository::load(&root).unwrap();
    let today = docket_core::status::today();
    let date: jiff::civil::Date = today.parse().unwrap();
    let day = |n: i32| date.checked_sub(n.days()).unwrap().to_string();
    let commit = day(9);
    let mut ages = repo.ages(&today, None, None).unwrap();
    for age in &mut ages {
        let (created, idle) = match age.ticket.id.as_str() {
            "test-2ht" => (13, 9),
            "test-2ht.1" => (12, 4),
            "test-7kv" => (11, 2),
            _ => (3, 0),
        };
        age.age_days = created;
        if idle != 0 {
            age.idle_days = Some(idle);
            age.effective_idle_days = Some(idle);
        }
        if age.ticket.id == "test-2ht" {
            age.commits = Some(1);
            age.last_commit = Some(commit.clone());
            age.last_note = Some(&commit);
            age.status_since = Some(day(13));
        }
    }
    let timeline = crate::timeline::Timeline::fixture(&today, ages);
    let mut model = Model::default();
    model.add_repo(repo);
    model.timelines.insert(root, timeline);
    shell.model = Some(model);
    show_chart(shell, dir, width, 800.)
}

#[test]
fn quiet_timeline_aligns_titles_with_direct_inherited_and_no_approval() {
    for width in [658., 1198.] {
        let mut s = quiet_chart(width);
        let epic = s.bounds("test-2ht title");
        assert_eq!(epic.left(), s.bounds("test-2ht.1 title").left());
        assert_eq!(epic.left(), s.bounds("test-7kv title").left());
        assert_eq!(epic.left(), s.bounds("test-8kp title").left());
        for (id, label) in [
            ("test-7kv", "Approved"),
            ("test-2ht.1", "Approved via test-2ht"),
        ] {
            let title = s.bounds(&format!("{id} title"));
            let state = s.bounds(&format!("{id} state"));
            let approval = s.bounds(&format!("{id} {label}"));
            let track = s.bounds(&format!("{id} track"));
            assert_eq!(approval.center().y, state.center().y);
            assert!(title.bottom() <= approval.top());
            assert!(state.right() <= approval.left() && approval.right() < track.left());
        }
    }
}

#[test]
fn quiet_timeline_header_only_shows_one_line_of_legend() {
    for width in [658., 1198.] {
        let mut s = quiet_chart(width);
        assert!(!s.visible("date range"));
        assert!(!s.visible("4 open tickets"));
        assert!(!s.visible("day 0"));
        let header = s.bounds("Timeline legend");
        assert_eq!(header.size.height, px(36.));
        let mut end = header.left();
        for label in ["Commit", "Idle", "No activity", "• Event"] {
            let key = s.bounds(label);
            assert_eq!(key.center().y, header.center().y);
            assert!(key.left() >= end && key.right() <= header.right());
            end = key.right();
        }
        assert!(header.bottom() <= s.bounds("test-2ht title").top());
        hover_row(&mut s, "Timeline one commit");
        s.wait(1000);
        s.draw();
        s.bounds("Tooltip ¹ One commit: idle since last note or creation");
    }
}

fn pin_dark_palette(s: &mut Session) {
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().theme = crate::theme::Theme::default().pinned();
    });
    s.draw();
}

#[test]
fn quiet_timeline_paints_three_shapes_and_retains_exact_event_dates() {
    let mut s = quiet_chart(1198.);
    pin_dark_palette(&mut s);
    let track = s.bounds("test-2ht track");
    let png = s.shell.update(&mut s.app, |shell, _| {
        shell.scale = 1.;
        shell.shot().unwrap()
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    let y = u32::from(track.center().y);
    let sample = |day: i32, dy: i32| {
        let width = i32::try_from(u32::from(track.size.width)).unwrap();
        let left = i32::try_from(u32::from(track.left())).unwrap();
        let x = left + (width + 3) * (27 - 2 * day) / 28 - 1;
        frame
            .get_pixel(u32::try_from(x).unwrap(), y.saturating_add_signed(dy))
            .0
    };
    assert_eq!(sample(9, -5), [0xb7, 0xd4, 0xff], "commit tile");
    assert_eq!(
        sample(9, 0),
        [0x10, 0x10, 0x19],
        "commit plus note has a dot"
    );
    assert_eq!(sample(5, -5), [0xe4, 0xb4, 0xa7], "full-height idle tile");
    assert_eq!(sample(10, 0), [0xa0, 0xa6, 0xba], "neutral bar");
    assert_ne!(sample(10, -5), sample(10, 0), "short neutral bar");
    let idle = s.bounds("test-2ht day 5");
    let tick_x = u32::from(idle.left()).saturating_add(4);
    assert_eq!(frame.get_pixel(tick_x, y).0, [0x10, 0x10, 0x19]);
    assert_eq!(
        frame.get_pixel(tick_x, y.saturating_sub(5)).0,
        [0xe4, 0xb4, 0xa7]
    );
    let date: jiff::civil::Date = docket_core::status::today().parse().unwrap();
    let long = |n: i32| {
        date.checked_sub(n.days())
            .unwrap()
            .strftime("%b %-d, %Y")
            .to_string()
    };
    hover_row(&mut s, "test-2ht day 9");
    s.wait(1000);
    s.draw();
    s.bounds(&format!("Tooltip {} · Commit · Last note", long(9)));

    let mut s = quiet_chart(658.);
    hover_row(&mut s, "test-2ht day 12");
    s.wait(1000);
    s.draw();
    s.bounds(&format!(
        "Tooltip {}–{} · No activity · Created ({}) · Status since ({})",
        long(13),
        long(12),
        long(13),
        long(13),
    ));
}

#[test]
fn quiet_timeline_uses_the_light_palette_at_both_widths() {
    use docket_platform::Appearance::Light;
    for width in [658., 1198.] {
        let mut s = quiet_chart(width);
        s.shell.update(&mut s.app, |shell, _| {
            shell.scale = 1.;
            shell.model.as_mut().unwrap().theme =
                crate::theme::Theme::default().resolve(Some(Light)).pinned();
        });
        s.draw();
        let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
        let frame = image::load_from_memory(&png).unwrap().into_rgba8();
        for (label, color) in [
            ("day 9", 0x0018_3e82),
            ("day 5", 0x0079_3d30),
            ("day 0", 0x0079_3d30),
        ] {
            s.assert_frame_ink(&format!("test-2ht {label}"), &frame, color);
        }
        s.assert_frame_ink("test-2ht day 9", &frame, 0x00ff_ffff);
        s.assert_frame_ink("test-2ht.1 day 12", &frame, 0x0061_6a7d);
    }
}

fn hover_row(s: &mut Session, id: &str) {
    let position = s.bounds(id).center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
}

#[test]
fn triage_column_captures() {
    let Some(dir) = std::env::var_os("DOCKET_TRIAGE_SHOTS") else {
        return;
    };
    for (width, height, name) in [(658., 940., "triage-658"), (1198., 897., "triage-1198")] {
        let mut s = chart_mode(width, height, false, true);
        hover_row(&mut s, "docket-v2m.1");
        s.hit("docket-v2m.1 Move to Backlog");
        hover_row(&mut s, "docket-v2m.1 Park");
        s.hit("docket-v2m.1 Park");
        s.draw();
        let repo = docket_core::Repository::load(&s.dir.path().join("docket")).unwrap();
        assert!(repo.get("docket-v2m.1").unwrap().is_backlogged());
        s.shell.update(&mut s.app, |shell, _| {
            let model = shell.model.as_mut().unwrap();
            model.repos.clear();
            let timelines = std::mem::take(&mut model.timelines);
            model.add_repo(repo);
            model.timelines = timelines;
        });
        hover_row(&mut s, LONG_ID);
        let png = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (_, png) = shell.request(Request::Shot);
            shell.graph.capture_motion = None;
            png
        });
        let path = std::path::Path::new(&dir).join(format!("{name}.png"));
        docket_platform::save_capture(&path, &png).unwrap();
    }
}

#[test]
fn triage_column_layout() {
    for width in [520., 658., 1198.] {
        let mut s = chart(width, 3100., true);
        let row = s.bounds(LONG_ID);
        let cell = |s: &mut Session, name| s.bounds(&format!("{LONG_ID} {name}"));
        let track = cell(&mut s, "track");
        let full_title = cell(&mut s, "title");
        hover_row(&mut s, LONG_ID);
        assert_eq!(row, s.bounds(LONG_ID));
        assert_eq!(track, cell(&mut s, "track"));
        let title = cell(&mut s, "title");
        // The actions reserve their width at rest, so hover leaves the title where it was.
        assert_eq!(title, full_title);
        check_ellipsis(&mut s, title);
        let mut right = title.right();
        for action in ["Still wanted", "Move to Backlog", "Close as stale"] {
            let target = cell(&mut s, action);
            assert!(
                target.left() > right
                    && target.bottom() <= track.top()
                    && target.top() >= row.top(),
                "{width} {action}: {target:?} {track:?}"
            );
            hover_row(&mut s, &format!("{LONG_ID} {action}"));
            let tip = s.bounds(&format!("Tooltip {action}"));
            assert!(
                tip.left() >= row.left()
                    && tip.right() <= target.left()
                    && tip.bottom() <= track.top(),
                "{width} {action} {tip:?} {track:?}"
            );
            right = target.right();
        }
        assert!(right < cell(&mut s, "3d idle").left());
        let copy = s.bounds(&format!("Copy number {LONG_ID}"));
        assert!(
            cell(&mut s, "number").right() <= copy.left()
                && copy.right() < cell(&mut s, "state").left()
        );
        s.copy_number(LONG_ID);
        assert_eq!(copy, s.bounds(&format!("Copied {LONG_ID}")));
    }
}

#[test]
fn timeline_captures() {
    let Some(dir) = std::env::var_os("DOCKET_TIMELINE_SHOTS") else {
        return;
    };
    for (width, height, name) in [(658., 874., "658"), (1198., 907., "1198")] {
        let mut s = chart(width, height, false);
        s.shell.update(&mut s.app, |shell, _| shell.scale = 1.);
        s.save_offscreen_fixture(&dir, name);
    }
}

// At 1× the native ellipsis ends in three short, separate ink runs. A
// clipped title or a run into the idle column must not pass on box sizes alone.
pub(in crate::input_tests) fn check_ellipsis(s: &mut Session, title: gpui::Bounds<gpui::Pixels>) {
    let theme = s.window_theme();
    check_dots(s, title, theme.foreground, theme.background);
}

pub(in crate::input_tests) fn check_dots(
    s: &mut Session,
    title: gpui::Bounds<gpui::Pixels>,
    foreground: u32,
    background: u32,
) {
    let png = s.shell.update(&mut s.app, |shell, _| {
        shell.scale = 1.;
        shell.shot().unwrap()
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    // Count the solid part of each dot (over two-thirds ink coverage).
    // The antialiased fringe can bridge dots; light mode reverses contrast.
    let paper = background.to_be_bytes()[1];
    let text = foreground.to_be_bytes()[1];
    let mut dots = 0_u8;
    let mut inside = false;
    for x in (u32::from(title.left())..u32::from(title.right())).rev() {
        let ink = (u32::from(title.top())..u32::from(title.bottom()))
            .filter(|&y| {
                let value = frame.get_pixel(x, y).0[0];
                value.abs_diff(text).saturating_mul(2) < value.abs_diff(paper)
            })
            .count();
        if ink > 4 {
            break;
        }
        if ink > 0 && !inside {
            dots = dots.saturating_add(1);
        }
        inside = ink > 0;
        if dots == 3 {
            return;
        }
    }
    panic!("no ellipsis inside {title:?}");
}

#[test]
fn measure_cards() {
    assert_eq!(LONG.len(), 160);
    for width in [520., 548., 658., 1198.] {
        let mut s = chart(width, 3100., true);
        let row = s.bounds(LONG_ID);
        let cell = |s: &mut Session, name| s.bounds(&format!("{LONG_ID} {name}"));
        let title = cell(&mut s, "title");
        check_ellipsis(&mut s, title);
        let idle = cell(&mut s, "3d idle");
        let number = cell(&mut s, "number");
        let state = cell(&mut s, "state");
        let track = cell(&mut s, "track");
        for b in [title, idle, number, state, track] {
            assert!(
                b.left() >= row.left()
                    && b.right() <= row.right()
                    && b.top() >= row.top()
                    && b.bottom() <= row.bottom(),
                "{width}: {row:?} {b:?}"
            );
        }
        assert!(title.right() < idle.left() && title.bottom() <= number.top());
        assert!(number.right() < state.left() && state.right() < track.left());
        let mut right = row.left();
        for key in ["Commit", "Idle", "No activity", "• Event"] {
            let b = s.bounds(key);
            assert!(
                right < b.left() && b.right() <= row.right(),
                "{width} {key}: {b:?}"
            );
            right = b.right();
        }
    }
}

#[test]
fn painted_days_match_the_facts() {
    let mut s = chart(1198., 3100., false);
    pin_dark_palette(&mut s);
    let png = s.shell.update(&mut s.app, |shell, _| {
        shell.scale = 1.;
        shell.shot().unwrap()
    });
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    let ink = |x, y| {
        let [red, green, blue] = frame.get_pixel(x, y).0;
        u32::from_be_bytes([0, red, green, blue])
    };
    let mut order = Vec::new();
    for i in (0..36).filter(|i| !matches!(i, 6 | 12 | 18)) {
        let id = key(i);
        let age = 13_i32.saturating_sub(i32::try_from(i / 3).unwrap());
        let idle = age
            .saturating_sub(2)
            .saturating_sub(i32::try_from(i % 8).unwrap())
            .max(0);
        let track = s.bounds(&format!("{id} track"));
        order.push((track.top(), idle));
        s.bounds(&format!("{id} {idle}d idle"));
        let y = u32::from(track.center().y);
        for n in 0_i32..14 {
            let day = s.bounds(&format!("{id} day {n}"));
            let x = u32::from(day.center().x);
            let event = n == age
                || i % 3 != 0 && age.saturating_sub(idle) > 2 && n == age.saturating_sub(1)
                || i % 2 == 0 && n == idle.saturating_add(1).min(age);
            let fill = match n.cmp(&idle) {
                std::cmp::Ordering::Equal => 0x00b7_d4ff,
                std::cmp::Ordering::Less => 0x00e4_b4a7,
                std::cmp::Ordering::Greater => 0x00a0_a6ba,
            };
            assert_eq!(ink(x.saturating_add(6), y), fill, "fill {id} {n}");
            assert_eq!(
                ink(x, y),
                if event { 0x0010_1019 } else { fill },
                "dot {id} {n}"
            );
        }
    }
    order.sort_by_key(|pair| pair.0);
    assert!(order.array_windows().all(|[a, b]| a.0 < b.0 && a.1 >= b.1));
}

#[test]
fn idle_cards() {
    for width in [520., 548., 658., 1198.] {
        let mut s = chart(width, 907., false);
        for label in ["Commit", "Idle", "No activity", "• Event"] {
            s.bounds(label);
        }
        assert!(
            s.bounds("docket-dnc.37 11d idle").bottom() < s.bounds("docket-r8b 10d idle").top()
        );
        let position = s.bounds("docket-v2m.1").center();
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        let first = s.bounds("docket-v2m.1 Still wanted");
        let park = s.bounds("docket-v2m.1 Move to Backlog");
        let last = s.bounds("docket-v2m.1 Close as stale");
        let row = s.bounds("docket-v2m.1");
        assert!(first.left() >= row.left() && last.right() <= row.right());
        assert!(first.right() < park.left() && park.right() < last.left());
        s.hit("docket-v2m.1 Move to Backlog");
        s.bounds("docket-v2m.1 Park");
        s.hit("docket-dnc.37 title");
        assert_eq!(s.state().selection.as_deref(), Some("docket-dnc.37"));
    }
}
