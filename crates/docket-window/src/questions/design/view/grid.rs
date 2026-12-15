use super::{Picture, Review, Shell, Theme, row, stack};
use gpui::{Div, MouseButton, ObjectFit, div, img, prelude::*, px, rgb};
use std::sync::Arc;

impl Shell {
    fn column_controls(
        first: usize,
        capacity: usize,
        total: usize,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let end = first.saturating_add(capacity);
        let label = if capacity == 1 {
            format!("Option {} of {total}", first.saturating_add(1))
        } else {
            format!("Options {}–{end} of {total}", first.saturating_add(1))
        };
        let arrow = |label: &'static str, target: usize| {
            t.compact_button(label, label.into(), false)
                .when(target == first, |b| b.opacity(0.45).cursor_default())
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some(r) = &mut s.inbox.design {
                        r.first_column = target;
                        cx.notify();
                    }
                }))
        };
        row()
            .justify_end()
            .text_xs()
            .child(arrow("←", first.saturating_sub(1)))
            .child(label)
            .child(arrow(
                "→",
                first.saturating_add(1).min(total.saturating_sub(capacity)),
            ))
    }

    fn grid_size(&self) -> (bool, usize) {
        let width = u32::from(self.size.width).saturating_sub(if self.split_visible() {
            self.ticket_width()
        } else {
            0
        });
        // Tight: reserve 60px of card chrome; each picture needs 82px + 8px gap.
        // Larger panes also reserve 84px for change names and use 110px pictures.
        let tight = width < 616;
        let cells = if tight {
            width.saturating_sub(52) / 90
        } else {
            width.saturating_sub(144) / 118
        };
        (
            tight,
            usize::try_from(cells.saturating_sub(1)).map_or(1, |n| n.max(1)),
        )
    }

    pub(super) fn design_grid(&self, review: &Review, t: Theme, cx: &Context<Self>) -> Div {
        let q = &review.card;
        let (columns, plain): (Vec<_>, Vec<_>) = q
            .header
            .options
            .iter()
            .enumerate()
            .partition(|(_, option)| review.pictures.iter().any(|p| &p.option == *option));
        let mut changes = Vec::new();
        for p in &review.pictures {
            if !changes.contains(&p.change) {
                changes.push(p.change.clone());
            }
        }
        let (tight, capacity) = self.grid_size();
        let total = columns.len();
        let first = review.first_column.min(total.saturating_sub(capacity));
        let columns: Vec<_> = columns.into_iter().skip(first).take(capacity).collect();
        let label = || div().w(px(84.)).flex_none().text_xs();
        let cell = || div().flex_1().min_w_0().text_xs();
        let mut headings = row()
            .when(!tight, |r| r.child(label()))
            .child(cell().text_color(rgb(t.identity)).child("Shared Before"));
        let mut picks = row().when(!tight, |r| r.child(label())).child(cell());
        for &(i, option) in &columns {
            headings = headings.child(
                cell()
                    .text_color(rgb(t.accent))
                    .child(format!("After · {option}")),
            );
            picks = picks.child(cell().child(self.design_option(review, option, i, t, cx)));
        }
        let mut table = stack()
            .border_t_1()
            .border_color(rgb(t.border))
            .pt_1()
            .child(headings);
        for change in changes {
            if tight {
                table = table.child(div().text_xs().child(change.clone()));
            }
            let mut line = row().when(!tight, |r| r.child(label().child(change.clone())));
            for key in std::iter::once(None).chain(columns.iter().map(|(_, option)| Some(*option)))
            {
                let picture = review.pictures.iter().enumerate().find(|(_, p)| {
                    p.change == change
                        && key.map_or(p.shared, |option| !p.shared && &p.option == option)
                });
                let content = if let Some((n, p)) = picture {
                    p.tile(n, tight, t, cx)
                } else {
                    let message = if key.is_none() { "No Before" } else { "—" };
                    row()
                        .w_full()
                        .justify_center()
                        .h(px(if tight { 40. } else { 50. }))
                        .rounded(px(7.))
                        .bg(rgb(t.well))
                        .text_color(rgb(t.colors[0]))
                        .map(crate::hit!(message))
                        .child(message)
                };
                line = line.child(cell().flex().child(content));
            }
            table = table.child(line);
        }
        let mut body = stack()
            .when(total > capacity, |b| {
                b.child(Self::column_controls(first, capacity, total, t, cx))
            })
            .child(table.child(picks));
        for (n, p) in review.pictures.iter().enumerate() {
            if let Some(Err(reason)) = p.result {
                let id = q.header.id.clone();
                let url = p.url.clone();
                body = body.child(
                    row()
                        .text_xs()
                        .text_color(rgb(t.colors[2]))
                        .child(format!("Cannot load {}. {reason}.", p.file()))
                        .child(
                            t.compact_button(("retry-image", n), "Retry".into(), false)
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.load_design(&id, false, Some(&url), cx);
                                    cx.notify();
                                })),
                        ),
                );
            }
        }
        for (i, option) in plain {
            body = body.child(
                row()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .pt_1()
                    .child(self.design_option(review, option, i, t, cx)),
            );
        }
        body
    }

    pub(super) fn grid_tabs(
        &self,
        review: &Review,
        current: &Picture,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let mut tabs = row().flex_wrap();
        let mut choices: Vec<_> = review
            .pictures
            .iter()
            .enumerate()
            .filter(|(_, p)| p.change == current.change && (!p.shared || !self.showing_pairs()))
            .collect();
        choices.sort_by_key(|(_, p)| !p.shared);
        for (n, p) in choices {
            let Some(Ok(image)) = &p.result else { continue };
            let label = if p.shared {
                "Shared Before".to_owned()
            } else {
                p.option.clone()
            };
            let active = if self.showing_pairs() {
                self.viewer.as_ref().and_then(|v| v.grid_option.as_ref()) == Some(&p.option)
            } else {
                p.url == current.url
            };
            let url = p.url.clone();
            tabs = tabs.child(
                row()
                    .id(("grid-tab", n))
                    .gap_1()
                    .p_1()
                    .rounded(px(7.))
                    .cursor_pointer()
                    .bg(rgb(t.surface))
                    .border_1()
                    .border_color(rgb(if active { t.accent } else { t.border }))
                    .text_color(rgb(if active { t.accent } else { t.foreground }))
                    .text_xs()
                    .map(crate::hit!(label.clone()))
                    .child(
                        img(Arc::clone(image))
                            .w(px(72.))
                            .h(px(28.))
                            .object_fit(ObjectFit::Contain),
                    )
                    .child(label)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.show_design(Some(&url));
                        cx.notify();
                    })),
            );
        }
        tabs
    }
}
