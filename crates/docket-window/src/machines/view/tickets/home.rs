//! The publisher supplies both the facts and the order. This view has no row actions.
use super::{Theme, View, row, stack};
use crate::{
    home::{lane_heading, panel},
    kit,
};
use docket_core::{
    remote::{HomeCard, HomeSnapshot},
    ticket_state::State,
};
use gpui::{Div, FontWeight, div, prelude::*, px, relative, rgb};
use std::time::SystemTime;

impl View<'_> {
    pub(super) fn home(&self, root: Div) -> Div {
        let name = self.machine;
        let read = self.s.home_read();
        let saved = read.and_then(|read| read.saved.as_ref());
        let offline = !matches!(
            self.s.state,
            super::State::Connected | super::State::Refreshing
        ) || read.is_some_and(|read| read.failed);
        let (ink, label, age, detail) = if offline {
            let age = saved.map_or_else(
                || "No Home page read yet".into(),
                |(_, at)| {
                    let seconds = SystemTime::now()
                        .duration_since(*at)
                        .unwrap_or(std::time::Duration::ZERO)
                        .as_secs();
                    format!("Last Home read {} ago", crate::view::elapsed_label(seconds))
                },
            );
            (
                self.t.needs_you,
                format!("Out of contact with {name}"),
                Some(age),
                None,
            )
        } else if !self.s.home_supported() {
            (
                self.t.needs_you,
                format!("{name}'s docket is older and can't show Home yet"),
                None,
                Some(format!(
                    "Update docket on {name} to see Home. The other tabs still work."
                )),
            )
        } else if !self.s.home_scope_available() {
            (
                self.t.needs_you,
                format!("No ticket checkout for this selection on {name}"),
                None,
                None,
            )
        } else if saved.is_none() {
            (
                self.t.identity,
                format!("Reading Home on {name}…"),
                None,
                None,
            )
        } else {
            (self.t.identity, format!("{name} · Read only"), None, None)
        };
        let strip = super::super::reader_status(self.t, ink, label, age, detail.as_deref(), false);
        let width = if self.shell.split_visible() {
            self.shell.ticket_frame_width()
        } else {
            self.shell.single_width()
        };
        let mut body = stack()
            .w_full()
            .px(px(18.))
            .pt_3()
            .pb(px(18.))
            .gap(px(10.))
            .child(
                row()
                    .child(heading("Home", 23.).line_height(px(28.)))
                    .children(saved.map(|(page, _)| muted(self.t, page.scope.clone()))),
            );
        if let Some((page, _)) = saved {
            body = body
                .children(page.problems.iter().map(|text| {
                    div()
                        .p_2()
                        .bg(rgb(self.t.wash(self.t.needs_you, 10)))
                        .child(text.clone())
                }))
                .when(!page.stuck.is_empty(), |d| {
                    d.child(lane(self.t, State::Stuck, &page.stuck, ""))
                })
                .child(lanes(self.t, page, width))
                .child(overview(self.t, page, width));
        }
        root.child(strip).child(
            kit::scroll_pane(self.t, "remote-home", "Home", self.s.scroll.clone()).child(body),
        )
    }
}

fn muted(t: Theme, text: impl Into<gpui::SharedString>) -> Div {
    div().text_color(rgb(t.muted)).child(text.into())
}

