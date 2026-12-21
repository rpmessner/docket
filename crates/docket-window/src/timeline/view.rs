mod chart;
use super::{Axis, Row, Timeline};
use crate::{Event, Shell, theme::Theme};
use chart::Chart;
use docket_core::graph::{self, State};
use gpui::{
    Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollEvent,
    SharedString, div, prelude::*, px, rgb,
};

impl Timeline {
    #[cfg(test)]
    pub(crate) fn fixture(today: &str, ages: Vec<docket_core::ages::Age<'_>>) -> Self {
        Self::layout(today, ages)
    }

    fn from_remote(item: &docket_core::remote::TicketRow) -> Row {
        let age = |day: &str| docket_core::ages::days_ago(&item.today, day);
        Row {
            id: item.id.clone(),
            title: item.title.clone(),
            age: item.age_days,
            idle: item.effective_idle_days,
            commit: item.last_commit.as_deref().and_then(age),
            note: item.last_note.as_deref().and_then(age),
            since: item.status_since.as_deref().and_then(age),
            single: false,
        }
    }
    pub(crate) fn far_track(item: &docket_core::remote::TicketRow, span: i32, t: Theme) -> Div {
        let row = Self::from_remote(item);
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
fn count_label(count: usize, open_only: bool) -> String {
    let kind = if open_only { "open ticket" } else { "ticket" };
    format!("{count} {kind}{}", if count == 1 { "" } else { "s" })
}

// The remote summary retains its compact continuous track.
const GUTTER: i32 = 16;
const LOCAL_METADATA: i32 = 312;
const BORDER: i32 = 3;
const INSET: i32 = 40;
const LINE: i32 = 41;

impl Shell {
    pub(crate) fn timeline(&self) -> Option<&Timeline> {
        self.model.as_ref()?.timelines.get(&self.repo()?.root)
    }
    pub(crate) fn far_timeline(
        &self,
        rows: &[docket_core::remote::TicketRow],
        scroll: &gpui::ScrollHandle,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let mut open: Vec<_> = rows
            .iter()
            .filter(|r| matches!(r.status.as_str(), "open" | "in_progress"))
            .collect();
        open.sort_by_key(|r| std::cmp::Reverse(r.age_days));
        if open.is_empty() {
            return div().p_4().child("No open tickets.");
        }
        let chart = Timeline {
            days: open.first().map_or(1, |r| r.age_days.max(1)),
            ..Timeline::default()
        };
        let calendar = Chart::remote(
            &chart,
            i32::try_from(self.single_width()).unwrap_or(i32::MAX),
            super::Viewport::default(),
        );
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(calendar.header(
                "Longest idle first",
                count_label(open.len(), true),
                false,
                t,
                cx,
            ))
            .child(crate::scroll_cue::wrap(
                div()
                    .id("far-timeline")
                    .track_scroll(scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(pixels(GUTTER))
                    .children(open.into_iter().map(|item| {
                        Timeline::from_remote(item).view(&calendar, t, self, Lane::Far(item), cx)
                    })),
                scroll,
                t.background,
                t,
            ))
    }
    pub(crate) fn timeline_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let groups: Vec<_> = self
            .ticket_repos()
            .into_iter()
            .filter_map(|repo| {
                let chart = self.model.as_ref()?.timelines.get(&repo.root)?;
                Some((repo, chart, self.displayed_rows(repo, chart)))
            })
            .collect();
        let Some((_, chart, _)) = groups.iter().max_by_key(|(_, chart, _)| chart.days) else {
            return div().p_4().child("Timeline unavailable.");
        };
        if groups.iter().all(|(_, _, rows)| rows.is_empty()) {
            return div().p_4().child("No open tickets.");
        }
        let width = i32::try_from(self.ticket_width()).unwrap_or(i32::MAX);
        let calendar = Chart::local(chart, width, self.time_view);
        let single = groups
            .iter()
            .any(|(_, _, rows)| rows.iter().any(|r| r.single));
        let header = calendar.local_header(single, t, cx);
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
                            .map(|row| row.view(&calendar, t, self, Lane::Local(repo), cx)),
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
            .child(
                crate::scroll_cue::wrap(list, &self.scroll.timeline, t.background, t)
                    .map(crate::hit!("timeline viewport")),
            )
    }
}
impl Axis {
    fn gestures(self, cx: &Context<Shell>) -> Div {
        use crate::graph::Event as Pointer;
        let x = |v: Pixels| i32::try_from(u32::from(v)).unwrap_or(i32::MAX);
        div()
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
            .flex_none()
    }
}
fn elapsed(idle: Option<i32>, age: i32) -> String {
    match idle {
        Some(n) => format!("{n}d idle"),
        None if age == 0 => "created today".into(),
        None => format!("{age}d old"),
    }
}

#[derive(Clone, Copy)]
enum Lane<'a> {
    Local(&'a docket_core::Repository),
    Far(&'a docket_core::remote::TicketRow),
}
impl Row {
    fn status(
        &self,
        shell: &Shell,
        repo: &docket_core::Repository,
        t: Theme,
    ) -> (&'static str, u32, Option<State>) {
        let Some(ticket) = repo.get(&self.id) else {
            return ("Unavailable", t.muted, None);
        };
        let live = shell.live.as_ref();
        if ticket.is_backlogged() && ticket.status() != docket_core::Status::Closed {
            return ("Backlog", t.muted, None);
        }
        if ticket.ticket_type == docket_core::TicketType::Epic {
            if ticket.status() == docket_core::Status::Closed {
                return ("Closed", t.closed, None);
            }
            if repo.owner_hold(&self.id, live).is_some() {
                return ("Waiting on you", t.needs_you, None);
            }
            return ("Epic", t.foreground, None);
        }
        let state = graph::display_state(repo, ticket, live);
        (state.label(), t.color(state), Some(state))
    }
    fn row_title(
        &self,
        repo: Option<&docket_core::Repository>,
        shell: &Shell,
        actions: Option<Div>,
        t: Theme,
    ) -> Div {
        let idle = elapsed(self.idle, self.age);
        strip()
            .w_full()
            .gap_3()
            .h(px(26.))
            .when(
                repo.is_none()
                    && shell
                        .machines
                        .far_row(&self.id)
                        .is_some_and(|r| r.approved_by.is_some() && r.hold.is_none()),
                |d| d.child(Shell::approval_marker("Approved".into(), t)),
            )
            .child(
                div()
                    .map(crate::hit!(format!("{} title", self.id)))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_base()
                    .child(self.title.clone()),
            )
            .when(
                repo.is_some_and(|repo| {
                    repo.get(&self.id)
                        .is_some_and(|t| t.ticket_type != docket_core::TicketType::Epic)
                        && repo.owner_hold(&self.id, shell.live.as_ref()).is_some()
                }),
                |row| {
                    row.child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(rgb(t.needs_you))
                            .child("Waiting on you"),
                    )
                },
            )
            .children(actions)
            .child(
                div()
                    .map(crate::hit!(format!("{} {idle}", self.id)))
                    .flex_none()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(if self.idle.is_some() {
                        t.needs_you
                    } else {
                        t.muted
                    }))
                    .child(idle),
            )
    }
    fn view(
        &self,
        chart: &Chart,
        t: Theme,
        shell: &Shell,
        lane: Lane<'_>,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let id = self.id.clone();
        let (repo, status) = match lane {
            Lane::Local(r) => (Some(r), self.status(shell, r, t)),
            Lane::Far(item) => (
                None,
                match item.state.as_str() {
                    _ if item.stale_claim => ("claimed, nothing running", t.needs_you, None),
                    _ if item.ticket_type == "epic" => ("Epic", t.foreground, None),
                    "ready" => ("Ready", t.colors[1], None),
                    "building" => ("Building", t.colors[0], None),
                    _ => ("Blocked", t.colors[2], None),
                },
            ),
        };
        let root = repo.map(|r| r.root.clone());
        let picked = shell.selected.as_deref() == Some(&id)
            && root
                .as_ref()
                .is_some_and(|path| shell.repo().is_some_and(|r| &r.root == path));
        let key = root.clone().map(|root| (root, id.clone()));
        let (shown, focus, feedback) = if let (Some(repo), Some(key)) = (repo, &key) {
            (
                shell.triage.hovered.as_ref() == Some(key)
                    || shell.triage.focused.as_ref() == Some(key),
                shell.triage.groups.get(key),
                self.feedback(shell, repo, t, cx),
            )
        } else {
            (
                shell.machines.show_tools(&id),
                shell.machines.tool_focus(&id),
                shell.machines.timeline_prompt(&id, t, cx),
            )
        };
        let hover_id = id.clone();
        let (label, _, state) = status;
        let done = state == Some(State::Closed) || label == "Closed";
        let actions = (feedback.is_none() && !done).then(|| {
            self.actions(
                repo,
                shell.machines.timeline_control(&id).as_ref(),
                t,
                shown,
                cx,
            )
        });
        let title = self.row_title(repo, shell, actions, t);
        let facts = match repo {
            Some(repo) => self.local_facts(chart, shown, t, status, (repo, shell)),
            None => self.facts(chart, shown, t, status),
        };
        let wash = t.wash(t.accent, 18);
        strip()
            .id(SharedString::from(id.clone()))
            .map(crate::hit!(id.clone()))
            .flex_col()
            .items_start()
            .when_some(focus, InteractiveElement::track_focus)
            .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                if key.is_none() {
                    s.machines.hover_tool(&hover_id, *over);
                } else if *over {
                    s.triage.hovered.clone_from(&key);
                } else if s.triage.hovered == key {
                    s.triage.hovered = None;
                }
                cx.notify();
            }))
            .when(done || label == "Backlog", |s| s.text_color(rgb(t.muted)))
            .rounded_md()
            .relative()
            .mb_1()
            .px_3()
            .py_2()
            .bg(rgb(if picked { t.border } else { t.surface }))
            .cursor_pointer()
            .when(shown, |s| s.bg(rgb(wash)))
            .on_click(cx.listener(move |s, _, _, cx| {
                if let Some(root) = &root {
                    if s.target_project(root) {
                        s.activate(Event::Pick, Some(id.clone()), cx);
                    }
                } else {
                    s.open_far_work(&id, cx);
                }
            }))
            .child(title)
            .child(facts)
            .when_some(feedback, |s, field| {
                s.child(
                    div()
                        .id("feedback")
                        .w_full()
                        .mt_1()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(field),
                )
            })
    }
    fn local_facts(
        &self,
        chart: &Chart,
        shown: bool,
        t: Theme,
        (label, color, state): (&'static str, u32, Option<State>),
        (repo, shell): (&docket_core::Repository, &Shell),
    ) -> Div {
        let approval = if repo.owner_hold(&self.id, shell.live.as_ref()).is_none() {
            Shell::go_marker(repo, &self.id, t)
        } else {
            None
        };
        let number = strip()
            .w(px(116.))
            .gap_1()
            .child(
                strip()
                    .min_w_0()
                    .flex_1()
                    .text_color(rgb(t.accent))
                    .child(
                        div()
                            .map(crate::hit!(format!("{} number", self.id)))
                            .min_w_0()
                            .truncate()
                            .child(self.id.clone()),
                    )
                    .when(self.single, |d| d.child(chart::one_commit(t).flex_none())),
            )
            .child(crate::number::timeline_copy(&self.id, shown, t));
        strip()
            .w_full()
            .gap_3()
            .h(px(30.))
            .child(
                strip()
                    .w(pixels(LOCAL_METADATA))
                    .gap_1()
                    .text_xs()
                    .child(number)
                    .child(
                        div()
                            .map(crate::hit!(format!("{} state", self.id)))
                            .map(crate::hit!(format!("Timeline {} {label}", self.id)))
                            .min_w(px(48.))
                            .max_w(px(112.))
                            .flex_none()
                            .truncate()
                            .text_color(rgb(color))
                            .when_some(state, |cell, state| {
                                cell.flex()
                                    .items_center()
                                    .gap_1()
                                    .child(t.state_mark_sized(state, 11.).flex_none())
                            })
                            .child(div().min_w_0().truncate().child(label)),
                    )
                    .children(approval.map(Styled::px_0)),
            )
            .child(chart.local_track(self, t))
    }
    fn facts(
        &self,
        chart: &Chart,
        shown: bool,
        t: Theme,
        (label, color, state): (&'static str, u32, Option<State>),
    ) -> Div {
        strip()
            .w_full()
            .gap_3()
            .h(px(30.))
            .text_sm()
            .child(self.number(shown, t))
            .child(
                div()
                    .map(crate::hit!(format!("{} state", self.id)))
                    .map(crate::hit!(format!("Timeline {} {label}", self.id)))
                    .w(px(72.))
                    .flex_none()
                    .truncate()
                    .text_color(rgb(color))
                    .when_some(state, |cell, state| {
                        cell.flex()
                            .items_center()
                            .gap_1()
                            .child(t.state_mark_sized(state, 11.))
                    })
                    .child(label),
            )
            .child(chart.track(self, t))
    }
    fn number(&self, shown: bool, t: Theme) -> Div {
        let marker = if self.single { "¹" } else { "" };
        strip()
            .w(px(152.))
            .gap_1()
            .child(
                div()
                    .map(crate::hit!(format!("{} number", self.id)))
                    .pr_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(t.accent))
                    .child(format!("{}{marker}", self.id)),
            )
            .child(crate::number::timeline_copy(&self.id, shown, t))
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
        assert_eq!(elapsed(None, 1), "1d old");
        assert_eq!(elapsed(Some(1), 12), "1d idle");
        assert_eq!(elapsed(Some(3), 40), "3d idle");
    }
}
