//! Keep the copy target in the tab order even when the pointer is elsewhere.
use crate::theme::Theme;
use gpui::{App, Div, IntoElement, SharedString, Stateful, Window, div, prelude::*, rgb};

#[derive(IntoElement)]
struct Number {
    id: String,
    presentation: Presentation,
    theme: Theme,
}

enum Presentation {
    Inline { selected: bool },
    ListOverlay,
}

pub(crate) fn list_overlay(line: Div, id: &str, theme: Theme) -> Div {
    line.relative().child(Number {
        id: id.to_owned(),
        presentation: Presentation::ListOverlay,
        theme,
    })
}

pub(crate) fn reveal(row: Stateful<Div>, id: &str, selected: bool, theme: Theme) -> Stateful<Div> {
    if id.is_empty() || id == crate::board::UNASSIGNED {
        return row;
    }
    row.group("ticket-number").child(Number {
        id: id.to_owned(),
        presentation: Presentation::Inline { selected },
        theme,
    })
}

pub(crate) fn line(content: Div, id: &str, t: Theme) -> Div {
    named_line(content, id, id, t)
}

pub(crate) fn named_line(content: Div, source: &str, id: &str, t: Theme) -> Div {
    let row = div()
        .id(SharedString::from(format!("number-{source}-{id}")))
        .flex()
        .items_center()
        .gap_2()
        .child(content.flex_1().min_w_0());
    div().child(reveal(row, id, false, t))
}

impl RenderOnce for Number {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let t = self.theme;
        let copied = w.use_state(cx, |_, _| false);
        let label = if *copied.read(cx) {
            "Copied"
        } else {
            "Copy number"
        };
        let reset = copied.clone();
        let value = id.clone();
        #[cfg(test)]
        let hit = format!("{label} {id}");
        let copy = move |cx: &mut App| {
            docket_platform::copy_text(cx, &value);
            copied.update(cx, |done, cx| {
                *done = true;
                cx.notify();
            });
            cx.stop_propagation();
        };
        let key = copy.clone();
        div()
            .id(SharedString::from(format!("copy-number-{id}")))
            .flex()
            .items_center()
            .justify_end()
            .flex_none()
            .gap_2()
            .text_xs()
            .min_w_0()
            .text_color(rgb(t.muted))
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .tab_index(1)
            .when(
                matches!(self.presentation, Presentation::ListOverlay),
                |d| {
                    // Keep both button borders inside the clipped second line.
                    d.absolute()
                        .inset_0()
                        .bg(rgb(t.surface))
                        .line_height(gpui::px(16.))
                        .map(crate::hit!(format!("List parent {id}")))
                },
            )
            .when(
                !matches!(self.presentation, Presentation::Inline { selected: true }),
                |d| {
                    d.opacity(0.)
                        .group_hover("ticket-number", |d| d.opacity(1.))
                },
            )
            .focus(|d| d.opacity(1.).text_color(rgb(t.accent)))
            .child(div().min_w_0().truncate().child(id))
            .child(
                div()
                    .id("copy-ticket")
                    .map(crate::hit!(hit))
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| copy(cx))
                    .flex_none()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(t.border))
                    .px_1()
                    .text_color(rgb(t.accent))
                    .child(label),
            )
            .on_hover(move |over, _, cx| {
                if !over {
                    reset.update(cx, |done, cx| {
                        *done = false;
                        cx.notify();
                    });
                }
            })
            .on_key_down(move |e, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") && !e.is_held {
                    key(cx);
                }
            })
    }
}
