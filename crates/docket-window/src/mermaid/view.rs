use gpui::{
    AnyElement, Div, FontFeatures, FontWeight, ListHorizontalSizingBehavior, ObjectFit, Pixels,
    RenderImage, Role, ScrollHandle, canvas, div, img, prelude::*, px, rgb, uniform_list,
};
use std::sync::Arc;

use super::{Drawing, Event, Preview, Reader, Source, State};
use crate::{
    Shell,
    theme::{Icon, Theme},
};

impl Reader {
    pub(crate) fn card(
        &self,
        index: usize,
        theme: Theme,
        scroll: &ScrollHandle,
        cx: &Context<Shell>,
        source: impl FnOnce() -> Div,
    ) -> Div {
        let Some(preview) = self.previews.get(&index) else {
            return source();
        };
        let parse_error = preview.phase == State::ParseError;
        let [warning, _, error] = theme.colors;
        let content = match (&preview.drawing, preview.phase) {
            (Some(Drawing::Ready(image)), State::Drawn) => diagram(image, index),
            (Some(Drawing::ParseError(message)), State::ParseError) => status(
                "ⓘ",
                "Couldn’t read this Mermaid diagram",
                Some(message),
                error,
                error,
                theme,
            )
            .into_any_element(),
            (_, State::TooLarge) => status(
                "ⓘ",
                "Diagram is too large to draw",
                Some("Split it into smaller diagrams to preview them."),
                warning,
                theme.foreground,
                theme,
            )
            .into_any_element(),
            (_, State::Stopped) => status(
                "ⓘ",
                "Drawing stopped",
                None,
                theme.muted,
                theme.foreground,
                theme,
            )
            .into_any_element(),
            _ => status(
                "◌",
                "Drawing diagram…",
                Some("You can keep reading."),
                theme.accent,
                theme.foreground,
                theme,
            )
            .into_any_element(),
        };
        let edge = theme.wash(theme.foreground, 22);
        let card = div()
            .relative()
            .overflow_hidden()
            .rounded_md()
            .border_1()
            .border_color(rgb(edge))
            .bg(rgb(theme.well))
            .child(content)
            .children(anchor(preview, index, scroll.clone(), cx));
        let card = card.when(!parse_error, |card| {
            card.child(
                div()
                    .id(("mermaid-code", index))
                    .role(Role::Button)
                    .aria_label("Mermaid code")
                    .aria_expanded(preview.code_open)
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .border_t_1()
                    .border_color(rgb(edge))
                    .bg(rgb(theme.chrome))
                    .text_color(rgb(theme.accent))
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_1()
                    .hover(|d| d.bg(rgb(theme.surface)))
                    .focus_visible(|d| d.bg(rgb(theme.border)))
                    .map(crate::hit!(format!("Mermaid code {index}")))
                    .child(
                        if preview.code_open {
                            Icon::Down
                        } else {
                            Icon::Right
                        }
                        .draw(12., theme.accent),
                    )
                    .child("Mermaid code")
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        if let Some(preview) = shell.mermaid.previews.get_mut(&index)
                            && preview.apply(Event::Toggle)
                        {
                            shell.handled_release = true;
                            cx.notify();
                        }
                    })),
            )
        });
        card.when(parse_error || preview.code_open, |card| {
            card.child(
                div()
                    .border_t_1()
                    .border_color(rgb(edge))
                    .map(crate::hit!(format!("Mermaid source {index}")))
                    .child(source()),
            )
        })
    }
}

