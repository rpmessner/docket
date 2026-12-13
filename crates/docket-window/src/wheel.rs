//! Capture sees wheel events even when a scrollable child consumes them.
//! The graph's bubble handler promotes that same burst to a zoom.
use crate::{Event, Shell};
use docket_wire::Detail;
use gpui::{Context, Pixels, Point, ScrollEvent, Task, px};
use std::time::Duration;

const GAP: Duration = Duration::from_millis(150);
pub(super) struct Burst {
    delta: Point<Pixels>,
    position: Point<Pixels>,
    zoom: Option<(i64, [i64; 2])>,
    _timer: Task<()>,
}
impl Shell {
    pub(super) fn scroll_tick(&mut self, event: &ScrollEvent, cx: &Context<Self>) {
        let mut delta = event.delta.pixel_delta(px(20.));
        let previous = self.wheel.take();
        if let Some(burst) = &previous {
            delta.x = [burst.delta.x, delta.x].into_iter().sum();
            delta.y = [burst.delta.y, delta.y].into_iter().sum();
        }
        // Dropping the previous GPUI task cancels its pending flush.
        let timer = cx.background_executor().timer(GAP);
        self.wheel = Some(Burst {
            delta,
            position: event.position,
            zoom: previous.and_then(|b| b.zoom),
            _timer: cx.spawn(async move |this, cx| {
                timer.await;
                drop(this.update(cx, |shell, _| shell.flush_wheel()));
            }),
        });
    }
    pub(super) fn wheel_zoom(&mut self, event: Event) {
        if self.apply_transition(event, None).is_ok()
            && let Some(burst) = &mut self.wheel
        {
            let (_, percent, pan) = self.graph.state();
            burst.zoom = Some((percent, pan));
        }
    }
    pub(super) fn flush_wheel(&mut self) {
        let Some(burst) = self.wheel.take() else {
            return;
        };
        let delta = [burst.delta.x.into(), burst.delta.y.into()];
        let position = [burst.position.x.into(), burst.position.y.into()];
        self.record(match burst.zoom {
            Some((percent, pan)) => Detail::Zoom {
                percent,
                pan,
                delta: Some(delta),
                position: Some(position),
            },
            None => Detail::Scroll { delta, position },
        });
    }
}
