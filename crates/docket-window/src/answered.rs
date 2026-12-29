//! The two question tabs share the existing question/evidence navigation and actions.
use crate::{Shell, editor::Editor, selection::Pane, theme::Theme};
use docket_core::question::{Action, Kind, Question, State as Status, pull_identity};
use gpui::{
    AnyElement, Div, Entity, KeyDownEvent, ListAlignment, ListOffset, ListState, SharedString,
    Window, div, list, prelude::*, px, rgb,
};
use jiff::{Timestamp, Zoned};

mod withdrawn;

docket_fsm::machine! {
    states { Waiting, List, Detail }
    events { Questions, Answers, Open }
    effects { ResetDetail }
    refusals {}
    transitions {
        Waiting | List | Detail + Questions => Waiting;
        Waiting | List | Detail + Answers => List;
        Waiting | List | Detail + Open => Detail / [ResetDetail];
    }
    refuse {}
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    Decisions,
    Choice,
    Confirm,
    Text,
    Merge,
    All,
    Withdrawn,
}
impl Filter {
    fn label(self) -> &'static str {
        match self {
            Self::Decisions => "No merges",
            Self::Choice => "Multiple choice",
            Self::Confirm => "Approvals",
            Self::Text => "Written answers",
            Self::Merge => "Merge approvals",
            Self::All => "All",
            Self::Withdrawn => "Withdrawn",
        }
    }
    fn includes(self, q: &Question) -> bool {
        if withdrawn::listed(q) {
            return match self {
                Self::All | Self::Withdrawn => true,
                Self::Decisions => !(q.header.kind == Kind::Confirm && q.header.pull.is_some()),
                Self::Choice | Self::Confirm | Self::Text | Self::Merge => false,
            };
        }
        listed(q)
            && match self {
                Self::Decisions => kind(q) != Self::Merge,
                Self::All => true,
                Self::Withdrawn => false,
                Self::Choice | Self::Confirm | Self::Text | Self::Merge => self == kind(q),
            }
    }
}

#[derive(Clone, Default)]
pub(super) struct Position {
    filter: Filter,
    query: String,
    offset: ListOffset,
    count: usize,
    expanded: Option<String>,
}

fn answer_list(count: usize) -> ListState {
    ListState::new(count, ListAlignment::Top, px(144.)).with_uniform_item_height(px(36.))
}

pub(super) struct Panel {
    filter: Filter,
    query: String,
    pub editor: Option<Entity<Editor>>,
    pub scroll: ListState,
    expanded: Option<String>,
}
impl Default for Panel {
    fn default() -> Self {
        Self::restore(&Position::default())
    }
}
impl Panel {
    pub(super) fn position(&self) -> Position {
        Position {
            filter: self.filter,
            query: self.query.clone(),
            offset: self.scroll.logical_scroll_top(),
            count: self.scroll.item_count(),
            expanded: self.expanded.clone(),
        }
    }
    pub(super) fn restore(p: &Position) -> Self {
        let scroll = answer_list(p.count);
        scroll.scroll_to(p.offset);
        Self {
            filter: p.filter,
            query: p.query.clone(),
            editor: None,
            scroll,
            expanded: p.expanded.clone(),
        }
    }
    fn reset_results(&mut self) {
        self.scroll = answer_list(0);
        self.expanded = None;
    }
    fn search(&mut self, text: &str) {
        if self.query != text {
            text.clone_into(&mut self.query);
            self.reset_results();
        }
    }
    fn resize_results(&self, count: usize) {
        if self.scroll.item_count() != count {
            let top = self.scroll.logical_scroll_top();
            self.scroll.reset_with_uniform_height(count, px(36.));
            self.scroll.scroll_to(top);
        }
    }
    pub(super) fn prepare(&mut self, t: Theme, cx: &mut Context<Shell>) {
        if self.editor.is_some() {
            return;
        }
        let editor = cx.new(|cx| Editor::search(t, self.query.clone(), cx));
        cx.observe(&editor, |s, e, cx| {
            if s.inbox.answers.editor.as_ref() == Some(&e) {
                s.inbox.answers.search(&e.read(cx).text);
                cx.notify();
            }
        })
        .detach();
        self.editor = Some(editor);
    }
}

