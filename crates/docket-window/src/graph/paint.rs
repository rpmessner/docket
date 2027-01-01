use super::{
    Camera, Diagram, Pos, Theme,
    diagram::{Chain, HEAD},
    pixels, point, sum,
};
use gpui::{PathBuilder, Pixels, Point, Window, px, rgb};

impl Diagram {
    pub(super) fn paint(
        &self,
        camera: Camera,
        chain: Option<&Chain>,
        t: Theme,
        origin: Point<Pixels>,
        window: &mut Window,
    ) {
        let screen = |p: Pos| camera.project(p).map(pixels);
        // Paint lit lines last, since routes can share a track.
        for lit in [false, true] {
            for line in &self.lines {
                if chain.is_none_or(|chain| chain.lights_line(line)) != lit {
                    continue;
                }
                let (Some(&first), Some(&end)) = (line.points.first(), line.points.last()) else {
                    continue;
                };
                let color = rgb(t.muted).opacity(if !lit {
                    0.24
                } else if line.closed {
                    0.55
                } else {
                    1.
                });
                let mut path =
                    PathBuilder::stroke(px(if camera.below_readable() { 1. } else { 1.5 }));
                path.move_to(screen(first));
                for &p in line.points.iter().skip(1) {
                    path.line_to(screen(p));
                }
                path.translate(origin);
                if let Ok(shape) = path.build() {
                    window.paint_path(shape, color);
                }
                let mut arrow = PathBuilder::fill();
                for (i, delta) in [point(-2, -5), point(HEAD, 0), point(-2, 5)]
                    .into_iter()
                    .enumerate()
                {
                    let tip = screen(sum(end, delta));
                    if i == 0 {
                        arrow.move_to(tip);
                    } else {
                        arrow.line_to(tip);
                    }
                }
                arrow.close();
                arrow.translate(origin);
                if let Ok(shape) = arrow.build() {
                    window.paint_path(shape, color);
                }
            }
        }
    }
}
