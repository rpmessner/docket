use crate::{Event, Shell, State, model};
use docket_core::{
    Repository,
    graph::{self, State as Status},
};
use gpui::{Div, SharedString, Window, div, prelude::*, px, rgb};

const ACCENT: u32 = 0x0089_b4fa;
const BORDER: u32 = 0x0045_475a;
const MUTED: u32 = 0x00ba_c2de;
const SURFACE: u32 = 0x0031_3244;
const COLORS: [u32; 3] = [0x00f9_e2af, 0x00a6_e3a1, 0x00f3_8ba8];

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}
fn button(label: String, active: bool) -> gpui::Stateful<Div> {
    div()
        .id(SharedString::from(label.clone()))
        .rounded_md()
        .px_3()
        .py_1()
        .cursor_pointer()
        .bg(rgb(if active { ACCENT } else { SURFACE }))
        .text_color(rgb(if active { 0x001e_1e2e } else { 0x00cd_d6f4 }))
        .hover(|s| s.bg(rgb(BORDER)).text_color(rgb(0x00cd_d6f4)))
        .child(label)
}
fn progress(states: &[Status]) -> (Div, usize) {
    let mut bar = row()
        .gap_0()
        .h(px(8.))
        .w(px(260.))
        .rounded_md()
        .overflow_hidden();
    let mut done = 0;
    for (index, color) in std::iter::once(0x006c_7086).chain(COLORS).enumerate() {
        let count = states
            .iter()
            .filter(|s| match s {
                Status::Closed => index == 0,
                Status::Building => index == 1,
                Status::Ready => index == 2,
                Status::Blocked => index == 3,
            })
            .count();
        if index == 0 {
            done = count;
        }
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
    (bar, done)
}
fn dashboard(repo: &Repository, cx: &Context<Shell>) -> Div {
    let board = graph::dashboard(repo, None);
    let mut epics = stack();
    for p in &board.epics {
        let (bar, done) = progress(&p.states);
        let title = p.epic.title.clone();
        epics = epics.child(
            row()
                .id(SharedString::from(p.epic.id.clone()))
                .cursor_pointer()
                .hover(|s| s.text_color(rgb(ACCENT)))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.navigate(Event::ShowGraph, cx);
                    shell.selected = Some(title.clone());
                }))
                .child(div().w(px(360.)).truncate().child(p.epic.title.clone()))
                .child(bar)
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child(format!("{done}/{} done", p.states.len())),
                ),
        );
    }
    let mut columns = div().flex().gap_4();
    for (column, color) in model::columns(&board).into_iter().zip(COLORS) {
        let mut list = stack()
            .flex_1()
            .min_w_0()
            .text_xs()
            .child(div().text_color(rgb(MUTED)).child(format!(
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
                    .bg(rgb(SURFACE))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(BORDER)))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.selected = Some(id.clone());
                        shell.navigate(Event::Pick, cx);
                    }))
                    .child(div().truncate().child(card.ticket.title.clone()))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(MUTED))
                            .truncate()
                            .child(detail),
                    ),
            );
        }
        columns = columns.child(list);
    }
    stack().gap_4().p_4().child(epics).child(columns)
}
impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut header = row().p_3().border_b_1().border_color(rgb(BORDER));
        let mut body = div().flex().flex_1().min_h_0();
        let mut notices = div();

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
                        .child(format!("docket · {}", model::name(&repo.root))),
                );
                let drawer = self.screen == State::Reading;
                if !drawer || window.viewport_size().width >= px(860.) {
                    let content = match self.screen {
                        State::Dashboard | State::Reading => dashboard(repo, cx),
                        State::Graph => div().p_4().child(
                            self.selected
                                .clone()
                                .unwrap_or_else(|| String::from("Graph")),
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
                        .when(window.viewport_size().width < px(860.), Styled::w_full)
                        .bg(rgb(SURFACE))
                        .p_4()
                        .child(button("Close".into(), false).on_click(
                            cx.listener(|shell, _, _, cx| shell.navigate(Event::Close, cx)),
                        ));
                    if let Some(ticket) = self.selected.as_deref().and_then(|id| repo.get(id)) {
                        pane = pane
                            .child(ticket.id.clone())
                            .child(ticket.title.clone())
                            .child(
                                div()
                                    .id("ticket")
                                    .flex_1()
                                    .overflow_y_scroll()
                                    .child(ticket.body.clone()),
                            );
                    } else {
                        pane = pane.child("Pick a ticket to read it here.");
                    }
                    body = body.child(pane);
                }
            }
            for (index, repo) in model.repos.iter().enumerate() {
                header = header.child(
                    button(model::name(&repo.root), index == self.repo).on_click(cx.listener(
                        move |shell, _, _, cx| {
                            shell.repo = index;
                            shell.navigate(Event::Switch, cx);
                        },
                    )),
                );
            }
        } else {
            body = body.children(model::loading(self.started.elapsed()));
        }
        let footer = self.footer(cx);
        stack()
            .size_full()
            .gap_0()
            .bg(rgb(0x001e_1e2e))
            .text_color(rgb(0x00cd_d6f4))
            .text_size(px(13.))
            .child(header)
            .child(notices)
            .child(body)
            .child(footer)
    }
}
impl Shell {
    fn footer(&self, cx: &Context<Self>) -> Div {
        let mut footer = row().px_4().py_2().border_t_1().border_color(rgb(BORDER));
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
                button(label.into(), active)
                    .on_click(cx.listener(move |shell, _, _, cx| shell.navigate(event, cx))),
            );
        }
        footer
    }
}
