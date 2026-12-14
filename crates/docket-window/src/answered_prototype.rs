//! Throwaway comparison on the Decisions pane: `DOCKET_ANSWERS=timeline` or `tab`.
use crate::{Shell, editor::Editor, theme::Theme};
use docket_core::question::{Action, Kind, Question, State, pull_identity};
use gpui::{Div, Entity, SharedString, div, prelude::*, px, rgb, uniform_list};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    Timeline,
    Tab,
}

#[derive(Clone, Default)]
pub(crate) struct History {
    variant: Option<Variant>,
    selected: bool,
    detail: Option<String>,
    filter: Option<&'static str>,
    query: String,
    editor: Option<Entity<Editor>>,
}

impl History {
    pub(crate) fn snapshot(&self) -> Self {
        Self {
            editor: None,
            ..self.clone()
        }
    }
    pub(crate) fn tab(&self) -> bool {
        self.variant == Some(Variant::Tab)
    }
    pub(crate) fn selected(&self) -> bool {
        self.tab() && self.selected
    }
    pub(crate) fn select(&mut self, selected: bool) {
        self.selected = selected;
        self.detail = None;
    }
    pub(crate) fn prepare(&mut self, t: Theme, cx: &mut Context<Shell>) {
        if self.variant.is_none() {
            self.variant = match std::env::var("DOCKET_ANSWERS").as_deref() {
                Ok("timeline") => Some(Variant::Timeline),
                Ok("tab") => Some(Variant::Tab),
                _ => return,
            };
            self.selected = self.tab();
        }
        if self.editor.is_none() {
            let editor = cx.new(|cx| Editor::search(t, self.query.clone(), cx));
            cx.observe(&editor, |s, e, cx| {
                if s.inbox.history.editor.as_ref() == Some(&e) {
                    s.inbox.history.query.clone_from(&e.read(cx).text);
                    cx.notify();
                }
            })
            .detach();
            self.editor = Some(editor);
        }
    }
}

fn line() -> Div {
    div().flex().items_center().gap_2().min_w_0()
}

fn kind(q: &Question) -> &'static str {
    if q.header.pull.as_ref().is_some_and(|url| q.approves(url)) {
        return "Merge";
    }
    match q.header.kind {
        Kind::Confirm => "Confirm",
        Kind::Text => "Text",
        Kind::Choice | Kind::Multi => "Choice",
    }
}

fn subject(q: &Question) -> String {
    q.header
        .ticket
        .clone()
        .or_else(|| {
            let (_, n) = pull_identity(q.header.pull.as_deref()?)?;
            Some(format!("PR #{n}"))
        })
        .unwrap_or_default()
}

fn summary(q: &Question) -> String {
    match &q.header.answer {
        Some(Action::Accept) => if kind(q) == "Merge" {
            "Approved"
        } else {
            "Yes"
        }
        .into(),
        Some(Action::Pick(items)) => items.join(", "),
        Some(Action::Write(text)) => text.split_whitespace().collect::<Vec<_>>().join(" "),
        _ => String::new(),
    }
}

fn stamp(q: &Question) -> &str {
    q.header.answered.as_deref().unwrap_or_default()
}

enum Item {
    Date(String),
    Answer(usize),
}

impl Shell {
    pub(crate) fn answered_count(&self) -> usize {
        self.questions()
            .iter()
            .filter(|q| q.header.status == State::Answered)
            .count()
    }

