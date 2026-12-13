use super::{Event, Shell, State, Theme, model, row, stack};
use crate::desk::{Event as Pane, State as Layout};
use gpui::{Div, Window, div, prelude::*, rgb};

fn tab(t: Theme, label: &'static str, active: bool) -> gpui::Stateful<Div> {
    div()
        .id(label)
        .map(crate::hit!(label))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap_1()
        .whitespace_nowrap()
        .px_1()
        .py_1()
        .border_b_2()
        .border_color(rgb(if active { t.accent } else { t.background }))
        .text_color(rgb(if active { t.accent } else { t.foreground }))
        .hover(|s| s.bg(rgb(t.surface)))
        .child(label)
}
fn group(t: Theme) -> Div {
    row()
        .flex_none()
        .flex_wrap()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(rgb(t.border))
}
impl Shell {
    fn pane_tab(
        &self,
        t: Theme,
        event: Pane,
        label: &'static str,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let decisions = event == Pane::Decisions;
        tab(t, label, self.desk.layout.decisions() == decisions)
            .when(decisions, |b| self.badges(t, b))
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.pane(event).is_ok() {
                    cx.notify();
                }
            }))
    }
    fn badges(&self, t: Theme, b: gpui::Stateful<Div>) -> gpui::Stateful<Div> {
        let b = t.counted_inline(b, self.waiting_count(self.repo), false);
        t.counted_inline(b, self.pull_count(self.repo).unwrap_or_default(), true)
    }
    fn tabs(&self, t: Theme, title: &'static str) -> Div {
        group(t).when(!self.desk.layout.narrow(), |bar| {
            bar.child(
                div()
                    .text_color(rgb(t.muted))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(title),
            )
        })
    }
    fn ticket_tabs(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut tabs = self.tabs(t, "Tickets");
        for (label, event, active) in [
            (
                "Board",
                Event::Home,
                matches!(
                    self.screen,
                    State::Dashboard | State::Reading | State::Document
                ),
            ),
            ("List", Event::ShowList, self.screen.list()),
            ("Graph", Event::ShowGraph, self.screen.graph()),
            ("Timeline", Event::ShowTimeline, self.screen.timeline()),
        ] {
            tabs = tabs.child(
                tab(t, label, active)
                    .on_click(cx.listener(move |s, _, _, cx| s.navigate(event, cx))),
            );
        }
        if !self.desk.layout.narrow() && !self.screen.pulls() {
            let focused = self.desk.layout == Layout::Focused;
            tabs = tabs.child(div().flex_1()).child(
                t.button(
                    "focus",
                    if focused {
                        "Show decisions"
                    } else {
                        "Focus tickets"
                    }
                    .into(),
                    false,
                )
                .when(focused, |b| self.badges(t, b))
                .on_click(cx.listener(|s, _, _, cx| {
                    s.layout(Pane::Focus);
                    cx.notify();
                })),
            );
        }
        tabs
    }
    fn decision_tabs(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut tabs = self.tabs(t, "Decisions");
        for (label, event, active, count) in [
            (
                "Questions",
                Event::ShowQuestions,
                !self.screen.pulls(),
                self.waiting_count(self.repo),
            ),
            (
                "Pull requests",
                Event::ShowPulls,
                self.screen.pulls(),
                self.pull_count(self.repo).unwrap_or_default(),
            ),
        ] {
            tabs = tabs.child(
                t.counted_inline(tab(t, label, active), count, event == Event::ShowPulls)
                    .on_click(cx.listener(move |s, _, _, cx| s.navigate(event, cx))),
            );
        }
        tabs
    }
    pub(crate) fn reading_label(&self, origin: &str) -> String {
        let name = self
            .model
            .as_ref()
            .and_then(|m| m.repos.get(self.repo))
            .map_or_else(String::new, |r| model::name(&r.root));
        format!("Reading {origin} · List now shows {name}")
    }
    fn decision_body(&self, t: Theme, cx: &Context<Self>) -> Div {
        let body = stack().flex_1().min_h_0();
        if let Some(reading) = &self.desk.pinned {
            return body
                .p_3()
                .child(
                    row()
                        .flex_wrap()
                        .child(self.reading_label(&reading.repo))
                        .child(
                            t.button("dismiss-decision", "Dismiss".into(), false)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.dismiss_decision();
                                    cx.notify();
                                })),
                        ),
                )
                .children(self.outage(t, cx))
                .child(
                    div()
                        .id("pinned")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(div().text_color(rgb(t.accent)).child(reading.title.clone()))
                        .child(div().py_2().child(reading.body.clone()))
                        .children(self.preview_view(t, cx)),
                );
        }
        if let Some(outage) = self.outage(t, cx) {
            return body.child(outage);
        }
        if self.screen.pulls()
            && let Some(repo) = self.repo()
        {
            return self.body(t, repo, self.desk.layout.narrow(), cx);
        }
        if self.desk.decision == State::Evidence {
            return body
                .p_3()
                .child(
                    row().child(
                        t.button("question-back", "Back to question".into(), false)
                            .on_click(cx.listener(|s, _, _, cx| {
                                if s.decision_transition(Event::Back, None).is_ok() {
                                    cx.notify();
                                }
                            })),
                    ),
                )
                .child(
                    div()
                        .id("preview")
                        .track_scroll(&self.scroll.preview)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .children(self.preview_view(t, cx)),
                );
        }
        body.child(
            div()
                .id("questions")
                .track_scroll(&self.scroll.questions)
                .min_h_0()
                .flex_1()
                .overflow_y_scroll()
                .child(self.question_cards(t, cx)),
        )
    }
    fn outage(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let repo = self.model.as_ref()?.repos.get(self.repo)?;
        Some(
            stack()
                .p_4()
                .children(self.outage_heading(t, cx))
                .child(div().text_color(rgb(t.colors[2])).child(repo.message()?)),
        )
    }
    pub(super) fn panes(&self, t: Theme, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let layout = self.desk.layout;
        let mut desk = stack().gap_0().flex_1().min_h_0();
        if layout.narrow() {
            desk = desk.child(
                group(t)
                    .child(self.pane_tab(t, Pane::Tickets, "Tickets", cx))
                    .child(self.pane_tab(t, Pane::Decisions, "Decisions", cx)),
            );
        }
        let mut panes = div().flex().flex_1().min_h_0();
        let pane = || stack().gap_0().relative().min_w_0().overflow_hidden();
        let image_visible = if self.desk.image_question.is_some() {
            self.questions_visible()
        } else {
            self.tickets_visible() || self.screen.pulls()
        };
        let mut modal = if image_visible {
            self.modal(t, w, cx)
        } else {
            None
        };
        if self.tickets_visible() {
            let mut left = pane()
                .map(|p| {
                    if layout.split() {
                        p.w(gpui::relative(0.65)).flex_none()
                    } else {
                        p.flex_1()
                    }
                })
                .child(self.ticket_tabs(t, cx));
            if let Some(repo) = self.repo() {
                left = left.child(self.body(t, repo, self.ticket_width() < 860, cx));
            } else {
                left = left.children(self.outage(t, cx));
            }
            if self.desk.image_question.is_none() {
                left = left.children(modal.take());
            }
            panes = panes.child(left);
        }
        if self.questions_visible() || self.screen.pulls() {
            let mut right = pane().flex_1();
            if self.screen.pulls() && !layout.narrow() {
                right = right.child(
                    row()
                        .flex_wrap()
                        .child(self.ticket_tabs(t, cx))
                        .child(self.decision_tabs(t, cx)),
                );
            } else {
                right = right
                    .border_l_1()
                    .border_color(rgb(t.border))
                    .child(self.decision_tabs(t, cx));
            }
            right = right.child(self.decision_body(t, cx));
            if self.desk.image_question.is_some() || self.screen.pulls() {
                right = right.children(modal);
            }
            panes = panes.child(right);
        }
        desk.child(panes)
    }
}
