use super::*;
use std::io::Write;

impl Viewport {
    pub(crate) fn has_edge(&self, from: &str, to: &str) -> bool {
        self.diagram().is_some_and(|d| {
            d.lines
                .iter()
                .any(|line| line.from == from && line.to == to)
        })
    }
}

#[test]
fn pan_is_in_screen_pixels_and_zoom_keeps_the_cursor_fixed() {
    let mut view = Camera::default();
    let card = point(300, 180);
    let cursor = point(224, 247);
    view.pan(card, cursor);
    assert_eq!(view.project(card), cursor);
    for _ in 0..40 {
        view.zoom(cursor, true);
        assert_eq!(view.project(card), cursor);
    }
    assert_eq!(view.percent, 300);
    let moved = point(254, 177);
    view.pan(cursor, moved);
    assert_eq!(view.project(card), moved);
    for _ in 0..40 {
        view.zoom(moved, false);
        assert_eq!(view.project(card), moved);
    }
    assert_eq!(view.percent, 25);
}

#[test]
fn graph_pinch_keeps_the_same_card_under_the_pointer_even_when_clamped() {
    let mut camera = Camera::default();
    let card = point(300, 180);
    let cursor = point(224, 247);
    camera.pan(card, cursor);
    for (delta, percent) in [(2000, 120), (-2500, 90), (30_000, 300), (-9500, 25)] {
        camera.pinch(cursor, delta);
        assert_eq!(camera.percent, percent);
        assert_eq!(camera.project(card), cursor);
    }
}

#[test]
fn fit_obeys_both_axes_and_zoom_limits() {
    let frame = point(800, 360);
    for (extent, percent) in [
        (point(300, 200), 100),
        (point(1600, 300), 50),
        (point(800, 900), 40),
        (point(4000, 2000), 25),
    ] {
        assert_eq!(Camera::fit(frame, extent).percent, percent);
    }
}

#[test]
fn opening_keeps_the_top_left_of_oversized_attention() {
    let top_left = point(350, 120);
    let camera = Camera::opening(
        point(800, 360),
        point(1200, 1000),
        Some((top_left, point(560, 800))),
    );
    assert_eq!(camera.percent, 65);
    assert_eq!(camera.project(top_left), point(0, 0));
}

