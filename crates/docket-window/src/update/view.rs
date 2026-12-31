use super::State;
use crate::{Shell, theme::Theme};
use gpui::{Div, KeyDownEvent, div, prelude::*, px, rgb};

fn row() -> Div {
    div().flex().items_center().gap_2()
}

impl Shell {
    pub(crate) fn update_pill(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        self.render_update_pill(t, false, cx)
    }

    pub(crate) fn update_pill_in_header(
        &self,
        t: Theme,
        compact: bool,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.render_update_pill(t, compact, cx).map(Styled::ml_0)
    }

    fn render_update_pill(&self, t: Theme, compact: bool, cx: &Context<Self>) -> Option<Div> {
        let label = self.update.label()?;
        let text = if compact {
            match self.update.state {
                State::Aged | State::Urgent => "Relaunch to update",
                State::Failed => "Update retrying…",
                State::Saving => "Saving draft…",
                State::None | State::Fresh | State::Relaunching => &label,
            }
        } else {
            &label
        }
        .to_owned();
        let tip = label.clone();
        let [amber, green, red] = t.colors;
        let ink = match self.update.state {
            State::None => return None,
            State::Fresh => green,
            State::Aged => amber,
            State::Urgent | State::Failed => red,
            State::Saving | State::Relaunching => t.accent,
        };
        let filled = matches!(self.update.state, State::Aged | State::Urgent);
        if self.update.clickable() {
            let pill = t
                .pill(ink)
                .id("update-pill")
                .h(px(28.))
                .px(px(if compact { 7. } else { 12. }))
                .rounded(px(14.))
                .text_size(px(12.5))
                .border_1()
                .border_color(rgb(ink))
                .when(filled, |b| b.bg(rgb(ink)).text_color(rgb(t.on(ink))))
                .cursor_pointer()
                .when_some(self.update.focus.as_ref(), InteractiveElement::track_focus)
                .tab_stop(true)
                .focus_visible(|s| crate::kit::ring(s, t))
                .role(gpui::Role::Button)
                .map(crate::hit!(label.clone()))
                .aria_label(label)
                .on_click(cx.listener(|shell, _, _, cx| shell.click_update_pill(cx)))
                .on_key_down(cx.listener(|shell, event: &KeyDownEvent, _, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space")
                        && !event.keystroke.modifiers.modified()
                    {
                        shell.click_update_pill(cx);
                        cx.stop_propagation();
                    }
                }))
                .when(compact, |pill| {
                    pill.tooltip(move |_, cx| {
                        cx.new(|_| crate::connection::Tip(tip.clone(), t)).into()
                    })
                })
                .child(text);
            Some(row().flex_none().ml(px(10.)).child(pill))
        } else {
            Some(
                row()
                    .flex_none()
                    .ml(px(10.))
                    .text_size(px(12.5))
                    .text_color(rgb(ink))
                    .map(crate::hit!(label.clone()))
                    .child(text)
                    .when(compact, |pill| {
                        div().child(pill.id("update-status").tooltip(move |_, cx| {
                            cx.new(|_| crate::connection::Tip(tip.clone(), t)).into()
                        }))
                    }),
            )
        }
    }
}
