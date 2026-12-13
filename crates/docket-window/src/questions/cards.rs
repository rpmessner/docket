use super::{Action, Command, Kind, Question, Response, Shell, Status, Theme, waiting};
use gpui::{Div, FontWeight, MouseButton, SharedString, div, prelude::*, px, rgb};

fn stack() -> Div {
    div().flex().flex_col().gap_2().min_w_0()
}
fn row() -> Div {
    div().flex().flex_wrap().items_center().gap_2()
}
fn label(text: &'static str, t: Theme) -> Div {
    div().text_xs().text_color(rgb(t.muted)).child(text)
}
fn answer(a: &Action) -> String {
    match a {
        Action::Accept => "Accepted".into(),
        Action::Write(s) => s.clone(),
        Action::Pick(items) | Action::AddEvidence(items) => items.join(", "),
        Action::SetAside => "Not now".into(),
        Action::RequestEvidence => "Asked for more evidence".into(),
        Action::Reopen => "Reopened".into(),
        Action::Withdraw => "Withdrawn".into(),
    }
}
impl Shell {
    pub(crate) fn badge(
        &self,
        ticket: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        let id = self.waiting_question(ticket)?.header.id.clone();
        Some(
            div()
                .id(SharedString::from(format!("badge-{ticket}")))
                .rounded_md()
                .px_1()
                .bg(rgb(t.accent))
                .text_color(rgb(t.background))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::BOLD)
                .cursor_pointer()
                .child("?")
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    s.click_question(&id, Command::Focus, cx);
                })),
        )
    }
    pub(crate) fn evidence_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some((_, name, text)) = &self.inbox.preview else {
            return div().child("Evidence no longer available. Go back to the question.");
        };
        let prose = crate::prose::Prose::new(t, self, cx);
        let mut view = stack().child(div().text_size(px(16.)).child(name.clone()));
        if name.starts_with("http://") || name.starts_with("https://") {
            let url = name.clone();
            view = view.child(
                t.button("open-link", "Open in browser".into(), true)
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            );
        } else {
            view = view.children(
                crate::markdown::parse(text)
                    .iter()
                    .enumerate()
                    .map(|(i, b)| prose.block(i, b)),
            );
        }
        view
    }
    pub(crate) fn question_cards(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut list = stack().p_4().gap_3();
        if let Some(error) = &self.inbox.error {
            list = list.child(div().text_color(rgb(t.colors[2])).child(error.clone()));
        }
        let mut open: Vec<_> = self.questions().iter().filter(|q| waiting(q)).collect();
        open.sort_by_key(|q| {
            (
                self.selected.as_ref() != Some(&q.header.id),
                q.header.status == Status::SetAside,
            )
        });
        if open.is_empty() {
            list = list.child("Nothing is waiting on you. Answered questions are kept below.");
        } else {
            list = list.child(
                div()
                    .text_size(px(18.))
                    .child(format!("Waiting on you · {}", open.len())),
            );
        }
        for q in open {
            list = list.child(self.question_card(q, t, cx));
        }
        for (status, title) in [
            (Status::NeedsEvidence, "Waiting for evidence"),
            (Status::Answered, "Answered"),
            (Status::Withdrawn, "Withdrawn"),
        ] {
            let mut items = self
                .questions()
                .iter()
                .rev()
                .filter(|q| q.header.status == status)
                .peekable();
            if items.peek().is_some() {
                list = list.child(div().pt_3().text_size(px(16.)).child(title));
            }
            for q in items {
                list = list.child(self.question_card(q, t, cx));
            }
        }
        list
    }
    fn question_card(
        &self,
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let h = &q.header;
        let id = &h.id;
        let mut card = stack()
            .id(SharedString::from(id.clone()))
            .p_4()
            .rounded_md()
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(if self.selected.as_ref() == Some(id) {
                t.accent
            } else {
                t.border
            }));
        let asker = h
            .asked_by
            .as_ref()
            .map_or("No terminal", |a| a.name.as_deref().unwrap_or(&a.address));
        card = card
            .child(div().text_xs().text_color(rgb(t.muted)).child(format!(
                "{} · {asker} · {} · {id}",
                h.ticket,
                h.status.as_str()
            )))
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .child(h.title.clone()),
            )
            .child(q.ask.clone());
        if let Some(rec) = &h.recommendation {
            card = card.child(
                div()
                    .text_color(rgb(t.colors[1]))
                    .child(format!("Recommendation: {rec}")),
            );
        }
        if !q.evidence.is_empty() {
            let mut evidence = stack().gap_1().child(label("Evidence", t));
            for (n, name) in q.evidence.iter().enumerate() {
                let key = id.clone();
                evidence = evidence.child(
                    div()
                        .id(("evidence", n))
                        .cursor_pointer()
                        .text_color(rgb(t.accent))
                        .hover(Styled::underline)
                        .child(format!("{}. {name}", n.saturating_add(1)))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.click_question(&key, Command::Inspect(n), cx);
                        })),
                );
            }
            card = card.child(evidence);
        }
        if let Some(a) = &h.answer {
            card = card.child(label("Your answer", t)).child(answer(a));
        }
        if let Some(notice) = self
            .inbox
            .notices
            .get(id)
            .filter(|n| n.revision == q.history.len())
        {
            let verb = match h.status {
                Status::Answered => "Answered",
                Status::NeedsEvidence => "Evidence requested",
                Status::Open => "Reopened",
                Status::SetAside | Status::Withdrawn | Status::Absent => "Saved",
            };
            let target = notice
                .asker
                .name
                .as_deref()
                .unwrap_or(&notice.asker.address);
            let message = match &notice.result {
                Some(Ok(())) => format!("{verb} · sent to {target}"),
                None => format!("{verb} · sending to {target}…"),
                Some(Err(reason)) => format!(
                    "{verb} · notice not delivered to {target}: {reason}. Saved on disk. Choose Resend to try again."
                ),
            };
            card = card.child(
                div()
                    .text_color(rgb(if matches!(notice.result, Some(Err(_))) {
                        t.colors[0]
                    } else {
                        t.colors[1]
                    }))
                    .child(message),
            );
        }
        card.child(self.responses(q, t, cx))
    }
    fn responses(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Div {
        let h = &q.header;
        let id = &h.id;
        let button = |name: &'static str, text: &'static str, primary: bool, response: Response| {
            let key = id.clone();
            t.button(name, text.into(), primary)
                .when(!primary, |b| b.bg(rgb(t.background)))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.click_question(&key, Command::Reply(response.clone()), cx);
                }))
        };
        let mut body = stack();
        let mut actions = row();
        if waiting(q) {
            if h.kind == Kind::Confirm {
                body = body.child(row().child(button("accept", "Accept", true, Response::Accept)));
            }
            if matches!(h.kind, Kind::Choice | Kind::Multi) {
                body = body.child(self.options(q, t, cx));
            }
            if let Some(input) = self.inbox.editors.get(id) {
                let key = id.clone();
                let input = input.clone();
                body = body
                    .child(label(
                        if h.kind == Kind::Text {
                            "Write your answer"
                        } else {
                            "Or write an answer"
                        },
                        t,
                    ))
                    .child(input.clone());
                actions = actions.child(
                    t.button("write", "Send answer".into(), h.kind == Kind::Text)
                        .border_1()
                        .border_color(rgb(t.accent))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            let text = input.read(cx).text.clone();
                            s.click_question(&key, Command::Reply(Response::Write(text)), cx);
                        })),
                );
            }
            actions = actions.child(button(
                "ask",
                "Ask for more evidence",
                false,
                Response::RequestEvidence,
            ));
            if h.status == Status::Open {
                actions = actions.child(button("later", "Not now", false, Response::SetAside));
            }
        } else if h.status == Status::Answered {
            actions = actions.child(button("reopen", "Change answer", false, Response::Reopen));
        }
        if self
            .inbox
            .notices
            .get(id)
            .is_some_and(|n| n.revision == q.history.len() && matches!(n.result, Some(Err(_))))
        {
            actions = actions.child(button("retry", "Resend", false, Response::Resend));
        }
        body.child(actions)
    }
    fn options(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Div {
        let multi = q.header.kind == Kind::Multi;
        let id = &q.header.id;
        let mut options = stack().gap_1().child(label(
            if multi {
                "Choose one or more"
            } else {
                "Choose one to answer"
            },
            t,
        ));
        let mut selected = Vec::new();
        for (n, opt) in q.header.options.iter().enumerate() {
            let marked = self
                .inbox
                .marked
                .get(id)
                .is_some_and(|set| set.contains(&n));
            if marked {
                selected.push(opt.clone());
            }
            let key = id.clone();
            let response = if multi {
                Response::Mark(n)
            } else {
                Response::Pick(vec![opt.clone()])
            };
            let mark = if !multi {
                "→"
            } else if marked {
                "☑"
            } else {
                "☐"
            };
            options = options.child(
                div()
                    .id(("option", n))
                    .rounded_md()
                    .p_2()
                    .cursor_pointer()
                    .bg(rgb(t.background))
                    .text_color(rgb(if marked { t.colors[1] } else { t.accent }))
                    .hover(|d| d.bg(rgb(t.border)))
                    .child(format!("{mark}  {opt}"))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.click_question(&key, Command::Reply(response.clone()), cx);
                    })),
            );
        }
        if !selected.is_empty() {
            let key = id.clone();
            options = options.child(
                row().child(
                    t.button("submit-picks", "Send choices".into(), true)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.click_question(
                                &key,
                                Command::Reply(Response::Pick(selected.clone())),
                                cx,
                            );
                        })),
                ),
            );
        }
        options
    }
}
