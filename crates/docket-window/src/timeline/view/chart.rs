mod quiet;

use super::{Axis, LOCAL_METADATA, Row, Shell, Theme, Timeline, pixels, strip};
use crate::timeline::Viewport;
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};
use jiff::{ToSpan, civil::Date};
pub(super) use quiet::one_commit;
use std::ops::Range;

// Two 16px gutters, two 12px card insets, and the gap before the track.
const FRAME: i32 = 2 * 16 + 2 * 12 + 12;
const REMOTE_RESERVED: i32 = FRAME + 152 + 72 + 12;
const LOCAL_RESERVED: i32 = FRAME + LOCAL_METADATA;

pub(super) struct Chart {
    axis: Axis,
    columns: Vec<Range<i32>>,
    today: Date,
}

#[derive(Default)]
enum Fill {
    BeforeCreation,
    #[default]
    Neutral,
    Commit,
    Idle,
}

#[derive(Default)]
struct Marks {
    created: bool,
    since: bool,
    note: bool,
    fill: Fill,
}

impl Marks {
    fn tile(&self, t: Theme) -> Div {
        let fill = match self.fill {
            Fill::Commit => t.accent,
            Fill::Idle => t.needs_you,
            Fill::BeforeCreation => t.well,
            Fill::Neutral => t.border,
        };
        let edge = |color| {
            div()
                .absolute()
                .inset_0()
                .rounded_sm()
                .border_color(rgb(color))
        };
        div()
            .relative()
            .rounded_sm()
            .h(px(12.))
            .bg(rgb(fill))
            .when(matches!(self.fill, Fill::Idle), |d| d.opacity(0.75))
            .when(self.created, |d| d.child(edge(t.foreground).border_l_2()))
            .when(self.since, |d| d.child(edge(t.colors[1]).border_t_2()))
            .when(self.note, |d| d.child(edge(t.identity).border_b_2()))
    }
}

fn legend(t: Theme, compact: bool) -> Div {
    let keys = [
        (
            "Created",
            t.foreground,
            Marks {
                created: true,
                ..Marks::default()
            },
        ),
        (
            "Status since",
            t.colors[1],
            Marks {
                since: true,
                ..Marks::default()
            },
        ),
        (
            "Last note",
            t.identity,
            Marks {
                note: true,
                ..Marks::default()
            },
        ),
        (
            "Last commit",
            t.accent,
            Marks {
                fill: Fill::Commit,
                ..Marks::default()
            },
        ),
        (
            "Idle",
            t.needs_you,
            Marks {
                fill: Fill::Idle,
                ..Marks::default()
            },
        ),
    ];
    strip()
        .gap_4()
        .text_sm()
        .when(compact, |d| d.gap_2().text_xs())
        .children(keys.into_iter().map(|(label, color, marks)| {
            strip().gap_1().child(marks.tile(t).w(px(17.))).child(
                div()
                    .map(crate::hit!(label))
                    .text_color(rgb(color))
                    .child(label),
            )
        }))
}

impl Chart {
    pub(super) fn remote(chart: &Timeline, width: i32, view: Viewport) -> Self {
        Self::with_reserved(chart, width, view, REMOTE_RESERVED)
    }

    pub(super) fn local(chart: &Timeline, width: i32, view: Viewport) -> Self {
        Self::with_reserved(chart, width, view, LOCAL_RESERVED)
    }

    fn with_reserved(chart: &Timeline, width: i32, view: Viewport, reserved: i32) -> Self {
        let axis = chart.axis(width.saturating_sub(reserved).max(1), view);
        // Bound the work by the pane, not the age of the oldest ticket. Each
        // bucket includes its newer endpoint; adjacent buckets share no day.
        let span = axis.days.saturating_add(1);
        let count = axis.width.div_euclid(22).clamp(1, span);
        let boundary = |i: i32| {
            axis.near
                .saturating_add(i.saturating_mul(span).div_euclid(count))
        };
        let columns = (0..count)
            .rev()
            .map(|i| boundary(i)..boundary(i.saturating_add(1)))
            .collect();
        Self {
            axis,
            columns,
            today: jiff::Zoned::now().date(),
        }
    }

    fn date(&self, offset: i32) -> Date {
        self.today.checked_sub(offset.days()).unwrap_or(Date::MIN)
    }

    fn range(&self) -> String {
        let first = self.date(self.axis.near.saturating_add(self.axis.days));
        let last = self.date(self.axis.near);
        if first.year() != last.year() {
            format!(
                "{}–{}",
                first.strftime("%b %-d %Y"),
                last.strftime("%b %-d %Y")
            )
        } else if first.month() != last.month() {
            format!("{}–{}", first.strftime("%b %-d"), last.strftime("%b %-d"))
        } else {
            format!("{}–{}", first.strftime("%b %-d"), last.day())
        }
    }

    pub(super) fn header(&self, count: usize, single: bool, t: Theme, cx: &Context<Shell>) -> Div {
        let count = format!("{count} open ticket{}", if count == 1 { "" } else { "s" });
        let range = self.range();
        let compact = self.axis.width < 354 || range.len() > 12 && self.axis.width < 450;
        let title = strip()
            .h(px(48.))
            .justify_between()
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child("Longest idle first"),
            )
            .child(
                div()
                    .map(crate::hit!(count.clone()))
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child(count),
            );
        let key = strip()
            .h(px(32.))
            .justify_between()
            .child(
                div()
                    .map(crate::hit!("date range"))
                    .text_sm()
                    .min_w_0()
                    .truncate()
                    .child(range),
            )
            .child(legend(t, compact));
        let scale = self
            .axis
            .gestures(cx)
            .flex()
            .gap(px(3.))
            .children(self.columns.iter().map(|days| {
                div()
                    .map(crate::hit!(format!("day {}", days.start)))
                    .flex_1()
                    .min_w_0()
                    .text_center()
                    .when(days.start == 0, |d| {
                        d.text_color(rgb(t.accent)).font_weight(FontWeight::BOLD)
                    })
                    .child(self.date(days.start).day().to_string())
            }));
        div()
            .flex_none()
            .px_4()
            .child(title)
            .child(key)
            .when(single, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .child("¹ One commit: idle since last note or creation"),
                )
            })
            .child(
                strip()
                    .px_3()
                    .gap_3()
                    .h(px(28.))
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(div().w(px(236.)).child("Ticket and status"))
                    .child(scale),
            )
    }

    fn fill(row: &Row, days: &Range<i32>) -> Fill {
        if row.commit.is_some_and(|n| days.contains(&n)) {
            Fill::Commit
        } else if days.start > row.age {
            Fill::BeforeCreation
        } else if row.idle.is_some_and(|n| days.start < n) {
            Fill::Idle
        } else {
            Fill::Neutral
        }
    }

    pub(super) fn track(&self, row: &Row, t: Theme) -> Div {
        strip()
            .map(crate::hit!(format!("{} track", row.id)))
            .w(pixels(self.axis.width))
            .gap(px(3.))
            .children(self.columns.iter().map(|days| {
                let marks = Marks {
                    created: days.contains(&row.age),
                    since: row.since.is_some_and(|n| days.contains(&n)),
                    note: row.note.is_some_and(|n| days.contains(&n)),
                    fill: Self::fill(row, days),
                };
                marks.tile(t).flex_1().when(marks.created, |d| {
                    d.map(crate::hit!(format!("{} created", row.id)))
                })
            }))
    }
}