fn anchor(
    preview: &Preview,
    index: usize,
    scroll: ScrollHandle,
    cx: &Context<Shell>,
) -> Option<impl IntoElement> {
    let phase = preview.phase;
    let measured = preview.measured;
    let source = Arc::clone(preview.source.as_ref()?);
    if phase != State::Drawing && !measured.is_some_and(|(previous, _)| previous == State::Drawing)
    {
        return None;
    }
    let shell = cx.weak_entity();
    Some(
        canvas(
            move |bounds, window, cx| {
                window.defer(cx, move |window, cx| {
                    let alive = shell.update(cx, |shell, _| {
                        let Some(current) = shell.mermaid.previews.get_mut(&index) else {
                            return false;
                        };
                        if current.phase != phase
                            || current.measured != measured
                            || !current
                                .source
                                .as_ref()
                                .is_some_and(|s| Arc::ptr_eq(s, &source))
                        {
                            return false;
                        }
                        current.measured = Some((phase, bounds));
                        true
                    });
                    let Ok(true) = alive else { return };
                    let Some((previous_phase, previous_bounds)) = measured else {
                        return;
                    };
                    let mut offset = scroll.offset();
                    let original = u32::from(offset.y.abs());
                    let old = u32::from(previous_bounds.size.height);
                    let new = u32::from(bounds.size.height);
                    if phase != previous_phase
                        && old != new
                        && offset.y < px(0.)
                        && previous_bounds.bottom() <= scroll.bounds().top()
                    {
                        let anchored = original.saturating_add(new).saturating_sub(old);
                        let y = i32::try_from(anchored).unwrap_or(i32::MAX).saturating_neg();
                        offset.y = Pixels::from(f64::from(y));
                        scroll.set_offset(offset);
                        window.refresh();
                    }
                });
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0(),
    )
}

fn diagram(image: &Arc<RenderImage>, index: usize) -> AnyElement {
    let device = image.size(0);
    let size = device.to_pixels(1.);
    let min_width = u32::from(device.width).saturating_mul(4).saturating_div(5);
    div()
        .id(("mermaid-pan", index))
        .overflow_x_scroll()
        .map(crate::hit!(format!("Mermaid diagram {index}")))
        .child(
            img(Arc::clone(image))
                .w(size.width)
                .max_w_full()
                .min_w(Pixels::from(f64::from(min_width)))
                .h(size.height)
                .mx_auto()
                .object_fit(ObjectFit::Contain),
        )
        .into_any_element()
}

impl Source {
    pub(crate) fn view(&self, index: usize, mono: &'static str, cx: &Context<Shell>) -> Div {
        let area = div()
            .font_family(mono)
            .font_features(FontFeatures::disable_ligatures());
        let pane = crate::selection::Pane::Reader;
        let Some(rows) = self.rows.as_ref() else {
            let code = self.text.strip_suffix('\n').unwrap_or(&self.text);
            return area.p_2().child(pane.plain(cx, code.to_owned()));
        };
        let text = Arc::clone(&self.text);
        let rows = Arc::clone(rows);
        let (count, widest) = (rows.ranges.len(), rows.widest);
        area.py_2().child(
            uniform_list(
                ("mermaid-source", index),
                count,
                cx.processor(move |_, range: std::ops::Range<usize>, _, cx| {
                    range
                        .filter_map(|i| {
                            let line = text.get(rows.ranges.get(i)?.clone())?;
                            Some(
                                div()
                                    .h(px(20.))
                                    .px_2()
                                    .whitespace_nowrap()
                                    .child(pane.plain(cx, line.to_owned())),
                            )
                        })
                        .collect()
                }),
            )
            .h(px(216.))
            .w_full()
            .with_width_from_item(Some(widest))
            .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained),
        )
    }
}

fn status(
    icon: &'static str,
    title: &'static str,
    detail: Option<&str>,
    hue: u32,
    title_color: u32,
    t: Theme,
) -> Div {
    div()
        .flex()
        .gap_2()
        .p_3()
        .map(crate::hit!(title))
        .child(div().text_color(rgb(hue)).child(icon))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_color(rgb(title_color))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .children(detail.map(|detail| {
                    div()
                        .text_sm()
                        .text_color(rgb(t.muted))
                        .child(detail.to_owned())
                })),
        )
}
