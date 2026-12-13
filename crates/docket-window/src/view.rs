use crate::{Event, Shell, State, model, theme::Theme};
use docket_core::{Repository, graph};
use gpui::{Div, Window, div, prelude::*, px, rgb};

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}

impl Theme {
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
            .hover(|s| s.bg(rgb(self.border)).text_color(rgb(self.foreground)))
            .child(label)
    }
}

impl Shell {
    fn body(&self, t: Theme, repo: &Repository, narrow: bool, cx: &Context<Self>) -> Div {
        let mut body = div().flex().flex_1().min_h_0();
        let drawer = self.screen == State::Reading;
        let board = graph::dashboard(repo, self.live.as_ref());
        if !drawer || !narrow {
            let content = match self.screen {
                State::Dashboard | State::Reading => t.board(&board, &self.scroll, cx),
                State::Graph => return body.child(self.graph.render(t, cx)),
                State::Questions => div().p_4().text_xs().child("Questions is not built yet."),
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
            let mut pane = stack()
                .w(px(380.))
                .when(narrow, Styled::w_full)
                .bg(rgb(t.surface))
                .p_4()
                .child(
                    t.button("close", "Close".into(), false)
                        .on_click(cx.listener(|shell, _, _, cx| shell.navigate(Event::Close, cx))),
                );
            if let Some(ticket) = self.selected.as_deref().and_then(|id| repo.get(id)) {
                let blockers = board.blockers(&ticket.id);
                pane = pane
                    .child(ticket.id.clone())
                    .child(ticket.title.clone())
                    .child(
                        div()
                            .id("ticket")
                            .track_scroll(&self.scroll.drawer)
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .children(blockers.map(|text| div().pb_3().child(text)))
                            .child(ticket.body.clone()),
                    );
            } else {
                pane = pane.child("Pick a ticket to read it here.");
            }
            body = body.child(pane);
        }
        body
    }
    fn footer(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut footer = row().px_4().py_2().border_t_1().border_color(rgb(t.border));
        for (label, event, active) in [
            (
                "Board",
                Event::Home,
                matches!(self.screen, State::Dashboard | State::Reading),
            ),
            ("Graph", Event::ShowGraph, self.screen == State::Graph),
            (
                "Questions",
                Event::ShowQuestions,
                self.screen == State::Questions,
            ),
        ] {
            footer = footer.child(
                t.button(label, label.into(), active)
                    .on_click(cx.listener(move |shell, _, _, cx| shell.navigate(event, cx))),
            );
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
        let t = self.model.as_ref().map_or_else(Theme::default, |m| m.theme);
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
                    .map(|n| div().px_4().py_2().child(n.clone())),
            );
            if let Some(repo) = model.repos.get(self.repo) {
                header = header.child(div().flex_1().truncate().child(model::name(&repo.root)));
                if self.screen == State::Graph {
                    self.graph
                        .prepare(repo, self.live.as_ref(), &mut self.selected);
                }
                body = self.body(t, repo, window.viewport_size().width < px(860.), cx);
            }
            let mut switcher = row()
                .id("repos")
                .track_scroll(&self.scroll.repos)
                .overflow_x_scroll();
            for (index, repo) in model.repos.iter().enumerate() {
                switcher = switcher.child(
                    t.button(("repo", index), model::name(&repo.root), index == self.repo)
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.repo = index;
                            shell.navigate(Event::Switch, cx);
                        })),
                );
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
                        let d = e.delta.pixel_delta(px(20.));
                        this.read(cx).record(docket_wire::Detail::Scroll {
                            delta: [d.x.into(), d.y.into()],
                            position: [e.position.x.into(), e.position.y.into()],
                        });
                    }
                });
            },
        )
        .absolute();
        stack()
            .capture_any_mouse_up(cx.listener(|s, _, _, cx| {
                s.hit = None;
                let this = cx.entity();
                cx.defer(move |cx| {
                    let shell = this.read(cx);
                    if shell.hit.as_deref() != Some("drag") {
                        shell.click(shell.hit.as_deref());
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
            .child(self.footer(t, cx))
            .child(monitor)
    }
}