fn line() -> Div {
    div().flex().items_center().gap_2().min_w_0()
}
fn kind(q: &Question) -> Filter {
    if q.header
        .pull
        .as_ref()
        .is_some_and(|url| q.accepted_pull(url))
    {
        return Filter::Merge;
    }
    match q.header.kind {
        Kind::Confirm => Filter::Confirm,
        Kind::Text => Filter::Text,
        Kind::Choice | Kind::Design | Kind::Multi | Kind::Review => Filter::Choice,
    }
}
/// Answered lists answered questions. A finished review stays in Results.
pub(super) fn listed(q: &Question) -> bool {
    q.header.status == Status::Answered && q.header.kind != Kind::Review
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
        Some(Action::Accept) => if kind(q) == Filter::Merge {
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
fn stamp(q: &Question) -> Option<Timestamp> {
    if withdrawn::listed(q) {
        return withdrawn::stamp(q);
    }
    let Ok(at) = q.header.answered.as_ref()?.parse() else {
        return None;
    };
    Some(at)
}
pub(super) fn date(at: Timestamp, now: &Zoned, detail: bool) -> String {
    let local = at.to_zoned(now.time_zone().clone());
    let pattern = if detail {
        "%F %H:%M"
    } else if local.year() == now.year() {
        "%m-%d"
    } else {
        "%F"
    };
    local.strftime(pattern).to_string()
}

impl Shell {
    pub(super) fn answer_view(&mut self, event: Event) {
        let Ok(next) = step(self.desk.answers, event);
        self.desk.answers = next.to;
        if next.effects.contains(&Effect::ResetDetail) {
            self.scroll.answer = gpui::ScrollHandle::default();
        }
    }
    pub(super) fn show_answers(&mut self, cx: &mut Context<Self>) {
        if self
            .pointer_transition(crate::Event::ShowQuestions, None)
            .is_ok()
        {
            // A return from Pull requests can resume a Questions evidence preview.
            // Answered always opens its own list instead.
            self.desk.decision = crate::State::Questions;
            self.desk.preview.clear();
            self.answer_view(Event::Answers);
            self.desk.question = None;
            self.desk.engaged = None;
            cx.notify();
        }
    }
    pub(super) fn answered_count(&self) -> usize {
        self.questions().iter().filter(|q| listed(q)).count()
    }
    pub(super) fn has_answer_history(&self) -> bool {
        self.questions()
            .iter()
            .any(|q| listed(q) || withdrawn::listed(q))
    }
    pub(super) fn answer_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let alongside = self.desk_answer_history() && self.review_desk_wide();
        if (self.desk.answers != State::List && !alongside)
            || self.desk.decision != crate::State::Questions
            || !self.questions_visible()
        {
            return;
        }
        let Some(editor) = &self.inbox.answers.editor else {
            return;
        };
        let focus = editor.read(cx).focus.clone();
        match e.keystroke.key.as_str() {
            "/" if self.desk.layout.decisions() && !focus.is_focused(w) => focus.focus(w, cx),
            "escape" if focus.is_focused(w) || self.desk.layout.decisions() => {
                self.inbox.answers.search("");
                self.inbox.answers.editor = None;
                cx.notify();
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }
    pub(super) fn answered_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let body = || {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .px_4()
                .py_3()
                .gap_2()
                .text_sm()
        };
        let alongside = self.desk_answer_history() && self.review_desk_wide();
        if self.desk.answers == State::Detail
            && let Some(q) = self
                .questions()
                .iter()
                .find(|q| self.desk.question.as_ref() == Some(&q.header.id))
        {
            let (card, actions) = self.question_parts(q, self.desk_answer_history(), t, cx);
            let reader = body()
                .child(
                    line()
                        .when(!alongside, |line| {
                            line.child(
                                crate::kit::control(
                                    t,
                                    "history-back",
                                    "Back to list".into(),
                                    crate::kit::Kind::Link,
                                    t.accent,
                                    crate::kit::State::Rest,
                                )
                                .on_key_down(crate::kit::tab_key)
                                .on_click(cx.listener(|s, _, _, cx| s.back_to_answers(cx))),
                            )
                        })
                        .when_some(stamp(q), |d, at| {
                            d.child(Pane::Questions.plain(cx, date(at, &Zoned::now(), true)))
                        }),
                )
                .child(crate::scroll_cue::wrap(
                    div()
                        .id("full-question")
                        .track_scroll(&self.scroll.answer)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(card),
                    &self.scroll.answer,
                    t.background,
                    t,
                ))
                .children(actions.map(|actions| {
                    if self.desk_answer_history() {
                        Self::review_action_rail(actions, t)
                    } else {
                        actions
                    }
                }));
            return if alongside {
                Self::review_desk_pair(self.answer_list(body(), t, cx), reader, t)
            } else {
                reader
            };
        }
        let list = self.answer_list(body(), t, cx);
        if alongside {
            Self::review_desk_pair(
                list,
                body()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(t.muted))
                    .child("Select an answered question."),
                t,
            )
        } else {
            list
        }
    }

    fn answer_list(&self, body: Div, t: Theme, cx: &Context<Self>) -> Div {
        if !self.has_answer_history() {
            return body.child("No answers yet. Questions you answer will appear here.");
        }
        let panel = &self.inbox.answers;
        let alongside = self.desk_answer_history() && self.review_desk_wide();
        let search = line()
            .flex_wrap()
            .when(alongside, |row| row.flex_col().items_start())
            .child("Find by text or ticket  /")
            .child(
                div()
                    .map(crate::hit!("answer search"))
                    .when(alongside, Styled::w_full)
                    .when(!alongside, Styled::flex_1)
                    .min_w_0()
                    .border_1()
                    .rounded_md()
                    .border_color(rgb(t.muted))
                    .children(panel.editor.clone()),
            );
        let items = self.answer_indices();
        let body = body
            .child(search)
            .child(self.answer_filters(items.len(), t, cx));
        panel.resize_results(items.len());
        if items.is_empty() {
            return body.child(div().map(crate::hit!("no answers found")).child(
                if panel.filter == Filter::Withdrawn && panel.query.trim().is_empty() {
                    "Nothing withdrawn."
                } else {
                    "No matching answers. Clear the search or choose All."
                },
            ));
        }
        let now = Zoned::now();
        // Keep the column aligned across years without localizing every timestamp.
        let mut times = items
            .iter()
            .filter_map(|&i| self.questions().get(i).filter(|q| listed(q)))
            .filter_map(stamp);
        let wide_date = [times.next(), times.next_back()]
            .into_iter()
            .flatten()
            .any(|at| at.to_zoned(now.time_zone().clone()).year() != now.year());
        body.child(crate::scroll_cue::wrap_variable_list(
            list(
                panel.scroll.clone(),
                cx.processor(move |s, i: usize, _, cx| {
                    match items.get(i).and_then(|&index| s.questions().get(index)) {
                        Some(q) => s.answer_row(i, q, &now, wide_date, t, cx),
                        None => div().into_any_element(),
                    }
                }),
            )
            .flex_1()
            .min_h_0(),
            &panel.scroll,
            t.background,
            t,
        ))
    }
    fn answer_filters(&self, count: usize, t: Theme, cx: &Context<Self>) -> Div {
        let chip = |filter: Filter| {
            let active = self.inbox.answers.filter == filter;
            t.filter(filter.label(), active)
                .when(active, |d| d.flex().gap_1().child(format!("({count})")))
                .on_click(cx.listener(move |s, _, _, cx| {
                    let panel = &mut s.inbox.answers;
                    if panel.filter != filter {
                        panel.filter = filter;
                        panel.reset_results();
                        cx.notify();
                    }
                }))
        };
        line()
            .flex_wrap()
            .gap_1()
            .child(
                line()
                    .gap_1()
                    .mr_1()
                    .pr_2()
                    .border_r_1()
                    .border_color(rgb(t.border))
                    .children([Filter::All, Filter::Withdrawn].map(chip)),
            )
            .children(
                [
                    Filter::Decisions,
                    Filter::Choice,
                    Filter::Confirm,
                    Filter::Text,
                    Filter::Merge,
                ]
                .map(chip),
            )
    }
    fn answer_indices(&self) -> Vec<usize> {
        let panel = &self.inbox.answers;
        let query = panel.query.trim().to_lowercase();
        let mut matches: Vec<_> = self
            .questions()
            .iter()
            .enumerate()
            .filter(|(_, q)| {
                panel.filter.includes(q)
                    && (query.is_empty()
                        || [&q.header.title, &q.ask, &subject(q), &summary(q)]
                            .iter()
                            .any(|text| text.to_lowercase().contains(&query)))
            })
            .map(|(index, q)| (std::cmp::Reverse(stamp(q)), index))
            .collect();
        matches.sort_unstable();
        matches.into_iter().map(|(_, i)| i).collect()
    }
    fn answer_row(
        &self,
        index: usize,
        q: &Question,
        now: &Zoned,
        wide_date: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> AnyElement {
        if withdrawn::listed(q) {
            return self.withdrawn_row(index, q, now, t, cx).into_any_element();
        }
        let key = q.header.id.clone();
        let alongside = self.desk_answer_history() && self.review_desk_wide();
        let roomy = !self.desk.layout.split() || self.decision_width() >= 500;
        let when = stamp(q).map_or_else(|| "—".into(), |at| date(at, now, false));
        // Reserve the kind column even when hidden so virtual rows keep stable offsets.
        let cell = |column, text| {
            Pane::Answers.list_cell(cx, index.saturating_mul(5).saturating_add(column), text)
        };
        let meta = |column, width, text: String| {
            div()
                .text_xs()
                .text_color(rgb(t.muted))
                .w(px(width))
                .truncate()
                .child(cell(column, text))
        };
        let note = self.timeout_note(q, t, cx);
        if alongside {
            return self.desk_row(index, q, when, note, t, cx);
        }
        if let Some(note) = note {
            return self.noted_row(q, when, wide_date, note, t, cx);
        }
        line()
            .id(SharedString::from(key.clone()))
            .map(crate::hit!(format!("answer {key}")))
            .on_mouse_down(gpui::MouseButton::Left, Pane::Answers.padding(cx))
            .w_full()
            .h(px(36.))
            .cursor_pointer()
            .border_b_1()
            .border_color(rgb(t.border))
            .hover(|d| d.bg(rgb(t.surface)).underline())
            .on_click(cx.listener(move |s, _, _, cx| {
                s.activate(crate::Event::ShowQuestions, Some(key.clone()), cx);
            }))
            .child(meta(0, if wide_date { 72. } else { 38. }, when))
            .when(roomy, |d| d.child(meta(1, 104., kind(q).label().into())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(t.foreground))
                    .child(cell(2, q.header.title.clone())),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(cell(3, summary(q))),
            )
            .child(meta(4, if roomy { 108. } else { 62. }, subject(q)))
            .child("›")
            .into_any_element()
    }
    /// An answer row beside the open question: title over date and answer, still 36px.
    fn desk_row(
        &self,
        index: usize,
        q: &Question,
        when: String,
        note: Option<Div>,
        t: Theme,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = q.header.id.clone();
        let cell = |column, text| {
            Pane::Answers.list_cell(cx, index.saturating_mul(5).saturating_add(column), text)
        };
        let selected = self.desk.question.as_ref() == Some(&key);
        let focused = key.clone();
        div()
            .id(SharedString::from(key.clone()))
            .map(crate::hit!(format!("answer {key}")))
            .on_mouse_down(gpui::MouseButton::Left, Pane::Answers.padding(cx))
            .h(px(36.))
            .w_full()
            .px_1()
            .flex()
            .flex_col()
            .justify_center()
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .aria_selected(selected)
            .border_b_1()
            .border_color(rgb(t.border))
            .when(selected, |d| d.bg(rgb(t.wash(t.accent, 14))))
            .hover(|d| d.bg(rgb(t.surface)))
            .focus_visible(|d| crate::kit::ring(d, t))
            .child(
                div()
                    .truncate()
                    .text_size(px(13.))
                    .line_height(px(17.))
                    .child(cell(2, q.header.title.clone())),
            )
            .child(
                line()
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(rgb(t.muted))
                    .child(cell(0, when))
                    .map(|l| match note {
                        Some(note) => l.child(note),
                        None => l
                            .child(cell(4, subject(q)))
                            .child(div().min_w_0().truncate().child(cell(3, summary(q)))),
                    }),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                s.activate(crate::Event::ShowQuestions, Some(key.clone()), cx);
            }))
            .on_key_down(cx.listener(move |s, e: &KeyDownEvent, _, cx| {
                if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    s.activate(crate::Event::ShowQuestions, Some(focused.clone()), cx);
                    cx.stop_propagation();
                }
            }))
            .into_any_element()
    }
    /// "! May not have reached <terminal> · Resend · Dismiss" for a timed-out notice.
    fn timeout_note(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let target = self.timed_out_target(q)?.to_owned();
        let id = q.header.id.clone();
        let link = |name: &'static str, label: &'static str| {
            let id = id.clone();
            div()
                .id(SharedString::from(format!("{name} {id}")))
                .map(crate::hit!(format!("{name} {id}")))
                .cursor_pointer()
                .text_color(rgb(t.accent))
                .hover(Styled::underline)
                .child(label)
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    if name == "resend" {
                        s.click_question(
                            &id,
                            crate::questions::Command::Reply(docket_wire::Response::Resend),
                            cx,
                        );
                    } else {
                        s.dismiss_notice(&id);
                    }
                    cx.notify();
                }))
        };
        Some(
            line()
                .gap(px(8.))
                .map(crate::hit!(format!("timeout note {id}")))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(t.needs_you))
                        .child(format!("! May not have reached {target}")),
                )
                .child(link("resend", "Resend"))
                .child(link("dismiss", "Dismiss")),
        )
    }
    /// The columns of an answer row with the timed-out line under them; still 36px.
    fn noted_row(
        &self,
        q: &Question,
        when: String,
        wide_date: bool,
        note: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = q.header.id.clone();
        let roomy = !self.desk.layout.split() || self.decision_width() >= 500;
        let index = self
            .questions()
            .iter()
            .position(|other| other.header.id == key)
            .unwrap_or_default();
        let cell = |column, text| {
            Pane::Answers.list_cell(cx, index.saturating_mul(5).saturating_add(column), text)
        };
        let meta = |column, width, text: String| {
            div()
                .text_xs()
                .text_color(rgb(t.muted))
                .w(px(width))
                .truncate()
                .child(cell(column, text))
        };
        div()
            .id(SharedString::from(key.clone()))
            .map(crate::hit!(format!("answer {key}")))
            .on_mouse_down(gpui::MouseButton::Left, Pane::Answers.padding(cx))
            .w_full()
            .h(px(36.))
            .flex()
            .flex_col()
            .justify_center()
            .cursor_pointer()
            .border_b_1()
            .border_color(rgb(t.border))
            .hover(|d| d.bg(rgb(t.surface)))
            .child(
                line()
                    .w_full()
                    .h(px(20.))
                    .child(meta(0, if wide_date { 72. } else { 38. }, when))
                    .when(roomy, |d| d.child(meta(1, 104., kind(q).label().into())))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(t.foreground))
                            .child(cell(2, q.header.title.clone())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(cell(3, summary(q))),
                    )
                    .child(meta(4, if roomy { 108. } else { 62. }, subject(q)))
                    .child("›"),
            )
            .child(div().text_size(px(11.)).line_height(px(14.)).child(note))
            .on_click(cx.listener(move |s, _, _, cx| {
                s.activate(crate::Event::ShowQuestions, Some(key.clone()), cx);
            }))
            .into_any_element()
    }
    fn toggle_withdrawn(&mut self, id: &str, index: usize) {
        let previous = self.inbox.answers.expanded.take();
        let scroll = &self.inbox.answers.scroll;
        scroll.remeasure_items(index..index.saturating_add(1));
        if previous.as_deref() != Some(id) {
            if let Some(previous) = previous
                && let Some(old) = self.answer_indices().iter().position(|&i| {
                    self.questions()
                        .get(i)
                        .is_some_and(|q| q.header.id == previous)
                })
            {
                scroll.remeasure_items(old..old.saturating_add(1));
            }
            self.inbox.answers.expanded = Some(id.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_use_the_local_day_and_year() {
        let now: Zoned = "2026-01-02T00:00-05:00[America/New_York]".parse().unwrap();
        let before = "2026-01-01T04:59:00Z".parse().unwrap();
        let after = "2026-01-01T05:00:00Z".parse().unwrap();
        assert_eq!(date(before, &now, false), "2025-12-31");
        assert_eq!(date(after, &now, false), "01-01");
        assert_eq!(date(before, &now, true), "2025-12-31 23:59");
    }
    #[test]
    fn only_opening_a_row_resets_detail_scroll() {
        for row in TABLE {
            for &from in row.from {
                assert_eq!(step(from, row.event), row.result);
                let next = row.result.expect("all answer routes accepted");
                assert_eq!(
                    next.effects.contains(&Effect::ResetDetail),
                    row.event == Event::Open
                );
            }
        }
    }
}
