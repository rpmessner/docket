//! The two question tabs share the existing question/evidence navigation and actions.
use crate::{Shell, editor::Editor, selection::Pane, theme::Theme};
use docket_core::question::{Action, Kind, Question, State as Status, pull_identity};
use gpui::{
    Div, Entity, KeyDownEvent, Pixels, Point, SharedString, UniformListScrollHandle, Window, div,
    prelude::*, px, rgb, uniform_list,
};
use jiff::{Timestamp, Zoned};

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
        }
    }
    fn includes(self, kind: Self) -> bool {
        match self {
            Self::Decisions => kind != Self::Merge,
            Self::All => true,
            Self::Choice | Self::Confirm | Self::Text | Self::Merge => self == kind,
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Position {
    filter: Filter,
    query: String,
    offset: Point<Pixels>,
}

#[derive(Default)]
pub(super) struct Panel {
    filter: Filter,
    query: String,
    pub editor: Option<Entity<Editor>>,
    pub scroll: UniformListScrollHandle,
}
impl Panel {
    pub(super) fn position(&self) -> Position {
        Position {
            filter: self.filter,
            query: self.query.clone(),
            offset: self.scroll.0.borrow().base_handle.offset(),
        }
    }
    pub(super) fn restore(p: &Position) -> Self {
        let scroll = UniformListScrollHandle::default();
        scroll.0.borrow().base_handle.set_offset(p.offset);
        Self {
            filter: p.filter,
            query: p.query.clone(),
            editor: None,
            scroll,
        }
    }
    fn search(&mut self, text: &str) {
        if self.query != text {
            text.clone_into(&mut self.query);
            self.scroll = UniformListScrollHandle::default();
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
    pub(super) fn answer_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.desk.answers != State::List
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
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .px_4()
            .py_3()
            .gap_2()
            .text_sm();
        if self.desk.answers == State::Detail
            && let Some(q) = self
                .questions()
                .iter()
                .find(|q| self.desk.question.as_ref() == Some(&q.header.id))
        {
            return body
                .child(
                    line()
                        .child(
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
                        .child(self.question_card(q, t, cx)),
                    &self.scroll.answer,
                    t.background,
                    t,
                ));
        }
        if self.answered_count() == 0 {
            return body.child("No answers yet. Questions you answer will appear here.");
        }
        let panel = &self.inbox.answers;
        let search = line().child("Find by text or ticket  /").child(
            div()
                .map(crate::hit!("answer search"))
                .flex_1()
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
        if items.is_empty() {
            return body.child(
                div()
                    .map(crate::hit!("no answers found"))
                    .child("No matching answers. Clear the search or choose All."),
            );
        }
        let now = Zoned::now();
        // Keep the column aligned across years without localizing every timestamp.
        let mut times = items
            .iter()
            .filter_map(|&i| stamp(self.questions().get(i)?));
        let wide_date = [times.next(), times.next_back()]
            .into_iter()
            .flatten()
            .any(|at| at.to_zoned(now.time_zone().clone()).year() != now.year());
        body.child(crate::scroll_cue::wrap_list(
            uniform_list(
                "answer-rows",
                items.len(),
                cx.processor(move |s, range: std::ops::Range<usize>, _, cx| {
                    range
                        .filter_map(|i| {
                            let q = s.questions().get(*items.get(i)?)?;
                            Some(s.answer_row(i, q, &now, wide_date, t, cx))
                        })
                        .collect()
                }),
            )
            .track_scroll(&panel.scroll)
            .flex_1()
            .min_h_0(),
            &panel.scroll,
            t.background,
            t,
        ))
    }
    fn answer_filters(&self, count: usize, t: Theme, cx: &Context<Self>) -> Div {
        let mut controls = line().flex_wrap().gap_1();
        for filter in [
            Filter::Decisions,
            Filter::Choice,
            Filter::Confirm,
            Filter::Text,
            Filter::Merge,
            Filter::All,
        ] {
            let active = self.inbox.answers.filter == filter;
            let label = filter.label();
            controls = controls.child(
                t.filter(label, active)
                    .when(active, |d| d.flex().gap_1().child(format!("({count})")))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.inbox.answers.filter != filter {
                            s.inbox.answers.filter = filter;
                            s.inbox.answers.scroll = UniformListScrollHandle::default();
                            cx.notify();
                        }
                    })),
            );
        }
        controls
    }
    fn answer_indices(&self) -> Vec<usize> {
        let panel = &self.inbox.answers;
        let query = panel.query.trim().to_lowercase();
        let mut matches: Vec<_> = self
            .questions()
            .iter()
            .enumerate()
            .filter(|(_, q)| {
                listed(q)
                    && panel.filter.includes(kind(q))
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
    ) -> impl IntoElement + use<> {
        let key = q.header.id.clone();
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
