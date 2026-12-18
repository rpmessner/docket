use super::{Shell, Theme, model, row, stack};
use crate::{kit, theme::Icon};
use docket_core::onboarding::{self, Request};
use gpui::{Div, div, prelude::*, px, rgb};

pub(super) fn top_bar_divider(t: Theme) -> Div {
    div()
        .relative()
        .flex_none()
        .w(px(1.))
        .h(px(20.))
        .mx(px(6.))
        .bg(rgb(t.border))
        .map(crate::hit!("request divider"))
}

impl Shell {
    pub(super) fn request_button(
        t: Theme,
        index: usize,
        request: &Request,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let shown = request.clone();
        let label = format!("Review {}", model::name(&request.root));
        kit::secondary_with_icon(t, ("request", index), Icon::Plus, label, kit::State::Rest)
            .max_w(px(210.))
            .flex_none()
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.review = Some(shown.clone());
                shell.review_error = None;
                cx.notify();
            }))
    }

    pub(super) fn request_detail(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let shown = self.review.as_ref()?;
        let action = |label: &'static str, add: bool| {
            let request = shown.clone();
            t.button(label, label.into(), add)
                .on_click(cx.listener(move |shell, _, _, cx| {
                    let Some(model) = &shell.model else { return };
                    let result = docket_platform::data_dir().and_then(|dir| {
                        onboarding::decide(&dir, &model.config_path, &request, add)
                    });
                    match result {
                        Ok(()) => shell.review = None,
                        Err(e) => {
                            shell.review_error = Some(format!("Could not save the decision: {e}"));
                        }
                    }
                    cx.notify();
                }))
        };
        let close = t
            .button("later", "Not now".into(), false)
            .on_click(cx.listener(|shell, _, _, cx| {
                shell.review = None;
                cx.notify();
            }));
        let summary = format!(
            "Repo request from {}  ·  Prefix: {}  ·  Tickets: {}",
            shown.requester, shown.prefix, shown.tickets
        );
        let path = div()
            .id("request-path")
            .overflow_x_scroll()
            .on_scroll(docket_platform::keep_horizontal_scroll)
            .whitespace_nowrap()
            .text_color(rgb(t.foreground))
            .child(shown.root.display().to_string());
        let explanation =
            "Add saves this path in your config and loads tickets, questions and pull requests.";
        let actions = row()
            .child(action("Add", true))
            .child(action("Decline", false))
            .child(close);
        Some(
            stack()
                .p_4()
                .border_b_1()
                .border_color(rgb(t.border))
                .child(summary)
                .child(path)
                .child(explanation)
                .children(self.review_error.clone())
                .child(actions),
        )
    }
}
