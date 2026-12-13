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
        let mut tabs = self.tabs(t, "Decisions");
        for (label, event, active, count) in [
            (
                "Questions",
                Event::ShowQuestions,
                !self.desk.decision.pulls(),
                self.waiting_count(self.repo),
            ),
            (
                "Pull requests",
                Event::ShowPulls,
                self.desk.decision.pulls(),
                self.pull_count(self.repo).unwrap_or_default(),
            ),
        ] {
            tabs = tabs.child(
                t.counted_inline(
                    tab(t, label, active && !self.desk.layout.reading()),
                    count,
                    event == Event::ShowPulls,
                )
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
    fn pin(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        use crate::desk::Snapshot;
        let reading = self.desk.pinned.as_ref()?;
        let title = div().text_color(rgb(t.accent)).child(reading.title.clone());
        let mut content = div().id("pinned").max_h(gpui::px(88.)).overflow_y_scroll();
        match &reading.content {
            Snapshot::Ticket { root, id } => {
                let root = root.clone();
                let id = id.clone();
                content = content.child(
                    title
                        .id("pinned-ticket")
                        .map(crate::hit!("pinned ticket"))
                        .cursor_pointer()
                        .hover(Styled::underline)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some(index) = s.model.as_ref().and_then(|model| {
                                model
                                    .repos
                                    .iter()
                                    .position(|r| r.root == root && r.readable().is_some())
                            }) {
                                s.change_repo(index);
                                s.dismiss_decision();
                                s.navigate(Event::Switch, cx);
                                let pick = if s.screen.graph() {
                                    Event::Toggle
                                } else {
                                    Event::Pick
                                };
                                s.activate(pick, Some(id.clone()), cx);
                            }
                        })),
                );
            }
            Snapshot::Pull(url) => {
                let url = url.clone();
                content = content.child(
                    title
                        .id("pinned-link")
                        .cursor_pointer()
                        .hover(Styled::underline)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.evidence.external(url.clone().into());
                            s.evidence.launch(cx);
                        })),
                );
            }
            Snapshot::Question {
                blocks, preview, ..
            } => {
                let prose = crate::prose::Prose::new(t, self, cx).snapshot();
                content = content.child(title).children(
                    blocks
                        .iter()
                        .chain(preview.iter())
                        .enumerate()
                        .map(|(i, b)| prose.block(i, b)),
                );
            }
        }
        Some(
            stack()
                .flex_none()
                .mx_3()
                .mt_3()
                .p_2()
                .rounded_md()
                .border_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.surface))
                .child(
                    row()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .child(self.reading_label(&reading.repo)),
                        )
                        .child(
                            t.button("dismiss-decision", "Dismiss".into(), false)
                                .bg(rgb(t.background))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.dismiss_decision();
                                    cx.notify();
                                })),
                        ),
                )
                .child(content),
        )
    }
    fn decision_body(&self, t: Theme, cx: &Context<Self>) -> Div {
        let body = stack().flex_1().min_h_0();
        let Some(repo) = self.repo() else {
            return body
                .children(self.outage_heading(t, cx))
                .children(self.outage(t));
        };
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
                        right
                            .children(self.pin(t, cx))
                            .child(self.decision_body(t, cx))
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
