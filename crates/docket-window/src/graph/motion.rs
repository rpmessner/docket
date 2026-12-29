//! Integer milliseconds and percent opacity; the shell supplies one clock per frame.
use super::{Backlog, DiagramState, Status, Work};
use std::time::{Duration, Instant};

const BREATH_MS: u64 = 3600;
pub(super) const FLOW_MS: u64 = 5000;
const SETTLE_MS: u64 = 360;
const REST: u64 = 78;
const SWING: u64 = 12;
pub(super) const FLOW_ALPHA: f32 = 0.48;
pub(super) const FRAME: Duration = Duration::from_millis(66);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Motion {
    Still,
    Waiting,
    Running,
    Settle(Instant),
}

pub(super) fn motion(state: DiagramState, go: bool, closed_at: Option<Instant>) -> Motion {
    match state {
        Work(Status::Building) => Motion::Running,
        Work(Status::Ready) if go => Motion::Waiting,
        Work(Status::Closed) => closed_at.map_or(Motion::Still, Motion::Settle),
        Work(Status::Ready | Status::Blocked | Status::Stalled) | Backlog => Motion::Still,
    }
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub(super) struct Sample {
    pub light: u64,
    pub flow: Option<u64>,
    pub animate: bool,
}

impl Motion {
    fn sample(self, id: &str, start: Instant, now: Instant, reduced: bool) -> Sample {
        let millis = |since| {
            u64::try_from(now.saturating_duration_since(since).as_millis()).unwrap_or(u64::MAX)
        };
        match self {
            Self::Running if !reduced => {
                let offset = id.bytes().fold(0_u64, |hash, b| {
                    (hash ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
                });
                let phase = |period: u64| {
                    offset
                        .wrapping_add(millis(start))
                        .checked_rem(period)
                        .unwrap_or_default()
                };
                let distance = phase(BREATH_MS).abs_diff(BREATH_MS / 2);
                let rise = distance.saturating_mul(SWING * 4) / BREATH_MS;
                Sample {
                    light: (REST - SWING).saturating_add(rise),
                    flow: Some(phase(FLOW_MS)),
                    animate: true,
                }
            }
            Self::Running | Self::Waiting => Sample {
                light: REST,
                ..Sample::default()
            },
            Self::Settle(at) if !reduced && millis(at) < SETTLE_MS => {
                let left = SETTLE_MS.saturating_sub(millis(at));
                Sample {
                    light: REST.saturating_mul(left).saturating_mul(left) / (SETTLE_MS * SETTLE_MS),
                    flow: None,
                    animate: true,
                }
            }
            Self::Still | Self::Settle(_) => Sample::default(),
        }
    }
}

#[derive(Default)]
pub(super) struct Playback {
    // Only transitions observed on the visible diagram count. A refresh
    // during the fade must preserve its original timestamp.
    open: std::collections::BTreeSet<String>,
    closing: std::collections::BTreeMap<String, Instant>,
    pending: Option<gpui::Task<()>>,
}

impl Playback {
    fn closure(&mut self, id: &str, state: DiagramState, now: Instant) -> Option<Instant> {
        if matches!(state, Work(Status::Closed)) {
            if self.open.remove(id) {
                self.closing.insert(id.to_owned(), now);
            }
            self.closing.get(id).copied()
        } else {
            if !self.open.contains(id) {
                self.open.insert(id.to_owned());
                self.closing.remove(id);
            }
            None
        }
    }
}

impl super::Viewport {
    #[cfg(test)]
    pub(crate) fn frame_pending(&self) -> bool {
        self.playback.pending.is_some()
    }

    pub(crate) fn animate(
        &mut self,
        visible: bool,
        start: Instant,
        now: Instant,
        cx: &mut gpui::Context<super::Shell>,
    ) {
        let map = self.on_map();
        let Some(Ok(diagrams)) = self.diagrams.as_mut().filter(|_| visible) else {
            self.playback = Playback::default();
            return;
        };
        let reduced = self.capture_motion.unwrap_or_else(|| cx.reduce_motion());
        let mut active = false;
        if map && self.map.includes(super::graph::EpicGroup::Active) {
            for d in diagrams
                .iter_mut()
                .filter(|d| d.summary.group == super::graph::EpicGroup::Active)
            {
                let sample = Motion::Running.sample(&d.id, start, now, reduced);
                d.light = sample.light;
                active |= sample.animate;
            }
        } else if !map && let Some(diagram) = diagrams.get_mut(self.current) {
            for card in &mut diagram.cards {
                let closed_at = self.playback.closure(&card.id, card.state, now);
                card.sample = motion(card.state, card.go.is_some(), closed_at)
                    .sample(&card.id, start, now, reduced);
                active |= card.sample.animate;
            }
        }
        // A shot borrows the live viewport but runs in a different GPUI app.
        // It can sample motion, never own the next frame.
        if self.capture_motion.is_some() {
            return;
        }
        if !active {
            self.playback.pending = None;
        } else if self.playback.pending.is_none() {
            self.playback.pending = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(FRAME).await;
                drop(this.update(cx, |shell, cx| {
                    shell.graph.playback.pending = None;
                    cx.notify();
                }));
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_offsets_repeat_and_flow_advances() {
        let start = Instant::now();
        let at =
            |id, ms| Motion::Running.sample(id, start, start + Duration::from_millis(ms), false);
        let a = at("test-1", 0);
        assert_ne!(a.flow, at("test-2", 0).flow);
        assert_ne!(a.light, at("test-2", 0).light);
        assert_eq!(a.light, at("test-1", BREATH_MS).light);
        assert_eq!(a.flow, at("test-1", FLOW_MS).flow);
        assert_ne!(a.flow, at("test-1", 100).flow);
    }

    #[test]
    fn closure_requires_a_visible_predecessor_and_does_not_restart() {
        let now = Instant::now();
        let next = now + FRAME;
        for open in [Work(Status::Ready), Backlog] {
            let mut playback = Playback::default();
            let closed = Work(Status::Closed);
            assert_eq!(playback.closure("id", closed, now), None);
            assert_eq!(playback.closure("id", open, now), None);
            assert_eq!(playback.closure("id", closed, now), Some(now));
            assert_eq!(playback.closure("id", closed, next), Some(now));
        }
    }

    #[test]
    fn settle_eases_out_and_stops() {
        let start = Instant::now();
        let at = |ms| {
            Motion::Settle(start).sample("id", start, start + Duration::from_millis(ms), false)
        };
        assert!(at(0).light > at(180).light * 2);
        assert!(at(180).light > 0);
        assert_eq!(at(360), Sample::default());
    }

    #[test]
    fn only_work_and_new_closures_request_frames() {
        let now = Instant::now();
        for (state, go, closed_at, expected) in [
            (Work(Status::Building), false, None, Motion::Running),
            (Work(Status::Ready), true, None, Motion::Waiting),
            (Work(Status::Ready), false, None, Motion::Still),
            (Work(Status::Blocked), true, None, Motion::Still),
            (Backlog, false, None, Motion::Still),
            (Work(Status::Closed), false, None, Motion::Still),
            (Work(Status::Closed), false, Some(now), Motion::Settle(now)),
        ] {
            let kind = motion(state, go, closed_at);
            assert_eq!(kind, expected);
            assert_eq!(
                kind.sample("a", now, now, false).animate,
                matches!(expected, Motion::Running | Motion::Settle(_))
            );
            let reduced = kind.sample("a", now, now, true);
            assert!(!reduced.animate);
            assert!(reduced.flow.is_none());
            assert_eq!(
                reduced.light > 0,
                matches!(kind, Motion::Running | Motion::Waiting)
            );
        }
    }
}
