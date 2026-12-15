use super::{
    Pull, Receipt, Shell,
    decision::{self, Event, State},
    forge,
};
use crate::model::Checkout;
use crate::theme::Theme;
use docket_core::pull::sent_back::Delivery;
use gpui::{Div, div, prelude::*, rgb};

fn pull_block(t: Theme, color: u32, source: String, screenshots: Option<Div>) -> Div {
    let label = div().map(crate::hit!(source.clone())).child(source);
    let header = if let Some(button) = screenshots {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(label.flex_1().min_w_0().truncate())
            .child(button)
    } else {
        label
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .rounded_md()
        .bg(rgb(t.surface))
        .border_l_4()
        .border_color(rgb(color))
        .p_3()
        .child(header)
}
fn pull_title_line(t: Theme, expanded: bool, title: impl IntoElement) -> Div {
    div()
        .when(!expanded, Styled::truncate)
        .text_color(rgb(t.foreground))
        .flex()
        .gap_1()
        .child("GitHub ·")
        .child(title)
}
fn pull_metadata(t: Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .text_sm()
        .text_color(rgb(t.muted))
}
fn pull_summary(title: Div, meta: Div) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .child(title)
        .child(meta)
}
fn earlier_receipt(t: Theme, label: String) -> Div {
    div()
        .text_sm()
        .text_color(rgb(t.accent))
        .map(crate::hit!(label.clone()))
        .child(label)
}