#[test]
fn largest_epic_routes_miss_every_card() -> std::io::Result<()> {
    // dot-ttt's dependency shape, including isolated tickets and long fan-out.
    let dir = tempfile::tempdir()?;
    let tickets = dir.path().join("tickets");
    std::fs::create_dir(&tickets)?;
    let template = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
    std::fs::File::create_new(tickets.join("test-1.md"))?
        .write_all(template.replace("type: task", "type: epic").as_bytes())?;
    for i in 1..=31 {
        let blockers = match i {
            1 => "8",
            5 => "11",
            6 => "1 10 12 2 3 5",
            7 => "6",
            13 => "9",
            15 => "1 13 4",
            20 => "21",
            22 => "20",
            23 => "22",
            24 => "23",
            25 => "24",
            26 => "16 25",
            27 => "18",
            29 => "26 28",
            30 => "28",
            _ => "",
        }
        .split_whitespace()
        .map(|id| format!("test-1.{id}"))
        .collect::<Vec<_>>()
        .join(", ");
        let id = format!("test-1.{i}");
        std::fs::File::create_new(tickets.join(format!("{id}.md")))?.write_all(
            template
                .replace("test-1", &id)
                .replace("parent: null", "parent: test-1")
                .replace("blocked_by: []", &format!("blocked_by: [{blockers}]"))
                .as_bytes(),
        )?;
    }
    let repo = Repository::load(dir.path()).map_err(std::io::Error::other)?;
    let graph = graph::build(&repo, None, None)?;
    let epic = graph
        .epics
        .first()
        .ok_or_else(|| std::io::Error::other("missing epic"))?;
    check_clearance(&Diagram::new(epic, &repo, &BTreeSet::new(), None, None));
    Ok(())
}
// Every line can be followed alone: no two share a stretch, except that lines
// into one ticket join for their last bend and arrival, and arrive together.
fn check_apart(diagram: &Diagram) {
    let segments: Vec<_> = diagram
        .lines
        .iter()
        .enumerate()
        .flat_map(|(i, l)| {
            let n = l.points.len().saturating_sub(1);
            l.points
                .windows(2)
                .enumerate()
                .map(move |(k, w)| (i, k.saturating_add(2) >= n, w[0], w[1]))
        })
        .collect();
    let span = |a: i64, b: i64| (a.min(b), a.max(b));
    for (n, &(i, tail, a, b)) in segments.iter().enumerate() {
        for &(j, other, c, d) in &segments[n.saturating_add(1)..] {
            if i == j || (tail && other && diagram.lines[i].to == diagram.lines[j].to) {
                continue;
            }
            let (shared, p, q) = if a.y == b.y && c.y == d.y && a.y == c.y {
                (true, span(a.x, b.x), span(c.x, d.x))
            } else if a.x == b.x && c.x == d.x && a.x == c.x {
                (true, span(a.y, b.y), span(c.y, d.y))
            } else {
                (false, (0, 0), (0, 0))
            };
            assert!(
                !(shared && p.0.max(q.0) < p.1.min(q.1)),
                "{} -> {} and {} -> {} share a stretch",
                diagram.lines[i].from,
                diagram.lines[i].to,
                diagram.lines[j].from,
                diagram.lines[j].to
            );
        }
    }
    // Lines into one ticket end at the same point, under one arrowhead.
    let mut ends = std::collections::BTreeMap::new();
    for line in &diagram.lines {
        let end = line.points.last().copied();
        assert_eq!(*ends.entry(&line.to).or_insert(end), end);
    }
}
fn check_clearance(diagram: &Diagram) {
    check_apart(diagram);
    assert_eq!(diagram.cards.len(), 31);
    assert_eq!(diagram.lines.len(), 24);
    for percent in [25, 28, 33, 45, 46, 54, 55, 60, 100, 300] {
        check_scale(
            diagram,
            Camera {
                percent,
                ..Camera::default()
            },
        );
    }
}
fn check_scale(diagram: &Diagram, camera: Camera) {
    for line in &diagram.lines {
        for pair in line.points.windows(2) {
            if let [a, b] = pair {
                let (a, b) = (camera.project(*a), camera.project(*b));
                assert!(a.x == b.x || a.y == b.y);
                for card in &diagram.cards {
                    let (p, end) = camera.card_bounds(card.origin);
                    assert!(
                        a.x.max(b.x) <= p.x
                            || a.x.min(b.x) >= end.x
                            || a.y.max(b.y) <= p.y
                            || a.y.min(b.y) >= end.y,
                        "{a:?} to {b:?} crosses {}",
                        card.id
                    );
                }
            }
        }
    }
}

#[test]
fn arrows_walk_each_map_group_in_both_directions_without_wrapping() {
    use graph::EpicGroup::{Active, CrossBlocked, Finished, Idle};
    let diagrams = [
        Active,
        Idle,
        CrossBlocked,
        Active,
        CrossBlocked,
        Idle,
        Finished,
        Finished,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, group)| Diagram {
        id: i.to_string(),
        saved_columns: false,
        summary: graph::Summary {
            group,
            blockers: vec![],
            closed: 0,
            total: 0,
            ready: 0,
            go: 0,
        },
        title: String::new(),
        light: 0,
        cards: vec![],
        lines: vec![],
        extent: Pos::default(),
        attention: None,
    })
    .collect();
    let mut view = Viewport {
        diagrams: Some(Ok(diagrams)),
        ..Viewport::default()
    };
    view.map.load_graph(8);
    // A blocker link can focus an epic outside the current map filter.
    view.map.filter = Some(Finished);
    assert!(!view.available(Nav::Next, None));
    view.map.filter = None;
    for (first, last) in [(0, 3), (1, 5), (2, 4), (6, 7)] {
        view.current = first;
        let mut epic = view.current_epic();
        for (event, destination) in [(Nav::Next, last), (Nav::Previous, first)] {
            assert!(view.available(event, None));
            view.apply(event, None, &mut epic);
            assert_eq!(epic, Some(destination.to_string()));
            assert!(!view.available(event, None));
            view.apply(event, None, &mut epic);
            assert_eq!(view.current, destination);
        }
    }
}

