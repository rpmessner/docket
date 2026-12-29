use super::{FILTERS, Overview};
use crate::{
    Shell, kit,
    theme::{Icon, Theme},
};
use gpui::{
    Bounds, Div, FocusHandle, KeyDownEvent, MouseDownEvent, Pixels, Window, canvas, div,
    prelude::*, px, rgb,
};

#[derive(Clone, Default)]
pub(super) struct Picker {
    focus: Option<FocusHandle>,
    active: Option<usize>,
    trigger: Option<Bounds<Pixels>>,
}

impl Overview {
    pub(crate) fn prepare_picker(&mut self, visible: bool, w: &Window, cx: &Context<Shell>) {
        if !visible {
            self.picker.active = None;
            return;
        }
        let focus = self
            .picker
            .focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        if !focus.is_focused(w) {
            self.picker.active = None;
        }
    }

    pub(crate) fn map_bar(&self, t: Theme, cx: &Context<Shell>) -> Div {
        let open = self.picker.active.is_some();
        let trigger = kit::dropdown(
            t,
            "graph-epic-status",
            Some("Epic status:"),
            self.filter().into(),
            open.into(),
        )
        .when_some(self.picker.focus.as_ref(), InteractiveElement::track_focus)
        .on_click(cx.listener(|s, _, w, cx| {
            let map = &mut s.graph.map;
            if let Some(focus) = &map.picker.focus {
                focus.focus(w, cx);
            }
            map.picker.active = if map.picker.active.is_some() {
                None
            } else {
                Some(map.filter_index())
            };
            cx.notify();
        }))
        .on_key_down(cx.listener(Shell::epic_filter_key));
        let picker = div()
            .relative()
            .flex_none()
            .child(trigger)
            .when(open, |anchor| {
                let shell = cx.entity();
                anchor
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), _, cx| {
                                shell.update(cx, |s, _| s.graph.map.picker.trigger = Some(bounds));
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(gpui::deferred(self.filter_panel(t, cx)).with_priority(2))
            });
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap_2()
            .px_4()
            .py_1()
            .child(picker)
    }

    fn filter_index(&self) -> usize {
        FILTERS
            .iter()
            .position(|(_, value)| *value == self.filter)
            .unwrap_or_default()
    }

    fn filter_panel(&self, t: Theme, cx: &Context<Shell>) -> gpui::Stateful<Div> {
        let current = self.filter_index();
        kit::menu_panel(t)
            .id("graph-epic-status-options")
            .role(gpui::Role::Menu)
            .aria_label("Epic status")
            .absolute()
            .top(px(32.))
            .right_0()
            .w(px(164.))
            .on_mouse_down_out(cx.listener(|s, event: &MouseDownEvent, _, cx| {
                let picker = &mut s.graph.map.picker;
                if !picker
                    .trigger
                    .is_some_and(|bounds| bounds.contains(&event.position))
                {
                    picker.active = None;
                    cx.notify();
                }
            }))
            .children(FILTERS.into_iter().enumerate().map(|(i, (label, _))| {
                let face = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .h(px(32.))
                    .rounded_md()
                    .cursor_pointer()
                    .when(self.picker.active == Some(i), |d| {
                        d.bg(rgb(t.wash(t.accent, 15)))
                    })
                    .child(
                        div()
                            .w(px(16.))
                            .when(i == current, |d| d.child(Icon::Check.draw(16., t.accent))),
                    )
                    .child(label);
                kit::menu_item(face, label, label.into())
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.graph.map.picker.active != Some(i) {
                            s.graph.map.picker.active = Some(i);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| s.choose_epic_filter(i, w, cx)))
            }))
    }
}

impl Shell {
    fn choose_epic_filter(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some((label, _)) = FILTERS.get(index) else {
            return;
        };
        self.graph.map.picker.active = None;
        if let Some(focus) = &self.graph.map.picker.focus {
            focus.focus(w, cx);
        }
        drop(self.epic_map(Some(label), None));
        cx.stop_propagation();
        cx.notify();
    }

    fn epic_filter_key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let map = &mut self.graph.map;
        map.picker.active = match (map.picker.active, event.keystroke.key.as_str()) {
            (_, "space" | "enter") if event.is_held => map.picker.active,
            (None, "down" | "up" | "enter" | "space") => Some(map.filter_index()),
            (Some(_), "escape") => None,
            (Some(i), "down") => Some(i.saturating_add(1).min(FILTERS.len().saturating_sub(1))),
            (Some(i), "up") => Some(i.saturating_sub(1)),
            (Some(i), "enter" | "space") => {
                self.choose_epic_filter(i, w, cx);
                w.prevent_default();
                return;
            }
            _ => return,
        };
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }
}
