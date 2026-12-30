use super::{Button, State, ring};
use crate::theme::{Icon, Theme};
use gpui::{
    Div, ElementId, FontWeight, Pixels, Role, ScrollHandle, div, point, prelude::*, px, rgb,
};

pub(crate) fn flat_button(t: Theme, id: impl Into<ElementId>, label: &str, face: Div) -> Button {
    button_face(t, label, face.id(id))
}

pub(crate) fn button_face(t: Theme, label: &str, face: Button) -> Button {
    face.map(crate::hit!(label.to_owned()))
        .role(Role::Button)
        .aria_label(label.to_owned())
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .focus_visible(move |d| ring(d, t))
}

pub(crate) fn scroll_pane(
    t: Theme,
    id: &'static str,
    label: &'static str,
    scroll: ScrollHandle,
) -> Button {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .focusable()
        .tab_stop(true)
        .aria_label(label)
        .focus_visible(move |d| ring(d, t))
        .on_key_down(move |e, w, cx| {
            if e.keystroke.modifiers.modified() {
                return;
            }
            let bottom = u32::from(scroll.max_offset().y);
            let here = u32::from(scroll.offset().y.abs());
            let page = u32::from(scroll.bounds().size.height);
            let y = match e.keystroke.key.as_str() {
                "pageup" => here.saturating_sub(page),
                "pagedown" => here.saturating_add(page).min(bottom),
                "home" => 0,
                "end" => bottom,
                _ => return,
            };
            scroll.set_offset(point(px(0.), Pixels::from(f64::from(y).copysign(-1.))));
            cx.stop_propagation();
            w.prevent_default();
            w.refresh();
        })
}

#[derive(Clone, Copy)]
pub(crate) enum LinkArrow {
    Forward,
    Back,
    External,
}

pub(crate) fn navigation_link(
    t: Theme,
    id: impl Into<ElementId>,
    label: String,
    direction: LinkArrow,
    state: State,
) -> Button {
    let (mark, leading) = match direction {
        LinkArrow::Forward => ("›", false),
        LinkArrow::Back => ("‹", true),
        LinkArrow::External => ("↗", false),
    };
    let arrow = || div().flex_none().text_size(px(15.)).child(mark);
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .h(px(32.))
        .rounded(px(4.))
        .whitespace_nowrap()
        .text_size(px(12.5))
        .text_color(rgb(if state.accepts_input() {
            t.accent
        } else {
            t.muted
        }))
        .when(state == State::On, |d| {
            d.font_weight(FontWeight::SEMIBOLD)
                .bg(rgb(t.wash(t.accent, 10)))
        })
        .when(leading, |d| d.child(arrow()))
        .child(
            div()
                .min_w_0()
                .truncate()
                .map(crate::hit!(format!("link caption {label}")))
                .child(label.clone()),
        )
        .when(!leading, |d| d.child(arrow()))
        .id(id)
        .role(Role::Link)
        .map(crate::hit!(match direction {
            LinkArrow::Back => format!("{mark} {label}"),
            LinkArrow::External => format!("{label} {mark}"),
            LinkArrow::Forward => label.clone(),
        }))
        .aria_label(label)
        .when(state.accepts_input(), |d| {
            d.focusable()
                .tab_stop(true)
                .cursor_pointer()
                .hover(Styled::underline)
                .active(|s| s.bg(rgb(t.wash(t.accent, 10))))
                .focus_visible(|s| ring(s, t))
        })
}

/// A link inside a line of copy: inherit its typography and keep its height.
pub(crate) fn inline_link(
    id: &'static str,
    label: &'static str,
    accessible_label: &'static str,
) -> Button {
    div()
        .id(id)
        .role(Role::Link)
        .aria_label(accessible_label)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .hover(Styled::underline)
        .focus_visible(Styled::underline)
        .child(label)
}

fn fold_control(t: Theme, id: impl Into<ElementId>, face: Div, open: bool) -> Button {
    face.rounded(px(4.))
        .id(id)
        .role(Role::Button)
        .aria_expanded(open)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(t.wash(t.accent, 10))))
        .focus_visible(|s| {
            s.shadow(vec![
                gpui::BoxShadow::new(px(0.), px(0.), rgb(t.accent).into())
                    .spread_radius(px(2.))
                    .inset(),
            ])
        })
}

#[cfg(test)]
pub(crate) fn list_disclosure(t: Theme, id: &'static str, label: String, open: bool) -> Button {
    let face = div()
        .flex()
        .items_center()
        .gap_1()
        .h(px(32.))
        .px_2()
        .text_size(px(12.5))
        .text_color(rgb(t.foreground))
        .child(div().text_size(px(15.)).child(if open { "⌃" } else { "⌄" }))
        .child(div().child(label.clone()));
    fold_control(t, id, face, open)
        .map(crate::hit!(label.clone()))
        .aria_label(label)
}

pub(crate) fn heading_disclosure(
    t: Theme,
    id: impl Into<ElementId>,
    contents: Div,
    label: String,
    open: bool,
) -> Button {
    let icon = if open { Icon::Down } else { Icon::Right };
    let face = div()
        .flex()
        .items_start()
        .flex_1()
        .min_w_0()
        .min_h(px(32.))
        .gap_2()
        .child(icon.draw(14., t.foreground).flex_none().mt(px(4.)))
        .child(contents);
    fold_control(t, id, face, open).aria_label(label)
}
