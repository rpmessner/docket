use super::{Picture, Review, Shell, Theme, row, stack};
use gpui::{Div, MouseButton, ObjectFit, div, img, prelude::*, px, rgb};
use std::sync::Arc;

fn column_letters(mut column: usize) -> String {
    let mut label = String::new();
    while let Some(letter) = ('A'..='Z').nth(column % 26) {
        label.insert(0, letter);
        let Some(next) = (column / 26).checked_sub(1) else {
            break;
        };
        column = next;
    }
    label
}

const TILE: u32 = 0x0010_101b;

impl Picture {
    fn grid_preview(
        &self,
        index: usize,
        tight: bool,
        image: &super::super::Image,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let size = image.size(0);
        let wide = i32::from(size.width) > i32::from(size.height).saturating_mul(5);
        let height = px(match (tight, wide) {
            (true, true) => 24.,
            (false, false) => 42.,
            _ => 32.,
        });
        let url = self.url.clone();
        let crop = div()
            .flex_1()
            .min_w_0()
            .flex()
            .justify_center()
            .mx(px(2.))
            .overflow_hidden()
            .h(height)
            .child(
                img(Arc::clone(image))
                    .w_full()
                    .h(height)
                    .max_h(height)
                    .object_fit(if wide {
                        ObjectFit::Cover
                    } else {
                        ObjectFit::Contain
                    }),
            );
        let preview = div()
            .id(("preview", index))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .aria_label(format!("Open {} / {}", self.change, self.file()))
            .rounded(px(7.))
            .border_2()
            .border_color(rgb(TILE))
            .hover(|d| d.border_color(rgb(t.accent)))
            .focus(|d| d.border_color(rgb(0x0094_e2d5)))
            .child(crop)
            .on_click(cx.listener(move |s, _, _, cx| {
                s.show_design(Some(&url));
                cx.notify();
            }));
        Self::tile_frame(tight)
            .bg(rgb(TILE))
            .map(crate::hit!(format!("{}/{}", self.change, self.file())))
            .child(div().size_full().p(px(1.)).child(preview))
    }
}

impl Shell {
    fn column_controls(
        source: Option<&crate::machines::Source>,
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
        let arrow = |name: &'static str, icon, target: usize| {
            let state = if target == first {
                crate::kit::State::Disabled
            } else {
                crate::kit::State::Rest
            };
            let source = source.cloned();
            crate::kit::icon_button(
                t,
                name,
                name,
                icon,
                32.,
                state,
                cx.listener(move |s, _, _, cx| {
                    if let Some(source) = &source {
                        if let Some(g) = s.machines.gallery_mut(source) {
                            g.first = target;
                            cx.notify();
                        }
                    } else if let Some(r) = &mut s.inbox.design {
                        r.first_column = target;
                        cx.notify();
                    }
                }),
            )
        };
        crate::kit::group(t)
            .justify_center()
            .gap_2()
            .text_xs()
            .child(arrow(
                "Previous option",
                crate::theme::Icon::Left,
                first.saturating_sub(1),
            ))
            .child(label)
            .child(arrow(
                "Next option",
                crate::theme::Icon::Right,
                first.saturating_add(1).min(total.saturating_sub(capacity)),
            ))
    }

    fn grid_size(&self) -> (bool, usize) {
        let width = self.decision_width();
        // Include the gap in each column budget; reserve the first column for Before.
        let tight = width < 616;
        let cells = if tight {
            width.saturating_sub(52) / 104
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
            .rounded_md()
            .bg(rgb(t.chrome))
            .py_1()
            .text_center()
            .when(!tight, |r| r.child(label()))
            .child(cell().text_color(rgb(t.foreground)).child("Shared Before"));
        let mut picks = row().when(!tight, |r| r.child(label())).child(cell());
        for (column, &(i, option)) in (first..).zip(&columns) {
            let letter = column_letters(column);
            let heading = format!("{letter} · {option}");
            headings = headings.child(
                cell()
                    .text_color(rgb(t.accent))
                    .map(crate::hit!(heading.clone()))
                    .child(heading),
            );
            picks = picks.child(cell().child(self.design_option(
                review,
                option,
                i,
                Some(&letter),
                t,
                cx,
            )));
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
                    if let Some(Ok(image)) = &p.result {
                        p.grid_preview(n, tight, image, t, cx)
                    } else {
                        p.tile(n, tight, t, cx)
                    }
                } else {
                    Self::missing_picture(key.is_none(), tight, t)
                };
                line = line.child(cell().flex().child(content));
            }
            table = table.child(line);
        }
        let body = stack()
            .when(total > capacity, |b| {
                b.child(Self::column_controls(
                    review.source().as_ref(),
                    first,
                    capacity,
                    total,
                    t,
                    cx,
                ))
            })
            .child(table.child(picks));
        let mut body = Self::grid_retries(body, review, t, cx);
        for (i, option) in plain {
            body = body.child(
                row()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .pt_1()
                    .child(self.design_option(review, option, i, None, t, cx)),
            );
        }
        body
    }

    fn missing_picture(before: bool, tight: bool, t: Theme) -> Div {
        let message = if before { "No Before" } else { "—" };
        row()
            .w_full()
            .justify_center()
            .h(px(if tight { 40. } else { 50. }))
            .rounded(px(7.))
            .bg(rgb(t.well))
            .text_color(rgb(t.colors[0]))
            .map(crate::hit!(message))
            .child(message)
    }

    fn grid_retries(mut body: Div, review: &Review, t: Theme, cx: &Context<Self>) -> Div {
        let q = &review.card;
        for (n, p) in review.pictures.iter().enumerate() {
            if let Some(Err(reason)) = p.result {
                let id = q.header.id.clone();
                let source = p.source.clone();
                let url = p.url.clone();
                body = body.child(
                    row()
                        .text_xs()
                        .text_color(rgb(t.colors[2]))
                        .child(format!("Cannot load {}. {reason}.", p.file()))
                        .child(
                            crate::kit::secondary(
                                t,
                                ("retry-image", n),
                                "Retry".into(),
                                crate::kit::State::Rest,
                            )
                            .on_click(cx.listener(
                                move |s, _, _, cx| {
                                    if let Some(source) = &source {
                                        s.machines.retry_images(source, Some(&url));
                                    } else {
                                        s.load_design(&id, false, Some(&url), cx);
                                    }
                                    cx.notify();
                                },
                            )),
                        ),
                );
            }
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
        let mut tabs = crate::kit::group(t)
            .justify_center()
            .max_w_full()
            .flex_wrap();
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
                crate::viewer::segment(t, ("grid-tab", n), label, active)
                    .h(px(36.))
                    .child(
                        img(Arc::clone(image))
                            .w(px(72.))
                            .h(px(28.))
                            .object_fit(ObjectFit::Contain),
                    )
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
