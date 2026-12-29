use crate::{connection::Tip, theme::Theme};
use gpui::{Div, div, prelude::*, px, rgb};

#[derive(IntoElement)]
pub(super) struct Reason {
    pub(super) id: String,
    pub(super) label: &'static str,
    pub(super) content: Div,
    pub(super) explanation: String,
    pub(super) theme: Theme,
}

impl RenderOnce for Reason {
    fn render(self, w: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let Self {
            id,
            label,
            content,
            explanation,
            theme,
        } = self;
        let focus = w
            .use_keyed_state(
                gpui::SharedString::from(format!("graph-status-focus-{id}")),
                cx,
                |_, cx| cx.focus_handle().tab_stop(true),
            )
            .read(cx)
            .clone();
        let bounds = w.use_keyed_state(
            gpui::SharedString::from(format!("graph-status-bounds-{id}")),
            cx,
            |_, _| gpui::Bounds::<gpui::Pixels>::default(),
        );
        let at = *bounds.read(cx);
        let tip = focus
            .is_focused(w)
            .then(|| cx.new(|_| Tip(explanation.clone(), theme)));
        div()
            .on_children_prepainted(move |children, _, app| {
                if let Some(label) = children.first() {
                    bounds.update(app, |bounds, _| *bounds = *label);
                }
            })
            .id(gpui::SharedString::from(format!(
                "graph-status-{id}-{explanation}"
            )))
            .relative()
            .ml_auto()
            .flex_none()
            .track_focus(&focus)
            .aria_label(format!("{id} · {label}"))
            .aria_description(explanation.clone())
            .focus_visible(|s| s.bg(rgb(theme.border)))
            .child(content)
            .when_some(tip, |el, tip| {
                el.child(gpui::deferred(
                    gpui::anchored()
                        .anchor(gpui::Anchor::TopRight)
                        .attach(at, gpui::Anchor::BottomRight)
                        .offset(gpui::point(px(0.), px(4.)))
                        .child(tip),
                ))
            })
            .tooltip(move |_, cx| cx.new(|_| Tip(explanation.clone(), theme)).into())
    }
}
