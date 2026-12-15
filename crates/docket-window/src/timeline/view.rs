use super::{Axis, Row, Timeline};
use crate::{Event, Shell, theme::Theme};
use gpui::{
    Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollEvent,
    SharedString, div, prelude::*, px, rgb,
};

impl Timeline {
    pub(crate) fn far_track(item: &docket_core::remote::TicketRow, span: i32, t: Theme) -> Div {
        let age = |day: &str| docket_core::ages::days_ago(&item.today, day);
        let row = Row {
            id: item.id.clone(),
            title: item.title.clone(),
            age: item.age_days,
            idle: item.effective_idle_days,
            commit: item.last_commit.as_deref().and_then(age),
            note: item.last_note.as_deref().and_then(age),
            since: item.status_since.as_deref().and_then(age),
            single: false,
        };
        let axis = Axis {
            days: span,
            total: span,
            width: 290,
            near: 0,
        };
        div().relative().h(px(64.)).child(row.track(axis, t))
    }
}

fn pixels(n: i32) -> Pixels {
    Pixels::from(f64::from(n))
}
fn strip() -> Div {
    div().flex().items_center().flex_none()
}

// Leave room for centered date labels. Absolute row offsets start inside
// the list gutter and status border, before the text padding.
const GUTTER: i32 = 16;
const BORDER: i32 = 3;
const INSET: i32 = 40;
const LINE: i32 = 41;

