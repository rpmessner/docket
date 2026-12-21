//! The open item stays available while the owner looks at its queue.
use super::{Filter, Kind, Shell, State, Theme, chrome::activate, kit, row, stack};
use gpui::{
    App, AvailableSpace, Div, FocusHandle, Stateful, Window, div, prelude::*, px, rgb, size,
};

impl Shell {
    pub(super) fn desk_item_navigation(
        &self,
        [questions, steps, pulls, go]: [usize; 4],
        (total, unread): (usize, usize),
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let panel = &self.desk.needs_you;
        let item = panel.target.as_ref()?;
        let peek = panel.state == State::Peek;
        let queue = panel.queue_label();
        let focus = panel.item_focus.as_ref();
        if !self.split_visible() {
            return Some(self.narrow_item_navigation(&item.title, t, cx));
        }
        let queue_label = if panel.filter == Filter::Open {
            let count = match panel.kind {
                None => total,
                Some(Kind::Question) => questions,
                Some(Kind::Step) => steps,
                Some(Kind::Pull) => pulls,
                Some(Kind::Go) => go,
                Some(Kind::Mail) => unread,
            };
            format!("{queue} · {count}")
        } else {
            queue.to_owned()
        };
        let title = item.title.clone();
        let hover_title = title.clone();
        let queue_tab = activate(
            switch_tab(t, "desk queue tab", &queue_label, peek)
                .flex_none()
                .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                    if tab_arrow(e) {
                        cx.stop_propagation();
                        w.focus_next(cx);
                        s.resume_item(w, cx);
                    }
                })),
            cx,
            |s, w, cx| s.peek_item(false, w, cx),
        );
        let item_tab = activate(
            switch_tab(t, "desk item tab", &title, !peek)
                .min_w_0()
                .when_some(focus, InteractiveElement::track_focus)
                .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                    if tab_arrow(e) {
                        cx.stop_propagation();
                        w.focus_prev(cx);
                        s.peek_item(false, w, cx);
                    }
                }))
                .tooltip(move |_, cx| {
                    cx.new(|_| crate::connection::Tip(hover_title.clone(), t))
                        .into()
                }),
            cx,
            Self::resume_item,
        );
        Some(
            div().child(ItemTabs {
                tabs: row()
                    .id("desk-item-tabs")
                    .role(gpui::Role::TabList)
                    .px_3()
                    .gap_2()
                    .flex_nowrap()
                    .child(queue_tab)
                    .child(item_tab),
                queue_label,
                title,
                focus: focus.cloned(),
                width: self.decision_width(),
                theme: t,
            }),
        )
    }

    fn narrow_item_navigation(&self, title: &str, t: Theme, cx: &Context<Self>) -> Div {
        let panel = &self.desk.needs_you;
        let peek = panel.state == State::Peek;
        let queue = panel.queue_label();
        let (label, accessible, focus) = if peek {
            (
                format!("Resume: {title} ›"),
                format!("Resume: {title}"),
                panel.item_focus.as_ref(),
            )
        } else {
            // Reuse the row's handle so focus stays on GPUI's dispatch path when the pane switches.
            (
                format!("‹ {queue}"),
                format!("Back to {queue}"),
                panel.focus.as_ref().map(|(_, handle)| handle),
            )
        };
        let button = kit::secondary(t, "desk-item-route", label, kit::State::Rest)
            .min_w_0()
            .max_w_full()
            .truncate()
            .aria_label(accessible)
            .when_some(focus, InteractiveElement::track_focus)
            .map(crate::hit!(if peek {
                "Resume item"
            } else {
                "Back to list"
            }));
        row()
            .px_3()
            .pb_2()
            .child(activate(button, cx, move |s, w, cx| {
                if peek {
                    s.resume_item(w, cx);
                } else {
                    s.peek_item(true, w, cx);
                }
            }))
    }

    pub(in crate::view) fn review_desk_queue(&self, t: Theme, cx: &Context<Self>) -> Div {
        let body = stack()
            .gap_0()
            .flex_1()
            .min_h_0()
            .on_key_down(kit::tab_key)
            .map(crate::hit!("review desk queue"));
        let result = self
            .results_tab()
            .filter(|_| self.desk.needs_you.filter == Filter::Open);
        body.when_some(result, |body, count| {
            let button = kit::secondary(
                t,
                "desk-results",
                format!("Results · {count} ›"),
                kit::State::Rest,
            )
            .when_some(
                self.desk.needs_you.results_focus.as_ref(),
                InteractiveElement::track_focus,
            )
            .map(crate::hit!("Research results"));
            body.child(
                row()
                    .px_3()
                    .pt_2()
                    .flex_none()
                    .child(activate(button, cx, |s, w, cx| {
                        s.desk.needs_you.results_focus = w.focused(cx);
                        s.show_results(cx);
                        if let Some(focus) = s.desk.needs_you.results_focus.as_ref() {
                            focus.focus(w, cx);
                        }
                    })),
            )
        })
        .child(self.needs_you_body(t, cx))
    }

    pub(super) fn results_back(&self, t: Theme, cx: &Context<Self>) -> Div {
        let label = format!("‹ {}", self.desk.needs_you.queue_label());
        let back = kit::secondary(t, "desk-results-back", label, kit::State::Rest)
            .aria_label("Back to decision queue")
            .when_some(
                self.desk.needs_you.results_focus.as_ref(),
                InteractiveElement::track_focus,
            )
            .map(crate::hit!("Back to list"));
        row()
            .px_3()
            .py_2()
            .flex_none()
            .child(activate(back, cx, Self::show_needs_you))
    }
}

