use crate::{Event, Shell, State, model, theme::Theme};
use docket_core::{Repository, graph};
use gpui::{Div, Window, div, prelude::*, px, rgb};

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}

fn count_label(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=9 => Some(count.to_string()),
        _ => Some("9+".into()),
    }
}

impl Theme {
    fn counted(
        self,
        button: gpui::Stateful<Div>,
        count: usize,
        pulls: bool,
    ) -> gpui::Stateful<Div> {
        let [gold, ..] = self.colors;
        button
            .relative()
            .when_some(count_label(count), |button, label| {
                button.child(
                    div()
                        .absolute()
                        .map(|dot| {
                            if pulls {
                                dot.bottom(px(-7.))
                            } else {
                                dot.top(px(-7.))
                            }
                        })
                        .right(px(-6.))
                        .size(px(20.))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(self.background))
                        .bg(rgb(if pulls { gold } else { self.accent }))
                        .text_color(rgb(self.background))
                        .text_size(px(10.))
                        .line_height(px(12.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(label),
                )
            })
    }
    pub(super) fn button(
        self,
        id: impl Into<gpui::ElementId>,
        label: String,
        active: bool,
    ) -> gpui::Stateful<Div> {
        div()
            .id(id)
            .rounded_md()
            .px_3()
            .py_1()
            .cursor_pointer()
            .whitespace_nowrap()
            .bg(rgb(if active { self.accent } else { self.surface }))
            .text_color(rgb(if active {
                self.background
            } else {
                self.foreground
            }))
            .hover(|s| {
                if active {
                    // Keep the selection visible until the pointer moves away.
                    s.underline().shadow(vec![
                        gpui::BoxShadow::new(px(0.), px(0.), rgb(self.background).into())
                            .spread_radius(px(2.))
                            .inset(),
                    ])
                } else {
                    s.bg(rgb(self.foreground)).text_color(rgb(self.background))
                }
            })
            .active(|s| {
                s.bg(rgb(self.background))
                    .text_color(rgb(self.foreground))
                    .shadow(vec![
                        gpui::BoxShadow::new(px(0.), px(0.), rgb(self.accent).into())
                            .spread_radius(px(2.))
                            .inset(),
                    ])
            })
            .child(label)
    }
}

impl Shell {
    fn body(&self, t: Theme, repo: &Repository, narrow: bool, cx: &Context<Self>) -> Div {
        let mut body = div().flex().flex_1().min_h_0();
        let drawer = self.screen.drawer();
        let narrow = narrow || (self.screen.pulls() && self.size.width < px(1360.));
        if (!drawer || !narrow) && self.screen.list() {
            body = body.child(self.list_view(t, cx));
        } else if (!drawer || !narrow) && self.screen.timeline() {
            body = body.child(self.timeline_view(t, cx));
        } else if (!drawer || !narrow) && self.screen.graph() {
            body = body.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .child(self.graph.render(t, self, cx)),
            );
        } else if !drawer || !narrow {
            let content = if matches!(self.screen, State::Questions | State::Evidence) {
                self.question_cards(t, cx)
            } else if self.screen.pulls() {
                self.pull_cards(repo, t, cx)
            } else {
                t.board(&graph::dashboard(repo, self.live.as_ref()), self, cx)
            };
            body = body.child(
                div()
                    .id(("body", self.repo))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .child(content),
            );
        }
        if drawer {
            body = body.child(self.drawer_view(t, repo, narrow, cx));
        }
        body
    }
    fn repo_button(
        &self,
        t: Theme,
        index: usize,
        repo: &model::Checkout,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let label = model::name(&repo.root);
        let active = index == self.repo;
        let button = if repo.readable().is_some() {
            let label = if self.coordinator_warning(&repo.root).is_some() {
                format!("{label}  !")
            } else {
                label
            };
            t.button(("repo", index), label, active)
                .map(|button| t.counted(button, self.waiting_count(index), false))
                .map(|button| t.counted(button, self.pull_count(index).unwrap_or_default(), true))
        } else {
            t.button(("repo", index), format!("{label}  !"), active)
                .bg(rgb(if active { t.colors[2] } else { t.surface }))
                .text_color(rgb(if active { t.background } else { t.colors[2] }))
        };
        button.on_click(cx.listener(move |shell, _, _, cx| {
            shell.flush_wheel();
            shell.repo = index;
            shell.navigate(Event::Switch, cx);
        }))
    }