#[test]
fn picker_prefers_open_work_and_refits_after_an_epic_disappears() {
    let root = tempfile::tempdir().expect("fixture root");
    let dir = root.path().join("tickets");
    std::fs::create_dir(&dir).expect("tickets");
    let mut view = Viewport::default();
    let mut requested = None;
    let empty = Repository::load(root.path()).expect("empty repo");
    assert!(
        view.prepare(&empty, None, &mut requested, None, None)
            .is_none()
    );
    assert!(matches!(&view.diagrams, Some(Ok(d)) if d.is_empty()));
    for id in ["test-1", "test-2"] {
        let template = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
        let epic = template
            .replace("test-1", id)
            .replace("type: task", "type: epic");
        let mut child = template
            .replace("test-1", &format!("{id}.1"))
            .replace("parent: null", &format!("parent: {id}"));
        if id == "test-1" {
            child = child
                .replace("status: open", "status: closed")
                .replace("closed: null", "closed: 2026-12-12")
                .replace("close_reason: null", "close_reason: done");
        }
        for (name, text) in [(id.to_owned(), epic), (format!("{id}.1"), child)] {
            std::fs::File::create_new(dir.join(format!("{name}.md")))
                .expect("ticket")
                .write_all(text.as_bytes())
                .expect("fixture");
        }
    }
    let repo = Repository::load(root.path()).expect("repo");
    view.invalidate();
    assert!(
        view.prepare(&repo, None, &mut requested, None, None)
            .is_none()
    );
    assert_eq!(requested.as_deref(), Some("test-2"));
    view.framing = Framing::Manual(Camera::default());
    assert!(view.pointer(Event::Press, Point::default()).is_some());
    view.invalidate();
    assert!(
        view.prepare(&empty, None, &mut requested, None, None)
            .is_some()
    );
    assert!(matches!(view.framing, Framing::Opening));
    assert_eq!(view.gesture, State::Idle);
}

#[test]
fn waiting_light_follows_the_saved_ready_column() {
    use docket_core::column::{Actor, Change, Event as Move, Run};
    docket_core::herdr::isolate_client(None).expect("no live Herdr");
    let dir = tempfile::tempdir().expect("fixture");
    let root = dir.path();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .expect("git init")
            .success()
    );
    let tickets = root.join("tickets");
    std::fs::create_dir(&tickets).expect("tickets");
    let template = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
    let epic = template.replace("type: task", "type: epic");
    let child = template
        .replace("test-1", "test-1.1")
        .replace("parent: null", "parent: test-1");
    for (id, text) in [("test-1", epic), ("test-1.1", child)] {
        std::fs::File::create_new(tickets.join(format!("{id}.md")))
            .expect("ticket")
            .write_all(text.as_bytes())
            .expect("write");
    }
    let read = || {
        let repo = Repository::load(root).expect("repo");
        let mut viewport = Viewport {
            saved_columns: true,
            ..Viewport::default()
        };
        viewport.prepare(&repo, None, &mut None, None, None);
        let diagram = viewport.diagram().expect("epic");
        let card = diagram.cards.first().expect("child");
        (
            diagram.summary.ready,
            motion::motion(card.state, card.go.is_some(), None),
        )
    };
    assert_eq!(read(), (0, motion::Motion::Still));
    Repository::move_column(
        root,
        "test-1.1",
        None,
        Change {
            actor: Actor::Owner,
            cause: Move::Schedule,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .expect("schedule the card");
    assert_eq!(read(), (1, motion::Motion::Waiting));
}

#[test]
fn only_a_click_selects() {
    for row in TABLE {
        for &from in row.from {
            let result = step(from, row.event);
            assert_eq!(
                result.is_ok_and(|s| s.effects.contains(&Effect::Pick)),
                from == State::Pressed && row.event == Event::Release
            );
        }
    }
}
