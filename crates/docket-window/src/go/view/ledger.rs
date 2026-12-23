use super::{GoText, Icon, Shell, Theme, column, context, group, line, number, row};
use crate::{
    Event,
    go::slots::{Detail, Tone},
    kit,
};
use docket_core::{
    Repository, Ticket,
    stalled::{
        account,
        ledger::{Row, Target},
    },
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::collections::BTreeMap;

fn with_header(rows: Vec<Div>, header: impl FnOnce(usize) -> Div) -> impl Iterator<Item = Div> {
    (!rows.is_empty())
        .then(|| header(rows.len()))
        .into_iter()
        .chain(rows)
}

#[derive(Default)]
struct LedgerRows<'a> {
    owner: Vec<Div>,
    quiet: Vec<Div>,
    maps: Vec<Div>,
    stuck: Vec<Div>,
    waiting: BTreeMap<String, Vec<(&'a Ticket, String)>>,
}

impl Shell {
    pub(super) fn ledger(
        &self,
        facts: &context::Local<'_>,
        only: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let rows = self.ledger_rows(facts, only, t, cx);
        self.render_ledger(facts, rows, t, cx)
    }

    fn ledger_rows<'a>(
        &self,
        facts: &context::Local<'a>,
        only: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> LedgerRows<'a> {
        let repo = facts.repo;
        let with_facts = |row: Div, ticket| {
            row.children(
                facts
                    .render(ticket, t, cx)
                    .map(|d| div().px_2().pb_2().child(d)),
            )
        };
        let mut rows = LedgerRows::default();
        let Some(evidence) = self.work_evidence(repo) else {
            return rows;
        };
        // Only actionable pulls have a destination on the Pull requests tab.
        let actionable: std::collections::BTreeSet<_> = self
            .pulls
            .waiting(&repo.root, evidence.questions)
            .into_iter()
            .flatten()
            .map(|r| r.1)
            .collect();
        let accounts = account(repo, &evidence);
        let unreadable = self
            .model
            .as_ref()
            .is_some_and(|m| m.incomplete_questions(&repo.root));
        for ticket in repo.list(None, None) {
            let id = &ticket.id;
            if only.is_some_and(|selected| selected != id)
                || ticket.owner_request().is_some()
                || repo.go_source(id).is_none()
                || repo.finished_epic(id).is_some()
            {
                continue;
            }
            let account = accounts.get(id);
            let base = evidence.ledger_row(ticket, account, self.live.as_ref(), unreadable);
            if !matches!(base, Row::Owner(Target::Question(_) | Target::Step(_))) {
                if ticket.status() != docket_core::Status::Closed && self.open_build.remote(id) {
                    rows.quiet.push(with_facts(
                        self.quiet_row(repo, ticket, ("Building", None), t, cx),
                        ticket,
                    ));
                    continue;
                }
                if let Some(slot) = self.slot_detail(repo, ticket) {
                    rows.quiet
                        .push(with_facts(self.slot_row(repo, ticket, slot, t, cx), ticket));
                    continue;
                }
            }
            match base {
                Row::Owner(Target::Pull(number)) if !actionable.contains(&number) => {
                    rows.quiet.push(with_facts(
                        self.quiet_row(repo, ticket, ("In review", None), t, cx),
                        ticket,
                    ));
                }
                Row::Owner(target) => rows.owner.push(with_facts(
                    self.owner_row(repo, ticket, target, t, cx),
                    ticket,
                )),
                Row::InHand(label, why) => {
                    rows.quiet.push(with_facts(
                        self.quiet_row(repo, ticket, (label, why), t, cx),
                        ticket,
                    ));
                }
                Row::Waiting(root, why) => {
                    rows.waiting.entry(root).or_default().push((ticket, why));
                }
                Row::Stuck(why) => {
                    if let Some(map) = crate::go::named_map(repo, account) {
                        rows.maps.push(with_facts(
                            self.map_row(repo, ticket, &map.title, t, cx),
                            ticket,
                        ));
                    } else {
                        rows.stuck
                            .push(with_facts(self.stuck_row(repo, ticket, why, t, cx), ticket));
                    }
                }
            }
        }
        rows
    }

    fn render_ledger(
        &self,
        facts: &context::Local<'_>,
        LedgerRows {
            owner,
            quiet,
            maps,
            stuck,
            waiting,
        }: LedgerRows<'_>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let in_hand = waiting
            .values()
            .fold(quiet.len(), |n, v| n.saturating_add(v.len()));
        let total = owner
            .len()
            .saturating_add(in_hand)
            .saturating_add(maps.len())
            .saturating_add(stuck.len());
        if total == 0 {
            return Vec::new();
        }
        let mut out = vec![group("Approved", total, Icon::Approved, t.foreground, t)];
        out.extend(with_header(owner, |n| {
            group("Waiting on you", n, Icon::Question, t.needs_you, t)
        }));
        if in_hand > 0 {
            out.push(group("In hand", in_hand, Icon::Layers, t.muted, t));
            out.extend(quiet);
            for (root, rows) in waiting {
                let (summary, open) = self.waiting_group(&root, rows.len(), t, cx);
                out.push(summary);
                if open {
                    out.extend(rows.into_iter().map(|(ticket, why)| {
                        self.quiet_row(
                            facts.repo,
                            ticket,
                            ("Blocked", Some(format!("Waiting on {root}: {why}"))),
                            t,
                            cx,
                        )
                        .children(
                            facts
                                .render(ticket, t, cx)
                                .map(|d| div().px_2().pb_2().child(d)),
                        )
                    }));
                }
            }
        }
        out.extend(with_header(maps, |n| {
            group("Map", n, Icon::Layers, t.muted, t)
        }));
        out.extend(with_header(stuck, |n| {
            group("Stuck · nobody on it", n, Icon::Terminal, t.colors[2], t)
        }));
        out
    }
    pub(super) fn waiting_group(
        &self,
        root: &str,
        count: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, bool) {
        let key = format!("{count} waiting on {root}");
        self.disclose(
            key.clone(),
            div().min_w_0().text_color(rgb(t.muted)).child(key),
            t,
            cx,
        )
    }
    fn quiet_row(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        (state, why): (&'static str, Option<String>),
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        self.work_summary(ticket, (state, why), t, cx, |d| {
            d.children(self.trial_card(&ticket.id, GoText, t, cx))
                .child(self.withdrawal_controls(repo, ticket, t, cx))
        })
    }
    fn map_row(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        map_name: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let title = div()
            .truncate()
            .map(crate::hit!(ticket.title.clone()))
            .child(ticket.title.clone());
        let attribution = div()
            .truncate()
            .text_size(px(12.))
            .text_color(rgb(t.muted))
            .map(crate::hit!(map_name.to_owned()))
            .child(map_name.to_owned());
        let content = line()
            .min_w_0()
            .flex_1()
            .gap(px(6.))
            .py_1()
            .child(column().min_w_0().flex_1().child(title).child(attribution))
            .child(number(ticket, t, cx).flex_none());
        self.work_disclosure(ticket, content, None, t, cx, |d| {
            d.children(self.trial_card(&ticket.id, GoText, t, cx))
                .child(self.withdrawal_controls(repo, ticket, t, cx))
        })
    }
    fn slot_row(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        slot: Detail,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let state = match slot.tone {
            Tone::Deadline => "Slot granted",
            Tone::Warning => "Building",
            Tone::Supporting | Tone::Error => "Waiting for a slot",
        };
        let small = self.compact_work();
        let status = div()
            .text_size(px(12.))
            .text_color(rgb(match slot.tone {
                Tone::Deadline => t.colors[1],
                Tone::Warning => t.colors[0],
                Tone::Supporting | Tone::Error => t.muted,
            }))
            .map(crate::hit!(format!("{state} {id}")))
            .child(if state == "Building" && self.open_build.ended(id) {
                ""
            } else {
                state
            });
        let detail = div()
            .min_w_0()
            .text_size(px(12.))
            .line_height(px(17.))
            .text_color(rgb(match slot.tone {
                Tone::Supporting => t.muted,
                Tone::Deadline => t.foreground,
                Tone::Warning => t.needs_you,
                Tone::Error => t.colors[2],
            }))
            .when(!small, |d| d.ml(px(160.)))
            .map(crate::hit!(slot.text.clone()))
            .child(GoText.plain(cx, slot.text));
        let header = line().min_w_0().gap(px(6.));
        let number = number(ticket, t, cx).flex_none();
        let action = self.work_build_action(ticket, t, cx);
        let header = if small {
            header.justify_between().child(status).child(number)
        } else {
            header
                .child(status.w(px(154.)).flex_none())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .map(crate::hit!(format!("summary {id}")))
                        .child(ticket.title.clone()),
                )
                .child(number)
        };
        let header = header.children(action);
        let content = column()
            .flex_1()
            .min_w_0()
            .py(px(5.))
            .gap(px(2.))
            .child(header)
            .child(detail);
        self.work_disclosure(ticket, content, None, t, cx, |d| {
            d.children(self.trial_card(id, GoText, t, cx))
                .child(self.withdrawal_controls(repo, ticket, t, cx))
        })
    }

    pub(super) fn work_summary(
        &self,
        ticket: &Ticket,
        (state, why): (&str, Option<String>),
        t: Theme,
        cx: &Context<Self>,
        details: impl FnOnce(Div) -> Div,
    ) -> Div {
        let small = self.compact_work();
        let state = if ticket.status() != docket_core::Status::Closed
            && self.open_build.remote(&ticket.id)
        {
            "Building"
        } else {
            state
        };
        let label = div()
            .min_w_0()
            .text_size(px(if small { 11.5 } else { 12. }))
            .text_color(rgb(if state == "Building" {
                t.colors[0]
            } else {
                t.muted
            }))
            .map(crate::hit!(format!("{state} {}", ticket.id)))
            .child(
                if state == "Building" && self.open_build.ended(&ticket.id) {
                    String::new()
                } else {
                    state.to_owned()
                },
            );
        let content = div()
            .flex()
            .items_center()
            .min_w_0()
            .flex_1()
            .gap(px(6.))
            .map(crate::hit!(format!(
                "{} {}",
                state.to_lowercase(),
                ticket.id
            )))
            .child(label.when(!small, |d| d.w(px(154.)).flex_none()))
            .when(!small, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .map(crate::hit!(format!("summary {}", ticket.id)))
                        .child(ticket.title.clone()),
                )
            })
            .justify_between()
            .child(number(ticket, t, cx).flex_none())
            .children(self.work_build_action(ticket, t, cx));
        self.work_disclosure(ticket, content, why, t, cx, details)
    }

    pub(super) fn work_build_action(
        &self,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if ticket.status() == docket_core::Status::Closed {
            return None;
        }
        let action =
            self.build_action(&ticket.id, crate::open_build::Placement::Approvals, t, cx)?;
        Some(
            div()
                .flex()
                .flex_none()
                .justify_end()
                .w(px(116.))
                .child(action.into_element()),
        )
    }

    fn work_disclosure(
        &self,
        ticket: &Ticket,
        content: Div,
        why: Option<String>,
        t: Theme,
        cx: &Context<Self>,
        details: impl FnOnce(Div) -> Div,
    ) -> Div {
        let (summary, open) = self.disclose(format!("expand {}", ticket.id), content, t, cx);
        summary.when(open, |d| {
            d.child(
                column()
                    .p_2()
                    .child(Self::go_title(ticket, t, cx))
                    .children(why)
                    .map(details),
            )
        })
    }
    fn stuck_row(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        why: String,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let small = self.compact_work();
        let id = &ticket.id;
        let detail = column()
            .gap(px(2.))
            .when(!small, Styled::flex_1)
            .child(Self::go_title(ticket, t, cx))
            .child(number(ticket, t, cx))
            .child(
                div()
                    .text_color(rgb(t.muted))
                    .map(crate::hit!(format!("reason {id}")))
                    .child(GoText.plain(cx, why)),
            )
            .children(self.pickup_warning(&repo.root, id))
            .children(self.trial_card(id, GoText, t, cx));
        row(t).map(crate::hit!(format!("ledger row {id}"))).child(
            div()
                .flex()
                .gap(px(8.))
                .when(small, Styled::flex_col)
                .when(!small, Styled::items_center)
                .child(detail)
                .child(
                    self.withdrawal_controls(repo, ticket, t, cx)
                        .when(!small, |d| d.w(px(232.)).flex_none()),
                ),
        )
    }
    fn owner_link(
        repo: &Repository,
        ticket: &Ticket,
        target: Target,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let label = match &target {
            Target::Options(_) => "View options".into(),
            Target::Question(_) => "Open question".into(),
            Target::Step(_) => "View step".into(),
            Target::Pull(n) => format!("View PR #{n}"),
        };
        let key = SharedString::from(format!("{label} {}", ticket.id));
        let root = repo.root.clone();
        let jump = move |s: &mut Self, cx: &mut Context<Self>| match &target {
            Target::Question(id) | Target::Options(id) => s.ticket_question(&root, id, cx),
            Target::Step(id) => s.activate(Event::ShowSteps, Some(id.clone()), cx),
            Target::Pull(n) => {
                let url = s
                    .pulls
                    .waiting(&root, s.checkout_questions(&root))
                    .and_then(|mut rows| rows.find(|r| r.1 == *n).map(|r| r.0.to_owned()));
                if let Some(url) = url
                    && s.decision_transition(Event::ShowPulls, None).is_ok()
                {
                    if s.desk.decision == crate::State::PullReading
                        && s.decision_transition(Event::ShowPulls, None).is_err()
                    {
                        return;
                    }
                    if s.all_projects() {
                        s.set_row(crate::scope::Row::Pull(root.clone(), url.clone()));
                    }
                    if s.selectable_pull(&url)
                        && s.decision_transition(Event::Pick, Some(url)).is_ok()
                    {
                        cx.notify();
                    }
                }
            }
        };
        let keyboard = jump.clone();
        kit::control(
            t,
            key.clone(),
            label,
            kit::Kind::Link,
            t.accent,
            kit::State::Rest,
        )
        .map(crate::hit!(key.to_string()))
        .aria_label(key)
        .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
            if crate::go::approved::activate(e) {
                keyboard(s, cx);
                cx.stop_propagation();
            }
        }))
        .on_click(cx.listener(move |s, _, _, cx| jump(s, cx)))
    }
    fn owner_row(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        target: Target,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let trial = self.trial_card(&ticket.id, GoText, t, cx);
        let instruction = if let Target::Step(id) = &target {
            self.decision_index()
                .into_iter()
                .flat_map(|index| self.owner_rows(index))
                .find(|s| s.id == *id)
                .map(|s| s.instruction.clone())
        } else {
            None
        };
        let options = matches!(target, Target::Options(_));
        let link = Self::owner_link(repo, ticket, target, t, cx);
        let text = if options {
            format!("Needs design approval · {}", ticket.title)
        } else {
            ticket.title.clone()
        };
        let id = ticket.id.clone();
        let title = div()
            .id(SharedString::from(format!("owner-{id}")))
            .cursor_pointer()
            .hover(Styled::underline)
            .min_w_0()
            .map(crate::hit!(format!("owner title {id}")))
            .map(crate::hit!(format!("waiting on you {id}")))
            .child(GoText.plain(cx, text))
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.decision_transition(Event::Pick, Some(id.clone())).is_ok() {
                    cx.notify();
                }
            }));
        let meta = number(ticket, t, cx);
        let action = self.work_build_action(ticket, t, cx);
        let body = if self.compact_work() {
            column().child(title).child(
                line()
                    .justify_between()
                    .child(meta)
                    .child(link)
                    .children(action),
            )
        } else {
            line()
                .gap(px(8.))
                .child(title.flex_1())
                .child(meta)
                .child(
                    div()
                        .flex()
                        .w(px(128.))
                        .flex_none()
                        .justify_end()
                        .child(link),
                )
                .children(action)
        };
        row(t)
            .map(crate::hit!(format!("ledger row {}", ticket.id)))
            .map(crate::hit!(format!("Waiting on you {}", ticket.id)))
            .child(body)
            .when(trial.is_none(), |d| {
                d.children(
                    instruction
                        .filter(|i| i != &ticket.title)
                        .map(|i| GoText.plain(cx, i)),
                )
            })
            .when_some(trial, |d, card| {
                d.child(card)
                    .child(self.withdrawal_controls(repo, ticket, t, cx))
            })
    }
}
