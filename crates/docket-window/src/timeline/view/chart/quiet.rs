use super::{Chart, Fill, Row, Shell, Theme, strip};
use crate::connection::Tip;
use gpui::{Div, div, prelude::*, px, rgb};
use jiff::civil::Date;

const ONE_COMMIT: &str = "¹ One commit: idle since last note or creation";

pub(in crate::timeline::view) fn one_commit(t: Theme) -> Div {
    div().child(
        div()
            .id("one-commit")
            .child("¹")
            .tooltip(move |_, cx| cx.new(|_| Tip(ONE_COMMIT.into(), t)).into()),
    )
}

#[derive(Clone, Copy)]
enum Cell {
    Commit,
    Idle,
    NoActivity,
}

impl Cell {
    fn label(self) -> &'static str {
        match self {
            Self::Commit => "Commit",
            Self::Idle => "Idle",
            Self::NoActivity => "No activity",
        }
    }

    fn tile(self, event: bool, t: Theme) -> Div {
        // The approved light and dark palettes keep the fills distinct from the
        // row, hover and selection surfaces. Shape carries the state as well.
        let ([commit, idle, quiet], ink) = if t.is_light() {
            ([0x0018_3e82, 0x0079_3d30, 0x0061_6a7d], 0x00ff_ffff)
        } else {
            ([0x00b7_d4ff, 0x00e4_b4a7, 0x00a0_a6ba], 0x0010_1019)
        };
        let (fill, height) = match self {
            Self::Commit => (commit, 14.),
            Self::Idle => (idle, 14.),
            Self::NoActivity => (quiet, 8.),
        };
        strip()
            .relative()
            .justify_center()
            .h(px(height))
            .w_full()
            .bg(rgb(fill))
            .when(!matches!(self, Self::Idle), Styled::rounded_sm)
            .when(matches!(self, Self::Idle), |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(3.))
                        .w(px(2.))
                        .h(px(6.))
                        .bg(rgb(ink)),
                )
            })
            .when(event, |d| {
                d.child(div().size(px(5.)).rounded_full().bg(rgb(ink)))
            })
    }
}

fn day_tip(
    first: Date,
    last: Date,
    state: Cell,
    commit: Option<Date>,
    events: [(Option<Date>, &'static str); 3],
) -> String {
    let grouped = first != last;
    let first = first.strftime("%b %-d, %Y");
    let mut text = if grouped {
        format!(
            "{first}–{} · {}",
            last.strftime("%b %-d, %Y"),
            state.label()
        )
    } else {
        format!("{first} · {}", state.label())
    };
    let append_date = |text: &mut String, date: Date| {
        text.push_str(" (");
        text.push_str(&date.strftime("%b %-d, %Y").to_string());
        text.push(')');
    };
    if grouped && let Some(commit) = commit {
        append_date(&mut text, commit);
    }
    for (date, label) in events {
        if let Some(date) = date {
            text.push_str(" · ");
            text.push_str(label);
            if grouped {
                append_date(&mut text, date);
            }
        }
    }
    text
}

impl Chart {
    pub(in crate::timeline::view) fn local_header(
        &self,
        single: bool,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let key = |cell: Cell| {
            strip()
                .gap_1()
                .child(div().w(px(17.)).child(cell.tile(false, t)))
                .child(div().map(crate::hit!(cell.label())).child(cell.label()))
        };
        strip()
            .map(crate::hit!("Timeline legend"))
            .relative()
            .w_full()
            .h(px(36.))
            .line_height(px(18.))
            .pl(px(28.))
            .gap_4()
            .text_sm()
            // The blank part above the track keeps the same gesture region.
            .child(
                self.axis
                    .gestures(cx)
                    .absolute()
                    .right(px(28.))
                    .top_0()
                    .h_full(),
            )
            .child(key(Cell::Commit).when(single, |d| {
                d.child(one_commit(t).map(crate::hit!("Timeline one commit")).px_1())
            }))
            .child(key(Cell::Idle))
            .child(key(Cell::NoActivity))
            .child(div().map(crate::hit!("• Event")).child("• Event"))
    }

    pub(in crate::timeline::view) fn local_track(&self, row: &Row, t: Theme) -> Div {
        strip()
            .map(crate::hit!(format!("{} track", row.id)))
            .w(super::pixels(self.axis.width))
            .h(px(14.))
            .gap(px(3.))
            .children(self.columns.iter().map(|days| {
                let state = match Self::fill(row, days) {
                    Fill::Commit => Cell::Commit,
                    Fill::Idle => Cell::Idle,
                    Fill::Neutral | Fill::BeforeCreation => Cell::NoActivity,
                };
                let date =
                    |age: Option<i32>| age.filter(|n| days.contains(n)).map(|n| self.date(n));
                let events = [
                    (date(Some(row.age)), "Created"),
                    (date(row.since), "Status since"),
                    (date(row.note), "Last note"),
                ];
                let first = self.date(days.end.saturating_sub(1));
                let last = self.date(days.start);
                let commit = date(row.commit);
                strip()
                    .map(crate::hit!(format!("{} day {}", row.id, days.start)))
                    .when(days.contains(&row.age), |d| {
                        d.map(crate::hit!(format!("{} created", row.id)))
                    })
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(state.tile(events.iter().any(|(date, _)| date.is_some()), t))
                    .id(("day", days.start.cast_unsigned()))
                    .tooltip(move |_, cx| {
                        cx.new(|_| Tip(day_tip(first, last, state, commit, events), t))
                            .into()
                    })
            }))
    }
}
