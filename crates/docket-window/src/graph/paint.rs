use super::motion::{FLOW_ALPHA, FLOW_MS};
use super::{Camera, Diagram, Pos, Theme, diagram::HEAD, difference, pixels, point, sum};
use gpui::{Bounds, PathBuilder, Pixels, Point, Window, fill, px, rgb, size};

// Routes are orthogonal. Measure distance along the track, not per segment,
// so the marker doesn't change speed at each turn.
fn marker(points: &[Pos], elapsed: u64) -> Option<Pos> {
    let segments = points.iter().zip(points.iter().skip(1)).map(|(&a, &b)| {
        let delta = difference(b, a);
        (
            a,
            delta,
            delta
                .x
                .unsigned_abs()
                .saturating_add(delta.y.unsigned_abs()),
        )
    });
    let total = segments
        .clone()
        .map(|(_, _, len)| len)
        .fold(0_u64, u64::saturating_add);
    let mut left = total.saturating_mul(elapsed) / FLOW_MS;
    for (a, delta, len) in segments {
        if left <= len {
            let distance = i64::try_from(left).unwrap_or(i64::MAX);
            return Some(sum(a, delta.map(|v| v.signum().saturating_mul(distance))));
        }
        left = left.saturating_sub(len);
    }
    None
}

fn dashed_route(points: &[Pos], camera: Camera, weight: Pixels) -> PathBuilder {
    const DASH: i64 = 7;
    const GAP: i64 = 5;
    let period = DASH.saturating_add(GAP);
    let mut path = PathBuilder::stroke(weight);
    let mut cursor = 0_i64;
    for pair in points.windows(2) {
        let &[a, b] = pair else { continue };
        let start = camera.project(a);
        let end = camera.project(b);
        let delta = difference(end, start);
        let len = delta.x.abs().saturating_add(delta.y.abs());
        if len == 0 {
            continue;
        }
        let step = delta.map(i64::signum);
        let mut pos = 0_i64;
        while pos < len {
            let phase = cursor.rem_euclid(period);
            if phase < DASH {
                let run = DASH.saturating_sub(phase).min(len.saturating_sub(pos));
                let p0 = sum(start, step.map(|s| s.saturating_mul(pos)));
                let p1 = sum(
                    start,
                    step.map(|s| s.saturating_mul(pos.saturating_add(run))),
                );
                path.move_to(p0.map(pixels));
                path.line_to(p1.map(pixels));
                pos = pos.saturating_add(run);
                cursor = cursor.saturating_add(run);
            } else {
                let skip = period.saturating_sub(phase).min(len.saturating_sub(pos));
                pos = pos.saturating_add(skip);
                cursor = cursor.saturating_add(skip);
            }
        }
    }
    path
}

// Each pair of bends is separated by at least a row. Even in the tightest
// gutter the six-pixel fillets clear the card and arrowhead.
fn route(points: &[Pos], camera: Camera, weight: Pixels) -> PathBuilder {
    let mut path = PathBuilder::stroke(weight);
    let screen = |p| camera.project(p).map(pixels);
    if let Some(&first) = points.first() {
        path.move_to(screen(first));
    }
    for triple in points.windows(3) {
        if let &[a, b, c] = triple {
            let toward = |p| sum(b, difference(p, b).map(|v| v.signum().saturating_mul(6)));
            path.line_to(screen(toward(a)));
            path.curve_to(screen(toward(c)), screen(b));
        }
    }
    if let Some(&last) = points.last() {
        path.line_to(screen(last));
    }
    path
}
fn arrow(end: Pos, camera: Camera) -> PathBuilder {
    let mut path = PathBuilder::fill();
    let at = |x, y| camera.project(sum(end, point(x, y))).map(pixels);
    path.move_to(at(-2, -5));
    path.line_to(at(HEAD, 0));
    path.line_to(at(-2, 5));
    path.close();
    path
}
impl Diagram {
    pub(super) fn paint(
        &self,
        camera: Camera,
        selected: Option<&str>,
        t: Theme,
        origin: Point<Pixels>,
        window: &mut Window,
    ) {
        let [_, _, blocked] = t.colors;
        // Paint shared tracks and their single arrow in priority order:
        // a closed blocker must not hide an open (or highlighted) one.
        let mut arrows = std::collections::BTreeMap::new();
        let mut strokes = Vec::new();
        for line in &self.lines {
            let hot = selected.is_some_and(|id| line.touches(id));
            let priority = (hot, !line.closed);
            strokes.push((priority, line));
        }
        strokes.sort_by_key(|(priority, _)| *priority);
        let mut draw = |mut path: PathBuilder, (hot, open)| {
            let color = if hot {
                t.accent
            } else if open {
                blocked
            } else {
                t.muted
            };
            let opacity = if selected.is_some() && !hot { 0.2 } else { 1. };
            path.translate(origin);
            if let Ok(shape) = path.build() {
                window.paint_path(shape, rgb(color).opacity(opacity));
            }
        };
        for (priority, line) in strokes {
            let weight = if priority.0 {
                px(2.5)
            } else if camera.below_readable() {
                px(1.)
            } else {
                px(1.5)
            };
            let path = if line.closed {
                // Dashes count from the arrowhead, so lines joining into one
                // ticket lay their dashes on the shared stretch exactly.
                let backwards: Vec<_> = line.points.iter().rev().copied().collect();
                dashed_route(&backwards, camera, weight)
            } else {
                route(&line.points, camera, weight)
            };
            draw(path, priority);
            if let Some(&end) = line.points.last() {
                arrows.insert(&line.to, (end, priority));
            }
        }
        for (end, priority) in arrows.into_values() {
            draw(arrow(end, camera), priority);
        }
        for line in &self.lines {
            let Some(flow) = self
                .cards
                .get(line.source)
                .and_then(|card| card.sample.flow)
            else {
                continue;
            };
            let Some(at) = marker(&line.points, flow) else {
                continue;
            };
            let faded = selected.is_some_and(|id| !line.touches(id));
            let color = rgb(t.foreground)
                .opacity(FLOW_ALPHA)
                .opacity(if faded { 0.2 } else { 1. });
            let center = sum(super::position(origin), camera.project(at));
            let top = sum(center, point(-2, -2)).map(pixels);
            let bounds = Bounds::new(top, size(px(4.), px(4.)));
            window.paint_quad(fill(bounds, color).corner_radii(px(2.)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flow_tracks_distance_across_bends() {
        let path = [point(0, 0), point(10, 0), point(10, -30)];
        assert_eq!(marker(&path, 0), Some(point(0, 0)));
        assert_eq!(marker(&path, FLOW_MS / 2), Some(point(10, -10)));
        assert_eq!(marker(&path, FLOW_MS), Some(point(10, -30)));
    }
}