fn approval_receipt(t: Theme, receipt: Option<&Receipt>, parked: bool) -> Div {
    let message = match receipt {
        Some(Receipt::Telling(target)) => format!("Approved ✓ · telling {target}…"),
        Some(Receipt::Sent(target)) => format!("Approved ✓ · sent to {target}"),
        Some(Receipt::Failed(target)) => format!("Approved ✓ · notice not delivered to {target}"),
        Some(Receipt::Local) if parked => "Approved ✓ · project parked".into(),
        Some(Receipt::Local) => "Approved ✓ · no coordinator to tell".into(),
        Some(Receipt::Unsaved(_) | Receipt::Saving) | None => "Approved ✓".into(),
    };
    t.recorded(
        message.replacen("Approved", "Approved on Local", 1),
        matches!(receipt, Some(Receipt::Failed(_))),
    )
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

    pub(crate) fn combined_pulls(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut items = Vec::new();
        let mut list = div().flex().flex_col().gap_2().p_3();
        for repo in self
            .model
            .iter()
            .flat_map(|m| &m.repos)
            .filter(|r| r.lists_pulls())
        {
            let Some(cache) = self.pulls.listings.get(&repo.root) else {
                continue;
            };
            if let Some(reason) = cache.error {
                list = list.child(div().text_color(rgb(t.foreground)).child(format!(
                    "{} · Stale · {reason}",
                    crate::model::name(&repo.root)
                )));
            }
            for p in cache.rows.iter().flatten() {
                items.push((repo, p, cache));
            }
        }
        items.sort_by_key(|(repo, p, _)| (&p.created_at, &repo.root, p.number));
        list = list.child(format!("{} waiting · Oldest first", self.queue_count(true)));
        for (i, (repo, p, cache)) in items.into_iter().enumerate() {
            let root = repo.root.clone();
            let name = crate::model::name(&root);
            let url = p.url.clone();
            let questions = self.checkout_questions(&root);
            let status = match p.decision(cache.approved(p, questions)) {
                State::Approved => "Approved",
                State::Mergeable => "Ready",
                State::Draft => "Draft",
                State::Failing => "Checks failed",
                State::Conflicts => "Conflicts",
                State::Pending => "Pending",
                State::SentBack => "Sent back",
            };
            list = list.child(
                div()
                    .id(("combined-pull", i))
                    .p_3()
                    .rounded_md()
                    .bg(rgb(t.surface))
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(t.border)))
                    .map(crate::hit!(format!("Pull {name} #{}", p.number)))
                    .child(div().text_color(rgb(t.muted)).child(format!(
                        "Local · {name} · GitHub · #{} · {status}",
                        p.number
                    )))
                    .child(p.title.clone())
                    .when_some(cache.stale(p, questions), |row, earlier| {
                        row.child(self.pulls.earlier_label(&earlier))
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.all_projects() && s.desk.decision == crate::State::Pulls {
                            s.set_row(crate::scope::Row::Pull(root.clone(), url.clone()));
                            if !s.selectable_pull(&url)
                                || s.decision_transition(crate::Event::Pick, Some(url.clone()))
                                    .is_err()
                            {
                                s.set_row(crate::scope::Row::List);
                            }
                            cx.notify();
                        }
                    })),
            );
        }
        list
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
                    .text_color(rgb(t.foreground))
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
                            .child(crate::menu::mark(
                                cx,
                                crate::menu::Subject::Pull(
                                    repo.root.clone(),
                                    url.clone(),
                                    p.head_ref_oid.clone(),
                                ),
                            ))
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
                let help = if rows
                    .iter()
                    .any(|p| matches!(p.status().0, State::Failing | State::Conflicts))
                {
                    "Send back asks the coordinator for a fix. It doesn’t change the pull request or revoke approval."
                } else {
                    "Approve records your assent in docket. It does not merge or submit a review."
                };
                list.child(div().text_sm().text_color(rgb(t.muted)).child(help))
            }
        }
    }
    pub(crate) fn pull_menu_target(
        &self,
        root: &std::path::Path,
        url: &str,
        head: &str,
    ) -> Option<crate::menu::Target> {
        if !self.pull_target(root, url)
            || self.desk.decision != crate::State::Pulls
            || !self.decisions_visible()
            || self.all_projects()
        {
            return None;
        }
        let pull = self.pull(url).filter(|p| p.head_ref_oid == head)?;
        let cache = self.pulls.listings.get(root)?;
        let state = pull.decision(cache.approved(pull, self.checkout_questions(root)));
        let fix = if self.pulls.sending.contains_key(&pull.key()) {
            None
        } else {
            match decision::action(state, pull.sent_back.as_ref()) {
                Some(Event::SendBack) => Some(crate::menu::Fix::Request),
                Some(Event::Retry) => Some(crate::menu::Fix::Retry),
                Some(Event::Approve) | None => None,
            }
        };
        Some(crate::menu::Target::Pull {
            screenshots: pull.screenshots > 0 && !self.pulls.description.card_label(pull).2,
            fix,
        })
    }
    pub(crate) fn run_pull_menu(
        &mut self,
        root: &std::path::Path,
        url: String,
        action: crate::menu::Action,
        cx: &mut Context<Self>,
    ) {
        use crate::menu::Action;
        match action {
            Action::OpenPull => {
                self.pull_click(&url);
                drop(self.decision_transition(crate::Event::Pick, Some(url)));
            }
            Action::OpenGithub => self.launch_pull(url, cx),
            Action::ViewScreenshots => self.card_screenshots(&url, cx),
            Action::SendBack | Action::SendAgain => {
                if let Some(pull) = self.pull(&url).cloned() {
                    let event = if action == Action::SendAgain {
                        Event::Retry
                    } else {
                        Event::SendBack
                    };
                    self.send_back(root, &pull, event, cx);
                }
            }
            Action::OpenTicket
            | Action::OpenQuestion
            | Action::Inspect(_)
            | Action::CopyCommand
            | Action::PreviewTicket
            | Action::SelectTab
            | Action::SelectProject
            | Action::Pin
            | Action::Unpin
            | Action::CopySelection => {}
        }
    }
    fn launch_pull(&mut self, url: String, cx: &mut Context<Self>) {
        self.pull_click("Open pull request");
        self.evidence.external(url.into());
        self.evidence.launch(cx);
    }
    pub(crate) fn pull_link(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some(url) = self.desk.pull.clone() else {
            return div();
        };
        div().child(
            t.button("host-pull", format!("Open on {} ↗", forge::HOST), false)
                .text_color(rgb(t.accent))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.launch_pull(url.clone(), cx);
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
            .when(self.all_projects(), |d| {
                d.child(
                    div()
                        .text_color(rgb(t.foreground))
                        .child(crate::model::name(&repo.root)),
                )
            })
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
    pub(crate) fn read_only_pull(
        t: Theme,
        source: &str,
        name: &str,
        p: &docket_core::remote::Pull,
    ) -> Div {
        let (status, color) = match p.approved {
            Some(true) => ("Approved", t.muted),
            Some(false) => ("Not approved", t.foreground),
            None => ("Approval unknown", t.foreground),
        };
        let title = format!("#{}   {}", p.number, p.title);
        let title = pull_title_line(t, true, div().map(crate::hit!(title.clone())).child(title));
        let meta = pull_metadata(t)
            .child(
                div()
                    .text_color(rgb(color))
                    .child(format!("{status} on {name}")),
            )
            .child(if p.draft { "Draft" } else { "Open" })
            .child(format!("{} → {}", p.head, p.base));
        pull_block(t, color, source.to_owned(), None)
            .flex_none()
            .child(pull_summary(title, meta))
            .child(p.url.clone())
            .when(!p.body.is_empty(), |d| d.child(p.body.clone()))
            .child(t.read_only_note())
    }
    fn pull_content(
        cx: &Context<Self>,
        pane: crate::selection::Pane,
        p: &Pull,
        color: u32,
        (status, reason): (State, Option<&'static str>),
        t: Theme,
        expanded: bool,
    ) -> Div {
        let title = pull_title_line(
            t,
            expanded,
            pane.plain(cx, format!("#{}   {}", p.number, p.title)),
        );
        let meta = pull_metadata(t)
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(color))
                    .child(pane.plain(cx, format!("{status:?}"))),
            )
            .when_some(reason, |meta, text| {
                meta.child(div().child(pane.plain(cx, text)))
            })
            .when(status != State::Draft, |meta| {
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
        pull_summary(title, meta)
    }
    fn fix_controls(
        &self,
        repo: &Checkout,
        p: &Pull,
        state: State,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let key = p.key();
        let mut controls = div().min_w_0().flex().flex_col().items_end().gap_2();
        if let Some(active) = self.pulls.sending.get(&key) {
            let text = if let Receipt::Telling(target) = active {
                format!("Sent back · telling {target}…")
            } else {
                "Saving request…".into()
            };
            return controls.child(t.recorded(text, true));
        }
        if let Some(record) = &p.sent_back {
            let when = record.at.parse::<jiff::Timestamp>().map_or_else(
                |_| record.at.clone(),
                |at| {
                    at.to_zoned(jiff::tz::TimeZone::system())
                        .strftime("%b %d, %H:%M")
                        .to_string()
                },
            );
            let suffix = match &record.delivery {
                Delivery::Local if self.parked(&repo.root) => "project parked".into(),
                Delivery::Local => "no coordinator to tell".into(),
                Delivery::Failed(target) => format!("notice not delivered to {target}"),
                Delivery::Sent(target) => format!("sent to {target}"),
                Delivery::Unknown => "delivery unconfirmed".into(),
            };
            let warning = !matches!(record.delivery, Delivery::Sent(_));
            controls = controls.child(
                t.recorded(format!("Sent back · {when} · {suffix}"), warning)
                    .whitespace_normal(),
            );
        }
        if let Some(error) = self.pulls.fix_errors.get(&key) {
            controls = controls.child(div().text_color(rgb(t.foreground)).child(error.clone()));
        }
        if let Some(event) = decision::action(state, p.sent_back.as_ref()) {
            let label = if event == Event::Retry {
                "Send again"
            } else {
                "Send back for a fix"
            };
            let root = repo.root.clone();
            let pull = p.clone();
            controls = controls.child(
                t.button(("send-back", p.number), label.into(), true)
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.pull_click(&format!("{label} #{}", pull.number));
                        shell.send_back(&root, &pull, event, cx);
                    })),
            );
        }
        controls
    }

    fn review_question(&mut self, root: &std::path::Path, id: &str, cx: &mut Context<Self>) {
        if self.decision_root() != Some(root) {
            return;
        }
        if self.all_projects() {
            self.navigate(crate::Event::ShowQuestions, cx);
            self.set_row(crate::scope::Row::Question(root.to_owned(), id.to_owned()));
        } else {
            self.activate(crate::Event::ShowQuestions, Some(id.to_owned()), cx);
        }
    }
    fn screenshot_button(&self, p: &Pull, t: Theme, cx: &Context<Self>) -> Div {
        let (label, failed, loading) = self.pulls.description.card_label(p);
        let url = p.url.clone();
        let button = div()
            .id(("screenshots", p.number))
            .map(crate::hit!(label.clone()))
            .flex()
            .items_center()
            .rounded_md()
            .px_2()
            .h(gpui::px(32.))
            .when(!loading, |d| {
                d.bg(rgb(t.background))
                    .text_color(rgb(t.foreground))
                    .cursor_pointer()
                    .hover(|h| h.bg(rgb(t.border)))
            })
            .child(label)
            .on_click(cx.listener(move |shell, _, _, cx| {
                cx.stop_propagation();
                shell.card_screenshots(&url, cx);
            }));
        // Borrow space from the card padding and gap without moving the title.
        div()
            .flex()
            .items_center()
            .gap_2()
            .my(gpui::px(-6.))
            .text_sm()
            .text_color(rgb(t.muted))
            .child(button)
            .when(failed > 0, |d| {
                d.child(div().truncate().child(format!("{failed} unavailable")))
            })
    }

    fn pull_row(
        &self,
        repo: &Checkout,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
        expanded: bool,
    ) -> Div {
        let pane = if expanded {
            crate::selection::Pane::PullCard
        } else {
            crate::selection::Pane::Pulls
        };
        let status = p.status();
        let color = match status.0 {
            State::Approved | State::Pending | State::Draft => t.muted,
            State::Mergeable | State::Failing | State::Conflicts | State::SentBack => t.foreground,
        };
        let mut row = div()
            .flex()
            .items_center()
            .justify_end()
            .flex_wrap()
            .gap_2();
        let questions = self.checkout_questions(&repo.root);
        let receipt = self.pulls.receipts.get(&p.url);
        let cache = self.pulls.listings.get(&repo.root);
        let approved = cache.is_some_and(|c| c.approved(p, questions));
        let card = questions.iter().find(|q| q.open_confirmation(&p.url));
        let mut block = pull_block(
            t,
            color,
            format!("Local · {}", crate::model::name(&repo.root)),
            (!expanded && p.screenshots > 0).then(|| self.screenshot_button(p, t, cx)),
        )
        .child(Self::pull_content(cx, pane, p, color, status, t, expanded));
        if let Some(earlier) = cache.and_then(|c| c.stale(p, questions)) {
            block = block.child(earlier_receipt(t, self.pulls.earlier_label(&earlier)));
        }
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
        let state = p.decision(approved);
        let blocked = matches!(state, State::Failing | State::Conflicts | State::SentBack);
        if blocked {
            row = row.child(self.fix_controls(repo, p, state, t, cx));
        } else if state == State::Approved {
            row = row.child(approval_receipt(t, receipt, self.parked(&repo.root)));
        } else if matches!(receipt, Some(Receipt::Saving)) {
            row = row.child(t.recorded("Saving approval…".into(), true));
        } else if let Some(q) = card
            && !q.can_accept_pull(&p.url)
        {
            let label = "Review in Questions";
            let id = q.header.id.clone();
            let root = repo.root.clone();
            row = row.child(
                t.button(("review", p.number), label.into(), false)
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.review_question(&root, &id, cx);
                    })),
            );
        } else {
            let root = repo.root.clone();
            let watched = repo.watched();
            let pull = p.clone();
            let card = card.cloned();
            let primary = status.1.is_none();
            row = row.child(
                t.button(("approve", p.number), "Approve on Local".into(), primary)
                    .map(crate::hit!("Approve"))
                    .when(!primary, |button| {
                        button.border_1().border_color(rgb(t.muted))
                    })
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.pull_click(&format!("Approve #{}", pull.number));
                        if shell
                            .decision_checkout()
                            .is_some_and(|r| watched == r.watched())
                        {
                            shell.approve(&root, &pull, card.clone(), cx);
                        }
                    })),
            );
        }
        block = block.child(row);
        if !blocked
            && !approved
            && let Some(message) = self.pulls.failure(&p.url)
        {
            block = block.child(div().text_color(rgb(t.foreground)).child(message));
        }
        block
    }
}
