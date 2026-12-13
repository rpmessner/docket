use super::{Pull, Receipt, Repository, Shell};
use crate::theme::Theme;
use docket_core::Status;
use gpui::{Div, div, prelude::*, rgb};

fn approval_receipt(t: Theme, receipt: Option<&Receipt>) -> Div {
    let message = match receipt {
        Some(Receipt::Telling(target)) => format!("Approved ✓ · telling {target}…"),
        Some(Receipt::Sent(target)) => format!("Approved ✓ · sent to {target}"),
        Some(Receipt::Failed(target)) => format!("Approved ✓ · notice not delivered to {target}"),
        Some(Receipt::Local) => "Approved ✓ · no coordinator to tell".into(),
        Some(Receipt::Unsaved | Receipt::Saving) | None => "Approved ✓".into(),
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
                    list = list.child(self.pull_row(repo, p, t, cx));
                }
                list.child(div().text_sm().text_color(rgb(t.muted)).child(
                    "Approve records your assent in docket. It does not merge or submit a GitHub review.",
                ))
            }
        }
    }
    fn pull_row(&self, repo: &Repository, p: &Pull, t: Theme, cx: &Context<Self>) -> Div {
        let [gold, green, red] = t.colors;
        let (status, reason) = p.status();
        let color = match status {
            "Mergeable" => green,
            "Pending" | "Draft" => gold,
            _ => red,
        };
        let url = p.url.clone();
        let title = div()
            .id(("pull", p.number))
            .truncate()
            .cursor_pointer()
            .text_color(rgb(t.accent))
            .hover(Styled::underline)
            .child(format!("#{}   {}", p.number, p.title))
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.pull_click("Open pull request");
                shell.evidence.external(url.clone().into());
                shell.evidence.launch(cx);
            }));
        let meta = div()
            .flex()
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
            .child(div().truncate().child(p.head_ref_name.clone()));
        let content = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(title)
            .child(meta);
        let mut row = div().flex().items_center().gap_2().child(content);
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
        let choosing = !approved && self.pulls.choosing.as_ref() == Some(&p.url);
        if approved {
            row = row.child(approval_receipt(t, receipt));
        } else if matches!(receipt, Some(Receipt::Saving)) {
            row = row.child(t.recorded("Saving approval…".into(), true));
        } else if choosing {
            row = row.child(t.recorded("Choose an epic below ↓".into(), true));
        } else if card.is_some_and(|q| {
            q.evidence
                .iter()
                .any(|item| item != &p.url && item.contains("/pull/"))
        }) {
            row = row.child("Review in Questions");
        } else {
            let root = repo.root.clone();
            let pull = p.clone();
            let card = card.cloned();
            row = row.child(
                t.button(("approve", p.number), "Approve".into(), reason.is_none())
                    .when(reason.is_some(), |button| {
                        button.border_1().border_color(rgb(t.muted))
                    })
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.pull_click(&format!("Approve #{}", pull.number));
                        shell.approve(&root, &pull, card.as_ref(), None, cx);
                    })),
            );
        }
        block = block.child(row);
        if !approved && matches!(receipt, Some(Receipt::Unsaved)) {
            block = block.child(
                div()
                    .text_color(rgb(red))
                    .child("Not saved. Check the question and ticket, then refresh."),
            );
        }
        if choosing {
            block = block.child(Self::choose_epic(repo, p, t, cx));
        }
        block
    }
    fn choose_epic(repo: &Repository, p: &Pull, t: Theme, cx: &Context<Self>) -> Div {
        let mut choices = div()
            .flex()
            .flex_col()
            .gap_2()
            .text_sm()
            .child("No matching ticket. Choose an epic to record your approval:");
        let mut empty = true;
        for ticket in repo
            .list(None, Some("epic"))
            .into_iter()
            .filter(|e| matches!(e.status, Status::Open | Status::InProgress))
        {
            empty = false;
            let root = repo.root.clone();
            let pull = p.clone();
            let id = ticket.id.clone();
            choices = choices.child(
                t.button(
                    gpui::SharedString::from(format!("epic-{id}")),
                    format!("Approve #{} on {id}   {}", p.number, ticket.title),
                    false,
                )
                .bg(rgb(t.background))
                .text_color(rgb(t.accent))
                .truncate()
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.pull_click(&format!("Approve #{} on {id}", pull.number));
                    shell.approve(&root, &pull, None, Some(&id), cx);
                })),
            );
        }
        if empty {
            choices =
                choices.child("No open epics. Ask for a merge confirmation on a ticket instead.");
        }
        choices.child(
            t.button("cancel-epic", "Cancel".into(), false)
                .bg(rgb(t.background))
                .on_click(cx.listener(|shell, _, _, cx| {
                    shell.pull_click("Cancel");
                    shell.pulls.cancel();
                    cx.notify();
                })),
        )
    }
}
