use super::arrange;
use proptest::prelude::*;
use std::collections::BTreeMap;

proptest! {
    #[test]
    fn routed_dags(masks in proptest::collection::vec(any::<u16>(), 1..=16)) {
        check_routes(&masks);
    }
}

fn check_routes(masks: &[u16]) {
    let names: Vec<_> = (0..masks.len()).map(|i| format!("task-{i}")).collect();
    let ids: Vec<_> = names.iter().map(String::as_str).collect();
    let mut links = Vec::new();
    for (i, &mask) in masks.iter().enumerate() {
        for (bit, &source) in ids.iter().take(i).enumerate() {
            if mask & (1u16 << bit) != 0 {
                links.push((source, ids[i]));
            }
        }
    }
    let layout = arrange(ids.clone(), &links).unwrap();
    assert_eq!(layout.edges.len(), links.len());
    let mut slots = BTreeMap::new();
    for id in ids {
        let position = layout.cards[id];
        assert!(slots.insert(position, id).is_none());
        let longest = links
            .iter()
            .filter(|(_, to)| *to == id)
            .map(|(from, _)| layout.cards[from].0.saturating_add(1))
            .max()
            .unwrap_or(0);
        assert_eq!(position.0, longest);
    }
    let mut lanes = BTreeMap::new();
    let mut chains = BTreeMap::new();
    for edge in &layout.edges {
        let (mut layer, mut row) = layout.cards[edge.from];
        let (end, dest) = layout.cards[edge.to];
        assert_eq!(edge.tracks.len(), end.saturating_sub(layer));
        assert_eq!(edge.waypoints.len().saturating_add(1), edge.tracks.len());
        assert_eq!(edge.levels.len(), edge.tracks.len().saturating_add(1));
        for (hop, (&next, &track)) in edge
            .waypoints
            .iter()
            .chain([&dest])
            .zip(&edge.tracks)
            .enumerate()
        {
            assert_eq!(row != next, track.is_some());
            let (here, there) = (edge.levels[hop], edge.levels[hop.saturating_add(1)]);
            if row == next {
                assert_eq!(here, there, "a straight hop keeps its height");
            }
            if let Some(number) = track {
                let key = (layer, number);
                // Only lines into the same ticket share a lane.
                let owner = *lanes.entry(key).or_insert(edge.to);
                assert_eq!(owner, edge.to, "{key:?} shared");
            }
            layer = layer.saturating_add(1);
            if layer != end {
                assert!(!layout.cards.values().any(|&card| card == (layer, next)));
                assert_eq!(*slots.entry((layer, next)).or_insert(edge.from), edge.from);
                assert_eq!(*chains.entry((layer, edge.from)).or_insert(next), next);
            }
            row = next;
        }
    }
    check_geometry(&layout, &lanes);
}

// Abstract plane: x grows with layer then lane, y is the row (100 apart) plus level.
type Seg = (Pt, Pt);
type Pt = (i64, i64);
fn n(v: usize) -> i64 {
    i64::try_from(v).unwrap_or(i64::MAX)
}
fn polyline(layout: &super::Layout<'_>, edge: &crate::graph::Edge<'_>) -> Vec<Pt> {
    let (layer, row) = layout.cards[edge.from];
    let (end, dest) = layout.cards[edge.to];
    let y = |row: usize, hop: usize| {
        n(row)
            .saturating_mul(100)
            .saturating_add(i64::from(edge.levels[hop]))
    };
    let mut points = vec![(n(layer).saturating_mul(1000).saturating_add(1), y(row, 0))];
    let mut row = row;
    for (hop, (&next, track)) in edge
        .waypoints
        .iter()
        .chain([&dest])
        .zip(&edge.tracks)
        .enumerate()
    {
        if let Some(lane) = track {
            let x = n(layer.saturating_add(hop))
                .saturating_mul(1000)
                .saturating_add(2)
                .saturating_add(n(*lane));
            points.extend([(x, y(row, hop)), (x, y(next, hop.saturating_add(1)))]);
        }
        row = next;
    }
    points.push((
        n(end).saturating_mul(1000),
        y(row, edge.levels.len().saturating_sub(1)),
    ));
    points
}
fn segments(points: &[Pt]) -> Vec<Seg> {
    points.windows(2).map(|w| (w[0], w[1])).collect()
}
fn span(from: i64, to: i64) -> (i64, i64) {
    (from.min(to), from.max(to))
}
fn overlap(first: Seg, second: Seg) -> bool {
    let (a, b) = (first, second);
    let (ah, bh) = (a.0.1 == a.1.1, b.0.1 == b.1.1);
    let meet = |p: (i64, i64), q: (i64, i64)| p.0.max(q.0) < p.1.min(q.1);
    if ah && bh {
        return a.0.1 == b.0.1 && meet(span(a.0.0, a.1.0), span(b.0.0, b.1.0));
    }
    if !ah && !bh {
        return a.0.0 == b.0.0 && meet(span(a.0.1, a.1.1), span(b.0.1, b.1.1));
    }
    false
}
fn crosses(first: Seg, second: Seg) -> bool {
    let (h, v) = if first.0.1 == first.1.1 {
        (first, second)
    } else {
        (second, first)
    };
    if h.0.1 != h.1.1 || v.0.0 != v.1.0 {
        return false;
    }
    let (x, y) = (v.0.0, h.0.1);
    let (hx, vy) = (span(h.0.0, h.1.0), span(v.0.1, v.1.1));
    hx.0 < x && x < hx.1 && vy.0 < y && y < vy.1
}
fn check_geometry(layout: &super::Layout<'_>, _lanes: &BTreeMap<(usize, usize), &str>) {
    let lines: Vec<_> = layout
        .edges
        .iter()
        .map(|e| (e, segments(&polyline(layout, e))))
        .collect();
    // Lines into one ticket join: their last bend and arrival run are one stretch.
    for (i, (ea, a)) in lines.iter().enumerate() {
        for (eb, b) in &lines[i.saturating_add(1)..] {
            let joined = ea.to == eb.to;
            let keep = |len: usize| len.saturating_sub(if joined { 2 } else { 0 });
            for &x in &a[..keep(a.len())] {
                for &y in &b[..keep(b.len())] {
                    assert!(!overlap(x, y), "{x:?} shares a stretch with {y:?}");
                }
            }
        }
    }
    // Lines leaving one ticket never cross on the way out: the first run and first rise.
    for (i, (ea, a)) in lines.iter().enumerate() {
        for (eb, b) in &lines[i.saturating_add(1)..] {
            if ea.from != eb.from {
                continue;
            }
            for &x in a.iter().take(2) {
                for &y in b.iter().take(2) {
                    assert!(
                        !crosses(x, y),
                        "{} lines {x:?} and {y:?} cross leaving",
                        ea.from
                    );
                }
            }
        }
    }
}

