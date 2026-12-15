use super::{Action, Preview};
use crate::backlog::Place::Go;
use crate::theme::Icon;
use crate::{Event, Shell, theme::Theme};
use docket_core::{
    Repository, Ticket, TicketType,
    ages::days_ago,
    graph::{self, State, stale_claim},
    status::today,
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::collections::BTreeSet;

use crate::selection::Pane::Go as GoText;
use docket_core::work_approval::{Verdict, check};
pub(super) mod card;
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
        return crate::number::named_line(line, &format!("wait-{}", ticket.id), parent, t);
    }
    for id in blockers {
        line = crate::number::named_line(line, &format!("wait-{}", ticket.id), id, t);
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

fn approved_waits(repo: &Repository) -> Vec<(&Ticket, String)> {
    repo.list(None, None)
        .into_iter()
        .filter(|ticket| {
            ticket.status() != docket_core::Status::Closed
                && repo.go_source(&ticket.id).is_some()
                && repo.finished_epic(&ticket.id).is_none()
        })
        .filter_map(|ticket| {
            let labels = ticket
                .blocked_by
                .iter()
                .filter(|id| !repo.blocker_closed(ticket, id))
                .map(|id| {
                    let label = ticket.blocker_label(id);
                    let title = repo
                        .get(id)
                        .map(|t| t.title.as_str())
                        .or_else(|| ticket.foreign_blockers.get(id)?.title.as_deref());
                    title.map_or_else(|| label.to_owned(), |title| format!("{label} {title}"))
                })
                .collect::<Vec<_>>();
            (!labels.is_empty()).then(|| (ticket, labels.join(", ")))
        })
        .collect()
}

impl Shell {
    fn design_notice(
        &self,
        repo: &Repository,
        row: &super::pickup::Approved<'_>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        use docket_core::question::{Kind, State};
        if row.state != docket_core::pickup::Pickup::NeedsDesign {
            return None;
        }
        let reason = row.reason.as_deref()?;
        let pending = reason == "pending";
        let question = self.checkout_questions(&repo.root).iter().find(|q| {
            pending
                && q.header.kind == Kind::Design
                && q.header.ticket.as_ref() == Some(&row.ticket.id)
                && matches!(q.header.status, State::Open | State::SetAside)
        });
        let [_, _, stopped] = t.colors;
        let color = if pending { t.needs_you } else { stopped };
        let message = match reason {
            "missing" => "No options yet. The coordinator needs to send mockups.",
            "pending" => "Waiting for your choice.",
            "incomplete" => "The coordinator needs to add the evidence you requested.",
            "not_approved" => "No design selected. The coordinator needs to revise the proposal.",
            _ => "Cannot read questions. Check the project warning.",
        };
        let icon = if pending { Icon::Question } else { Icon::Pen };
        Some(
            column()
                .mt_1()
                .rounded_md()
                .border_l_4()
                .border_color(rgb(color))
                .bg(rgb(t.wash(color, 12)))
                .px_3()
                .py_2()
                .child(
                    line()
                        .gap_2()
                        .text_color(rgb(color))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(icon.draw(17., color))
                        .child(GoText.plain(cx, row.state.label().to_owned())),
                )
                .child(
                    line()
                        .gap_2()
                        .child(GoText.plain(cx, message.to_owned()))
                        .when_some(question, |d, q| {
                            let id = q.header.id.clone();
                            let root = repo.root.clone();
                            let key_target = (root.clone(), id.clone());
                            d.child(
                                t.compact_button(
                                    SharedString::from(format!("design-{id}")),
                                    "Open question".into(),
                                    true,
                                )
                                .focusable()
                                .tab_stop(true)
                                .map(crate::hit!(format!("Open question {}", row.ticket.id)))
                                .on_key_down(cx.listener(
                                    move |s, e: &gpui::KeyDownEvent, _, cx| {
                                        if super::approved::activate(e) {
                                            s.ticket_question(&key_target.0, &key_target.1, cx);
                                            cx.stop_propagation();
                                        }
                                    },
                                ))
                                .on_click(cx.listener(
                                    move |s, _, _, cx| {
                                        s.ticket_question(&root, &id, cx);
                                    },
                                )),
                            )
                        }),
                ),
        )
    }
}

fn line() -> Div {
    div().flex().items_center().gap_1().flex_wrap()
}
fn column() -> Div {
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
    pub(crate) fn go_panel(&self, repo: &Repository, t: Theme, cx: &Context<Self>) -> Div {
        let mut rows: Vec<_> = repo
            .waiting_go(self.live.as_ref())
            .into_iter()
            .map(|ticket| (ticket, check(ticket)))
            .collect();
        let ready =
            |ticket: &Ticket| graph::state(repo, ticket, self.live.as_ref()) == State::Ready;
        let waiting = rows.partition_point(|(ticket, _)| ready(ticket));
        let ready_ids: BTreeSet<_> = rows
            .iter()
            .take(waiting)
            .filter(|(_, proposal)| proposal.gaps.is_empty())
            .map(|(ticket, _)| ticket.id.clone())
            .collect();
        if let Some((index, id)) = &self.go.inline
            && let Some(ticket) = repo.get(id)
            && ticket.own_go().is_some()
            && repo.finished_epic(id).is_none()
        {
            rows.insert((*index).min(rows.len()), (ticket, check(ticket)));
        }
        let mut panel = column()
            .on_key_down(cx.listener(Self::approval_tab))
            .flex_1()
            .min_h_0()
            .text_sm()
            .children(self.connection_panel(&repo.root, t, cx))
            .children(self.go_feedback(t, cx))
            .children(self.epic_message(repo, t, cx))
            .children(self.park_message((&repo.root, Go), t, cx));
        let stalled = self.stalled(repo);
        let ids: BTreeSet<_> = stalled.iter().map(|row| &row.id).collect();
        let mut approved = self.approved(repo);
        let mut designs: std::collections::BTreeMap<_, _> = approved
            .iter()
            .filter(|r| ids.contains(&r.ticket.id))
            .filter_map(|r| Some((r.ticket.id.as_str(), self.design_notice(repo, r, t, cx)?)))
            .collect();
        panel = panel.children(self.limit_notice(repo, &approved, t));
        self.include_blocked(repo, &mut approved);
        let mut blocked = approved_waits(repo);
        blocked.retain(|(ticket, _)| !ids.contains(&ticket.id));
        let mut sections = self.new_and_finished_rows(repo, t, cx);
        if sections.is_empty()
            && rows.is_empty()
            && approved.is_empty()
            && blocked.is_empty()
            && stalled.is_empty()
            && !matches!(self.go.receipt, Some(super::Receipt::Withdrawn(..)))
        {
            panel = panel.child(Self::empty_go(repo, t));
        }
        let date = today();
        let split = rows.partition_point(|(ticket, _)| ready(ticket));
        let blocked_waiting = split < rows.len();
        let heading = Self::go_heading;
        let mut decisions = rows
            .into_iter()
            .enumerate()
            .map(|(index, (ticket, proposal))| {
                let age = match days_ago(&date, &ticket.created) {
                    Some(0) => "today".into(),
                    Some(days) => format!("{days}d"),
                    None => ticket.created.clone(),
                };
                self.go_row(repo, (ticket, proposal), index, &age, t, cx)
            });
        if split > 0 {
            sections.push(heading("Awaiting approval"));
        }
        if waiting > 0 {
            sections.push(self.go_bar(t, ready_ids, waiting, cx));
        }
        sections.extend(decisions.by_ref().take(split));
        if !stalled.is_empty() {
            sections.push(heading("Stalled"));
            sections.extend(stalled.into_iter().map(|row| {
                let design = designs.remove(row.id.as_str());
                self.stalled_row(repo, row, design, t, cx)
            }));
        }
        if blocked_waiting {
            sections.push(heading("Blocked, awaiting approval"));
            sections.extend(decisions);
        }
        if !approved.is_empty() {
            panel = panel.child(Self::approved_summary(
                approved.len(),
                sections.len(),
                t,
                cx,
            ));
        }
        sections.extend(self.approved_section(repo, &approved, t, cx));
        Self::blocked_rows(&mut sections, blocked, t, cx);
        panel.child(self.waiting_list(sections))
    }

    fn waiting_list(&self, sections: Vec<Div>) -> gpui::Stateful<Div> {
        div()
            .id("waiting-go")
            .track_scroll(&self.go.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .children(sections)
    }

    fn empty_go(repo: &Repository, t: Theme) -> Div {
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

    fn limit_notice(
        &self,
        repo: &Repository,
        rows: &[super::pickup::Approved<'_>],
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

    fn new_and_finished_rows(&self, repo: &Repository, t: Theme, cx: &Context<Self>) -> Vec<Div> {
        let mut rows = Vec::new();
        let new = repo.new_tickets();
        if !new.is_empty() {
            rows.push(Self::go_heading("New, needs your decision"));
            rows.extend(new.iter().map(|ticket| Self::new_row(repo, ticket, t, cx)));
        }
        let mut finished = repo
            .list(None, Some("epic"))
            .into_iter()
            .filter_map(|epic| {
                self.finished_action(repo, &epic.id, t, cx).map(|action| {
                    column()
                        .px_3()
                        .py_2()
                        .child(format!("{} · {}", epic.id, epic.title))
                        .child(action)
                })
            })
            .peekable();
        if finished.peek().is_some() {
            rows.push(Self::go_heading("Finished epics"));
            rows.extend(finished);
        }
        rows
    }

    fn stalled_row(
        &self,
        repo: &Repository,
        row: docket_wire::StalledTicket,
        design: Option<Div>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = row.id;
        let warning = self.pickup_warning(&repo.root, &id);
        let go = repo
            .get(&id)
            .and_then(|ticket| super::wording(ticket).label);
        column()
            .px_3()
            .py_2()
            .child(
                div()
                    .id(SharedString::from(format!("stalled-{id}")))
                    .map(crate::hit!(format!("unclaimed {id}")))
                    .cursor_pointer()
                    .text_color(rgb(t.accent))
                    .hover(Styled::underline)
                    .child(GoText.plain(cx, format!("{id} · {}", row.title)))
                    .children(go)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.decision_transition(Event::Pick, Some(id.clone())).is_ok() {
                            cx.notify();
                        }
                    })),
            )
            .child(design.unwrap_or_else(|| {
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(GoText.plain(cx, row.why))
            }))
            .when_some(warning, |c, text| {
                c.child(
                    div()
                        .text_color(rgb(t.needs_you))
                        .child(GoText.plain(cx, text)),
                )
            })
    }
    fn blocked_rows(
        sections: &mut Vec<Div>,
        blocked: Vec<(&Ticket, String)>,
        t: Theme,
        cx: &Context<Self>,
    ) {
        if !blocked.is_empty() {
            sections.push(
                div()
                    .px_3()
                    .pt_3()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Blocked"),
            );
            for (ticket, labels) in blocked {
                let id = ticket.id.clone();
                sections.push(
                    column()
                        .px_3()
                        .py_2()
                        .child(
                            div()
                                .id(SharedString::from(format!("blocked-{id}")))
                                .map(crate::hit!(format!("blocked go {id}")))
                                .cursor_pointer()
                                .text_color(rgb(t.accent))
                                .hover(Styled::underline)
                                .child(GoText.plain(cx, format!("{id} · {}", ticket.title)))
                                .children(super::wording(ticket).label)
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if s.decision_transition(Event::Pick, Some(id.clone())).is_ok()
                                    {
                                        cx.notify();
                                    }
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(t.muted))
                                .child(GoText.plain(cx, format!("Waiting on {labels}"))),
                        ),
                );
            }
        }
    }

    pub(super) fn approved_row(
        &self,
        repo: &Repository,
        row: &super::pickup::Approved<'_>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = row.ticket.id.clone();
        let design = self.design_notice(repo, row, t, cx);
        let state = graph::state(repo, row.ticket, self.live.as_ref());
        let trial = self.trial_card(&id, GoText, t, cx);
        let go = super::wording(row.ticket).label.filter(|_| trial.is_none());
        let title = div()
            .id(SharedString::from(format!("approved-{id}")))
            .map(crate::hit!(format!("{} {id}", row.state.label())))
            .cursor_pointer()
            .text_color(rgb(t.foreground))
            .hover(Styled::underline)
            .child(GoText.plain(cx, row.ticket.title.clone()))
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.decision_transition(Event::Pick, Some(id.clone())).is_ok() {
                    cx.notify();
                }
            }));
        column()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(
                line()
                    .text_xs()
                    .text_color(rgb(if row.warning.is_some() {
                        t.needs_you
                    } else {
                        t.muted
                    }))
                    .child(GoText.plain(cx, row.ticket.id.clone()))
                    .when_some(go, |d, label| {
                        d.child(
                            line()
                                .gap_1()
                                .items_center()
                                .text_color(rgb(t.closed))
                                .child(Icon::Approved.draw(13., t.closed))
                                .child(label),
                        )
                    })
                    .when(design.is_none(), |d| {
                        d.child(self.approval_badge(repo, row, t))
                    }),
            )
            .child(title)
            .when_some(
                row.reason
                    .clone()
                    .filter(|_| trial.is_none() && design.is_none()),
                |d, reason| d.child(GoText.plain(cx, reason)),
            )
            .children(design)
            .when_some(
                wait_line(repo, row.ticket, state).filter(|_| state == State::Blocked),
                |d, why| {
                    d.child(wait_numbers(
                        div().child(GoText.plain(cx, why)),
                        repo,
                        row.ticket,
                        t,
                    ))
                },
            )
            .children(trial)
            .when_some(row.owner_step.clone(), |c, step| {
                c.child(
                    div()
                        .id(SharedString::from(format!("open-{step}")))
                        .map(crate::hit!(format!("View step {}", row.ticket.id)))
                        .cursor_pointer()
                        .text_color(rgb(t.accent))
                        .hover(Styled::underline)
                        .child("View step →")
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.activate(Event::ShowSteps, Some(step.clone()), cx);
                        })),
                )
            })
            .when_some(row.warning.clone(), |c, text| {
                c.child(
                    div()
                        .text_color(rgb(t.needs_you))
                        .child(GoText.plain(cx, text)),
                )
            })
            .child(self.withdrawal_controls(repo, row.ticket, t, cx))
    }

    fn go_bar(&self, t: Theme, ids: BTreeSet<String>, waiting: usize, cx: &Context<Self>) -> Div {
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
                .child(
                    t.button("confirm-go", "Confirm".into(), true)
                        .on_click(cx.listener(move |s, _, _, cx| s.go_action(&all, cx))),
                )
                .child(
                    t.button("cancel-go", "Cancel".into(), false)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.go.preview = Preview::Off;
                            cx.notify();
                        })),
                );
        } else if !ids.is_empty() {
            let selection = ids.clone();
            actions = actions.child(
                t.button("all-go", "Approve all ready".into(), false)
                    .on_hover(cx.listener(|s, over: &bool, _, cx| {
                        if !matches!(s.go.preview, Preview::Confirm(_)) {
                            s.go.preview = if *over { Preview::Hover } else { Preview::Off };
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.go.preview = Preview::Confirm(selection.clone());
                        cx.notify();
                    })),
            );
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
    fn go_feedback(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let receipt =
            self.go.receipt.as_ref().filter(|r| {
                self.go.inline.is_none() && !matches!(r, super::Receipt::Withdrawn(..))
            });
        if receipt.is_none() && self.go.error.is_none() {
            return None;
        }
        Some(
            column()
                .flex_none()
                .px_3()
                .pt_2()
                .when_some(receipt, |bar, saved| {
                    bar.child(
                        line()
                            .text_color(rgb(t.closed))
                            .child(saved.message())
                            .child(Self::go_undo(t, cx)),
                    )
                })
                .when_some(self.go.error.clone(), |bar, message| {
                    bar.child(
                        div()
                            .flex()
                            .gap_1()
                            .items_center()
                            .text_color(rgb(t.colors[2]))
                            .child(Icon::Error.draw(13., t.colors[2]))
                            .map(crate::hit!(message.clone()))
                            .child(message),
                    )
                }),
        )
    }
    pub(super) fn go_undo(t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        t.button("undo-waiting", "Undo".into(), false)
            .focusable()
            .tab_stop(true)
            .focus_visible(|s| s.border_1().border_color(rgb(t.accent)))
            .map(crate::hit!("Undo Go"))
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                if super::approved::activate(e) {
                    s.go_action(&Action::Undo, cx);
                    cx.stop_propagation();
                }
            }))
            .on_click(cx.listener(|s, _, _, cx| s.go_action(&Action::Undo, cx)))
    }
    pub(super) fn go_title(ticket: &Ticket, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        let id = &ticket.id;
        let target = id.clone();
        div()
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
    fn go_row(
        &self,
        repo: &Repository,
        (ticket, proposal): (&Ticket, Verdict),
        index: usize,
        age: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let go = super::wording(ticket);

        let state = graph::state(repo, ticket, self.live.as_ref());
        let eligible = go.label.is_none() && proposal.gaps.is_empty();
        let mut actions = div().flex().flex_wrap().items_center().gap_2();
        if let Some(label) = go.label {
            actions = actions
                .child(Icon::Approved.draw(13., t.closed))
                .child(div().text_color(rgb(t.closed)).child(label))
                .child(Self::go_undo(t, cx));
        } else {
            let mark = Action::Mark(index, id.clone());
            actions = actions
                .when(eligible, |d| {
                    d.child(
                        t.button(
                            SharedString::from(format!("mark-{id}")),
                            go.action.into(),
                            true,
                        )
                        .map(crate::hit!(format!("mark go {id}")))
                        .on_click(cx.listener(move |s, _, _, cx| s.go_action(&mark, cx))),
                    )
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
                        .map(|line| crate::number::named_line(line, id, &parent.id, t)),
                )
            })
            .child(card::answers(proposal, t, cx));
        let row = column()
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