impl Shell {
    pub(crate) fn timeline(&self) -> Option<&Timeline> {
        self.model.as_ref()?.timelines.get(&self.repo()?.root)
    }
    pub(crate) fn timeline_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let groups: Vec<_> = self
            .ticket_repos()
            .into_iter()
            .filter_map(|repo| {
                let chart = self.model.as_ref()?.timelines.get(&repo.root)?;
                Some((repo, chart, self.displayed_rows(&repo.root, chart)))
            })
            .collect();
        let Some((_, chart, _)) = groups.iter().max_by_key(|(_, chart, _)| chart.days) else {
            return div().p_4().child("Timeline unavailable.");
        };
        if groups.iter().all(|(_, _, rows)| rows.is_empty()) {
            return div().p_4().child("No open tickets.");
        }
        let width = i32::try_from(self.ticket_width()).unwrap_or(i32::MAX);
        let axis = chart.axis(width.saturating_sub(2 * INSET).max(1), self.time_view);
        let rows = || groups.iter().flat_map(|(_, _, rows)| rows.iter().copied());
        let mut hints = strip()
            .px_4()
            .text_color(rgb(t.muted))
            .text_xs()
            .child("Longest idle first")
            .child(div().flex_1());
        if axis.total > 1 {
            hints = hints.child("Wheel on dates to zoom · Drag to pan");
        }
        let header = div()
            .flex_none()
            .text_xs()
            .text_color(rgb(t.muted))
            .children(axis.legend(rows(), t))
            .when(rows().any(|row| row.single), |s| {
                s.child(
                    div()
                        .px_4()
                        .child("¹ One commit: idle since last note or creation"),
                )
            })
            .child(hints)
            .child(div().pl(pixels(INSET)).child(axis.header(cx)));
        let mut list = div()
            .id(("timeline", self.repo))
            .track_scroll(&self.scroll.timeline)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(pixels(GUTTER));
        for (repo, _, rows) in groups {
            if rows.is_empty() {
                continue;
            }
            list = list.child(
                div()
                    .id(SharedString::from(repo.root.to_string_lossy().into_owned()))
                    .when(self.all_projects(), |d| {
                        d.child(Self::section(&repo.root, rows.len(), t))
                    })
                    .children(
                        rows.into_iter()
                            .map(|row| row.view(axis, t, self, repo, cx)),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .when_some(self.triage.focus.as_ref(), InteractiveElement::track_focus)
            .on_key_down(cx.listener(super::triage::tab))
            .child(header)
            .child(list)
    }
}
impl Axis {
    fn legend<'a>(self, rows: impl Iterator<Item = &'a Row>, t: Theme) -> Option<Div> {
        let [_, ready, _] = t.colors;
        let visible = |days| self.visible(days);
        let mut created = false;
        let mut note = false;
        let mut commit = false;
        let mut since = false;
        let mut idle = false;
        for row in rows {
            created |= visible(row.age);
            note |= row.note.is_some_and(visible);
            commit |= row.commit.is_some_and(visible);
            since |= row.since.is_some_and(visible);
            // A clipped idle bar can span the view even when its start is offscreen.
            idle |= row.idle.is_some_and(|days| self.x(days) < self.width);
        }
        let keys = [
            ("○ Created", t.foreground, created),
            ("◆ Last note", t.foreground, note),
            ("● Last commit", t.accent, commit),
            ("▪ Status since", ready, since),
            ("━ Idle", t.needs_you, idle),
        ];
        let mut legend = strip()
            .h(px(26.))
            .px_4()
            .gap_2()
            .text_xs()
            .overflow_hidden()
            .whitespace_nowrap();
        for (name, color, shown) in keys {
            if shown {
                legend = legend.child(
                    div()
                        .map(crate::hit!(name))
                        .text_color(rgb(color))
                        .child(name),
                );
            }
        }
        keys.iter().any(|key| key.2).then_some(legend)
    }
    fn header(self, cx: &Context<Shell>) -> Div {
        use crate::graph::Event as Pointer;
        let x = |v: Pixels| i32::try_from(u32::from(v)).unwrap_or(i32::MAX);
        let mut track = div()
            .map(crate::hit!("timeline scale"))
            .cursor(gpui::CursorStyle::OpenHand)
            .on_scroll(cx.listener(move |shell, e: &ScrollEvent, _, cx| {
                let dy = e.delta.pixel_delta(px(20.)).y;
                if dy != px(0.) {
                    shell.time_view.zoom(self, dy > px(0.));
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |shell, e: &MouseDownEvent, _, _| {
                    shell
                        .time_view
                        .pointer(self, Pointer::Press, x(e.position.x));
                }),
            )
            .on_mouse_move(cx.listener(move |shell, e: &MouseMoveEvent, _, cx| {
                if e.dragging() {
                    shell
                        .time_view
                        .pointer(self, Pointer::Drag, x(e.position.x));
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |shell, e: &MouseUpEvent, _, _| {
                    shell
                        .time_view
                        .pointer(self, Pointer::Release, x(e.position.x));
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(move |shell, e: &MouseUpEvent, _, _| {
                    shell
                        .time_view
                        .pointer(self, Pointer::Cancel, x(e.position.x));
                }),
            )
            .relative()
            .w(pixels(self.width))
            .h(px(28.))
            .line_height(px(28.))
            .flex_none();
        // Space ticks by whole days so rounding cannot crowd adjacent labels.
        let slots = self.width.div_euclid(84).max(1);
        let step = self
            .days
            .saturating_add(slots.saturating_sub(1))
            .div_euclid(slots);
        let count = self.days.div_euclid(step.max(1)).max(1);
        for i in 0..=count {
            let days = self
                .days
                .saturating_mul(i)
                .checked_div(count)
                .unwrap_or_default()
                .saturating_add(self.near);
            let label = if days == 0 {
                "Today".to_owned()
            } else {
                format!("{days}d ago")
            };
            track = track.child(
                div()
                    .absolute()
                    .left(pixels(self.x(days).saturating_sub(36)))
                    .w(px(72.))
                    .text_center()
                    .child(label),
            );
        }
        track
    }
}
fn elapsed(idle: Option<i32>, age: i32) -> String {
    let days = |n| {
        if n == 1 {
            "1 day".to_owned()
        } else {
            format!("{n} days")
        }
    };
    let age = match age {
        0 => "created today".to_owned(),
        _ => format!("{} old", days(age)),
    };
    match idle {
        Some(n) => format!("idle {}, {age}", days(n)),
        None => age,
    }
}

impl Row {
    fn status(
        &self,
        shell: &Shell,
        repo: &docket_core::Repository,
        t: Theme,
    ) -> (&'static str, u32) {
        use docket_core::{
            TicketType,
            graph::{self, State},
        };
        let [building, ready, blocked] = t.colors;
        let Some(ticket) = repo.get(&self.id) else {
            return ("Unavailable", t.muted);
        };
        let live = shell.live.as_ref();
        match graph::state(repo, ticket, live) {
            State::Closed => ("Closed", t.closed),
            _ if ticket.is_backlogged() => ("Backlog", t.muted),
            _ if repo.owner_hold(&self.id, live).is_some() => ("Waiting on you", t.needs_you),
            _ if graph::stale_claim(ticket, live) => ("claimed, nothing running", t.needs_you),
            _ if ticket.ticket_type == TicketType::Epic => ("Epic", t.foreground),
            State::Building => ("Building", building),
            State::Ready => ("Ready", ready),
            State::Blocked => ("Blocked", blocked),
        }
    }
    fn view(
        &self,
        axis: Axis,
        t: Theme,
        shell: &Shell,
        repo: &docket_core::Repository,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let (label, color) = self.status(shell, repo, t);
        let root = repo.root.clone();
        let picked = shell.selected.as_deref() == Some(&self.id)
            && shell.repo().is_some_and(|r| r.root == root);
        let id = self.id.clone();
        let marker = if self.single { "¹" } else { "" };
        let meta = format!("{}{marker}", self.id);
        let title = strip()
            .w_full()
            .h(px(24.))
            .when(
                repo.owner_hold(&self.id, shell.live.as_ref()).is_none(),
                |d| d.children(Shell::go_marker(repo, &self.id, t)),
            )
            .child(
                div()
                    .map(crate::hit!(format!("{} title", self.id)))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(self.title.clone()),
            );
        let facts = div()
            .flex_1()
            .min_w_0()
            .text_xs()
            .text_color(rgb(t.muted))
            .child(div().truncate().child(format!("{meta} · {label}")))
            .child(div().truncate().child(elapsed(self.idle, self.age)));
        let actions = strip().w_full().h(px(38.)).child(facts).child(
            strip()
                .w(px(300.))
                .justify_end()
                .child(self.controls(shell, repo, t, picked, cx)),
        );
        strip()
            .id(SharedString::from(id.clone()))
            .map(crate::hit!(id.clone()))
            .flex_col()
            .items_start()
            .group("timeline-row")
            .when(matches!(label, "Backlog" | "Closed"), |s| {
                s.text_color(rgb(t.muted))
            })
            .rounded_md()
            .h(pixels(LINE + 56))
            .justify_between()
            .pb(px(3.))
            .pl(px(7.))
            .pr(px(36.))
            .border_l(pixels(BORDER))
            .border_color(rgb(color))
            .bg(rgb(if picked { t.border } else { t.surface }))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(t.border)))
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.target_project(&root) {
                    s.activate(Event::Pick, Some(id.clone()), cx);
                }
            }))
            .child(title)
            .child(actions)
            .child(self.track(axis, t))
    }
    fn track(&self, axis: Axis, t: Theme) -> Div {
        let mut track = div()
            .absolute()
            .left(pixels(INSET - GUTTER - BORDER))
            .top_0()
            .h_full()
            .w(pixels(axis.width))
            .child(
                div()
                    .absolute()
                    .map(crate::hit!(format!("{} track", self.id)))
                    .top(pixels(LINE - 1))
                    .h(px(2.))
                    .w_full()
                    .bg(rgb(t.muted))
                    .opacity(0.35),
            );
        let created = axis.x(self.age);
        track = track.child(
            div()
                .absolute()
                .map(crate::hit!(format!("{} rail", self.id)))
                .left(pixels(axis.width.saturating_sub(1)))
                .w(px(2.))
                .h_full()
                .bg(rgb(t.muted))
                .opacity(0.55),
        );
        if let Some(days) = self.idle {
            let x = axis.x(days);
            track = track
                .child(
                    div()
                        .absolute()
                        .left(pixels(x.min(created)))
                        .top(pixels(LINE - 1))
                        .w(pixels(x.max(created).saturating_sub(x.min(created))))
                        .h(px(2.))
                        .bg(rgb(t.muted)),
                )
                .child(
                    div()
                        .absolute()
                        .left(pixels(x))
                        .top(pixels(LINE - 2))
                        .w(pixels(axis.width.saturating_sub(x)))
                        .h(px(4.))
                        .bg(rgb(t.needs_you)),
                );
        }
        if axis.visible(self.age) {
            track = track.child(
                div()
                    .absolute()
                    .map(crate::hit!(format!("{} created", self.id)))
                    .left(pixels(created.saturating_sub(7)))
                    .top(pixels(LINE - 7))
                    .size(px(14.))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(t.foreground))
                    .bg(rgb(t.surface)),
            );
        }
        if let Some(days) = self.commit.filter(|d| axis.visible(*d)) {
            track = track.child(
                div()
                    .absolute()
                    .left(pixels(axis.x(days).saturating_sub(4)))
                    .top(pixels(LINE - 4))
                    .size(px(8.))
                    .rounded_full()
                    .bg(rgb(t.accent)),
            );
        }
        self.annotations(track, axis, t)
    }
    fn annotations(&self, mut track: Div, axis: Axis, t: Theme) -> Div {
        let [_, ready, _] = t.colors;
        // Separate coincident events without losing their date on the track.
        let stem = |days, y, color| {
            div()
                .absolute()
                .left(pixels(axis.x(days).saturating_sub(1)))
                .top(pixels(y))
                .w(px(2.))
                .h(px(8.))
                .bg(rgb(color))
        };
        if let Some(days) = self.note.filter(|d| axis.visible(*d)) {
            track = track.child(stem(days, LINE - 8, t.foreground));
            track = track.child(
                div()
                    .absolute()
                    .left(pixels(axis.x(days).saturating_sub(8)))
                    .top(pixels(LINE - 18))
                    .text_xs()
                    .w(px(16.))
                    .text_center()
                    .text_color(rgb(t.foreground))
                    .child("◆"),
            );
        }
        if let Some(days) = self.since.filter(|d| axis.visible(*d)) {
            track = track.child(stem(days, LINE, ready)).child(
                div()
                    .absolute()
                    .left(pixels(axis.x(days).saturating_sub(3)))
                    .top(pixels(LINE + 8))
                    .size(px(6.))
                    .bg(rgb(ready)),
            );
        }
        track
    }
}

#[cfg(test)]
mod tests {
    use super::elapsed;

    #[test]
    fn elapsed_omits_unknown_idle() {
        assert_eq!(elapsed(None, 0), "created today");
        assert_eq!(elapsed(None, 1), "1 day old");
        assert_eq!(elapsed(Some(1), 12), "idle 1 day, 12 days old");
        assert_eq!(elapsed(Some(3), 40), "idle 3 days, 40 days old");
    }
}
