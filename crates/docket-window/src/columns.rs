//! Each column scrolls in whole cards. Measure the space below the epic list
//! rather than assuming a window height or covering the last card with the bar.
use crate::{Event, Shell, model, theme::Theme};
use docket_core::graph::{Card, Dashboard};
use gpui::{Bounds, Div, Pixels, ScrollEvent, SharedString, div, prelude::*, px, rgb};

const CARD: u16 = 60;
const GAP: u16 = 8;
const HEADER: u16 = 24;
#[derive(Default)]
pub(super) struct Viewport {
    offsets: [usize; 3],
    capacity: usize,
}
fn capacity(height: usize) -> usize {
    height
        .saturating_sub(usize::from(HEADER))
        .checked_div(usize::from(CARD.saturating_add(GAP)))
        .unwrap_or(0)
        .max(1)
}
impl Viewport {
    pub(super) fn render(&self, t: Theme, board: &Dashboard<'_>, cx: &Context<Shell>) -> Div {
        let mut columns = div().size_full().flex().gap_4();
        for (index, ((column, color), offset)) in model::columns(board)
            .into_iter()
            .zip(t.colors)
            .zip(self.offsets)
            .enumerate()
        {
            let total = column.cards.len();
            let visible = self.capacity.max(1);
            let last = total.saturating_sub(visible);
            let start = offset.min(last);
            let shift = move |shell: &mut Shell, down: bool, cx: &mut Context<Shell>| {
                let next = if down {
                    start.saturating_add(1).min(last)
                } else {
                    start.saturating_sub(1)
                };
                if let Some(pos) = shell.columns.offsets.get_mut(index)
                    && *pos != next
                {
                    *pos = next;
                    cx.notify();
                }
            };
            let mut heading = div()
                .flex()
                .items_center()
                .gap_1()
                .flex_none()
                .h(px(f32::from(HEADER)))
                .text_color(rgb(t.muted))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .child(format!("{} ({total})", column.title)),
                );
            if last > 0 {
                heading = heading.child(div().text_size(px(11.)).child(format!(
                    "{}–{}",
                    start.saturating_add(1),
                    start.saturating_add(visible)
                )));
                for (label, down, enabled) in [("↑", false, start > 0), ("↓", true, start < last)]
                {
                    heading = heading.child(
                        div()
                            .id((label, index))
                            .rounded_md()
                            .px_2()
                            .bg(rgb(t.surface))
                            .child(label)
                            .when(enabled, |el| {
                                el.cursor_pointer()
                                    .text_color(rgb(t.accent))
                                    .hover(|s| s.bg(rgb(t.border)))
                                    .on_click(
                                        cx.listener(move |shell, _, _, cx| shift(shell, down, cx)),
                                    )
                            }),
                    );
                }
            }
            let lane = div()
                .flex()
                .flex_col()
                .gap(px(f32::from(GAP)))
                .flex_1()
                .min_w_0()
                .text_xs()
                .overflow_hidden()
                .on_scroll(cx.listener(move |shell, ev: &ScrollEvent, _, cx| {
                    let delta = ev.delta.pixel_delta(px(20.)).y;
                    if delta != px(0.) {
                        shift(shell, delta < px(0.), cx);
                    }
                }))
                .child(heading)
                .children(column.empty())
                .children(
                    column
                        .cards
                        .iter()
                        .skip(start)
                        .take(visible)
                        .map(|card| ticket(t, card, color, board.epics.len() > 1, cx)),
                );
            columns = columns.child(lane);
        }
        Self::measured(columns, cx)
    }
    fn measured(columns: Div, cx: &Context<Shell>) -> Div {
        div()
            .flex_1()
            .min_h(px(92.))
            .on_children_prepainted(cx.processor(|shell, bounds: Vec<Bounds<Pixels>>, _, cx| {
                if let Some(area) = bounds.first() {
                    let rows = capacity(usize::from(area.size.height));
                    if rows != shell.columns.capacity {
                        shell.columns.capacity = rows;
                        let entity = cx.entity_id();
                        cx.defer(move |app| app.notify(entity));
                    }
                }
            }))
            .child(columns)
    }
}
fn ticket(
    t: Theme,
    card: &Card<'_>,
    color: u32,
    multiple: bool,
    cx: &Context<Shell>,
) -> impl IntoElement {
    let id = card.ticket.id.clone();
    let detail = model::detail(&id, &card.blockers, card.unblocks);
    let mut line = div()
        .flex()
        .text_size(px(11.))
        .text_color(rgb(t.muted))
        .child(
            div()
                .flex_none()
                .max_w_full()
                .line_height(px(14.))
                .child(detail),
        );
    if multiple && let Some(parent) = card.parent {
        line = line.child(div().min_w_0().truncate().child(format!(" · {parent}")));
    }
    div()
        .id(SharedString::from(id.clone()))
        .flex()
        .flex_col()
        .justify_center()
        .flex_none()
        .h(px(f32::from(CARD)))
        .px_2()
        .gap_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(color))
        .bg(rgb(t.surface))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(t.border)))
        .on_click(cx.listener(move |shell, _, _, cx| {
            shell.selected = Some(id.clone());
            shell.navigate(Event::Pick, cx);
        }))
        .child(div().truncate().child(card.ticket.title.clone()))
        .child(line)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_excludes_partial_cards() {
        assert_eq!(capacity(363), 4);
        assert_eq!(capacity(364), 5);
        assert_eq!(capacity(92), 1);
    }
}