    fn footer(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut footer = row()
            .flex_wrap()
            .px_4()
            .py_2()
            .border_t_1()
            .border_color(rgb(t.border));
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
            (
                "Questions",
                Event::ShowQuestions,
                matches!(self.screen, State::Questions | State::Evidence),
            ),
            ("Pull requests", Event::ShowPulls, self.screen.pulls()),
        ] {
            footer = footer.child(
                t.button(label, label.into(), active)
                    .when(matches!(event, Event::ShowQuestions), |button| {
                        t.counted(button, self.waiting_count(self.repo), false)
                    })
                    .when(event == Event::ShowPulls, |button| {
                        t.counted(button, self.pull_count(self.repo).unwrap_or_default(), true)
                    })
                    .on_click(cx.listener(move |shell, _, _, cx| shell.navigate(event, cx))),
            );
        }
        if let Some(indicator) = self.build_indicator(t, cx) {
            footer = footer.child(div().flex_1()).child(indicator);
            if let Some(warning) = self.repo().and_then(|r| self.coordinator_warning(&r.root)) {
                footer = footer.child(
                    div()
                        .w_full()
                        .text_right()
                        .text_color(rgb(t.colors[2]))
                        .child(warning),
                );
            }
        }
        footer
    }
}
impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let start = std::time::Instant::now();
        if self.size != window.viewport_size() {
            self.size = window.viewport_size();
            self.record(docket_wire::Detail::Resize {
                size: self.state().size,
            });
        }
        self.scale = window.scale_factor();
        self.prepare();
        let narrow = self.size.width < px(860.);
        self.prepare_graph(narrow, start, window, cx);
        let t = self.model.as_ref().map_or_else(Theme::default, |m| m.theme);
        self.prepare_editors(t, cx);
        self.prepare_search(t, window, cx);
        self.prepare_timeline(window, cx);
        self.refresh_pulls(cx);
        let mut header = row().p_3().border_b_1().border_color(rgb(t.border));
        let mut body = div().flex_1();
        let mut notices = div()
            .id("notices")
            .track_scroll(&self.scroll.notices)
            .max_h(px(120.))
            .overflow_y_scroll();
        if let Some(model) = &self.model {
            notices = notices.children(
                model
                    .notices
                    .iter()
                    .chain(&model.question_notices)
                    .map(|n| div().px_4().py_2().child(n.clone())),
            );
            if let Some(repo) = model.repos.get(self.repo) {
                header = header.child(div().flex_1().truncate().child(model::name(&repo.root)));
                if let Some(snapshot) = repo.readable() {
                    body = self.body(t, snapshot, narrow, cx);
                } else {
                    body = body
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_6()
                        .children(self.outage_heading(t, cx))
                        .child(div().text_color(rgb(t.colors[2])).children(repo.message()));
                }
            }
            let mut switcher = row()
                .id("repos")
                // Leave room inside the scroll clip without moving the last tab.
                .py(px(7.))
                .my(px(-7.))
                .pr(px(6.))
                .mr(px(-6.))
                .track_scroll(&self.scroll.repos)
                .overflow_x_scroll();
            for (index, repo) in model.repos.iter().enumerate() {
                switcher = switcher.child(self.repo_button(t, index, repo, cx));
            }
            header = header.child(switcher);
        } else {
            body = body.children(model::loading(self.started.elapsed()));
        }
        let this = cx.entity();
        let monitor = gpui::canvas(
            |_, _, _| (),
            move |_, (), window, cx| {
                this.read(cx).slow("frame", start);
                window.on_mouse_event(move |e: &gpui::ScrollEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        this.update(cx, |shell, cx| shell.scroll_tick(e, cx));
                    }
                });
            },
        )
        .absolute();
        stack()
            .capture_any_mouse_up(cx.listener(|s, _, _, cx| {
                s.flush_wheel();
                s.handled_release = false;
                let this = cx.entity();
                cx.defer(move |cx| {
                    let shell = this.read(cx);
                    if !shell.handled_release {
                        shell.click(None);
                    }
                });
            }))
            .size_full()
            .gap_0()
            .bg(rgb(t.background))
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
            .child(header)
            .child(notices)
            .child(body)
            .children(self.limit_controls(t, cx))
            .child(self.footer(t, cx))
            .child(monitor)
            .when(self.repo().is_some(), |page| {
                page.children(self.modal(t, window, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::count_label;
    #[test]
    fn count_label_hides_zero_and_caps_only_above_nine() {
        assert_eq!(count_label(0), None);
        assert_eq!(count_label(1).as_deref(), Some("1"));
        assert_eq!(count_label(9).as_deref(), Some("9"));
        assert_eq!(count_label(10).as_deref(), Some("9+"));
    }
}
