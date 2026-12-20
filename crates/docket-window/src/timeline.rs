mod triage;
mod view;
use docket_core::{
    Repository,
    ages::{Age, days_ago},
};
pub(super) use triage::Decisions;

#[derive(Default)]
pub(super) struct Timeline {
    days: i32,
    rows: Vec<Row>,
    done: Vec<Row>,
    // Reuse the history read for List, including tickets omitted from Timeline.
    pub(super) dates: std::collections::BTreeMap<String, (i32, i32)>,
}
#[derive(Clone)]
struct Row {
    id: String,
    age: i32,
    idle: Option<i32>,
    commit: Option<i32>,
    note: Option<i32>,
    since: Option<i32>,
    single: bool,
    title: String,
}
impl Timeline {
    pub(super) fn read(repo: &Repository) -> Result<Self, docket_core::ParseError> {
        let today = docket_core::status::today();
        repo.ages(&today, None, None)
            .map(|ages| Self::layout(&today, ages))
    }
    fn layout(today: &str, mut ages: Vec<Age<'_>>) -> Self {
        let dates = ages
            .iter()
            .map(|a| {
                let latest = a
                    .idle_days
                    .into_iter()
                    .chain(a.last_note.and_then(|date| days_ago(today, date)))
                    .chain(
                        a.ticket
                            .closed
                            .as_deref()
                            .and_then(|date| days_ago(today, date)),
                    )
                    .min()
                    .unwrap_or(a.age_days);
                (a.ticket.id.clone(), (a.age_days, latest))
            })
            .collect();
        let mut done: Vec<_> = ages
            .extract_if(.., |a| a.ticket.status() == docket_core::Status::Closed)
            .filter(|a| a.ticket.ticket_type != docket_core::TicketType::Epic)
            .collect();
        done.sort_by_key(|a| std::cmp::Reverse(a.ticket.closed.as_deref()));
        docket_core::ages::triage_order(today, &mut ages);
        let days = ages
            .iter()
            .chain(&done)
            .map(|a| a.age_days)
            .max()
            .unwrap_or_default()
            .max(1);
        let row = |a: Age<'_>| Row {
            id: a.ticket.id.clone(),
            title: a.ticket.title.clone(),
            age: a.age_days,
            idle: a.effective_idle_days,
            commit: a.idle_days,
            note: a.last_note.and_then(|d| days_ago(today, d)),
            since: a.status_since.as_deref().and_then(|d| days_ago(today, d)),
            single: a.commits == Some(1),
        };
        Self {
            days,
            rows: ages.into_iter().map(row).collect(),
            done: done.into_iter().map(row).collect(),
            dates,
        }
    }
    pub(super) fn contains(&self, id: &str) -> bool {
        self.rows.iter().chain(&self.done).any(|row| row.id == id)
    }
    fn axis(&self, width: i32, view: Viewport) -> Axis {
        let days = view.span.unwrap_or(self.days).clamp(1, self.days);
        Axis {
            days,
            width,
            near: view.near.clamp(0, self.days.saturating_sub(days)),
            total: self.days,
        }
    }
}
#[derive(Clone, Copy)]
struct Axis {
    days: i32,
    width: i32,
    near: i32,
    total: i32,
}
#[derive(Clone, Copy)]
pub(super) struct Viewport {
    span: Option<i32>,
    near: i32,
    gesture: crate::graph::State,
    press: i32,
    start: i32,
}
impl Viewport {
    pub(super) fn resting(self) -> Self {
        Self {
            span: self.span,
            near: self.near,
            ..Self::default()
        }
    }
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            span: None,
            near: 0,
            gesture: crate::graph::State::Idle,
            press: 0,
            start: 0,
        }
    }
}
impl Viewport {
    fn zoom(&mut self, axis: Axis, inward: bool) {
        let days = if inward {
            axis.days.div_euclid(2).max(1)
        } else {
            axis.days.saturating_mul(2).min(axis.total)
        };
        self.span = (days < axis.total).then_some(days);
        self.near = axis.near.min(axis.total.saturating_sub(days));
    }
    fn pointer(&mut self, axis: Axis, event: crate::graph::Event, x: i32) {
        use crate::graph::{self, Event, State};
        if event == Event::Drag && self.gesture == State::Pressed && self.press.abs_diff(x) <= 4 {
            return;
        }
        let Ok(next) = graph::step(self.gesture, event) else {
            return;
        };
        self.gesture = next.to;
        if event == Event::Press {
            self.press = x;
            self.start = axis.near;
        }
        if next.effects.contains(&graph::Effect::Pan) {
            // Measure from press, so sub-day mouse moves accumulate.
            let delta = x
                .saturating_sub(self.press)
                .saturating_mul(axis.days)
                .checked_div(axis.width)
                .unwrap_or_default();
            self.near = self
                .start
                .saturating_add(delta)
                .clamp(0, axis.total.saturating_sub(axis.days));
        }
    }
}
impl Axis {
    fn visible(self, days: i32) -> bool {
        (self.near..=self.near.saturating_add(self.days)).contains(&days)
    }
    fn x(self, days: i32) -> i32 {
        let dx = i64::from(days.saturating_sub(self.near).max(0))
            .saturating_mul(i64::from(self.width))
            .checked_div(i64::from(self.days))
            .unwrap_or_default();
        self.width
            .saturating_sub(i32::try_from(dx).unwrap_or(i32::MAX))
            .clamp(0, self.width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_and_drag_stay_in_history_and_ignore_four_pixels() {
        use crate::graph::Event;
        let chart = Timeline {
            days: 60,
            ..Timeline::default()
        };
        let mut view = Viewport::default();
        view.zoom(chart.axis(120, view), true);
        let axis = chart.axis(120, view);
        assert_eq!(axis.days, 30);
        view.pointer(axis, Event::Press, 10);
        view.pointer(axis, Event::Drag, 14);
        assert_eq!(view.near, 0);
        view.pointer(axis, Event::Drag, 50);
        let moved = chart.axis(120, view);
        assert_eq!((moved.x(40), moved.x(10)), (0, 120));
        view.pointer(moved, Event::Drag, 200);
        assert_eq!(view.near, 30);
        view.pointer(moved, Event::Release, 200);
        view.zoom(chart.axis(120, view), false);
        assert_eq!(chart.axis(120, view).near, 0);
    }
    #[test]
    fn one_day_range_orders_idle_before_recent_before_unknown() {
        use docket_core::ages::IdleBasis::{Commit, Note};
        let ticket = docket_core::parse(include_str!(
            "../../docket-core/tests/fixtures/canonical.ticket"
        ))
        .expect("ticket");
        let age = |commits, idle, effective, basis, age_days| Age {
            ticket: &ticket,
            commits,
            idle_days: idle,
            effective_idle_days: effective,
            idle_basis: basis,
            age_days,
            last_commit: None,
            last_note: Some("2026-12-12"),
            status_since: None,
            ready: true,
            dirty: None,
        };
        let chart = Timeline::layout(
            "2026-12-13",
            vec![
                age(None, None, None, None, 1),
                age(Some(2), Some(0), Some(0), Some(Commit), 1),
                age(Some(1), Some(0), Some(1), Some(Note), 1),
            ],
        );
        let [first, second, last]: &[Row; 3] =
            chart.rows.as_slice().try_into().expect("three tickets");
        assert_eq!(
            (first.idle, second.idle, last.idle),
            (Some(1), Some(0), None)
        );
        assert!(first.single && !last.single);
        assert_eq!(first.commit, Some(0));
        assert_eq!((first.note, last.since), (Some(1), None));
        assert_eq!(
            (
                chart.axis(300, Viewport::default()).x(first.age),
                chart.axis(300, Viewport::default()).x(0)
            ),
            (0, 300)
        );
    }
}
