mod awaiting;
pub(super) mod card;
mod context;
mod ledger;
mod requests;
use crate::{
    Shell,
    backlog::Place::Go,
    selection::Pane::Go as GoText,
    theme::{Icon, Theme},
};
pub(crate) use awaiting::epic;
use awaiting::{column, line};
use docket_core::{Repository, Ticket, ages::days_ago, graph, status::today, work_approval::check};
use gpui::{Div, div, prelude::*, px, rgb};

fn group(label: &'static str, count: usize, icon: Icon, color: u32, t: Theme) -> Div {
    line()
        .gap(px(8.))
        .mt(px(10.))
        .min_h(px(32.))
        .px(px(8.))
        .text_size(px(14.))
        .text_color(rgb(color))
        .map(crate::hit!(format!("{label} {count}")))
        .map(crate::hit!(label))
        .child(icon.draw(16., color))
        .child(label)
        .child(t.pill(color).child(count.to_string()))
        .when(label == "Approved", |d| {
            d.min_h(px(36.))
                .child(div().flex_1().h(px(1.)).bg(rgb(t.border)))
        })
        .when(label != "Approved", |d| {
            d.border_b_1().border_color(rgb(color))
        })
}
fn row(t: Theme) -> Div {
    div()
        .min_w_0()
        .px(px(8.))
        .py(px(5.))
        .border_b_1()
        .border_color(rgb(t.border))
}
fn number(ticket: &Ticket, t: Theme, cx: &Context<Shell>) -> Div {
    div()
        .min_w_0()
        .font_family(crate::theme::mono(cx))
        .text_color(rgb(t.muted))
        .text_size(px(11.5))
        .line_height(px(18.))
        .map(crate::hit!(format!("ledger number {}", ticket.id)))
        .child(GoText.plain(cx, ticket.id.clone()))
}
impl Shell {
    fn compact_work(&self) -> bool {
        self.decision_width() < 610
    }
    pub(super) fn decision_row(
        &self,
        (ticket, disclosure): (&Ticket, Option<bool>),
        label: String,
        actions: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let small = self.compact_work()
            || ticket.ticket_type == docket_core::TicketType::Epic && label.starts_with("New");
        let meta = div()
            .flex()
            .min_w_0()
            .when(small, |d| d.items_center().gap(px(8.)).flex_wrap())
            .when(!small, |d| d.flex_col().w(px(134.)).flex_none())
            .child(number(ticket, t, cx))
            .child(
                div()
                    .text_color(rgb(t.needs_you))
                    .text_size(px(12.))
                    .map(crate::hit!(label.clone()))
                    .child(label),
            );
        let title = match disclosure {
            Some(open) => Self::proposal_title(ticket, open, t, cx),
            None => div().min_w_0().child(Self::go_title(ticket, t, cx)),
        };
        let body = if small {
            column()
                .child(title)
                .child(meta)
                .child(actions.justify_end())
        } else {
            line()
                .gap(px(8.))
                .child(title.flex_1())
                .child(meta)
                .child(actions.w(px(212.)).flex_none().justify_end())
        };
        row(t)
            .map(crate::hit!(format!("ledger row {}", ticket.id)))
            .child(body)
    }
    fn decisions(
        &self,
        facts: &context::Local<'_>,
        only: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let repo = facts.repo;
        let mut sections = repo
            .new_tickets()
            .into_iter()
            .filter(|ticket| only.is_none_or(|id| ticket.id == id))
            .map(|ticket| self.new_row(repo, (ticket, facts.render(ticket, t, cx)), t, cx))
            .collect::<Vec<_>>();
        sections.extend(
            repo.list(None, Some("epic"))
                .into_iter()
                .filter(|ticket| only.is_none_or(|id| ticket.id == id))
                .filter_map(|ticket| {
                    let count = repo.finished_epic(&ticket.id)?;
                    let actions = self.finished_controls(repo, &ticket.id, false, t, cx)?;
                    Some(
                        self.decision_row(
                            (ticket, None),
                            format!("{count} closed"),
                            actions,
                            t,
                            cx,
                        )
                        .children(facts.render(ticket, t, cx)),
                    )
                }),
        );
        let mut waiting = repo.waiting_go(self.live.as_ref());
        if let Some(id) = only {
            waiting.retain(|ticket| ticket.id == id);
        }
        let count = sections.len().saturating_add(waiting.len());
        if count > 0 {
            sections.insert(
                0,
                group("Needs your decision", count, Icon::Pen, t.needs_you, t),
            );
        }
        if only.is_none()
            && let Some(batch) = self.ready_go_bar(repo, &waiting, t, cx)
        {
            sections.push(batch);
        }
        let date = today();
        for ticket in waiting {
            let proposal = check(ticket);
            let age = match days_ago(&date, &ticket.created) {
                Some(0) => "today".into(),
                Some(days) => format!("{days}d"),
                None => ticket.created.clone(),
            };
            sections.push(self.go_row(
                repo,
                (ticket, proposal, facts.render(ticket, t, cx)),
                &age,
                t,
                cx,
            ));
        }
        sections
    }
    fn ready_go_bar(
        &self,
        repo: &Repository,
        waiting: &[&Ticket],
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let ready = waiting.iter().take_while(|ticket| {
            graph::state(repo, ticket, self.live.as_ref()) == graph::State::Ready
        });
        let count = ready.clone().count();
        (count > 0).then(|| {
            self.go_bar(
                t,
                ready
                    .filter(|ticket| check(ticket).gaps.is_empty())
                    .map(|ticket| ticket.id.clone())
                    .collect(),
                count,
                cx,
            )
        })
    }