    pub(crate) fn history_prototype(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let h = &self.inbox.history;
        h.editor.as_ref()?;
        if h.tab() && !h.selected() {
            return None;
        }
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .p_3()
            .gap_2()
            .text_sm();
        if let Some(q) = self
            .questions()
            .iter()
            .find(|q| h.detail.as_ref() == Some(&q.header.id))
        {
            return Some(
                body.child(
                    line()
                        .child(
                            t.button("history-back", "Back to list".into(), false)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.inbox.history.detail = None;
                                    cx.notify();
                                })),
                        )
                        .when_some(stamp(q).get(..16), |d, at| {
                            d.child(format!("{} UTC", at.replace('T', " ")))
                        }),
                )
                .child(
                    div()
                        .id("full-question")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(self.question_card(q, t, cx)),
                ),
            );
        }
        self.history_list(body, t, cx)
    }

    fn history_list(&self, mut body: Div, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let h = &self.inbox.history;
        let editor = h.editor.clone()?;
        if !h.tab() {
            let (waiting, count) = self.waiting_cards();
            body = body.child(div().text_lg().child(format!("Waiting on you ({count})")));
            let mut open = div().id("open").max_h(px(170.)).overflow_y_scroll();
            for q in waiting {
                open = open.child(self.history_row(q, false, t, cx));
            }
            body = body.child(open).child(
                div()
                    .pt_2()
                    .text_base()
                    .child(format!("Answered ({})", self.answered_count())),
            );
        }
        if self.answered_count() == 0 {
            return Some(body.child("No answers yet. Questions you answer will appear here."));
        }
        let search = line().child("Find by text or ticket").child(
            div()
                .flex_1()
                .min_w_0()
                .border_1()
                .rounded_md()
                .border_color(rgb(t.muted))
                .child(editor),
        );
        let (items, count) = self.history_items();
        let mut controls = line().flex_wrap();
        for label in ["No merges", "Choice", "Confirm", "Text", "Merge", "All"] {
            let active = h.filter.unwrap_or("No merges") == label;
            controls = controls.child(
                div()
                    .id(label)
                    .cursor_pointer()
                    .py_1()
                    .border_b_2()
                    .border_color(rgb(if active { t.accent } else { t.background }))
                    .text_color(rgb(if active { t.accent } else { t.foreground }))
                    .hover(|d| d.bg(rgb(t.surface)))
                    .child(if active {
                        format!("{label} ({count})")
                    } else {
                        label.to_owned()
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.inbox.history.filter = Some(label);
                        cx.notify();
                    })),
            );
        }
        body = body.child(search).child(controls);
        if items.is_empty() {
            return Some(body.child("No matching answers. Clear the search or choose All."));
        }
        let tab = h.tab();
        Some(
            body.child(
                uniform_list(
                    "answer-rows",
                    items.len(),
                    cx.processor(move |s, range: std::ops::Range<usize>, _, cx| {
                        range
                            .filter_map(|i| match items.get(i)? {
                                Item::Date(date) => Some(
                                    line()
                                        .h(px(36.))
                                        .w_full()
                                        .bg(rgb(t.surface))
                                        .px_2()
                                        .child(date.clone()),
                                ),
                                Item::Answer(index) => {
                                    Some(s.history_row(s.questions().get(*index)?, tab, t, cx))
                                }
                            })
                            .collect()
                    }),
                )
                .flex_1()
                .min_h_0(),
            ),
        )
    }

    fn history_items(&self) -> (Vec<Item>, usize) {
        let h = &self.inbox.history;
        let query = h.query.trim().to_lowercase();
        let mut matches: Vec<_> = self
            .questions()
            .iter()
            .enumerate()
            .filter(|(_, q)| {
                q.header.status == State::Answered
                    && match h.filter {
                        None | Some("No merges") => kind(q) != "Merge",
                        Some("All") => true,
                        Some(k) => kind(q) == k,
                    }
                    && (query.is_empty()
                        || [&q.header.title, &q.ask, &subject(q), &summary(q)]
                            .iter()
                            .any(|text| text.to_lowercase().contains(&query)))
            })
            .collect();
        matches.sort_by_key(|(_, q)| std::cmp::Reverse(stamp(q)));
        let count = matches.len();
        let mut items = Vec::new();
        let mut previous = None;
        for (index, q) in matches {
            let date = stamp(q).get(..10);
            if !h.tab() && previous != date {
                items.push(Item::Date(format!("{}  ·  UTC", date.unwrap_or_default())));
                previous = date;
            }
            items.push(Item::Answer(index));
        }
        (items, count)
    }

    fn history_row(&self, q: &Question, tab: bool, t: Theme, cx: &Context<Self>) -> Div {
        let key = q.header.id.clone();
        let answered = q.header.status == State::Answered;
        let mut row = line()
            .id(SharedString::from(key.clone()))
            .h(px(36.))
            .cursor_pointer()
            .border_b_1()
            .border_color(rgb(t.border))
            .hover(|d| d.bg(rgb(t.surface)).underline())
            .on_click(cx.listener(move |s, _, _, cx| {
                s.inbox.history.detail = Some(key.clone());
                cx.notify();
            }));
        if answered {
            let date = stamp(q)
                .get(if tab { 5..10 } else { 11..16 })
                .unwrap_or_default();
            row = row.child(
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .w(px(38.))
                    .child(date.to_owned()),
            );
            let width = u32::from(self.size.width);
            if tab
                && (!self.desk.layout.split() || width.saturating_sub(self.ticket_width()) >= 500)
            {
                row = row.child(
                    div()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .w(px(46.))
                        .child(kind(q)),
                );
            }
        }
        row = row.child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(rgb(t.accent))
                .child(q.header.title.clone()),
        );
        if answered {
            row = row.child(div().flex_1().min_w_0().truncate().child(summary(q)));
        }
        div().child(
            row.child(
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .w(px(62.))
                    .truncate()
                    .child(subject(q)),
            )
            .child("›"),
        )
    }
}
