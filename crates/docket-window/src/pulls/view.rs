use super::{Candidates, Pull, Receipt, Repository, Shell, Target, approval::Event};
use crate::theme::Theme;
use gpui::{Div, div, prelude::*, rgb};

fn approval_receipt(t: Theme, receipt: Option<&Receipt>) -> Div {
    let message = match receipt {
        Some(Receipt::Telling(target)) => format!("Approved ✓ · telling {target}…"),
        Some(Receipt::Sent(target)) => format!("Approved ✓ · sent to {target}"),
        Some(Receipt::Failed(target)) => format!("Approved ✓ · notice not delivered to {target}"),
        Some(Receipt::Local) => "Approved ✓ · no coordinator to tell".into(),
        Some(Receipt::Unsaved | Receipt::Saving | Receipt::Created(_) | Receipt::NotCreated)
        | None => "Approved ✓".into(),
    };
    t.recorded(message, matches!(receipt, Some(Receipt::Failed(_))))
}

impl Shell {
    fn pull_click(&mut self, hit: &str) {
        self.flush_wheel();
        self.handled_release = true;
        self.source = "click";
        self.click(Some(hit));
        self.source = "window";
    }
    pub(crate) fn pull_cards(&self, repo: &Repository, t: Theme, cx: &Context<Self>) -> Div {
        let cache = self.pulls.listings.get(&repo.root);
        let busy = cache.is_some_and(super::Cache::busy);
        let mut header = div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().text_lg().child("Pull requests"));
        if let Some(count) = self.pull_count(self.repo) {
            header = header.child(
                div()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child(format!("{count} waiting")),
            );
        }
        if let Some(age) = cache.and_then(|c| c.age(cx.background_executor().now())) {
            header = header.child(div().text_sm().text_color(rgb(t.muted)).child(age));
        }
        // Keep the first row under the pointer when a read fails or recovers.
        if let Some(reason) = cache.and_then(|c| c.error) {
            header = header.child(
                div()
                    .truncate()
                    .text_color(rgb(t.colors[0]))
                    .child(format!("Stale · {reason}")),
            );
        }
        header = header.child(div().flex_1());
        header = if busy {
            header.child("Refreshing…")
        } else {
            header.child(
                t.button("refresh-pulls", "Refresh".into(), false)
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.pull_click("Refresh");
                        shell.fetch_pulls(super::Trigger::Manual, cx);
                    })),
            )
        };
        let mut list = div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .max_w(gpui::px(1200.))
            .mx_auto()
            .child(header);
        match cache.and_then(|c| c.rows.as_ref()) {
            None => list,
            Some(rows) if rows.is_empty() => list.child("No open pull requests."),
            Some(rows) => {
                if rows.len() == super::gh::MAX_ROWS {
                    list = list.child("Showing the newest 1,000 pull requests only. Counts exclude older requests.");
                }
                for p in rows {
                    let url = p.url.clone();
                    list = list.child(
                        self.pull_row(repo, p, t, cx, false)
                            .id(("pull", p.number))
                            .cursor_pointer()
                            .hover(|d| d.border_color(rgb(t.accent)))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.activate(crate::Event::Pick, Some(url.clone()), cx);
                            })),
                    );
                }
                list.child(div().text_sm().text_color(rgb(t.muted)).child(
                    "Approve records your assent in docket. It does not merge or submit a GitHub review.",
                ))
            }
        }
    }
    pub(crate) fn pull_link(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some(url) = self.selected.clone() else {
            return div();
        };
        div().child(
            t.button("github", "Open on GitHub ↗".into(), false)
                .text_color(rgb(t.accent))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.pull_click("Open pull request");
                    shell.evidence.external(url.clone().into());
                    shell.evidence.launch(cx);
                })),
        )
    }
    pub(crate) fn pull_description(&self, repo: &Repository, t: Theme, cx: &Context<Self>) -> Div {
        let Some(p) = self.selected.as_deref().and_then(|url| self.pull(url)) else {
            return div().child("This pull request is no longer in the open list.");
        };
        let card = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.pull_row(repo, p, t, cx, true).flex_none());
        let blocks = &self.pulls.description.blocks;
        if blocks.is_empty() {
            return card.child(
                div()
                    .p_3()
                    .text_color(rgb(t.muted))
                    .child("No description provided."),
            );
        }
        let prose = crate::prose::Prose::new(t, self, cx).pull();
        card.children(blocks.iter().enumerate().map(|(i, b)| prose.block(i, b)))
    }
    fn pull_content(
        p: &Pull,
        color: u32,
        (status, reason): (&'static str, Option<&'static str>),
        t: Theme,
        expanded: bool,
    ) -> Div {
        let title = div()
            .when(!expanded, Styled::truncate)
            .text_color(rgb(t.accent))
            .child(format!("#{}   {}", p.number, p.title));
        let meta = div()
            .flex()
            .when(expanded, Styled::flex_wrap)
            .items_center()
            .gap_3()
            .text_sm()
            .text_color(rgb(t.muted))
            .child(div().flex_none().text_color(rgb(color)).child(status))
            .when_some(reason, |meta, text| meta.child(div().child(text)))
            .when(status != "Draft", |meta| {
                meta.child(if p.is_draft { "Draft" } else { "Open" })
            })
            .child(
                div()
                    .flex_none()
                    .child(format!("{}d", p.age().unwrap_or_default())),
            )
            .child(
                div()
                    .when(!expanded, Styled::truncate)
                    .child(p.head_ref_name.clone()),
            );
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(title)
            .child(meta)
    }
    fn pull_row(
        &self,
        repo: &Repository,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
        expanded: bool,
    ) -> Div {
        let [gold, green, red] = t.colors;
        let status = p.status();
        let color = match status.0 {
            "Mergeable" => green,
            "Pending" | "Draft" => gold,
            _ => red,
        };
        let mut row = div()
            .flex()
            .items_center()
            .gap_2()
            .child(Self::pull_content(p, color, status, t, expanded));
        let questions = self.repo_questions(self.repo);
        let receipt = self.pulls.receipts.get(&p.url);
        let approved = questions.iter().any(|q| q.approves(&p.url));
        let card = questions.iter().find(|q| q.open_confirmation(&p.url));
        let mut block = div()
            .flex()
            .flex_col()
            .gap_2()
            .rounded_md()
            .bg(rgb(t.surface))
            .border_l_4()
            .border_color(rgb(color))
            .p_3();
        let candidates = p.candidates(repo);
        let direct = match (card, receipt, candidates.open.as_slice()) {
            (Some(q), _, _) => Some((
                q.header.ticket.clone(),
                Target::Confirmation(Box::new(q.clone())),
            )),
            (_, Some(Receipt::Created(id)), _) => Some((id.clone(), Target::Ticket(id.clone()))),
            (_, _, [candidate]) if candidates.no_parent.is_empty() => Some((
                candidate.label(),
                Target::Ticket(candidate.ticket.id.clone()),
            )),
            _ => None,
        };
        let choosing =
            !approved && direct.is_none() && self.pulls.choosing.as_ref() == Some(&p.url);
        if approved {
            row = row.child(approval_receipt(t, receipt));
        } else if matches!(receipt, Some(Receipt::Saving)) {
            row = row.child(t.recorded("Saving approval…".into(), true));
        } else if choosing {
            row = row.child(t.recorded("Confirm below ↓".into(), true));
        } else if let Some(q) = card
            && (repo.open_ticket(&q.header.ticket).is_none()
                || q.evidence
                    .iter()
                    .any(|item| item != &p.url && item.contains("/pull/")))
        {
            let label = if repo
                .get(&q.header.ticket)
                .is_some_and(|t| t.status == docket_core::Status::Closed)
            {
                "Ticket closed · Review in Questions"
            } else {
                "Review in Questions"
            };
            let id = q.header.id.clone();
            row = row.child(
                t.button(("review", p.number), label.into(), false)
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.activate(crate::Event::ShowQuestions, Some(id.clone()), cx);
                    })),
            );
        } else {
            row = row.child(Self::approve_button(
                repo,
                p,
                direct,
                status.1.is_none(),
                t,
                cx,
            ));
        }
        block = block.child(row);
        let failure = match receipt {
            Some(Receipt::Unsaved) => {
                Some("Not saved. Check the question and ticket, then refresh.".into())
            }
            Some(Receipt::NotCreated) => Some("Ticket not created. Approval not saved.".into()),
            Some(Receipt::Created(id)) => Some(format!("Created {id}. Approval not saved.")),
            _ => None,
        };
        if !approved
            && !choosing
            && let Some(message) = failure
        {
            block = block.child(div().text_color(rgb(red)).child(message));
        }
        if choosing {
            block = block.child(Self::choose_ticket(repo, p, &candidates, t, cx));
        }
        block
    }
    fn approve_button(
        repo: &Repository,
        p: &Pull,
        direct: Option<(String, Target)>,
        primary: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let root = repo.root.clone();
        let pull = p.clone();
        let (label, target) = direct.unzip();
        let group = div()
            .flex()
            .items_center()
            .gap_2()
            .when_some(label, |group, label| {
                group.child(
                    div()
                        .text_sm()
                        .text_color(rgb(t.muted))
                        .child(format!("→ {label}")),
                )
            });
        group.child(
            t.button(("approve", p.number), "Approve".into(), primary)
                .when(!primary, |button| {
                    button.border_1().border_color(rgb(t.muted))
                })
                .on_click(cx.listener(move |shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.pull_click(&format!("Approve #{}", pull.number));
                    let event = if target.is_some() {
                        Event::Matched
                    } else {
                        Event::Unmatched
                    };
                    shell.approve(&root, &pull, target.clone(), event, cx);
                })),
        )
    }
    fn choose_ticket(
        repo: &Repository,
        p: &Pull,
        candidates: &Candidates<'_>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let prompt = if !candidates.open.is_empty() {
            "Choose a ticket to record your approval:".into()
        } else if !candidates.no_parent.is_empty() {
            "Create a ticket to record your approval?".into()
        } else if let Some(ticket) = candidates.closed {
            format!(
                "{} is closed. Create a ticket to record your approval?",
                ticket.id
            )
        } else {
            "No matching ticket. Create a ticket to record your approval?".into()
        };
        let mut choices = div().flex().flex_col().gap_2().text_sm().child(prompt);
        for candidate in &candidates.open {
            let root = repo.root.clone();
            let pull = p.clone();
            let id = candidate.ticket.id.clone();
            choices = choices.child(
                t.button(
                    gpui::SharedString::from(format!("ticket-{}", candidate.id)),
                    format!(
                        "Approve #{} on {}   {}",
                        p.number,
                        candidate.label(),
                        candidate.ticket.title
                    ),
                    false,
                )
                .bg(rgb(t.background))
                .text_color(rgb(t.accent))
                .truncate()
                .on_click(cx.listener(move |shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.pull_click(&format!("Approve #{} on {id}", pull.number));
                    shell.approve(
                        &root,
                        &pull,
                        Some(Target::Ticket(id.clone())),
                        Event::Pick,
                        cx,
                    );
                })),
            );
        }
        for id in &candidates.no_parent {
            choices = choices.child(format!(
                "{id} is new in this pull request and has no parent here yet."
            ));
        }
        if candidates.open.is_empty() || !candidates.no_parent.is_empty() {
            let root = repo.root.clone();
            let pull = p.clone();
            choices = choices.child(
                t.button(
                    "new-pull-ticket",
                    "New ticket for this pull request".into(),
                    true,
                )
                .on_click(cx.listener(move |shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.pull_click(&format!("New ticket for #{}", pull.number));
                    shell.approve(&root, &pull, Some(Target::New), Event::Pick, cx);
                })),
            );
        }
        choices.child(
            t.button("cancel-ticket", "Cancel".into(), false)
                .bg(rgb(t.background))
                .on_click(cx.listener(|shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.pull_click("Cancel");
                    shell.pulls.cancel();
                    cx.notify();
                })),
        )
    }
}