    pub(crate) fn desk_ready_go(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if self.all_projects() {
            return None;
        }
        let repo = self.repo()?;
        self.ready_go_bar(repo, &repo.waiting_go(self.live.as_ref()), t, cx)
    }

    pub(crate) fn go_panel(&self, repo: &Repository, t: Theme, cx: &Context<Self>) -> Div {
        self.go_content(repo, None, t, cx)
    }
    pub(crate) fn needs_you_go(
        &self,
        repo: &Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        if self.desk_go_reader(id) {
            if let Some(ticket) = repo
                .new_tickets()
                .into_iter()
                .find(|ticket| ticket.id == id)
            {
                return self.desk_go_proposal(repo, ticket, t, cx);
            }
            if let Some(ticket) = repo
                .waiting_go(self.live.as_ref())
                .into_iter()
                .find(|ticket| ticket.id == id)
            {
                return self.desk_go_ready(repo, ticket, t, cx);
            }
        }
        self.go_content(repo, Some(id), t, cx)
    }
    fn go_content(
        &self,
        repo: &Repository,
        only: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let status = self.model.as_ref().and_then(|model| {
            if model.parked.contains(&repo.root) {
                Some("Project parked")
            } else if self.ranked_slots().is_some() && self.live.is_none() {
                Some("Approved work waits for Herdr")
            } else {
                None
            }
        });
        let mut sections: Vec<_> = status
            .into_iter()
            .map(|message| column().p_3().map(crate::hit!(message)).child(message))
            .collect();
        let reading = match self.ranked_slots() {
            Some(crate::SlotReading::Ranked(reading)) => Some(&**reading),
            _ => None,
        };
        let loaded = self
            .model
            .iter()
            .flat_map(|model| &model.repos)
            .filter_map(crate::model::Checkout::readable);
        let facts = context::Local::new(repo, reading, loaded);
        sections.extend(self.decisions(&facts, only, t, cx));
        sections.extend(self.requests(&facts, only, t, cx));
        sections.extend(self.ledger(&facts, only, t, cx));
        if sections.is_empty() {
            sections.push(Self::empty_go(repo, t));
        }
        let receipts = div()
            .flex()
            .flex_col()
            .min_w_0()
            .rounded_sm()
            .overflow_hidden()
            .children(
                self.go
                    .receipts
                    .iter()
                    .filter(|r| r.root == repo.root)
                    .map(|r| r.row(false, t, cx)),
            )
            .children(self.request_receipt(repo, t, cx))
            .children(self.epic_message(repo, t, cx))
            .children(self.park_message((&repo.root, Go), t, cx))
            .when_some(self.go.error.clone(), |d, message| {
                d.child(
                    div()
                        .text_color(rgb(t.colors[2]))
                        .map(crate::hit!(message.clone()))
                        .child(message),
                )
            });
        sections.insert(0, receipts);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .px(px(if self.compact_work() { 6. } else { 12. }))
            .pt(px(6.))
            .text_size(px(12.5))
            .line_height(px(18.))
            .on_key_down(cx.listener(Self::approval_tab))
            .children(self.connection_panel(&repo.root, t, cx))
            .children(self.limit_notice(repo, &self.approved(repo), t))
            .child(self.waiting_list(sections, t))
    }
}
