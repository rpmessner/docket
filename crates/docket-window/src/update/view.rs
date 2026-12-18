use super::State;
use crate::{Shell, theme::Theme};
use gpui::{Div, KeyDownEvent, div, prelude::*, px, rgb};

fn row() -> Div {
    div().flex().items_center().gap_2()
}

impl Shell {
    pub(crate) fn update_pill(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let label = self.update.label()?;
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
                .px(px(12.))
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
                .aria_label(label.clone())
                .map(crate::hit!(label.clone()))
                .on_click(cx.listener(|shell, _, _, cx| shell.click_update_pill(cx)))
                .on_key_down(cx.listener(|shell, event: &KeyDownEvent, _, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space")
                        && !event.keystroke.modifiers.modified()
                    {
                        shell.click_update_pill(cx);
                        cx.stop_propagation();
                    }
                }))
                .child(label);
            Some(row().flex_none().ml(px(10.)).child(pill))
        } else {
            Some(
                row()
                    .flex_none()
                    .ml(px(10.))
                    .text_size(px(12.5))
                    .text_color(rgb(ink))
                    .map(crate::hit!(label.clone()))
                    .child(label),
            )
        }
    }
}
