use super::{Camera, Diagram, Pos, Theme, diagram::HEAD, difference, pixels, point, sum};
use gpui::{PathBuilder, Pixels, Point, Window, px, rgb};

// Each pair of bends is separated by at least a row. Even in the tightest
// gutter the six-pixel fillets clear the card and arrowhead.
fn route(points: &[Pos], camera: Camera, hot: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(if hot { px(2.5) } else { px(1.5) });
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
            draw(route(&line.points, camera, priority.0), priority);
            if let Some(&end) = line.points.last() {
                arrows.insert(&line.to, (end, priority));
            }
        }
        for (end, priority) in arrows.into_values() {
            draw(arrow(end, camera), priority);
        }
    }
}
