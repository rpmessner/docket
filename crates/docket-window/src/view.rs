use crate::{Event, Shell, State, model, theme::Theme};
use docket_core::{
    Repository,
    graph::{self, State as Status},
};
use gpui::{Div, SharedString, Window, div, prelude::*, px, rgb};

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}

impl Theme {
    fn button(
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

    fn progress(self, states: &[Status]) -> (Div, usize) {
        let mut bar = row()
            .gap_0()
            .h(px(8.))
            .w(px(260.))
            .rounded_md()
            .overflow_hidden();
        let (mut closed, mut building, mut ready, mut blocked) =
            (0_usize, 0_usize, 0_usize, 0_usize);
        for state in states {
            let count = match state {
                Status::Closed => &mut closed,
                Status::Building => &mut building,
                Status::Ready => &mut ready,
                Status::Blocked => &mut blocked,
            };
            *count = count.saturating_add(1);
        }
        let colors = std::iter::once(self.closed).chain(self.colors);
        for (count, color) in [closed, building, ready, blocked].into_iter().zip(colors) {
            if count > 0 {
                bar = bar.child(
                    div()
                        .h_full()
                        .flex_basis(px(0.))
                        .flex_grow(f32::from(u16::try_from(count).unwrap_or(u16::MAX)))
                        .bg(rgb(color)),
                );
            }
        }
        (bar, closed)
    }

    fn dashboard(self, board: &graph::Dashboard<'_>, cx: &Context<Shell>) -> Div {
        let mut epics = stack();
        for p in &board.epics {
            let (bar, done) = self.progress(&p.states);
            let id = p.epic.id.clone();
            epics = epics.child(
                row()
                    .id(SharedString::from(id.clone()))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(self.accent)))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.navigate(Event::ShowGraph, cx);
                        shell.selected = Some(id.clone());
                    }))
                    .child(div().w(px(360.)).truncate().child(p.epic.title.clone()))
                    .child(bar)
                    .child(
                        div()
                            .text_xs()
                            .whitespace_nowrap()
                            .text_color(rgb(self.muted))
                            .child(format!("{done}/{} done", p.states.len())),
                    ),
            );
        }
        let mut columns = div().flex().gap_4();
        for (column, color) in model::columns(board).into_iter().zip(self.colors) {
            let mut list = stack()
                .flex_1()
                .min_w_0()
                .text_xs()
                .child(div().text_color(rgb(self.muted)).child(format!(
                    "{} ({})",
                    column.title,
                    column.cards.len()
                )))
                .children(column.empty());
            for card in column.cards.iter().take(12) {
                let id = card.ticket.id.clone();
                let mut detail = id.clone();
                if let Some(parent) = card.parent {
                    detail.push_str(" · ");
                    detail.push_str(parent);
                }
                if card.unblocks > 0 {
                    detail = format!("{detail} · unblocks {}", card.unblocks);
                }
                list = list.child(
                    stack()
                        .gap_1()
                        .id(SharedString::from(id.clone()))
                        .p_2()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(color))
                        .bg(rgb(self.surface))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(self.border)))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.selected = Some(id.clone());
                            shell.navigate(Event::Pick, cx);
                        }))
                        .child(div().truncate().child(card.ticket.title.clone()))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(self.muted))
                                .truncate()
                                .child(detail),
                        ),
                );
            }
            columns = columns.child(list);
        }
        stack().gap_4().p_4().child(epics).child(columns)
    }
}

impl Shell {
    fn body(&self, t: Theme, repo: &Repository, narrow: bool, cx: &Context<Self>) -> Div {
        let mut body = div().flex().flex_1().min_h_0();
        let drawer = self.screen == State::Reading;
        if !drawer || !narrow {
            let content = match self.screen {
                State::Dashboard | State::Reading => {
                    t.dashboard(&graph::dashboard(repo, self.live.as_ref()), cx)
                }
                State::Graph => div().p_4().child(
                    self.selected
                        .as_deref()
                        .and_then(|id| repo.get(id))
                        .map_or_else(
                            || String::from("Graph"),
                            |ticket| format!("Graph · {}", ticket.title),
                        ),
                ),
                State::Questions => div().p_4().child("Questions"),
            };
            body = body.child(
                div()
                    .id(("body", self.repo))
                    .flex_1()
                    .min_w_0()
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
                pane = pane
                    .child(ticket.id.clone())
                    .child(ticket.title.clone())
                    .child(
                        div()
                            .id("ticket")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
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
                "Dashboard",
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
        let t = self.model.as_ref().map_or_else(Theme::default, |m| m.theme);
        let mut header = row().p_3().border_b_1().border_color(rgb(t.border));
        let mut body = div().flex_1();
        let mut notices = div().id("notices").max_h(px(120.)).overflow_y_scroll();
        if let Some(model) = &self.model {
            notices = notices.children(
                model
                    .notices
                    .iter()
                    .map(|n| div().px_4().py_2().child(n.clone())),
            );
            if let Some(repo) = model.repos.get(self.repo) {
                header = header.child(
                    div()
                        .flex_1()
                        .truncate()
                        .child(format!("docket · {}", model::name(&repo.root))),
                );
                body = self.body(t, repo, window.viewport_size().width < px(860.), cx);
            }
            let mut switcher = row().id("repos").overflow_x_scroll();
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
        stack()
            .size_full()
            .gap_0()
            .bg(rgb(t.background))
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
            .child(header)
            .child(notices)
            .child(body)
            .child(self.footer(t, cx))
    }
}
