use crate::{number, theme::Theme};
use gpui::{
    AnyElement, App, AvailableSpace, Div, Pixels, Window, canvas, div, prelude::*, px, rgb, size,
};

pub(super) enum Action {
    Link(Div),
    Pictures { control: Div, probe: Div },
}

pub(super) fn render(
    t: Theme,
    source: String,
    kind: Option<&'static str>,
    ticket: Option<&str>,
    action: Option<Action>,
) -> AnyElement {
    let action = match (action, ticket) {
        (Some(Action::Pictures { control, probe }), Some(ticket)) => {
            return adaptive(t, source, kind, ticket.to_owned(), control, probe).into_any_element();
        }
        (Some(Action::Link(control) | Action::Pictures { control, .. }), _) => Some(control),
        (None, _) => None,
    };
    let label = source_label(t, source, kind);
    if action.is_none() && ticket.is_none() {
        label.into_any_element()
    } else {
        row(label)
            .children(ticket.map(|id| number::pull_header_copy(id, t)))
            .children(action)
            .into_any_element()
    }
}

fn source_label(t: Theme, source: String, kind: Option<&'static str>) -> Div {
    let project = source.rsplit(" · ").next().unwrap_or_default();
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_size(px(11.5))
        .text_color(rgb(t.muted))
        .h(px(20.))
        .child(t.mark(project))
        .map(crate::hit!(source.clone()))
        .child(div().min_w_0().truncate().child(source))
        .children(kind.map(|name| super::project_type::label(t, name)))
}

fn row(label: Div) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(label.flex_1().min_w_0().truncate())
}

fn natural_width(element: Div, w: &mut Window, cx: &mut App) -> Pixels {
    element
        .into_any_element()
        .layout_as_root(
            size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
            w,
            cx,
        )
        .width
}

fn adaptive(
    t: Theme,
    source: String,
    kind: Option<&'static str>,
    ticket: String,
    pictures: Div,
    picture_probe: Div,
) -> impl IntoElement {
    // The two variants are the same height. Use the laid-out card's width (including
    // the narrower header inside a stacked card), not a breakpoint on the window.
    canvas(
        move |bounds, w, cx| {
            let label = source_label(t, source.clone(), kind);
            let source_width = natural_width(source_label(t, source, kind), w, cx);
            let pictures_width = natural_width(picture_probe, w, cx);
            let copy_width = natural_width(number::pull_header_copy_probe(), w, cx);
            let remaining = u32::from(bounds.size.width.floor())
                .saturating_sub(u32::from(source_width.ceil()))
                .saturating_sub(u32::from(pictures_width.ceil()))
                .saturating_sub(16);
            let compact = remaining < u32::from(copy_width.ceil());
            let copy = if compact {
                number::pull_header_copy_icon(&ticket, t)
            } else {
                number::pull_header_copy(&ticket, t).max_w(Pixels::from(remaining))
            };
            let mut header = row(label)
                .when(compact, Styled::gap_1)
                .child(copy)
                .child(pictures.flex_shrink_0())
                .size_full()
                .into_any_element();
            header.prepaint_as_root(
                bounds.origin,
                size(bounds.size.width.into(), bounds.size.height.into()),
                w,
                cx,
            );
            header
        },
        |_, mut header, w, cx| header.paint(w, cx),
    )
    .h(px(20.))
    .w_full()
}
