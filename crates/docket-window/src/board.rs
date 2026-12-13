//! Keep the column headings outside the single scrolling stack of project rows.
use crate::{Event, Shell, theme::Theme};
use docket_core::graph::{
    State,
    dashboard::{Card, Dashboard, Row},
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

const COLUMN_GAP: f32 = 12.;
const CARD_GAP: f32 = 8.;
const LINE_HEIGHT: f32 = 19.;
const STRIPE_WIDTH: f32 = 3.;
const DOT_SIZE: f32 = 8.;
const BAR_MAX_FRACTION: f32 = 0.3;
const BAR_WIDTH: f32 = 160.;
const BAR_HEIGHT: f32 = 6.;

fn columns() -> Div {
    div().flex().gap(px(COLUMN_GAP))
}

fn column() -> Div {
    div().flex().flex_1().min_w_0()
}

impl Theme {
    fn color(self, state: State) -> u32 {
        let [building, ready, blocked] = self.colors;
        match state {
            State::Closed => self.closed,
            State::Building => building,
            State::Ready => ready,
            State::Blocked => blocked,
        }
    }

    pub(super) fn board(self, board: &Dashboard<'_>, shell: &Shell, cx: &Context<Shell>) -> Div {
        let scroll = &shell.scroll;
        let colors = board.headers.each_ref().map(|h| self.color(h.state));
        let mut headings = columns()
            .flex_none()
            .py_3()
            .text_xs()
            .text_color(rgb(self.muted));
        for (header, color) in board.headers.iter().zip(colors) {
            headings = headings.child(
                column()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(DOT_SIZE))
                            .flex_none()
                            .rounded_full()
                            .bg(rgb(color)),
                    )
                    .child(
                        div()
                            .truncate()
                            .child(format!("{} ({})", header.title, header.count)),
                    ),
            );
        }
        let mut rows = div()
            .id("projects")
            .track_scroll(&scroll.board)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .pb_4()
            .children(board.empty.map(|text| div().py_3().child(text)));
        for row in &board.rows {
            let mut cards = columns();
            for (cell, color) in row.cells.iter().zip(colors) {
                cards =
                    cards.child(
                        column()
                            .flex_col()
                            .gap(px(CARD_GAP))
                            .children(
                                cell.cards
                                    .iter()
                                    .map(|card| self.card(card, color, shell, cx)),
                            )
                            .children(cell.note.clone().map(|text| {
                                div().text_xs().text_color(rgb(self.muted)).child(text)
                            })),
                    );
            }
            rows = rows.child(
                div()
                    .border_t_1()
                    .border_color(rgb(self.border))
                    .pb_3()
                    .child(self.project(row, colors, cx))
                    .child(cards),
            );
        }
        if let Some(text) = &board.finished {
            rows = rows.child(
                div()
                    .id("finished")
                    .track_scroll(&scroll.finished)
                    .overflow_x_scroll()
                    .whitespace_nowrap()
                    .text_xs()
                    .text_color(rgb(self.muted))
                    .py_2()
                    .child(text.clone()),
            );
        }
        div()
            .flex()
            .flex_col()
            .size_full()
            .px_4()
            .child(headings)
            .child(rows)
    }

    fn project(self, row: &Row<'_>, colors: [u32; 4], cx: &Context<Shell>) -> Div {
        let mut bar = div()
            .flex()
            .h(px(BAR_HEIGHT))
            .w(px(BAR_WIDTH))
            .max_w(gpui::relative(BAR_MAX_FRACTION))
            .rounded_full()
            .overflow_hidden();
        for (cell, color) in row.cells.iter().zip(colors).rev() {
            bar = bar.child(
                div()
                    .h_full()
                    .flex_basis(px(0.))
                    .flex_grow(f32::from(u16::try_from(cell.count).unwrap_or(u16::MAX)))
                    .bg(rgb(color)),
            );
        }
        let title = div().min_w_0().truncate().child(row.title.to_owned());
        let mut heading = columns().py_2().items_center();
        if let Some(id) = row.epic_id {
            let id = id.to_owned();
            heading = heading.child(
                title
                    .id(SharedString::from(id.clone()))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(self.accent)))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.activate(Event::ShowGraph, Some(id.clone()), cx);
                    })),
            );
        } else {
            heading = heading.child(title);
        }
        heading.child(bar).child(
            div()
                .flex_none()
                .text_xs()
                .text_color(rgb(self.muted))
                .whitespace_nowrap()
                .child(row.progress.clone()),
        )
    }

    fn card(
        self,
        card: &Card<'_>,
        color: u32,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let id = card.ticket.id.clone();
        div()
            .id(SharedString::from(id.clone()))
            .rounded_md()
            .bg(rgb(self.surface))
            .border_l(px(STRIPE_WIDTH))
            .border_color(rgb(color))
            .px_2()
            .py_2()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(self.border)))
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.activate(Event::Pick, Some(id.clone()), cx);
            }))
            .child(
                div()
                    .truncate()
                    .line_height(px(LINE_HEIGHT))
                    .child(card.ticket.title.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(self.metadata(card)))
                    .children(shell.go_marker(&card.ticket.id, self))
                    .children(shell.badge(&card.ticket.id, self, cx)),
            )
    }

    fn metadata(self, card: &Card<'_>) -> Div {
        let id = card.ticket.id.clone();
        let full = card.detail.clone();
        let compact = card.compact.clone();
        div()
            .text_xs()
            .line_height(px(LINE_HEIGHT))
            .text_color(rgb(self.muted))
            .child(
                gpui::container_query(move |size, window, _| {
                    let style = window.text_style();
                    let font_size = style.font_size.to_pixels(window.rem_size());
                    let text = std::iter::once(full)
                        .chain(compact)
                        .find(|text| {
                            let run = style.to_run(text.len());
                            window
                                .text_system()
                                .layout_line(text.clone(), font_size, &[run], None)
                                .width
                                <= size.width
                        })
                        .unwrap_or(id);
                    div().w_full().truncate().child(text)
                })
                .h(px(LINE_HEIGHT)),
            )
    }
}