#[test]
fn sweep_uncrosses_independent_paths() {
    let result = arrange(vec!["a", "b", "c", "d"], &[("a", "d"), ("b", "c")]).unwrap();
    assert_eq!(result.cards["a"].1, result.cards["d"].1);
    assert_eq!(result.cards["b"].1, result.cards["c"].1);
}

fn levels_of<'a>(layout: &'a super::Layout<'_>, from: &str, to: &str) -> &'a [i32] {
    &layout
        .edges
        .iter()
        .find(|e| e.from == from && e.to == to)
        .unwrap()
        .levels
}

#[test]
fn a_ticket_with_one_line_out_keeps_it_in_the_middle() {
    let layout = arrange(vec!["a", "b", "c"], &[("a", "c"), ("b", "c")]).unwrap();
    assert_eq!(levels_of(&layout, "a", "c")[0], 0);
    assert_eq!(levels_of(&layout, "b", "c")[0], 0);
}

#[test]
fn a_line_between_tickets_on_one_row_stays_straight() {
    let layout = arrange(vec!["a", "b"], &[("a", "b")]).unwrap();
    assert_eq!(levels_of(&layout, "a", "b"), [0, 0]);
    assert_eq!(layout.edges[0].tracks, [None]);
}

#[test]
fn lines_out_of_one_ticket_start_at_their_own_heights() {
    let links: Vec<_> = ["b", "c", "d", "e", "f"]
        .iter()
        .map(|&t| ("a", t))
        .collect();
    let layout = arrange(vec!["a", "b", "c", "d", "e", "f"], &links).unwrap();
    let mut starts: Vec<_> = layout.edges.iter().map(|e| e.levels[0]).collect();
    starts.sort_unstable();
    starts.dedup();
    assert_eq!(starts.len(), 5);
    assert!(starts.windows(2).all(|w| w[1] - w[0] >= 2));
    // Every arrival has a lane of its own too.
    let mut lanes: Vec<_> = layout.edges.iter().filter_map(|e| e.tracks[0]).collect();
    let bent = lanes.len();
    lanes.sort_unstable();
    lanes.dedup();
    assert_eq!((lanes.len(), bent), (4, 4));
}

#[test]
fn lines_into_one_ticket_join_into_one_arrival() {
    let links: Vec<_> = ["a", "b", "c", "d"].iter().map(|&t| (t, "z")).collect();
    let layout = arrange(vec!["a", "b", "c", "d", "z"], &links).unwrap();
    for edge in &layout.edges {
        assert_eq!(*edge.levels.last().unwrap(), 0);
    }
    let mut lanes: Vec<_> = layout.edges.iter().filter_map(|e| e.tracks[0]).collect();
    lanes.dedup();
    assert!(lanes.len() <= 1, "{lanes:?}");
}

#[test]
fn the_same_tickets_always_lay_out_the_same() {
    let links = [
        ("a", "d"),
        ("a", "e"),
        ("b", "d"),
        ("b", "e"),
        ("c", "e"),
        ("a", "f"),
        ("d", "f"),
    ];
    let ids = vec!["a", "b", "c", "d", "e", "f"];
    let first = format!("{:?}", arrange(ids.clone(), &links).unwrap().edges);
    for _ in 0..5 {
        assert_eq!(
            format!("{:?}", arrange(ids.clone(), &links).unwrap().edges),
            first
        );
    }
}

#[test]
fn no_two_lines_share_a_stretch_in_a_dense_fan() {
    check_routes(&[
        0, 1, 3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 0xffff, 0xffff,
    ]);
}
