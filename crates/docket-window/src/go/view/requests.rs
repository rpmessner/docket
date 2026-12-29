use super::{GoText, Icon, Shell, Theme, column, context, group, line, number, row};
use crate::{
    go::{Action, approved::activate},
    kit,
};
use docket_core::{
    Repository, Ticket,
    owner_request::{Event, Request, step},
    pickup::Pickup,
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

fn filed(r: &Request) -> String {
    let now = jiff::Zoned::now();
    let at = r.at.parse::<jiff::Timestamp>().map_or_else(
        |_| r.at.clone(),
        |at| {
            let local = at.to_zoned(now.time_zone().clone());
            local
                .strftime(if local.date() == now.date() {
                    "%-I:%M %p"
                } else {
                    "%F %-I:%M %p"
                })
                .to_string()
        },
    );
    format!("Filed by {} · {at}", r.terminal)
}

impl Shell {
    pub(super) fn request_receipt(
        &self,
        repo: &Repository,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let (root, r) = self.go.undone_request.as_ref()?;
        if root != &repo.root || !repo.get(&r.id)?.is_backlogged() {
            return None;
        }
        let text = format!("Moved {} to Backlog.", r.id);
        Some(
            row(t)
                .bg(rgb(t.surface))
                .child(
                    line()
                        .child(Icon::Check.draw(14., t.foreground))
                        .map(crate::hit!(text.clone()))
                        .child(text)
                        .child(div().text_color(rgb(t.muted)).child(filed(r))),
                )
                .child(
                    div()
                        .text_color(rgb(t.muted))
                        .child(GoText.plain(cx, format!("“{}”", r.quote))),
                ),
        )
    }

    pub(super) fn requests(
        &self,
        facts: &context::Local<'_>,
        only: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let repo = facts.repo;
        let mut rows: Vec<_> = repo
            .list(None, None)
            .into_iter()
            .filter(|ticket| only.is_none_or(|id| ticket.id == id))
            .filter_map(|ticket| Some((ticket, ticket.owner_request()?)))
            .collect();
        if rows.is_empty() {
            return Vec::new();
        }
        rows.sort_by_key(|(_, r)| {
            std::cmp::Reverse(
                r.at.parse::<jiff::Timestamp>()
                    .unwrap_or(jiff::Timestamp::MIN),
            )
        });
        let mut out = vec![group(
            "Started from your message",
            rows.len(),
            Icon::Question,
            t.identity,
            t,
        )];
        let pickup: std::collections::BTreeMap<_, _> = self
            .approved(repo)
            .into_iter()
            .map(|row| (&row.ticket.id, row.state))
            .collect();
        for (ticket, r) in rows {
            out.push(
                self.request_row(ticket, r, pickup.get(&ticket.id).copied(), t, cx)
                    .children(facts.render(ticket, t, cx)),
            );
        }
        out
    }

    fn request_row(
        &self,
        ticket: &Ticket,
        r: &Request,
        pickup: Option<Pickup>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let now = jiff::Timestamp::now();
        let live = self.build_reading(&r.id);
        let locked = step(r.state(now, ticket.status(), live), Event::Undo).is_err();
        let label = if locked {
            if live.is_none() {
                "Build state unknown · Undo locked"
            } else {
                "Building · Undo locked"
            }
            .to_owned()
        } else if self.open_build.remote(&r.id) {
            "Building".to_owned()
        } else if r.seconds_left(now) > 0 {
            format!("Starts in {} s", r.seconds_left(now))
        } else {
            match pickup {
                Some(Pickup::WaitingForSlot) => "Waiting for a slot",
                Some(Pickup::Unclaimed) => "Ready",
                None => "Waiting",
                Some(other) => other.label(),
            }
            .to_owned()
        };
        let id = SharedString::from(format!("Undo {}", r.id));
        let action = Action::UndoRequest(r.clone());
        let key = action.clone();
        let button = kit::secondary(
            t,
            id.clone(),
            "Undo".into(),
            if locked {
                kit::State::Disabled
            } else {
                kit::State::Rest
            },
        )
        .when(!locked, |b| {
            b.key_context("RequestUndo")
                .aria_label(id.clone())
                .map(crate::hit!(id.to_string()))
                .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                    if activate(e) {
                        s.go_action(&key, cx);
                        cx.stop_propagation();
                    }
                }))
                .on_click(cx.listener(move |s, _, _, cx| s.go_action(&action, cx)))
        });
        row(t)
            .py(px(8.))
            .map(crate::hit!(format!("request row {}", r.id)))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_start()
                    .child(
                        column()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .child(GoText.plain(cx, ticket.title.clone())),
                            )
                            .child(
                                div()
                                    .border_l_2()
                                    .border_color(rgb(t.identity))
                                    .pl(px(8.))
                                    .child(GoText.plain(cx, format!("“{}”", r.quote))),
                            ),
                    )
                    .child(button)
                    .children(self.work_build_action(ticket, t, cx)),
            )
            .child(
                line()
                    .mt(px(4.))
                    .gap_2()
                    .text_size(px(11.5))
                    .text_color(rgb(t.muted))
                    .child(number(ticket, t, cx))
                    .child(filed(r))
                    .child(div().flex_1())
                    .child(
                        div()
                            .map(crate::hit!(label.clone()))
                            .when(locked, |d| d.text_color(rgb(t.colors[0])))
                            .child(label),
                    ),
            )
    }
}