fn tab_arrow(e: &gpui::KeyDownEvent) -> bool {
    !e.is_held
        && e.keystroke.modifiers == gpui::Modifiers::default()
        && matches!(e.keystroke.key.as_str(), "left" | "right")
}

fn switch_tab(t: Theme, id: &'static str, label: &str, selected: bool) -> Stateful<Div> {
    row()
        .id(id)
        .map(crate::hit!(id))
        .role(gpui::Role::Tab)
        .aria_label(label.to_owned())
        .aria_selected(selected)
        .cursor_pointer()
        .focusable()
        .tab_stop(true)
        .h(px(34.))
        .px_2()
        .border_b_2()
        .border_color(if selected {
            rgb(t.accent).into()
        } else {
            gpui::transparent_black()
        })
        .text_size(px(13.))
        .text_color(rgb(if selected { t.foreground } else { t.muted }))
        .hover(|d| d.bg(rgb(t.surface)))
        .focus_visible(move |d| kit::ring(d, t))
        .child(div().min_w_0().truncate().child(label.to_owned()))
}

#[derive(IntoElement)]
struct ItemTabs {
    tabs: Stateful<Div>,
    queue_label: String,
    title: String,
    focus: Option<FocusHandle>,
    width: u32,
    theme: Theme,
}
impl RenderOnce for ItemTabs {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let keyboard_focus =
            w.last_input_was_keyboard() && self.focus.as_ref().is_some_and(|h| h.is_focused(w));
        let clipped = keyboard_focus && {
            let mut measure = row()
                .px_3()
                .gap_2()
                .text_size(px(13.))
                .font_family(crate::theme::font(cx))
                .child(div().px_2().child(self.queue_label))
                .child(div().px_2().child(self.title.clone()))
                .into_any_element();
            let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
            u32::from(measure.layout_as_root(space, w, cx).width.ceil()) > self.width
        };
        let t = self.theme;
        div().relative().child(self.tabs).when(clipped, |bar| {
            bar.child(gpui::deferred(
                div()
                    .absolute()
                    .top_full()
                    .left_3()
                    .right_3()
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .border_1()
                    .border_color(rgb(t.control_border()))
                    .bg(rgb(t.chrome))
                    .text_size(px(13.))
                    .text_color(rgb(t.foreground))
                    .map(crate::hit!("desk full item title"))
                    .child(self.title),
            ))
        })
    }
}
