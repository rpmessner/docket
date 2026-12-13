use super::{Axis, Row, Timeline};
use crate::{Event, Shell, theme::Theme};
use gpui::{
    Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollEvent,
    SharedString, div, prelude::*, px, rgb,
};

fn pixels(n: i32) -> Pixels {
    Pixels::from(f64::from(n))
}
fn strip() -> Div {
    div().flex().items_center().flex_none()
}

const ACTIONS: i32 = 300;

#[derive(Clone, Copy)]
struct Columns {
    title: i32,
    axis: Axis,
    compact: bool,
}

impl Shell {
    pub(crate) fn timeline(&self) -> Option<&Timeline> {
        self.model.as_ref()?.timelines.get(&self.repo()?.root)
    }
    pub(crate) fn timeline_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some(chart) = self.timeline() else {
            return div().p_4().child("Timeline unavailable.");
        };
        let rows = self.displayed_rows(chart);
        if rows.is_empty() {
            return div().p_4().child("No open tickets.");
        }
        let width = i32::try_from(u32::from(self.size.width))
            .unwrap_or(i32::MAX)
            .saturating_sub(if self.screen.drawer() { 380 } else { 0 });
        // Keep date markers aligned across rows, even as the pointer moves.
        let compact = width < 880;
        let available = if compact {
            width
        } else {
            width.saturating_sub(ACTIONS)
        };
        let title = available.saturating_mul(2).div_euclid(5).max(226);
        let track = available
            .saturating_sub(title)
            .saturating_sub(if compact { 64 } else { 142 });
        let axis = chart.axis(track.max(1), self.time_view);
        let columns = Columns {
            title,
            axis,
            compact,
        };
        let [warm, ready, _] = t.colors;
        let mut legend = strip()
            .h(px(34.))
            .px_4()
            .gap_2()
            .text_xs()
            .overflow_hidden()
            .whitespace_nowrap();
        for (name, color) in [
            ("○ Created", t.foreground),
            ("◆ Last note", warm),
            ("● Last commit", t.accent),
            ("▪ Status since", ready),
            ("━ Idle", warm),
        ] {
            legend = legend.child(div().text_color(rgb(color)).child(name));
        }
        let single = div()
            .text_xs()
            .text_color(rgb(t.muted))
            .child("¹ One commit: idle since last note or creation");
        let show_zoom = width >= 760 && axis.total > 1;
        let stacked = width < if show_zoom { 1040 } else { 780 };
        if show_zoom {
            legend = legend
                .child(div().flex_1())
                .child("Wheel on dates to zoom · Drag to pan");
        }
        legend = if stacked {
            div().child(legend).child(single.px_4().pb_1())
        } else {
            legend.child(single)
        };
        let header = strip()
            .h(px(32.))
            .pl(px(22.))
            .text_color(rgb(t.muted))
            .text_xs()
            .child(
                div()
                    .w(pixels(title))
                    .truncate()
                    .child("Ticket · longest idle first"),
            )
            .child(axis.header(cx))
            .when(!compact, |s| {
                s.child(div().flex_1().pr_5().text_right().child("Idle / Age"))
                    .child(div().w(pixels(ACTIONS)).child("Triage"))
            });
        let mut list = div()
            .id(("timeline", self.repo))
            .track_scroll(&self.scroll.timeline)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(12.));
        for row in rows {
            list = list.child(row.view(columns, t, self, cx));
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .when_some(self.triage.focus.as_ref(), InteractiveElement::track_focus)
            .on_key_down(cx.listener(super::triage::tab))
            .child(legend)
            .child(header)
            .child(list)
    }
}
impl Axis {
    fn header(self, cx: &Context<Shell>) -> Div {
        use crate::graph::Event as Pointer;
        let x = |v: Pixels| i32::try_from(u32::from(v)).unwrap_or(i32::MAX);
        let mut track = div()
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
        let count = self.days.min(self.width.div_euclid(84)).max(1);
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
impl Row {
    fn status(&self, shell: &Shell, t: Theme) -> (&'static str, u32) {
        use docket_core::{
            Status, TicketType,
            graph::{self, State},
        };
        let [building, ready, blocked] = t.colors;
        let Some((repo, ticket)) = shell
            .repo()
            .and_then(|repo| Some((repo, repo.get(&self.id)?)))
        else {
            return ("Unavailable", t.muted);
        };
        let live = shell.live.as_ref();
        match ticket.status {
            Status::Closed => ("Closed", t.closed),
            Status::Deferred => ("Deferred", t.muted),
            _ if graph::stale_claim(ticket, live) => ("claimed, nothing running", building),
            _ if ticket.ticket_type == TicketType::Epic => ("Epic", t.accent),
            Status::Open | Status::InProgress => match graph::state(repo, ticket, live) {
                State::Building => ("Building", building),
                State::Ready => ("Ready", ready),
                State::Blocked => ("Blocked", blocked),
                State::Closed => ("Closed", t.closed),
            },
        }
    }
    fn view(
        &self,
        columns: Columns,
        t: Theme,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let (label, color) = self.status(shell, t);
        let Columns {
            axis,
            title,
            compact,
        } = columns;
        let picked = shell.selected.as_deref() == Some(&self.id);
        let id = self.id.clone();
        let marker = if self.single { "¹" } else { "" };
        let meta = format!("{}{marker}", self.id);
        let idle = self.idle.map_or_else(|| "—".into(), |d| format!("{d}d"));
        let facts = strip()
            .h(px(if compact { 44. } else { 50. }))
            .child(
                div()
                    .w(pixels(title))
                    .flex_none()
                    .pr_5()
                    .overflow_hidden()
                    .child(
                        strip()
                            .children(shell.go_marker(&self.id, t))
                            .child(div().min_w_0().truncate().child(self.title.clone())),
                    )
                    .child(
                        strip()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .child(div().min_w_0().truncate().child(meta))
                            .child(
                                div()
                                    .flex_none()
                                    .whitespace_nowrap()
                                    .child(format!(" · {label}")),
                            ),
                    ),
            )
            .child(self.track(axis, t));
        let prefix = if compact { "Idle / Age  " } else { "" };
        let actions = strip()
            .when(compact, Styled::w_full)
            .when(!compact, Styled::flex_1)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .when(!compact, Styled::text_right)
                    .child(format!("{prefix}{idle} / {}d", self.age)),
            )
            .child(
                strip()
                    .w(pixels(ACTIONS))
                    .justify_end()
                    .child(self.controls(shell, t, picked, cx)),
            );
        strip()
            .id(SharedString::from(id.clone()))
            .when(compact, |s| s.flex_col().items_start())
            .group("timeline-row")
            .when(matches!(label, "Deferred" | "Closed"), |s| {
                s.text_color(rgb(t.muted))
            })
            .rounded_md()
            .h(px(if compact { 86. } else { 50. }))
            .mb(px(4.))
            .pl(px(7.))
            .pr(px(10.))
            .border_l(px(3.))
            .border_color(rgb(color))
            .bg(rgb(if picked { t.border } else { t.surface }))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(t.border)))
            .on_click(cx.listener(move |s, _, _, cx| s.activate(Event::Pick, Some(id.clone()), cx)))
            .child(facts)
            .child(actions)
    }
    fn track(&self, axis: Axis, t: Theme) -> Div {
        let [warm, ready, _] = t.colors;
        let mut track = div().relative().flex_none().w(pixels(axis.width)).h_full();
        let created = axis.x(self.age);
        if axis.near == 0 {
            track = track.child(
                div()
                    .absolute()
                    .left(pixels(axis.width))
                    .w(px(1.))
                    .h_full()
                    .bg(rgb(t.muted))
                    .opacity(0.55),
            );
        }
        if let Some(days) = self.idle {
            let x = axis.x(days);
            track = track
                .child(
                    div()
                        .absolute()
                        .left(pixels(x.min(created)))
                        .top(px(24.))
                        .w(pixels(x.max(created).saturating_sub(x.min(created))))
                        .h(px(2.))
                        .bg(rgb(t.muted)),
                )
                .child(
                    div()
                        .absolute()
                        .left(pixels(x))
                        .top(px(23.))
                        .w(pixels(axis.width.saturating_sub(x)))
                        .h(px(4.))
                        .bg(rgb(warm)),
                );
        }
        if axis.visible(self.age) {
            track = track.child(
                div()
                    .absolute()
                    .left(pixels(created.saturating_sub(7)))
                    .top(px(18.))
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
                    .top(px(21.))
                    .size(px(8.))
                    .rounded_full()
                    .bg(rgb(t.accent)),
            );
        }
        if let Some(days) = self.note.filter(|d| axis.visible(*d)) {
            track = track.child(
                div()
                    .absolute()
                    .left(pixels(axis.x(days).saturating_sub(8)))
                    .top(px(1.))
                    .text_xs()
                    .w(px(16.))
                    .text_center()
                    .text_color(rgb(warm))
                    .child("◆"),
            );
        }
        if let Some(days) = self.since.filter(|d| axis.visible(*d)) {
            track = track.child(
                div()
                    .absolute()
                    .left(pixels(axis.x(days).saturating_sub(3)))
                    .top(px(35.))
                    .size(px(6.))
                    .bg(rgb(ready)),
            );
        }
        track
    }
}
