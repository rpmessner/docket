//! Connect the measured stage cards. The blueprint decides which of these
//! pictured routes exist; everything else is listed as an alternate route.
use super::super::{Pos, difference, pixels, position, sum};
use crate::{Shell, theme::Theme};
use gpui::{Bounds, Div, PathBuilder, Pixels, canvas, point, prelude::*, px, rgb};
use std::collections::BTreeMap;

pub(super) const GAP: f32 = 26.;

pub(super) type Cards = BTreeMap<String, Bounds<Pixels>>;

#[derive(Clone, Copy)]
enum Route {
    Right,
    Left,
    Down,
    FeedbackLeft,
    FeedbackRight,
    Under,
}

const ROUTES: [(&str, &str, Route); 11] = [
    ("select", "prepare", Route::Right),
    ("prepare", "design", Route::Right),
    ("design", "build", Route::Right),
    ("build", "review", Route::Down),
    ("review", "correct", Route::FeedbackLeft),
    ("correct", "review", Route::FeedbackRight),
    ("review", "try-it", Route::Under),
    ("try-it", "publish", Route::Left),
    ("publish", "merge-approval", Route::Down),
    ("merge-approval", "integrate", Route::Right),
    ("integrate", "close-out", Route::Right),
];

pub(super) struct Layout(Vec<(&'static str, &'static str, Route)>);

impl Layout {
    pub(super) fn new(stages: &BTreeMap<&str, &docket_core::factory::Stage>) -> Self {
        Self(
            ROUTES
                .into_iter()
                .filter(|(from, to, _)| {
                    stages
                        .get(from)
                        .is_some_and(|stage| stage.next.iter().any(|target| target == to))
                })
                .collect(),
        )
    }

    pub(super) fn contains(&self, from: &str, to: &str) -> bool {
        self.0.iter().any(|&(a, b, _)| (a, b) == (from, to))
    }

    pub(super) fn paint(&self, t: Theme, cx: &Context<Shell>) -> impl IntoElement + use<> {
        let shell = cx.entity();
        let routes = self.0.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, app| {
                let relative = |p| position(Bounds::from_corners(bounds.origin, p).size.into());
                let cards = &shell.read(app).graph.factory.cards;
                let mut path = PathBuilder::stroke(px(1.5));
                for &(from, to, shape) in &routes {
                    if let (Some(a), Some(b)) = (cards.get(from), cards.get(to)) {
                        shape.trace(&mut path, *a, *b, relative);
                    }
                }
                path.translate(bounds.origin);
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(t.muted));
                }
            },
        )
        .absolute()
        .size_full()
    }
}

pub(super) fn measure(key: &str, card: Div, cx: &Context<Shell>) -> Div {
    let shell = cx.entity();
    let key = key.to_owned();
    card.on_children_prepainted(move |bounds, _, app| {
        if let [bounds] = bounds.as_slice() {
            shell.update(app, |shell, _| {
                shell.graph.factory.cards.insert(key.clone(), *bounds);
            });
        }
    })
}

impl Route {
    fn trace(
        self,
        path: &mut PathBuilder,
        a: Bounds<Pixels>,
        b: Bounds<Pixels>,
        relative: impl Fn(gpui::Point<Pixels>) -> Pos,
    ) {
        struct Rect {
            start: Pos,
            center: Pos,
            end: Pos,
        }
        let rect = |bounds: Bounds<Pixels>| Rect {
            start: relative(bounds.origin),
            center: relative(bounds.center()),
            end: relative(bounds.bottom_right()),
        };
        let from = rect(a);
        let to = rect(b);
        match self {
            Self::Right => arrow(
                path,
                &[
                    point(from.end.x, from.center.y),
                    point(to.start.x, to.center.y),
                ],
                point(1, 0),
            ),
            Self::Left => arrow(
                path,
                &[
                    point(from.start.x, from.center.y),
                    point(to.end.x, to.center.y),
                ],
                point(-1, 0),
            ),
            Self::Down => arrow(
                path,
                &[
                    point(from.center.x, from.end.y),
                    point(to.center.x, to.start.y),
                ],
                point(0, 1),
            ),
            Self::FeedbackLeft => {
                let y = from.center.y.saturating_sub(7);
                arrow(
                    path,
                    &[point(from.start.x, y), point(to.end.x, y)],
                    point(-1, 0),
                );
            }
            Self::FeedbackRight => {
                let y = from.center.y.saturating_add(7);
                arrow(
                    path,
                    &[point(from.end.x, y), point(to.start.x, y)],
                    point(1, 0),
                );
            }
            Self::Under => {
                let branch = from.center.x.saturating_add(from.end.x).div_euclid(2);
                let turn = from.end.y.saturating_add(13);
                arrow(
                    path,
                    &[
                        point(branch, from.end.y),
                        point(branch, turn),
                        point(to.center.x, turn),
                        point(to.center.x, to.end.y),
                    ],
                    point(0, -1),
                );
            }
        }
    }
}

fn arrow(path: &mut PathBuilder, route: &[Pos], direction: Pos) {
    if let [first, rest @ ..] = route {
        path.move_to(first.map(pixels));
        for p in rest {
            path.line_to(p.map(pixels));
        }
    }
    if let [.., tip] = route {
        let back = difference(*tip, direction.map(|n| n.saturating_mul(8)));
        let side = point(direction.y, direction.x.saturating_neg()).map(|n| n.saturating_mul(3));
        path.move_to(sum(back, side).map(pixels));
        path.line_to(difference(*tip, direction.map(|n| n.saturating_mul(2))).map(pixels));
        path.line_to(difference(back, side).map(pixels));
    }
}
