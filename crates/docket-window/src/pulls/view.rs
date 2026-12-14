use super::{Pull, Receipt, Shell, forge};
use crate::model::Checkout;
use crate::theme::Theme;
use gpui::{Div, div, prelude::*, rgb};

fn approval_receipt(t: Theme, receipt: Option<&Receipt>) -> Div {
    let message = match receipt {
        Some(Receipt::Telling(target)) => format!("Approved ✓ · telling {target}…"),
        Some(Receipt::Sent(target)) => format!("Approved ✓ · sent to {target}"),
        Some(Receipt::Failed(target)) => format!("Approved ✓ · notice not delivered to {target}"),
        Some(Receipt::Local) => "Approved ✓ · no coordinator to tell".into(),
        Some(Receipt::Unsaved(_) | Receipt::Saving) | None => "Approved ✓".into(),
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
    pub(crate) fn outage_heading(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if !self.desk.decision.pulls() {
            return None;
        }
        let model = self.model.as_ref()?;
        let remote = model.remotes.get(&model.repos.get(self.repo)?.root)?;
        remote.repo()?;
        Some(Self::pull_heading(Some(forge::heading(remote)), t, cx))
    }

    fn pull_heading(
        heading: Option<(String, Option<String>)>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let mut header = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_wrap()
            .child(div().text_lg().child("Pull requests"));
        if let Some((label, url)) = heading {
            let link = div().text_sm().min_w_0().truncate().child(label);
            if let Some(url) = url {
                header = header.child(
                    link.id("host-pulls")
                        .map(crate::hit!("host pulls"))
                        .text_color(rgb(t.accent))
                        .cursor_pointer()
                        .hover(Styled::underline)
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.pull_click("Open pull requests");
                            shell.evidence.external(url.clone().into());
                            shell.evidence.launch(cx);
                        })),
                );
            } else {
                header = header.child(link.text_color(rgb(t.muted)));
            }
        }
        header
    }

    pub(crate) fn pull_cards(&self, repo: &Checkout, t: Theme, cx: &Context<Self>) -> Div {
        let cache = self.pulls.listings.get(&repo.root);
        let busy = cache.is_some_and(super::Cache::busy);
        // Keep the first row under the pointer when a refresh fails or recovers.
        let mut header = div().flex().items_center().min_h(gpui::px(30.)).gap_2();
        if let Some(reason) = cache.and_then(|c| c.error) {
            header = header.child(
                div()
                    .text_sm()
                    .min_w_0()
                    .text_color(rgb(t.colors[0]))
                    .child(format!("Stale · {reason}")),
            );
        } else if let Some(count) = self.pull_count(self.repo) {
            header = header.child(
                div()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child(format!("{count} waiting")),
            );
            if let Some(age) = cache.and_then(|c| c.age(cx.background_executor().now())) {
                header = header.child(div().text_sm().text_color(rgb(t.muted)).child(age));
            }
        }
        header = header.child(div().flex_1());
        header = if cache.is_some_and(|c| c.remote.repo().is_none()) {
            header
        } else if busy {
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
            .p_3()
            .when(repo.watched(), |list| {
                list.child(div().text_color(rgb(t.muted)).child(
                    crate::selection::Pane::Pulls.plain(cx, "Watched for pull requests only."),
                ))
            })
            .child(Self::pull_heading(cache.map(super::Cache::heading), t, cx))
            .child(header);
        match cache.and_then(|c| c.rows.as_ref()) {
            None => list,
            Some(rows) if rows.is_empty() => list.child("No open pull requests."),
            Some(rows) => {
                if rows.len() == forge::MAX_ROWS {
                    list = list.child("Showing the newest 1,000 pull requests only. Counts exclude older requests.");
                }
                for p in rows {
                    let url = p.url.clone();
                    list = list.child(
                        self.pull_row(repo, p, t, cx, false)
                            .id(("pull", p.number))
                            .map(crate::hit!("pull row"))
                            .cursor_pointer()
                            .hover(|d| d.border_color(rgb(t.accent)))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.pull_click(&url);
                                if s.decision_transition(crate::Event::Pick, Some(url.clone()))
                                    .is_ok()
                                {
                                    cx.notify();
                                }
                            })),
                    );
                }
                list.child(div().text_sm().text_color(rgb(t.muted)).child(
                    "Approve records your assent in docket. It does not merge or submit a review.",
                ))
            }
        }
    }
    pub(crate) fn pull_link(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some(url) = self.desk.pull.clone() else {
            return div();
        };
        div().child(
            t.button("host-pull", format!("Open on {} ↗", forge::HOST), false)
                .text_color(rgb(t.accent))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.pull_click("Open pull request");
                    shell.evidence.external(url.clone().into());
                    shell.evidence.launch(cx);
                })),
        )
    }
    pub(crate) fn pull_description(&self, repo: &Checkout, t: Theme, cx: &Context<Self>) -> Div {
        let Some(p) = self.desk.pull.as_deref().and_then(|url| self.pull(url)) else {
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
        cx: &Context<Self>,
        pane: crate::selection::Pane,
        p: &Pull,
        color: u32,
        (status, reason): (&'static str, Option<&'static str>),
        t: Theme,
        expanded: bool,
    ) -> Div {
        let title = div()
            .when(!expanded, Styled::truncate)
            .text_color(rgb(t.accent))
            .child(pane.plain(cx, format!("#{}   {}", p.number, p.title)));
        let meta = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_sm()
            .text_color(rgb(t.muted))
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(color))
                    .child(pane.plain(cx, status)),
            )
            .when_some(reason, |meta, text| {
                meta.child(div().child(pane.plain(cx, text)))
            })
            .when(status != "Draft", |meta| {
                meta.child(pane.plain(cx, if p.is_draft { "Draft" } else { "Open" }))
            })
            .child(
                div()
                    .flex_none()
                    .child(pane.plain(cx, format!("{}d", p.age().unwrap_or_default()))),
            )
            .child(
                div()
                    .when(!expanded, Styled::truncate)
                    .child(pane.plain(cx, p.head_ref_name.clone())),
            );
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(title)
            .child(meta)
    }
    fn pull_row(
        &self,
        repo: &Checkout,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
        expanded: bool,
    ) -> Div {
        let [gold, green, red] = t.colors;
        let pane = if expanded {
            crate::selection::Pane::PullCard
        } else {
            crate::selection::Pane::Pulls
        };
        let status = p.status();
        let color = match status.0 {
            "Mergeable" => green,
            "Pending" | "Draft" => gold,
            _ => red,
        };
        let mut row = div()
            .flex()
            .items_center()
            .justify_end()
            .flex_wrap()
            .gap_2();
        let questions = self.repo_questions(self.repo);
        let receipt = self.pulls.receipts.get(&p.url);
        let approved = self
            .pulls
            .listings
            .get(&repo.root)
            .is_some_and(|cache| cache.approved(&p.url, questions));
        let card = questions.iter().find(|q| q.open_confirmation(&p.url));
        let mut block = div()
            .flex()
            .flex_col()
            .gap_2()
            .rounded_md()
            .bg(rgb(t.surface))
            .border_l_4()
            .border_color(rgb(color))
            .p_3()
            .child(Self::pull_content(cx, pane, p, color, status, t, expanded));
        if let Some(id) = repo.readable().and_then(|r| p.ticket_hint(r)) {
            row = row
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(t.muted))
                        .child(pane.plain(cx, format!("→ {id}"))),
                )
                .child(div().flex_1());
        }
        if approved {
            row = row.child(approval_receipt(t, receipt));
        } else if matches!(receipt, Some(Receipt::Saving)) {
            row = row.child(t.recorded("Saving approval…".into(), true));
        } else if let Some(q) = card
            && !q.can_accept_pull(&p.url)
        {
            let label = "Review in Questions";
            let id = q.header.id.clone();
            row = row.child(
                t.button(("review", p.number), label.into(), false)
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.activate(crate::Event::ShowQuestions, Some(id.clone()), cx);
                    })),
            );
        } else {
            let root = repo.root.clone();
            let watched = repo.watched();
            let pull = p.clone();
            let card = card.cloned();
            let primary = status.1.is_none();
            row = row.child(
                t.button(("approve", p.number), "Approve".into(), primary)
                    .when(!primary, |button| {
                        button.border_1().border_color(rgb(t.muted))
                    })
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.pull_click(&format!("Approve #{}", pull.number));
                        if watched == shell.watched() {
                            shell.approve(&root, &pull, card.clone(), cx);
                        }
                    })),
            );
        }
        block = block.child(row);
        if !approved && let Some(message) = self.pulls.failure(&p.url) {
            block = block.child(div().text_color(rgb(red)).child(message));
        }
        block
    }
}
