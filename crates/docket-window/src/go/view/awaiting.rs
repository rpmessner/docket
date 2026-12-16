use super::card;
use crate::backlog::Place::Go;
use crate::go::{Action, Preview, approved::invoke, pickup};
use crate::{Event, Shell, theme::Theme};
use crate::{kit, theme::Icon};
use docket_core::{
    Repository, Ticket, TicketType,
    graph::{self, State, stale_claim},
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::collections::BTreeSet;

use crate::selection::Pane::Go as GoText;
use docket_core::work_approval::Verdict;
pub(crate) fn epic<'a>(repo: &'a Repository, ticket: &'a Ticket) -> Option<&'a Ticket> {
    let mut parent = ticket.parent.as_deref();
    while let Some(t) = parent.and_then(|id| repo.get(id)) {
        if t.ticket_type == TicketType::Epic {
            return Some(t);
        }
        parent = t.parent.as_deref();
    }
    None
}
fn wait_numbers(mut line: Div, repo: &Repository, ticket: &Ticket, t: Theme) -> Div {
    let mut blockers = ticket
        .blocked_by
        .iter()
        .filter(|id| !repo.blocker_closed(ticket, id))
        .peekable();
    if blockers.peek().is_none()
        && let Some(parent) = &ticket.parent
    {
        return crate::number::rail_line(line, &format!("wait-{}", ticket.id), parent, t);
    }
    for id in blockers {
        line = crate::number::rail_line(line, &format!("wait-{}", ticket.id), id, t);
    }
    line
}
fn wait_line(repo: &Repository, ticket: &Ticket, state: State) -> Option<String> {
    match state {
        State::Building => Some("Building".into()),
        State::Blocked => {
            let labels = ticket
                .blocked_by
                .iter()
                .filter(|id| !repo.blocker_closed(ticket, id))
                .map(|id| {
                    repo.get(id)
                        .map(|t| t.title.as_str())
                        .or_else(|| ticket.foreign_blockers.get(id)?.title.as_deref())
                        .unwrap_or_else(|| ticket.blocker_label(id))
                })
                .collect::<Vec<_>>();
            if labels.is_empty() {
                ticket
                    .parent
                    .as_deref()
                    .and_then(|id| repo.get(id))
                    .map(|t| format!("Parent closed: {}", t.title))
            } else {
                Some(format!("Waiting on {}", labels.join(", ")))
            }
        }
        State::Closed | State::Ready => None,
    }
}

pub(super) fn line() -> Div {
    div().flex().items_center().gap_1().flex_wrap()
}
pub(super) fn column() -> Div {
    div().flex().flex_col().gap_1().min_w_0()
}

impl Shell {
    pub(crate) fn go_heading(name: &'static str) -> Div {
        div()
            .flex()
            .items_center()
            .h(px(30.))
            .px(px(8.))
            .text_size(px(11.5))
            .font_weight(gpui::FontWeight::MEDIUM)
            .map(crate::hit!(name))
            .child(name)
    }
    pub(super) fn waiting_list(&self, sections: Vec<Div>) -> gpui::Stateful<Div> {
        div()
            .id("waiting-go")
            .track_scroll(&self.go.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .children(sections)
    }

    pub(super) fn empty_go(repo: &Repository, t: Theme) -> Div {
        let marked = repo
            .list(None, None)
            .iter()
            .filter(|r| r.own_go().is_some())
            .count();
        column()
            .p_3()
            .child("Nothing is waiting for your approval.")
            .when(marked > 0, |c| {
                c.child(
                    div()
                        .text_color(rgb(t.muted))
                        .child(format!("{marked} already approved")),
                )
            })
    }

    pub(super) fn limit_notice(
        &self,
        repo: &Repository,
        rows: &[pickup::Approved<'_>],
        t: Theme,
    ) -> Option<Div> {
        if !rows
            .iter()
            .any(|row| row.state == docket_core::pickup::Pickup::WaitingForSlot)
        {
            return None;
        }
        let capacity = self.model.as_ref()?.limits.capacity(
            repo.prefix(),
            repo.repo_limit,
            self.builds.as_deref(),
        );
        capacity.waiting_for_limit().then(|| {
            let message = "Choose Set build limit below to let approved work start.";
            div()
                .px_3()
                .py_1()
                .text_color(rgb(t.needs_you))
                .map(crate::hit!(message))
                .child(message)
        })
    }

    pub(super) fn go_bar(
        &self,
        t: Theme,
        ids: BTreeSet<String>,
        waiting: usize,
        cx: &Context<Self>,
    ) -> Div {
        let mut actions = line().gap_2();
        if let Preview::Confirm(preview) = &self.go.preview
            && preview == &ids
        {
            let all = Action::All(ids.clone());
            actions = actions
                .child(if ids.len() == 1 {
                    "Approve 1 ready ticket?".into()
                } else {
                    format!("Approve {} ready tickets?", ids.len())
                })
                .child(invoke(
                    kit::primary(t, "confirm-go", "Confirm".into(), kit::State::Rest),
                    cx,
                    move |s, cx| s.go_action(&all, cx),
                ))
                .child(invoke(
                    kit::secondary(t, "cancel-go", "Cancel".into(), kit::State::Rest),
                    cx,
                    |s, cx| {
                        s.go.preview = Preview::Off;
                        cx.notify();
                    },
                ));
        } else if !ids.is_empty() {
            let selection = ids.clone();
            actions = actions.child(invoke(
                kit::secondary(t, "all-go", "Approve all ready".into(), kit::State::Rest).on_hover(
                    cx.listener(|s, over: &bool, _, cx| {
                        if !matches!(s.go.preview, Preview::Confirm(_)) {
                            s.go.preview = if *over { Preview::Hover } else { Preview::Off };
                            cx.notify();
                        }
                    }),
                ),
                cx,
                move |s, cx| {
                    s.go.preview = Preview::Confirm(selection.clone());
                    cx.notify();
                },
            ));
        }
        if !matches!(&self.go.preview, Preview::Confirm(preview) if preview == &ids) {
            let counts = format!(
                "{} ready · {} not ready",
                ids.len(),
                waiting.saturating_sub(ids.len())
            );
            actions = actions.child(
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .map(crate::hit!(counts.clone()))
                    .child(counts),
            );
        }
        let mut bar = column().flex_none().px_3().pt_2().child(actions);
        if !matches!(self.go.preview, Preview::Off) && !ids.is_empty() {
            bar = bar.child(
                div()
                    .id("go-preview")
                    .max_h(px(64.))
                    .overflow_y_scroll()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(ids.into_iter().collect::<Vec<_>>().join(" · ")),
            );
        }
        bar
    }
    pub(in crate::go) fn go_title(
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let id = &ticket.id;
        let target = id.clone();
        div()
            .min_w_0()
            .line_height(px(19.))
            .id(SharedString::from(format!("go-read-{id}")))
            .map(crate::hit!(format!("read go {id}")))
            .cursor_pointer()
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .hover(Styled::underline)
            .child(GoText.plain(cx, ticket.title.clone()))
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.decision_transition(Event::Pick, Some(target.clone()))
                    .is_ok()
                {
                    cx.notify();
                }
            }))
    }
    pub(super) fn go_row(
        &self,
        repo: &Repository,
        (ticket, proposal): (&Ticket, Verdict),
        age: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let go = crate::go::wording(ticket);

        let state = graph::state(repo, ticket, self.live.as_ref());
        let eligible = go.label.is_none() && proposal.gaps.is_empty();
        let mut actions = div().flex().flex_wrap().items_center().gap_2();
        if let Some(label) = go.label {
            actions = actions
                .child(Icon::Approved.draw(13., t.closed))
                .child(div().text_color(rgb(t.closed)).child(label));
        } else {
            let mark = Action::Mark(id.clone());
            actions = actions
                .when(eligible, |d| {
                    d.child(invoke(
                        kit::primary(
                            t,
                            SharedString::from(format!("mark-{id}")),
                            go.action.into(),
                            kit::State::Rest,
                        )
                        .map(crate::hit!(format!("mark go {id}"))),
                        cx,
                        move |s, cx| s.go_action(&mark, cx),
                    ))
                })
                .child(Self::park_button(id, (&repo.root, Go), t, cx));
        }
        let title = Self::go_title(ticket, t, cx);
        let meta = line()
            .text_xs()
            .text_color(rgb(t.accent))
            .font_family(crate::theme::mono(cx))
            .text_size(px(11.5))
            .child(GoText.plain(
                cx,
                format!("{id} · {} · {age}", ticket.ticket_type.as_str()),
            ))
            .when(stale_claim(ticket, self.live.as_ref()), |m| {
                m.child(
                    div()
                        .text_color(rgb(t.needs_you))
                        .child(GoText.plain(cx, "Stale claim")),
                )
            });
        let detail = column()
            .gap(px(6.))
            .child(if ticket.own_go().is_some() {
                meta
            } else {
                card::header(meta, &proposal, t)
            })
            .child(title)
            .when_some(wait_line(repo, ticket, state), |c, wait| {
                c.child(
                    div()
                        .truncate()
                        .text_color(rgb(if state == State::Building {
                            t.colors[0]
                        } else {
                            t.colors[2]
                        }))
                        .text_size(px(11.5))
                        .child(GoText.plain(cx, wait))
                        .when(state == State::Blocked, |line| {
                            wait_numbers(line, repo, ticket, t)
                        }),
                )
            })
            .when_some(epic(repo, ticket), |c, parent| {
                c.child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .child(GoText.plain(cx, parent.title.clone()))
                        .map(|line| crate::number::rail_line(line, id, &parent.id, t)),
                )
            })
            .child(card::answers(proposal, t, cx));
        let row = column()
            .map(crate::hit!(format!("approval row {id}")))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(7.))
            .when(
                eligible && state == State::Ready && !matches!(self.go.preview, Preview::Off),
                |r| r.bg(rgb(t.wash(t.accent, 9))),
            )
            .gap_2()
            .child(detail)
            .child(actions);
        column()
            .px_2()
            .pt_1()
            .pb_2()
            .child(row)
            .when_some(self.park_field(id, (&repo.root, Go), t, cx), |d, f| {
                d.child(f.px_3().pb_2())
            })
    }
}
