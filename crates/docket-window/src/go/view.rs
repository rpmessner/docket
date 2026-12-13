use super::{Action, Preview};
use crate::{Event, Shell, theme::Theme};
use docket_core::{
    Repository, Ticket, TicketType, ages::days_ago, graph::stale_claim, status::today,
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::collections::BTreeSet;

fn why(body: &str) -> String {
    let mut lines = body
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .peekable();
    if lines.peek().is_some_and(|line| line.starts_with('#')) {
        lines.next();
    }
    let mut sentence = String::new();
    for word in lines
        .take_while(|line| !line.starts_with('#'))
        .flat_map(str::split_whitespace)
    {
        if !sentence.is_empty() {
            sentence.push(' ');
        }
        sentence.push_str(word);
        if word.ends_with(['.', '!', '?']) {
            break;
        }
    }
    sentence
}
fn epic<'a>(repo: &'a Repository, ticket: &'a Ticket) -> Option<&'a str> {
    let mut parent = ticket.parent.as_deref();
    while let Some(t) = parent.and_then(|id| repo.get(id)) {
        if t.ticket_type == TicketType::Epic {
            return Some(&t.title);
        }
        parent = t.parent.as_deref();
    }
    None
}
fn line() -> Div {
    div().flex().items_center().gap_1().flex_wrap()
}
fn column() -> Div {
    div().flex().flex_col().gap_1().min_w_0()
}

impl Shell {
    pub(crate) fn go_panel(&self, repo: &Repository, t: Theme, cx: &Context<Self>) -> Div {
        let mut rows = repo.waiting_go(self.live.as_ref(), true);
        let ids: BTreeSet<_> = rows
            .iter()
            .filter(|r| !repo.is_hidden(&r.id))
            .map(|r| r.id.clone())
            .collect();
        let hidden = rows.len().saturating_sub(ids.len());
        if !self.go.show_hidden {
            rows.retain(|r| !repo.is_hidden(&r.id));
        }
        if let Some((index, id)) = &self.go.inline
            && let Some(ticket) = repo.get(id)
            && ticket.go.is_some()
        {
            rows.insert((*index).min(rows.len()), ticket);
        }
        let mut panel = column()
            .flex_1()
            .min_h_0()
            .text_sm()
            .child(self.go_bar(t, ids, hidden, cx));
        if rows.is_empty() {
            let marked = repo
                .list(None, None)
                .iter()
                .filter(|r| r.go.is_some())
                .count();
            panel = panel.child(
                column()
                    .p_3()
                    .child("Nothing is waiting for your Go.")
                    .when(marked > 0, |c| {
                        c.child(
                            div()
                                .text_color(rgb(t.muted))
                                .child(format!("{marked} already marked")),
                        )
                    }),
            );
        }
        let date = today();
        panel.child(
            div()
                .id("waiting-go")
                .track_scroll(&self.go.scroll)
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(rows.into_iter().enumerate().map(|(index, ticket)| {
                    let age = match days_ago(&date, &ticket.created) {
                        Some(0) => "today".into(),
                        Some(days) => format!("{days}d"),
                        None => ticket.created.clone(),
                    };
                    self.go_row(repo, ticket, index, &age, t, cx)
                })),
        )
    }

    fn go_bar(&self, t: Theme, ids: BTreeSet<String>, hidden: usize, cx: &Context<Self>) -> Div {
        let mut actions = line();
        if let Preview::Confirm(preview) = &self.go.preview
            && preview == &ids
        {
            let all = Action::All(ids.clone());
            actions = actions
                .child(format!("Mark {} go?", ids.len()))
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
                t.button("all-go", "Mark all go".into(), false)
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
        if hidden > 0 {
            let label = if self.go.show_hidden {
                "Hide again".to_owned()
            } else {
                format!("Show hidden ({hidden})")
            };
            actions = actions.child(t.button("hidden", label, false).on_click(cx.listener(
                |s, _, _, cx| {
                    s.go.show_hidden = !s.go.show_hidden;
                    s.go.preview = Preview::Off;
                    cx.notify();
                },
            )));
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
        if let Some(receipt) = &self.go.receipt
            && self.go.inline.is_none()
        {
            let count = receipt.ids().len();
            let label = if count == 1 {
                receipt.ids().next().cloned().unwrap_or_default()
            } else {
                count.to_string()
            };
            bar = bar.child(
                line()
                    .child(format!("Marked {label} go"))
                    .child(Self::go_undo(t, cx)),
            );
        }
        bar.when_some(self.go.error.clone(), |bar, message| {
            bar.child(div().text_color(rgb(t.colors[2])).child(message))
        })
    }
    fn go_undo(t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        t.button("undo-waiting", "Undo".into(), false)
            .on_click(cx.listener(|s, _, _, cx| s.go_action(&Action::Undo, cx)))
    }
    fn go_row(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        index: usize,
        age: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = &ticket.id;
        let hidden = repo.is_hidden(id);
        let done = ticket.go.is_some();
        let mut actions = line().flex_none();
        if done {
            actions = actions.child("Marked go").child(Self::go_undo(t, cx));
        } else if hidden {
            let restore = Action::Restore(id.clone());
            actions = actions.child(
                t.button(
                    SharedString::from(format!("restore-{id}")),
                    "Bring back".into(),
                    false,
                )
                .on_click(cx.listener(move |s, _, _, cx| s.go_action(&restore, cx))),
            );
        } else {
            let mark = Action::Mark(index, id.clone());
            let hide = Action::Hide(id.clone());
            actions = actions
                .child(
                    t.button(
                        SharedString::from(format!("mark-{id}")),
                        "Mark go".into(),
                        true,
                    )
                    .map(crate::hit!(format!("mark go {id}")))
                    .on_click(cx.listener(move |s, _, _, cx| s.go_action(&mark, cx))),
                )
                .child(
                    t.button(
                        SharedString::from(format!("hide-{id}")),
                        "Not now".into(),
                        false,
                    )
                    .map(crate::hit!(format!("not now {id}")))
                    .on_click(cx.listener(move |s, _, _, cx| s.go_action(&hide, cx))),
                );
        }
        let target = id.clone();
        let title = div()
            .id(SharedString::from(format!("go-read-{id}")))
            .map(crate::hit!(format!("read go {id}")))
            .cursor_pointer()
            .text_color(rgb(t.accent))
            .hover(Styled::underline)
            .child(ticket.title.clone())
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.decision_transition(Event::Pick, Some(target.clone()))
                    .is_ok()
                {
                    cx.notify();
                }
            }));
        let meta = line()
            .text_xs()
            .text_color(rgb(t.muted))
            .child(format!("{id} · {age}"))
            .when(stale_claim(ticket, self.live.as_ref()), |m| {
                m.child(div().text_color(rgb(t.colors[0])).child("Stale claim"))
            });
        let detail = column()
            .flex_1()
            .child(meta)
            .child(title)
            .when_some(epic(repo, ticket), |c, parent| {
                c.child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .child(parent.to_owned()),
                )
            })
            .child(
                div()
                    .truncate()
                    .text_color(rgb(t.muted))
                    .child(why(&ticket.body)),
            );
        let width = u32::from(self.size.width);
        let narrow = self.desk.layout.split() && width.saturating_sub(self.ticket_width()) < 400;
        div()
            .flex()
            .gap_2()
            .p_3()
            .border_b_1()
            .border_color(rgb(t.border))
            .when(
                !hidden && !done && !matches!(self.go.preview, Preview::Off),
                |r| r.border_l_2().border_color(rgb(t.colors[1])),
            )
            .when(narrow, Styled::flex_col)
            .when(!narrow, Styled::items_center)
            .child(detail)
            .child(actions)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn why_stops_at_the_first_sentence_or_section() {
        assert_eq!(super::why("## Why\n\nFirst\nline. Second."), "First line.");
        assert_eq!(super::why("## Why\nOne\n## Acceptance\nNext"), "One");
    }
}
