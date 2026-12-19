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
        let mut right = s.bounds("date range").right();
        for key in [
            "Created",
            "Status since",
            "Last note",
            "Last commit",
            "Idle",
        ] {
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
    let mut s = chart(658., 3100., false);
    let t = s.window_theme();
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
    let mut idle_fill = None;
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
            let day = s.bounds(&format!("day {n}"));
            let x = u32::from(day.center().x);
            let fill = ink(x, y);
            if n < idle {
                assert_eq!(fill, *idle_fill.get_or_insert(fill));
                assert!(![t.well, t.border, t.accent].contains(&fill));
            } else {
                assert_eq!(
                    fill,
                    if n == idle {
                        t.accent
                    } else if n > age {
                        t.well
                    } else {
                        t.border
                    },
                    "{id} {n}"
                );
            }
            assert_eq!(
                ink(u32::from(day.left()).saturating_add(1), y) == t.foreground,
                n == age,
                "created {id} {n}"
            );
            assert_eq!(
                ink(x, y.saturating_sub(5)) == t.colors[1],
                i % 3 != 0 && age.saturating_sub(idle) > 2 && n == age.saturating_sub(1),
                "status {id} {n}"
            );
            assert_eq!(
                ink(x, y.saturating_add(5)) == t.identity,
                i % 2 == 0 && n == idle.saturating_add(1).min(age),
                "note {id} {n}"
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
        s.bounds("33 open tickets");
        for label in [
            "Created",
            "Status since",
            "Last note",
            "Last commit",
            "Idle",
        ] {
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
