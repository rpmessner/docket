use super::{Event, Shell, State, Theme, row, stack};
use crate::desk::{Event as Pane, State as Layout};
use crate::steps::Variant;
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
        .gap_1()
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
        let b = t.counted_inline(b, self.inbox_count(self.repo), t.accent);
        let b = t.counted_inline(b, self.step_badge(self.repo), t.colors[2]);
        let b = t.counted_inline(
            b,
            self.pull_count(self.repo).unwrap_or_default(),
            t.colors[0],
        );
        t.counted_inline(b, self.go_count(self.repo), t.colors[1])
    }
    fn ticket_tabs(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut tabs = group(t);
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
            ("Backlog", Event::ShowBacklog, self.screen.backlog()),
        ] {
            tabs = tabs.child(
                tab(t, label, active)
                    .when(event == Event::ShowBacklog, |b| {
                        // A plain count: parked work is not asking for attention.
                        let parked = self.repo().map_or(0, |r| r.backlog().len());
                        b.map(crate::hit!("Backlog tab")).when(parked > 0, |b| {
                            b.child(div().text_color(rgb(t.muted)).child(format!("({parked})")))
                        })
                    })
                    .on_click(cx.listener(move |s, _, _, cx| s.navigate(event, cx))),
            );
        }
        if !self.desk.layout.narrow() {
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
                .when(focused, |b| self.badges(t, b.flex().items_center().gap_1()))
                .on_click(cx.listener(|s, _, _, cx| {
                    drop(s.pane(Pane::Focus));
                    cx.notify();
                })),
            );
        }
        tabs
    }
    fn decision_tabs(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut tabs = group(t);
        for (label, event, active, count, color) in [
            (
                if self.steps.variant == Variant::Inbox {
                    "Inbox"
                } else {
                    "Questions"
                },
                Event::ShowQuestions,
                matches!(self.desk.decision, State::Questions | State::Evidence)
                    && !(self.steps.separate() && self.steps.selected),
                self.inbox_count(self.repo),
                t.accent,
            ),
            (
                "Pull requests",
                Event::ShowPulls,
                self.desk.decision.pulls(),
                self.pull_count(self.repo).unwrap_or_default(),
                t.colors[0],
            ),
            (
                "Go",
                Event::ShowGo,
                self.desk.decision == State::Go,
                self.go_count(self.repo),
                t.colors[1],
            ),
        ] {
            tabs = tabs.child(
                t.counted_inline(
                    tab(t, label, active && !self.desk.layout.reading()),
                    count,
                    color,
                )
                .on_click(cx.listener(move |s, _, _, cx| s.navigate(event, cx))),
            );
            if event == Event::ShowQuestions && self.steps.separate() {
                tabs = tabs.child(
                    t.counted_inline(
                        tab(
                            t,
                            "Your steps",
                            self.steps.selected
                                && self.desk.decision == State::Questions
                                && !self.desk.layout.reading(),
                        ),
                        self.step_badge(self.repo),
                        t.colors[2],
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.navigate(Event::ShowQuestions, cx);
                        s.steps.selected = true;
                    })),
                );
            }
        }
        tabs
    }
    fn decision_body(&self, t: Theme, cx: &Context<Self>) -> Div {
        let body = stack().flex_1().min_h_0();
        let Some(repo) = self.repo() else {
            return body
                .children(self.outage_heading(t, cx))
                .children(self.outage(t));
        };
        if self.desk.decision == State::Go {
            return self.go_panel(repo, t, cx);
        }
        if self.desk.decision == State::PullReading {
            return body
                .p_3()
                .child(
                    row().justify_between().child(self.pull_link(t, cx)).child(
                        t.button("close-pull", "Close".into(), false)
                            .on_click(cx.listener(|s, _, _, cx| {
                                if s.decision_transition(Event::Close, None).is_ok() {
                                    cx.notify();
                                }
                            })),
                    ),
                )
                .child(
                    div()
                        .id("pull-card")
                        .track_scroll(&self.scroll.pull_card)
                        .min_h_0()
                        .flex_1()
                        .overflow_y_scroll()
                        .child(self.pull_description(repo, t, cx)),
                );
        }
        if self.desk.decision == State::Pulls {
            return body.child(
                div()
                    .id("pull-list")
                    .track_scroll(&self.scroll.pulls)
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .child(self.pull_cards(repo, t, cx)),
            );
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
        self.inbox_body(body, t, cx)
    }
    fn inbox_body(&self, mut body: Div, t: Theme, cx: &Context<Self>) -> Div {
        if self.steps.variant == Variant::Inbox {
            let mut filters = group(t);
            for (label, selected, n) in [
                (
                    "Your steps",
                    true,
                    self.inbox_count(self.repo)
                        .saturating_sub(self.waiting_count(self.repo)),
                ),
                ("Questions", false, self.waiting_count(self.repo)),
            ] {
                filters = filters.child(
                    t.button(
                        label,
                        format!("{label} · {n}"),
                        self.steps.selected == selected,
                    )
                    .map(crate::hit!(label))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.steps.selected = selected;
                        cx.notify();
                    })),
                );
            }
            body = body.child(filters);
        }
        if self.steps.selected && matches!(self.steps.variant, Variant::Inbox | Variant::Tab) {
            return body.child(
                div()
                    .id("steps")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(self.step_list(t, cx)),
            );
        }
        body.child(
            div()
                .id("questions")
                .track_scroll(&self.scroll.questions)
                .min_h_0()
                .flex_1()
                .overflow_y_scroll()
                .when(self.steps.variant == Variant::Section, |d| {
                    d.child(self.step_list(t, cx))
                })
                .child(self.question_cards(t, cx)),
        )
    }
    fn outage(&self, t: Theme) -> Option<Div> {
        let repo = self.model.as_ref()?.repos.get(self.repo)?;
        Some(
            stack()
                .p_4()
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
        let mut panes = div().relative().flex().flex_1().min_h_0();
        let pane = || stack().gap_0().relative().min_w_0().overflow_hidden();
        let image_visible = if self.decision_image() {
            self.decisions_visible()
        } else {
            layout.reading()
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
                        p.w(self.split_position()).flex_none()
                    } else {
                        p.flex_1()
                    }
                })
                .child(self.ticket_tabs(t, cx));
            if let Some(repo) = self.repo() {
                left = left.child(if self.finder_visible() {
                    self.body(t, repo, cx)
                } else {
                    self.ticket_reading(t, repo, cx)
                });
            } else {
                left = left.children(self.outage(t));
            }
            if layout.narrow() {
                left = left.children(modal.take());
            }
            panes = panes.child(left);
        }
        if layout.split() || layout.decisions() {
            let right = pane()
                .flex_1()
                .when(layout.split(), Styled::pl_px)
                .child(self.decision_tabs(t, cx))
                .map(|right| {
                    if layout.reading()
                        && let Some(repo) = self.repo()
                    {
                        right.child(self.ticket_reading(t, repo, cx))
                    } else {
                        right.child(self.decision_body(t, cx))
                    }
                })
                .children(modal);
            panes = panes.child(right);
        }
        if layout.split() {
            panes = panes.child(self.divider_view(t, cx));
        }
        desk.child(panes)
    }
}
