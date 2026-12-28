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
    ancestor_epic(ticket, |id| repo.get(id))
}
pub(super) fn ancestor_epic<'a>(
    ticket: &'a Ticket,
    find: impl Fn(&str) -> Option<&'a Ticket>,
) -> Option<&'a Ticket> {
    let mut visited = BTreeSet::new();
    let mut parent = ticket.parent.as_deref();
    while let Some(id) = parent.filter(|&id| visited.insert(id)) {
        let t = find(id)?;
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
        State::Closed | State::Ready | State::Stalled => None,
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
    pub(super) fn waiting_list(&self, sections: Vec<Div>, t: Theme) -> Div {
        crate::scroll_cue::wrap(
            div()
                .id("waiting-go")
                .track_scroll(&self.go.scroll)
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(sections),
            &self.go.scroll,
            t.background,
            t,
        )
    }

    pub(super) fn empty_go(repo: &Repository, t: Theme) -> Div {
        let marked = repo
            .list(None, None)
            .iter()
            .filter(|r| r.own_go().is_some())
            .count();
        column()
            .p_3()
            .map(crate::hit!("Nothing is waiting for your approval."))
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
            let label = crate::builds::SET_GLOBAL_LIMIT;
            let message = format!("Choose {label} below to let approved work start.");
            div()
                .px_3()
                .py_1()
                .text_color(rgb(t.needs_you))
                .map(crate::hit!(message.clone()))
                .child(message)
        })
    }

    fn go_preview(&self) -> &Preview {
        self.machines.preview().unwrap_or(&self.go.preview)
    }
    fn set_preview(&mut self, preview: Preview) {
        if let Some(slot) = self.machines.preview_mut() {
            *slot = preview;
        } else if self.machines.selected.is_none() {
            self.go.preview = preview;
        }
    }
    pub(super) fn go_bar(
        &self,
        t: Theme,
        ids: BTreeSet<String>,
        waiting: usize,
        cx: &Context<Self>,
    ) -> Div {
        let mut actions = line().gap_2();
        let target = self.machines.work_control("ready");
        let state = if target.as_ref().is_some_and(|w| !w.enabled) {
            kit::State::Disabled
        } else {
            kit::State::Rest
        };
        if let Preview::Confirm(preview) = self.go_preview()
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
                    kit::primary(t, "confirm-go", "Confirm".into(), state),
                    cx,
                    move |s, cx| s.routed_go(target.as_ref(), &all, cx),
                ))
                .child(invoke(
                    kit::secondary(t, "cancel-go", "Cancel".into(), kit::State::Rest),
                    cx,
                    |s, cx| {
                        s.set_preview(Preview::Off);
                        cx.notify();
                    },
                ));
        } else if !ids.is_empty() {
            let selection = ids.clone();
            actions = actions.child(invoke(
                kit::secondary(t, "all-go", "Approve all ready".into(), state).on_hover(
                    cx.listener(|s, over: &bool, _, cx| {
                        if !matches!(s.go_preview(), Preview::Confirm(_)) {
                            s.set_preview(if *over { Preview::Hover } else { Preview::Off });
                            cx.notify();
                        }
                    }),
                ),
                cx,
                move |s, cx| {
                    if target.as_ref().is_some_and(|w| !w.enabled) {
                        return;
                    }
                    s.set_preview(Preview::Confirm(selection.clone()));
                    cx.notify();
                },
            ));
        }
        if !matches!(self.go_preview(), Preview::Confirm(preview) if preview == &ids) {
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
        if !matches!(self.go_preview(), Preview::Off) && !ids.is_empty() {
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
        let title = div()
            .min_w_0()
            .line_height(px(19.))
            .id(SharedString::from(format!("go-read-{id}")))
            .map(crate::hit!(format!("read go {id}")))
            .cursor_pointer()
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .hover(Styled::underline)
            .child(GoText.plain(cx, ticket.title.clone()));
        invoke(title, cx, move |s, cx| {
            if s.machines.selected.is_some() {
                s.open_far_work(&target, cx);
                return;
            }
            if let Some(root) = s.ledger_work_root().map(std::path::Path::to_owned)
                && s.all_projects()
                && !s.target_project(&root)
            {
                return;
            }
            if s.decision_transition(Event::Pick, Some(target.clone()))
                .is_ok()
            {
                cx.notify();
            }
        })
    }
    pub(super) fn go_row(
        &self,
        source: crate::go::Source<'_>,
        (ticket, proposal, facts): (&Ticket, Verdict, Option<Div>),
        age: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let go = crate::go::wording(ticket);

        let (repo, state, wait, live) = match source {
            crate::go::Source::Local(repo) => {
                let state = graph::state(repo, ticket, self.live.as_ref());
                (
                    Some(repo),
                    state,
                    wait_line(repo, ticket, state),
                    self.live.as_ref(),
                )
            }
            crate::go::Source::Far(row) => (
                None,
                match row.progress.as_str() {
                    "Building" => State::Building,
                    "Ready" => State::Ready,
                    _ => State::Blocked,
                },
                row.hold.clone(),
                self.machines.far_approvals().and_then(|a| a.live.as_ref()),
            ),
        };
        let eligible = go.label.is_none() && proposal.gaps.is_empty();
        let actions = self.approval_buttons(repo, ticket, eligible, true, t, cx);
        self.approval_card(
            (ticket, proposal, facts),
            age,
            (repo, state, wait, live),
            actions,
            t,
            cx,
        )
    }
    pub(super) fn desk_go_ready(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let proposal = docket_core::work_approval::check(ticket);
        let state = graph::state(repo, ticket, self.live.as_ref());
        let wait = wait_line(repo, ticket, state);
        let eligible = crate::go::wording(ticket).label.is_none() && proposal.gaps.is_empty();
        let actions = self.approval_buttons(Some(repo), ticket, eligible, false, t, cx);
        let header = self.approval_card(
            (ticket, proposal, None),
            "",
            (Some(repo), state, wait, self.live.as_ref()),
            div(),
            t,
            cx,
        );
        let content = column().p_3().gap_3().child(header).child(
            div()
                .text_sm()
                .text_color(rgb(t.muted))
                .child("Approves work to start, not a pull request."),
        );
        let content = crate::scroll_cue::wrap(
            div()
                .id("review-ready-go")
                .track_scroll(&self.go.scroll)
                .overflow_y_scroll()
                .min_h_0()
                .flex_1()
                .child(content),
            &self.go.scroll,
            t.background,
            t,
        );
        column()
            .flex_1()
            .min_h_0()
            .child(content)
            .child(Self::review_action_rail(actions.justify_end(), t))
    }
    fn approval_buttons(
        &self,
        repo: Option<&Repository>,
        ticket: &Ticket,
        eligible: bool,
        row: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let target = self.machines.work_control(&ticket.id);
        let go = crate::go::wording(ticket);
        let id = &ticket.id;
        let mut actions = div().flex().flex_wrap().items_center().gap_2();
        if let Some(label) = go.label {
            actions = actions
                .child(Icon::Approved.draw(13., t.closed))
                .child(div().text_color(rgb(t.closed)).child(label));
        } else {
            let mark = Action::Mark(id.clone());
            actions = actions.when(eligible, |d| {
                let control = if row { kit::secondary } else { kit::primary };
                let disabled = target.as_ref().is_some_and(|w| !w.enabled);
                let button = control(
                    t,
                    SharedString::from(format!("mark-{id}")),
                    go.action.into(),
                    if disabled {
                        kit::State::Disabled
                    } else {
                        kit::State::Rest
                    },
                )
                .map(crate::hit!(format!("mark go {id}")));
                d.child(button.when(!disabled, |b| {
                    invoke(b, cx, move |s, cx| {
                        s.routed_go(target.as_ref(), &mark, cx);
                    })
                }))
            });
            if row {
                use crate::menu::row;
                let remote = self.machines.work_control(id);
                let mut items = Vec::new();
                let scope = if let Some(repo) = repo {
                    let root = repo.root.clone();
                    let target = id.clone();
                    items.push(row::Item::action(
                        "Move to Backlog",
                        Icon::Archive,
                        move |s, w, cx| {
                            s.begin_park(&root, Go, &target, t, w, cx);
                        },
                    ));
                    format!("awaiting-{}", repo.root.display())
                } else {
                    remote.as_ref().map_or_else(
                        || "far-awaiting".into(),
                        |work| work.row_scope("far-awaiting"),
                    )
                };
                items.extend(remote.map(|w| w.park_item(t)));
                return row::rail(&scope, id, actions, items, t, cx);
            }
            actions = actions
                .when_some(repo, |d, repo| {
                    d.child(Self::park_button(id, (&repo.root, Go), t, cx))
                })
                .when_some(self.machines.work_control(id), |d, w| {
                    d.child(w.button("Move to Backlog", "park_ticket", t, cx))
                });
        }
        actions
    }
    fn approval_card(
        &self,
        (ticket, proposal, facts): (&Ticket, Verdict, Option<Div>),
        age: &str,
        (repo, state, wait, live): (
            Option<&Repository>,
            State,
            Option<String>,
            Option<&BTreeSet<String>>,
        ),
        actions: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let eligible = crate::go::wording(ticket).label.is_none() && proposal.gaps.is_empty();
        let title = Self::go_title(ticket, t, cx);
        let meta = line()
            .text_xs()
            .text_color(rgb(t.accent))
            .font_family(crate::theme::mono(cx))
            .text_size(px(11.5))
            .child(GoText.plain(
                cx,
                if age.is_empty() {
                    format!("{id} · {}", ticket.ticket_type.as_str())
                } else {
                    format!("{id} · {} · {age}", ticket.ticket_type.as_str())
                },
            ))
            .when(stale_claim(ticket, live), |m| {
                m.child(
                    div()
                        .text_color(rgb(t.needs_you))
                        .child(GoText.plain(cx, "Stale claim")),
                )
            });
        let has_facts = facts.is_some();
        let detail = column()
            .gap(px(6.))
            .child(if ticket.own_go().is_some() {
                meta
            } else {
                card::header(meta, &proposal, t)
            })
            .child(title)
            .when_some(wait, |c, wait| {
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
                        .when_some(repo.filter(|_| state == State::Blocked), |line, repo| {
                            wait_numbers(line, repo, ticket, t)
                        }),
                )
            })
            .when_some(repo, |c, repo| {
                let badge = self.coverage_chip(repo, id, t);
                let Some(parent) = epic(repo, ticket) else {
                    return c.children(badge);
                };
                let parent_title = div()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(GoText.plain(cx, parent.title.clone()))
                    .map(|line| crate::number::rail_line(line, id, &parent.id, t));
                match badge {
                    Some(badge) => c.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(parent_title)
                            .child(badge),
                    ),
                    None => c.child(parent_title),
                }
            })
            .children(facts)
            .when(repo.is_none() || self.desk_go_reader(id), |detail| {
                detail.children(self.defect_pictures(ticket, proposal.visual.as_ref(), repo, t, cx))
            })
            .child(
                card::answers(proposal, self.desk_go_reader(id), t, cx)
                    .when(has_facts, |d| d.mt(px(6.))),
            );
        let row = column()
            .map(crate::hit!(format!("approval row {id}")))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(7.))
            .when(
                eligible && state == State::Ready && !matches!(self.go_preview(), Preview::Off),
                |r| r.bg(rgb(t.wash(t.accent, 9))),
            )
            .gap_2()
            .child(detail)
            .child(actions);
        column().px_2().pt_1().pb_2().child(row).when_some(
            repo.and_then(|r| self.park_field(id, (&r.root, Go), t, cx)),
            |d, f| d.child(f.px_3().pb_2()),
        )
    }
}
