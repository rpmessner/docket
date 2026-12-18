use super::{Number, Presentation, Theme};
use gpui::{
    App, AvailableSpace, IntoElement, Pixels, Window, canvas, div, point, prelude::*, size,
};

#[derive(IntoElement)]
pub(super) struct Reveal {
    pub id_len: usize,
    pub prefix: String,
    pub name: String,
    pub parent: String,
    pub theme: Theme,
}

// Measure in the metadata line's font. The selectable line stays a single text
// run; the hover target starts immediately after the ticket number and dot.
fn width(w: &Window, cx: &App, text: &str) -> u32 {
    let text = text.lines().next().unwrap_or_default();
    let mut style = w.text_style();
    style.font_family = crate::theme::ui_font(cx).into();
    u32::from(
        w.text_system()
            .shape_line(
                text.to_owned().into(),
                style.font_size.to_pixels(w.rem_size()),
                &[style.to_run(text.len())],
                None,
            )
            .width
            .ceil(),
    )
}

fn prefix_width(w: &Window, cx: &App, prefix: &str, id_len: usize) -> u32 {
    let mut ui_style = w.text_style();
    ui_style.font_family = crate::theme::ui_font(cx).into();
    let mut id_style = ui_style.clone();
    id_style.font_family = crate::theme::mono(cx).into();
    let tail_len = prefix.len().saturating_sub(id_len);
    let runs = [id_style.to_run(id_len), ui_style.to_run(tail_len)];
    u32::from(
        w.text_system()
            .shape_line(
                prefix.to_owned().into(),
                ui_style.font_size.to_pixels(w.rem_size()),
                &runs,
                None,
            )
            .width
            .ceil(),
    )
}

impl RenderOnce for Reveal {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let hovered = w.use_state(cx, |_, _| false);
        let focus = w
            .use_state(cx, |_, cx| cx.focus_handle().tab_stop(true).tab_index(1))
            .read(cx)
            .clone();
        canvas(
            move |bounds, w, cx| {
                let prefix = prefix_width(w, cx, &self.prefix, self.id_len);
                let available = u32::from(bounds.size.width);
                let suffix = available.saturating_sub(prefix);
                let mut area = div()
                    .id("list-epic")
                    .font_family(crate::theme::ui_font(cx))
                    .h(bounds.size.height);
                let (left, span) = if *hovered.read(cx) || focus.is_focused(w) {
                    let parent = width(w, cx, &self.parent);
                    // Full: 8 gap + 8 padding + 2 border. Compact: 4 gap + 14 icon + 4 padding + 2 border.
                    let compact = parent
                        .saturating_add(width(w, cx, "Copy number"))
                        .saturating_add(18)
                        > suffix;
                    let whole = compact && parent.saturating_add(24) > suffix;
                    area = area.child(Number {
                        id: self.parent,
                        theme: self.theme,
                        presentation: Presentation::ListOverlay { compact, focus },
                    });
                    if whole {
                        (0, available)
                    } else {
                        (prefix, suffix)
                    }
                } else {
                    area = area
                        .track_focus(&focus)
                        .tab_stop(true)
                        .tab_index(1)
                        .focus(|d| d.opacity(1.))
                        .map(crate::hit!(format!("Epic name {}", self.parent)));
                    (prefix, suffix.min(width(w, cx, &self.name)))
                };
                let span = Pixels::from(f64::from(span));
                let x = u32::from(bounds.left()).saturating_add(left);
                let mut target = area
                    .w(span)
                    .on_hover(move |over, _, cx| {
                        hovered.update(cx, |active, cx| {
                            if *active != *over {
                                *active = *over;
                                cx.notify();
                            }
                        });
                    })
                    .into_any_element();
                target.prepaint_as_root(
                    point(Pixels::from(f64::from(x)), bounds.top()),
                    size(
                        AvailableSpace::Definite(span),
                        AvailableSpace::Definite(bounds.size.height),
                    ),
                    w,
                    cx,
                );
                target
            },
            |_, mut target, w, cx| target.paint(w, cx),
        )
        .absolute()
        .inset_0()
    }
}