fn heading(text: &'static str, size: f32) -> Div {
    div()
        .text_size(px(size))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

fn lanes(t: Theme, page: &HomeSnapshot, width: u32) -> Div {
    let building = lane(t, State::Building, &page.building, "Nothing is building.");
    let finishing = lane(
        t,
        State::FinishingUp,
        &page.finishing,
        "Nothing is being reviewed, tested or merged.",
    );
    let deck = if page.order_pending {
        panel(t)
            .child(lane_heading(t, State::OnDeck, None))
            .child(muted(t, "Working out the order…"))
    } else {
        lane(
            t,
            State::OnDeck,
            &page.start_order,
            "Nothing approved can start.",
        )
    };
    let blocked = panel(t)
        .child(lane_heading(t, State::Blocked, Some(page.blocked_count)))
        .when(page.blocked.is_empty(), |d| {
            d.child(muted(t, "Nothing is blocked."))
        })
        .children(page.blocked.iter().map(|cause| {
            tile(
                t,
                None,
                &cause.title,
                &format!("{} waiting", cause.waiting),
                None,
            )
        }));
    if width >= 1320 {
        row()
            .items_start()
            .gap_3()
            .child(building)
            .child(finishing)
            .child(deck)
            .child(blocked)
    } else if width >= 870 {
        row()
            .items_start()
            .gap_3()
            .child(building)
            .child(finishing)
            .child(stack().flex_1().child(deck).child(blocked))
    } else {
        stack()
            .child(building)
            .child(finishing)
            .child(deck)
            .child(blocked)
    }
}

fn lane(t: Theme, state: State, cards: &[HomeCard], empty: &str) -> Div {
    panel(t)
        .min_w_0()
        .child(lane_heading(t, state, Some(cards.len())))
        .when(cards.is_empty(), |d| d.child(muted(t, empty.to_owned())))
        .children(
            cards
                .iter()
                .map(|card| tile(t, Some(&card.id), &card.title, &card.detail, card.rank)),
        )
}

fn tile(t: Theme, id: Option<&str>, title: &str, detail: &str, rank: Option<usize>) -> Div {
    stack()
        .gap(px(2.))
        .line_height(px(16.))
        .min_h(px(62.))
        .px(px(9.))
        .py(px(5.))
        .rounded(px(5.))
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.surface))
        .children(id.map(|id| {
            row()
                .text_size(px(11.5))
                .child(muted(t, id.to_owned()))
                .children(rank.map(|rank| {
                    t.pill(t.color(docket_core::graph::State::Ready))
                        .text_size(px(11.))
                        .px(px(6.))
                        .child(format!("#{rank}"))
                }))
        }))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.))
                .child(title.to_owned()),
        )
        .child(muted(t, detail.to_owned()).text_size(px(11.5)))
}

fn overview(t: Theme, page: &HomeSnapshot, width: u32) -> Div {
    let table = |title: Div, closed: Div, activity: Div| {
        if width >= 870 {
            row()
                .min_h(px(27.))
                .px_2()
                .child(title.flex_1())
                .child(closed.w(px(52.)).flex_none())
                .child(activity.w(relative(0.54)).flex_none())
        } else {
            stack()
                .gap_0()
                .px_2()
                .py_1()
                .child(row().child(title.flex_1()).child(closed))
                .child(activity)
        }
    };
    let rule = || div().border_t_1().border_color(rgb(t.border));
    let mut work = panel(t).child(heading("Epics and other work", 16.));
    let mut has_work = false;
    for project in &page.work {
        if project.epics.is_empty() && project.standalone.is_empty() {
            continue;
        }
        has_work = true;
        if page.project.is_none() {
            work = work.child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(t.badge_hue(&project.project)))
                    .child(project.project.clone()),
            );
        }
        work = work
            .when(width >= 870 && !project.epics.is_empty(), |d| {
                d.child(
                    table(
                        muted(t, "Epic"),
                        muted(t, "Closed"),
                        muted(t, "What’s happening"),
                    )
                    .text_size(px(11.)),
                )
            })
            .children(project.epics.iter().map(|epic| {
                let closed = if epic.total == 0 {
                    "—".into()
                } else {
                    format!("{}/{}", epic.closed, epic.total)
                };
                rule().child(table(
                    div().child(epic.title.clone()),
                    muted(t, closed),
                    muted(t, epic.activity.clone()),
                ))
            }))
            .when(!project.standalone.is_empty(), |d| {
                d.child(muted(t, "Not in an epic").font_weight(FontWeight::SEMIBOLD))
            })
            .children(project.standalone.iter().map(|card| {
                rule().child(table(
                    div().child(card.title.clone()),
                    div(),
                    muted(t, card.detail.clone()),
                ))
            }));
    }
    let mut landed = panel(t).child(heading("Landed", 16.));
    for (label, tickets) in ["Today", "Yesterday"].into_iter().zip(&page.landed) {
        landed = if tickets.is_empty() {
            landed.child(muted(
                t,
                format!("Nothing landed {}.", label.to_lowercase()),
            ))
        } else {
            landed
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("{label} · {}", tickets.len())),
                )
                .children(
                    tickets
                        .iter()
                        .map(|title| rule().py_1().child(title.clone())),
                )
        };
    }
    work = work.when(!has_work, |d| d.child(muted(t, "No open work.")));
    if width >= 1100 {
        row()
            .w_full()
            .items_start()
            .gap_3()
            .child(work.flex_none().w(relative(0.59)))
            .child(landed)
    } else {
        stack().child(work).child(landed)
    }
}
