use super::*;
use std::path::Path;

const FINISHED: [(&str, &str, &str, usize); 8] = [
    ("docket-8", "Map room catalog", "2026-12-19", 12),
    (
        "docket-7",
        "Trail guide to the North Fork and the old fire lookout",
        "2026-12-18",
        4,
    ),
    ("docket-6", "Spring field survey", "2026-12-17", 9),
    ("docket-5", "Visitor center displays", "2026-12-16", 6),
    ("docket-4", "Bridge inspection", "2026-12-15", 5),
    ("docket-3", "Lakeshore route notes", "2026-12-14", 3),
    ("docket-2", "Trail sign inventory", "2026-12-13", 8),
    ("docket-1", "Winter access guide", "2026-12-12", 4),
];

fn seed(dir: &Path, finished: usize) {
    fs::create_dir_all(dir).unwrap();
    let write = |id: &str, title: &str, fields: &[(&str, &str)]| {
        let mut text = COMPLETE.replace("test-1", id).replace("Read me", title);
        for (from, to) in fields {
            text = text.replace(from, to);
        }
        fs::File::create_new(dir.join(format!("{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    for (id, title, date, total) in FINISHED.into_iter().take(finished) {
        write(
            id,
            title,
            &[
                ("type: task", "type: epic"),
                ("status: open", "status: closed"),
                ("closed: null", &format!("closed: {date}")),
            ],
        );
        for n in 1..=total {
            write(
                &format!("{id}.{n}"),
                "Field note",
                &[
                    ("parent: null", &format!("parent: {id}")),
                    ("status: open", "status: closed"),
                    ("closed: null", "closed: 2026-12-11"),
                ],
            );
        }
    }
    for (id, title) in [
        ("docket-9", "Verify trail markers"),
        ("docket-10", "Check the contour labels"),
    ] {
        write(id, title, &[("status: open", "status: in_progress")]);
    }
}

const OPEN: [Epic<'static>; 3] = [
    (
        "11",
        "Print the summer atlas",
        "wdddd",
        [
            "Check print proof",
            "Field note",
            "Field note",
            "Field note",
            "Field note",
        ],
    ),
    (
        "12",
        "Publish cabin maps",
        "rdddd",
        [
            "Send cabin maps to the printer",
            "Field note",
            "Field note",
            "Field note",
            "Field note",
        ],
    ),
    (
        "13",
        "Plan the autumn survey",
        "ddddd",
        [
            "Pick the survey dates",
            "Field note",
            "Field note",
            "Field note",
            "Field note",
        ],
    ),
];

fn fixture(width: f32, height: f32, mixed: bool) -> Session {
    let mut s = sample_seeded(
        width,
        false,
        if mixed { &OPEN } else { &[] },
        height,
        |id, text| match id {
            "docket-12.17" => text.replace("blocked_by: []", "blocked_by: [docket-11.17]"),
            "docket-13.17" => text.replace("status: open", "status: deferred"),
            _ => text,
        },
        |dir| seed(dir, 8),
    );
    s.shell.update(&mut s.app, |shell, _| {
        let live = shell
            .repo()
            .unwrap()
            .list(Some("in_progress"), None)
            .into_iter()
            .map(|t| t.id.clone())
            .collect();
        shell.live = Some(live);
    });
    s.draw();
    s
}

fn before(s: &mut Session, first: &str, second: &str) {
    let a = s.bounds(first);
    let b = s.bounds(second);
    assert!(
        a.bottom() <= b.top(),
        "{first} must precede {second}: {a:?} vs {b:?}"
    );
}

fn compact(width: f32) {
    let mut s = fixture(width, 618., false);
    before(&mut s, "map group Outside epics", "map group Finished");
    before(&mut s, "standalone-docket-9", "map group Finished");
    before(&mut s, "standalone-docket-10", "map group Finished");
    finished_rows(&mut s, 3);
    before(&mut s, "tile-docket-6", "Show all 8");
}

fn finished_rows(s: &mut Session, count: usize) {
    let mut previous = String::from("map group Finished");
    let mut right = None;
    s.bounds("Finished · 8");
    for (id, _, _, total) in FINISHED.into_iter().take(count) {
        let tile = format!("tile-{id}");
        before(s, &previous, &tile);
        let title = s.bounds(&format!("title {id}"));
        let tally = s.bounds(&format!("{id} {total} of {total} done"));
        assert_eq!(title.size.height, px(18.), "{id} is not one line");
        assert_eq!(
            title.center().y,
            tally.center().y,
            "{id} tally is not on the title line"
        );
        if let Some(right) = right {
            assert_eq!(right, tally.right(), "{id} tally is not right-aligned");
        }
        right = Some(tally.right());
        previous = tile;
    }
    for (id, ..) in FINISHED.into_iter().skip(count) {
        assert!(!s.visible(&format!("tile-{id}")), "{id} should be hidden");
    }
}

fn expanded(width: f32) {
    let mut s = fixture(width, 742., false);
    s.hit("Show all 8");
    s.draw();
    finished_rows(&mut s, 8);
    before(&mut s, "tile-docket-1", "Show fewer");
    s.hit("Show fewer");
    s.draw();
    finished_rows(&mut s, 3);
}

#[test]
fn compact_658() {
    compact(658.);
}

#[test]
fn compact_1198() {
    compact(1198.);
}

#[test]
fn expanded_658() {
    expanded(658.);
}

#[test]
fn expanded_1198() {
    expanded(1198.);
}

#[test]
fn urgency_order() {
    let mut s = fixture(1198., 830., true);
    let groups = [
        "Active",
        "Cross-blocked",
        "Idle",
        "Outside epics",
        "Finished",
    ];
    for [first, second] in groups.array_windows() {
        before(
            &mut s,
            &format!("map group {first}"),
            &format!("map group {second}"),
        );
    }
}

#[test]
fn finished_filter_lists_every_epic() {
    let mut s = fixture(1198., 742., false);
    s.hit("Finished");
    s.draw();
    finished_rows(&mut s, 8);
    assert!(!s.visible("Show fewer") && !s.visible("Show all 8"));
}

#[test]
fn keyboard_reveals_the_disclosure_at_the_bottom_of_the_board() {
    let mut s = fixture(658., 440., false);
    s.hit("List");
    s.draw();
    s.hit("Board");
    s.draw();
    // No epic, two ticket cards, three finished rows, then the disclosure.
    for _ in 0..7 {
        s.list_key("tab");
    }
    assert!(s.bounds("Show all 8").bottom() <= s.bounds("overview viewport").bottom());
    for (key, disclosure) in [("enter", "Show fewer"), ("space", "Show all 8")] {
        s.list_key(key);
        s.dispatch(PlatformInput::KeyUp(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        }));
        s.draw();
        assert!(s.bounds(disclosure).bottom() <= s.bounds("overview viewport").bottom());
    }
}

#[test]
fn three_finished_epics_need_no_disclosure() {
    let mut s = sample_seeded(658., false, &[], 618., |_, text| text, |dir| seed(dir, 3));
    s.bounds("Finished · 3");
    for (id, ..) in FINISHED.into_iter().take(3) {
        s.bounds(&format!("tile-{id}"));
    }
    assert!(!s.visible("Show all 3") && !s.visible("Show fewer"));
}

#[test]
fn expansion_is_kept_per_repo_and_across_tabs() {
    let mut s = fixture(1198., 742., false);
    let other = s.dir.path().join("another");
    seed(&other.join("tickets"), 8);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .model
            .as_mut()
            .unwrap()
            .add_repo(Repository::load(&other).unwrap());
    });
    s.draw();
    s.hit("Show all 8");
    s.draw();
    s.hit("List");
    s.draw();
    s.hit("Board");
    s.draw();
    finished_rows(&mut s, 8);
    s.hit("another");
    s.draw();
    finished_rows(&mut s, 3);
    s.hit("docket");
    s.draw();
    finished_rows(&mut s, 8);
}
