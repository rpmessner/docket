mod view;
use docket_core::{
    Repository, Status, TicketType,
    ages::{Age, days_ago},
};

#[derive(Default)]
pub(super) struct Timeline {
    days: i32,
    rows: Vec<Row>,
}
struct Row {
    id: String,
    age: i32,
    idle: Option<i32>,
    note: Option<i32>,
    since: Option<i32>,
    single: bool,
    title: String,
    label: &'static str,
}
impl Timeline {
    pub(super) fn read(repo: &Repository) -> Result<Self, docket_core::ParseError> {
        let today = docket_core::status::today();
        repo.ages(&today, None, None)
            .map(|ages| Self::layout(&today, ages))
    }
    fn layout(today: &str, mut ages: Vec<Age<'_>>) -> Self {
        ages.retain(|a| a.ticket.status != Status::Closed);
        ages.sort_by_key(|a| (std::cmp::Reverse(a.idle_days), a.ticket.priority));
        let days = ages
            .iter()
            .map(|a| a.age_days)
            .max()
            .unwrap_or_default()
            .max(1);
        let rows = ages
            .into_iter()
            .map(|a| Row {
                id: a.ticket.id.clone(),
                title: a.ticket.title.clone(),
                age: a.age_days,
                idle: a.idle_days,
                note: a.last_note.and_then(|d| days_ago(today, d)),
                since: a.status_since.as_deref().and_then(|d| days_ago(today, d)),
                single: a.commits == Some(1),
                label: if a.ticket.ticket_type == TicketType::Epic {
                    "Epic"
                } else if a.ticket.status == Status::InProgress {
                    "Building"
                } else if a.ready {
                    "Ready"
                } else {
                    "Blocked"
                },
            })
            .collect();
        Self { days, rows }
    }
    pub(super) fn contains(&self, id: &str) -> bool {
        self.rows.iter().any(|row| row.id == id)
    }
    fn axis(&self, width: i32) -> Axis {
        Axis {
            days: self.days,
            width,
        }
    }
}
#[derive(Clone, Copy)]
struct Axis {
    days: i32,
    width: i32,
}
impl Axis {
    fn x(self, days: i32) -> i32 {
        let dx = i64::from(days)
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
    fn one_day_range_orders_idle_before_recent_before_unknown() {
        let ticket = docket_core::parse(include_str!(
            "../../docket-core/tests/fixtures/canonical.ticket"
        ))
        .expect("ticket");
        let age = |idle: Option<i32>| Age {
            ticket: &ticket,
            commits: idle.map(|_| 1),
            idle_days: idle,
            age_days: 1,
            last_commit: None,
            last_note: Some("2026-12-12"),
            status_since: None,
            ready: true,
            dirty: None,
        };
        let chart = Timeline::layout("2026-12-13", vec![age(None), age(Some(0)), age(Some(1))]);
        let [first, second, last]: &[Row; 3] =
            chart.rows.as_slice().try_into().expect("three tickets");
        assert_eq!(
            (first.idle, second.idle, last.idle),
            (Some(1), Some(0), None)
        );
        assert!(first.single && !last.single);
        assert_eq!((first.note, last.since), (Some(1), None));
        assert_eq!(
            (chart.axis(300).x(first.age), chart.axis(300).x(0)),
            (0, 300)
        );
    }
}
