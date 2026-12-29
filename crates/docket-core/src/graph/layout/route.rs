//! Gives every line its own vertical lane in each gutter it bends in, and its
//! own height in each row it runs along, so no two lines share a stretch.
//! Lines into one ticket are the exception: their last bend shares a lane and
//! their arrival runs along the row's center into one arrow.
//!
//! Positions are abstract: a column has a left and a right edge and each gutter
//! holds numbered lanes between them; heights are in half-steps from a row's
//! center, and distinct lines in one row differ by at least two.
use std::collections::BTreeMap;

pub(super) struct Path<'a> {
    pub from: &'a str,
    pub to: &'a str,
    /// Layer of the source card.
    pub first: usize,
    /// Row at every layer from the source to the target, both included.
    pub stops: Vec<usize>,
}
pub(super) struct Routed {
    pub tracks: Vec<Option<usize>>,
    pub levels: Vec<i32>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Port<'a> {
    Out(&'a str),
    Alone(usize, usize),
}
struct Run<'a> {
    line: usize,
    first_stop: usize,
    last_stop: usize,
    row: usize,
    x0: usize,
    x1: usize,
    side: i8,
    order: usize,
    port: Port<'a>,
    join: Option<&'a str>,
}

fn lane_x(stride: usize, gap: usize, lane: usize) -> usize {
    gap.saturating_mul(stride)
        .saturating_add(2)
        .saturating_add(lane)
}
fn left(stride: usize, layer: usize) -> usize {
    layer.saturating_mul(stride)
}
fn right(stride: usize, layer: usize) -> usize {
    left(stride, layer).saturating_add(1)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Lane<'a> {
    Join(&'a str),
    Own(usize),
}

// A line's last bend shares a lane with the others into its ticket. Downward
// lanes run leftmost, those reaching furthest down first; upward lanes follow,
// those reaching furthest up first.
fn lanes(paths: &[Path<'_>]) -> BTreeMap<(usize, usize), usize> {
    let mut gaps = BTreeMap::<usize, BTreeMap<Lane<'_>, Vec<(usize, usize, usize)>>>::new();
    for (line, path) in paths.iter().enumerate() {
        let last = path
            .stops
            .windows(2)
            .rposition(|pair| pair.first() != pair.get(1));
        for (j, pair) in path.stops.windows(2).enumerate() {
            if let &[a, b] = pair
                && a != b
            {
                let key = if Some(j) == last {
                    Lane::Join(path.to)
                } else {
                    Lane::Own(line)
                };
                gaps.entry(path.first.saturating_add(j))
                    .or_default()
                    .entry(key)
                    .or_default()
                    .push((line, a, b));
            }
        }
    }
    let mut lanes = BTreeMap::new();
    for (gap, groups) in gaps {
        let mut groups: Vec<_> = groups.into_values().collect();
        groups.sort_by_key(|hops| {
            let n = hops.len();
            let from = hops
                .iter()
                .map(|h| h.1)
                .sum::<usize>()
                .saturating_mul(1024)
                .checked_div(n)
                .unwrap_or(0);
            let (dest, first) = hops.first().map_or((0, 0), |h| (h.2, h.0));
            if from < dest.saturating_mul(1024) {
                (
                    0,
                    usize::MAX.saturating_sub(dest),
                    usize::MAX.saturating_sub(from),
                    first,
                )
            } else {
                (1, dest, from, first)
            }
        });
        for (lane, hops) in groups.into_iter().enumerate() {
            for (line, _, _) in hops {
                lanes.insert((gap, line), lane);
            }
        }
    }
    lanes
}

fn runs<'a>(
    paths: &[Path<'a>],
    lanes: &BTreeMap<(usize, usize), usize>,
    stride: usize,
) -> Vec<Run<'a>> {
    let mut out = Vec::new();
    for (line, path) in paths.iter().enumerate() {
        let last = path.stops.len().saturating_sub(1);
        let bend = |j: usize| {
            let gap = path.first.saturating_add(j);
            lane_x(stride, gap, lanes.get(&(gap, line)).copied().unwrap_or(0))
        };
        let mut start = 0;
        for stop in 0..=last {
            let ends =
                stop == last || path.stops.get(stop) != path.stops.get(stop.saturating_add(1));
            if !ends {
                continue;
            }
            let row = path.stops.get(start).copied().unwrap_or(0);
            let (first, finish) = (start == 0, stop == last);
            let x0 = if first {
                right(stride, path.first)
            } else {
                bend(start.saturating_sub(1))
            };
            let x1 = if finish {
                left(stride, path.first.saturating_add(last))
            } else {
                bend(stop)
            };
            let after = path
                .stops
                .get(stop.saturating_add(1))
                .copied()
                .unwrap_or(row);
            let (side, port, order) = if finish {
                (0, Port::Alone(line, start), 0)
            } else {
                let side = if after > row { 1 } else { -1 };
                let port = if first {
                    Port::Out(path.from)
                } else {
                    Port::Alone(line, start)
                };
                (side, port, x1)
            };
            out.push(Run {
                line,
                first_stop: start,
                last_stop: stop,
                row,
                x0,
                x1,
                side,
                order,
                port,
                join: finish.then_some(path.to),
            });
            start = stop.saturating_add(1);
        }
    }
    out
}

type Placed<'a> = (usize, usize, i32, Option<&'a str>);
fn free(placed: &[Placed<'_>], run: &Run<'_>, y: i32) -> bool {
    !placed.iter().any(|&(p, q, o, join)| {
        p < run.x1
            && run.x0 < q
            && o.saturating_sub(y).unsigned_abs() < 2
            && (join.is_none() || join != run.join)
    })
}

/// Reaching this far from the center still keeps a line on its card.
const COMFORT: i32 = 6;

// The nearest spot to the ideal heights where none of the stack touches a
// line that must stay apart; a straight line at the center splits a port, so
// then no line crosses to the other side of it.
fn shift_for(base: &[i32], stack: &[&Run<'_>], here: &[Placed<'_>], split: bool) -> i32 {
    let fits = |shift: i32, limit: Option<i32>| {
        base.iter().zip(stack).all(|(&y, run)| {
            let y = y.saturating_add(shift);
            limit.is_none_or(|l| y.unsigned_abs() <= l.unsigned_abs())
                && (!split || y.saturating_mul(i32::from(run.side)) >= 2)
                && free(here, run, y)
        })
    };
    let nudge = |limit: Option<i32>, n: i32| {
        [n, n.saturating_neg()]
            .into_iter()
            .find(|&s| fits(s, limit))
    };
    // Prefer a spot within comfortable reach; else anywhere clear.
    (0..=COMFORT.saturating_mul(2))
        .find_map(|n| nudge(Some(COMFORT), n))
        .or_else(|| (0..).find_map(|n| nudge(None, n)))
        .unwrap_or(0)
}

pub(super) fn route<'a>(paths: &[Path<'a>]) -> Vec<Routed> {
    let stride = paths.len().saturating_add(4);
    let lanes = lanes(paths);
    let all = runs(paths, &lanes, stride);
    let mut placed = BTreeMap::<usize, Vec<Placed<'a>>>::new();
    let mut levels: Vec<Vec<i32>> = paths.iter().map(|p| vec![0; p.stops.len()]).collect();
    let mut set = |run: &Run<'a>, y: i32, placed: &mut BTreeMap<usize, Vec<Placed<'a>>>| {
        if let Some(l) = levels.get_mut(run.line) {
            for stop in run.first_stop..=run.last_stop {
                if let Some(slot) = l.get_mut(stop) {
                    *slot = y;
                }
            }
        }
        placed
            .entry(run.row)
            .or_default()
            .push((run.x0, run.x1, y, run.join));
    };
    let mut straight = std::collections::BTreeSet::new();
    let mut groups = BTreeMap::<Port<'_>, Vec<&Run<'_>>>::new();
    for run in &all {
        if run.side == 0 {
            set(run, 0, &mut placed);
            if let Some(path) = paths.get(run.line).filter(|_| run.first_stop == 0) {
                straight.insert(Port::Out(path.from));
            }
        } else {
            groups.entry(run.port).or_default().push(run);
        }
    }
    let mut order: Vec<_> = groups.into_iter().collect();
    order.sort_by_key(|(port, items)| {
        (
            items.first().map_or(0, |r| r.row),
            usize::MAX.saturating_sub(items.len()),
            *port,
        )
    });
    for (port, items) in order {
        let Some(row) = items.first().map(|r| r.row) else {
            continue;
        };
        let mut up: Vec<_> = items.iter().copied().filter(|r| r.side < 0).collect();
        let mut down: Vec<_> = items.iter().copied().filter(|r| r.side > 0).collect();
        // Top to bottom, in the order that keeps lines at one card from crossing.
        up.sort_by_key(|r| (r.order, r.line, r.first_stop));
        down.sort_by_key(|r| (std::cmp::Reverse(r.order), r.line, r.first_stop));
        let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
        // A straight line at the center splits the port: lines never hop over
        // it, so each side finds its own spot.
        let split = straight.contains(&port);
        let stacks: Vec<(Vec<&Run<'_>>, Vec<i32>)> = if split {
            let above = (0..up.len())
                .map(|k| count(k).saturating_sub(count(up.len())).saturating_mul(2))
                .collect();
            let below = (0..down.len())
                .map(|k| count(k).saturating_add(1).saturating_mul(2))
                .collect();
            vec![(up, above), (down, below)]
        } else {
            let n = count(up.len().saturating_add(down.len()));
            vec![(
                up.into_iter().chain(down).collect(),
                (0..n)
                    .map(|k| k.saturating_mul(2).saturating_sub(n.saturating_sub(1)))
                    .collect(),
            )]
        };
        for (stack, base) in stacks {
            let here = placed.entry(row).or_default().clone();
            let shift = shift_for(&base, &stack, &here, split);
            for (run, y) in stack.into_iter().zip(base) {
                set(run, y.saturating_add(shift), &mut placed);
            }
        }
    }
    paths
        .iter()
        .enumerate()
        .zip(levels)
        .map(|((line, path), levels)| Routed {
            tracks: path
                .stops
                .windows(2)
                .enumerate()
                .map(|(j, pair)| {
                    let gap = path.first.saturating_add(j);
                    (pair.first() != pair.get(1))
                        .then(|| lanes.get(&(gap, line)).copied())
                        .flatten()
                })
                .collect(),
            levels,
        })
        .collect()
}
