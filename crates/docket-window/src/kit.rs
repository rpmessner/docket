//! Rail controls. GPUI dispatches Enter and Space as clicks on focusable elements.
use crate::theme::{Icon, Theme};
use gpui::{
    Div, ElementId, FocusHandle, FontWeight, Role, Stateful, Toggled, div, prelude::*, px, rgb,
};

mod navigation;
#[cfg(test)]
pub(crate) use navigation::list_disclosure;
pub(crate) use navigation::{
    LinkArrow, button_face, flat_button, heading_disclosure, inline_link, navigation_link,
    scroll_pane,
};

type Button = Stateful<Div>;
pub(crate) fn tab_key(e: &gpui::KeyDownEvent, w: &mut gpui::Window, cx: &mut gpui::App) {
    if e.keystroke.key == "tab" && !w.default_prevented() {
        if e.keystroke.modifiers.shift {
            w.focus_prev(cx);
        } else {
            w.focus_next(cx);
        }
        cx.stop_propagation();
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum State {
    #[default]
    Rest,
    On,
    Disabled,
    Busy(&'static str),
    #[cfg(test)]
    Hover,
    #[cfg(test)]
    Focus,
}
impl State {
    const fn accepts_input(self) -> bool {
        !matches!(self, Self::Disabled | Self::Busy(_))
    }
}
impl From<bool> for State {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Rest }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Primary,
    Secondary,
    Status,
    Sort,
    Tool,
    Check,
    Link,
    Menu,
    Tab,
}

// Layout rule: a hover- or focus-revealed control keeps its box at rest and hides by opacity only.
// Never reveal with absolute, w_0, overflow clipping or a border that appears on reveal. Outlines
// use `ring` (a box-shadow) or a colour on the border the box already has. Tests: input_tests/reveal_bounds.rs.
pub(crate) fn ring<S: Styled>(d: S, t: Theme) -> S {
    d.border_color(rgb(t.foreground)).shadow(vec![
        gpui::BoxShadow::new(px(0.), px(0.), rgb(t.accent).into()).spread_radius(px(2.)),
    ])
}
fn hover<S: Styled>(d: S, t: Theme, kind: Kind, hue: u32) -> S {
    match kind {
        Kind::Primary => {
            let fill = t.key_fill(hue, 8);
            d.bg(rgb(fill)).text_color(rgb(t.on(fill)))
        }
        Kind::Secondary | Kind::Status | Kind::Sort | Kind::Tool | Kind::Tab => {
            d.bg(rgb(t.wash(hue, 20)))
        }
        Kind::Menu => d.bg(rgb(t.picker_fill(20))),
        Kind::Link => d
            .bg(rgb(t.wash(hue, 20)))
            .border_color(rgb(hue))
            .text_color(rgb(t.foreground)),
        Kind::Check => d.bg(rgb(t.wash(hue, 20))).border_color(rgb(hue)),
    }
}
fn down<S: Styled>(d: S, t: Theme, kind: Kind, hue: u32) -> S {
    if !matches!(kind, Kind::Primary | Kind::Secondary) {
        return pressed(d, t, kind, hue);
    }
    let (fill, ink) = if kind == Kind::Primary {
        let fill = t.key_fill(hue, 16);
        (fill, t.on(fill))
    } else {
        (t.wash(hue, 20), t.foreground)
    };
    // The fixed outer height and width leave room for the face to travel inside the key.
    d.border_b_1().pt(px(4.)).bg(rgb(fill)).text_color(rgb(ink))
}
fn pressed<S: Styled>(d: S, t: Theme, kind: Kind, hue: u32) -> S {
    let (fill, ink) = match kind {
        Kind::Primary => (t.foreground, t.on(t.foreground)),
        Kind::Sort => (hue, t.on(hue)),
        Kind::Menu => (t.picker_fill(14), hue),
        Kind::Secondary | Kind::Status | Kind::Tool | Kind::Check | Kind::Link | Kind::Tab => {
            (t.wash(hue, 14), hue)
        }
    };
    let d = d.bg(rgb(fill)).text_color(rgb(ink));
    match kind {
        // A tab's selection underline is an overlay (see rail_tab); pressing it never changes its border.
        Kind::Status | Kind::Sort | Kind::Tool | Kind::Link => d.border_color(rgb(fill)),
        Kind::Primary | Kind::Secondary | Kind::Check | Kind::Menu | Kind::Tab => d,
    }
}
#[derive(IntoElement)]
struct BusyEdge(u32);

impl RenderOnce for BusyEdge {
    fn render(self, _: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        use gpui::{Animation, AnimationExt, relative};
        let line = div()
            .absolute()
            .bottom_0()
            .w(relative(0.44))
            .h(px(3.))
            .rounded_full()
            .bg(rgb(self.0));
        if cx.reduce_motion() {
            return line
                .left(relative(0.28))
                .map(crate::hit!("static edge"))
                .into_any_element();
        }
        line.map(crate::hit!("moving edge"))
            .with_animation(
                "busy-edge",
                Animation::new(std::time::Duration::from_millis(1600))
                    .repeat()
                    .with_easing(gpui::pulsating_between(0.04, 0.52)),
                |line, offset| line.left(relative(offset)),
            )
            .into_any_element()
    }
}

fn face(t: Theme, kind: Kind, hue: u32, state: State) -> Div {
    let compact = matches!(kind, Kind::Status | Kind::Sort);
    let primary = kind == Kind::Primary;
    let edge = match kind {
        Kind::Secondary => rgb(t.control_border()).into(),
        Kind::Primary => rgb(t.key_edge(hue)).into(),
        Kind::Check => rgb(t.needs_you).into(),
        Kind::Link => rgb(t.surface).into(),
        Kind::Status | Kind::Sort | Kind::Tool | Kind::Menu | Kind::Tab => {
            gpui::transparent_black()
        }
    };
    let raised = matches!(kind, Kind::Primary | Kind::Secondary);
    let boxed = raised || matches!(kind, Kind::Check | Kind::Link);
    let ink = if primary {
        t.on(hue)
    } else if kind == Kind::Link {
        hue
    } else {
        t.foreground
    };
    let d = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .h(px(if compact { 26. } else { 32. }))
        .px(px(if compact { 7. } else { 14. }))
        .text_size(px(if compact { 11.5 } else { 12.5 }))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .rounded(px(5.))
        .border_1()
        .border_color(edge)
        .text_color(rgb(ink))
        .when(boxed, |d| d.bg(rgb(if primary { hue } else { t.surface })))
        .when(raised, |d| d.border_b_3().pt(px(2.)));
    match state {
        State::Rest => d,
        State::On if compact => d.bg(rgb(t.surface)).border_color(rgb(t.control_border())),
        State::On if kind == Kind::Tool => d,
        State::On => pressed(d, t, kind, hue),
        State::Disabled if raised => d
            .border_b_1()
            .border_dashed()
            .pt_0()
            .bg(gpui::transparent_black())
            .text_color(rgb(t.muted))
            .border_color(rgb(t.border)),
        State::Disabled if kind == Kind::Menu => d.text_color(rgb(t.muted)),
        State::Disabled => d.opacity(0.46),
        State::Busy(_) => {
            let wait = t.colors[0];
            d.relative()
                .cursor_default()
                .text_color(rgb(t.foreground))
                .bg(rgb(t.wash(wait, 10)))
                .border_color(rgb(t.control_border()))
                .child(BusyEdge(wait))
        }
        #[cfg(test)]
        State::Hover => hover(d, t, kind, hue),
        #[cfg(test)]
        State::Focus => ring(d, t),
    }
}
fn control_body(
    t: Theme,
    id: impl Into<ElementId>,
    label: String,
    kind: Kind,
    hue: u32,
    state: State,
    content: impl FnOnce(Button, String) -> Button,
) -> Button {
    let role = match kind {
        Kind::Check => Role::CheckBox,
        Kind::Tab => Role::Tab,
        Kind::Link => Role::Link,
        Kind::Primary | Kind::Secondary | Kind::Status | Kind::Sort | Kind::Tool | Kind::Menu => {
            Role::Button
        }
    };
    let enabled = state.accepts_input();
    let label = if let State::Busy(text) = state {
        text.to_owned()
    } else {
        label
    };
    let button = face(t, kind, hue, state)
        .id(id)
        .role(role)
        .when(matches!(state, State::Busy(_)), |d| {
            // Shield even a listener attached by a caller, without trapping scroll.
            d.map(crate::hit!(label.clone()))
                .child(div().absolute().inset(px(-1.)).block_mouse_except_scroll())
        })
        .when(enabled, |d| d.map(crate::hit!(label.clone())))
        .aria_label(label.clone());
    content(button, label).when(enabled, |d| {
        d.focusable()
            .tab_stop(true)
            .cursor_pointer()
            .hover(|s| {
                if state == State::On && kind != Kind::Menu {
                    s.underline()
                } else {
                    hover(s, t, kind, hue)
                }
            })
            .active(|s| down(s, t, kind, hue))
            .focus_visible(|s| ring(s, t))
    })
}
pub(crate) fn control(
    t: Theme,
    id: impl Into<ElementId>,
    label: String,
    kind: Kind,
    hue: u32,
    state: State,
) -> Button {
    control_body(t, id, label, kind, hue, state, |d, label| {
        d.when(kind == Kind::Link, |d| link(d, t, state))
            .when(!matches!(kind, Kind::Check | Kind::Status), |d| {
                d.child(label)
            })
            .when(kind == Kind::Tab, |d| d.aria_selected(state == State::On))
    })
}
pub(crate) fn primary(t: Theme, id: impl Into<ElementId>, label: String, state: State) -> Button {
    control(t, id, label, Kind::Primary, t.accent, state)
}
pub(crate) fn secondary(t: Theme, id: impl Into<ElementId>, label: String, state: State) -> Button {
    control(t, id, label, Kind::Secondary, t.accent, state)
}
pub(crate) fn unreadable_record(t: Theme, label: impl Into<gpui::SharedString>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .rounded(px(5.))
        .border_l_2()
        .border_color(rgb(t.needs_you))
        .bg(rgb(t.wash(t.needs_you, 8)))
        .px_3()
        .py_2()
        .text_size(px(13.))
        .child(
            div()
                .text_color(rgb(t.needs_you))
                .font_weight(FontWeight::SEMIBOLD)
                .child(label.into()),
        )
        .child(
            div()
                .text_color(rgb(t.foreground))
                .child("Update docket to read it."),
        )
}

pub(crate) fn status_receipt(label: String, color: u32, icon: Option<Icon>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .h(px(28.))
        .px(px(10.))
        .cursor_default()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(rgb(color))
        .when_some(icon, |d, glyph| d.child(glyph.draw(14., color)))
        .child(label)
}
pub(crate) fn named_link(t: Theme, id: impl Into<ElementId>, label: String, icon: Icon) -> Button {
    div()
        .flex()
        .items_center()
        .gap_1()
        .min_w_0()
        .max_w_full()
        .h(px(32.))
        .px_2()
        .text_size(px(12.5))
        .text_color(rgb(t.accent))
        .underline()
        .child(icon.draw(15., t.accent))
        .child(div().min_w_0().truncate().child(label.clone()))
        .id(id)
        .role(Role::Link)
        .map(crate::hit!(label.clone()))
        .aria_label(label)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .hover(|s| hover(s, t, Kind::Link, t.accent))
        .focus_visible(|s| ring(s, t))
}

pub(crate) fn preview(t: Theme, id: impl Into<ElementId>, name: String, content: Div) -> Button {
    content
        .min_w_0()
        .rounded_md()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(t.surface)))
        .focus_visible(|s| ring(s, t))
}

pub(crate) fn select_card(t: Theme, id: impl Into<ElementId>, name: String, face: Div) -> Button {
    face.id(id)
        .role(Role::Button)
        .aria_label(name)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .focus_visible(move |d| ring(d, t))
        .hover(move |d| d.border_color(rgb(t.accent)))
}

pub(crate) fn group(t: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .bg(rgb(t.chrome))
        .rounded(px(6.))
        .p(px(2.))
        .gap(px(2.))
}
pub(crate) fn choice_group(t: Theme) -> Div {
    group(t).bg(rgb(t.well))
}

pub(crate) fn arrows(d: Button, first: bool, last: bool) -> Button {
    d.on_key_down(move |e, w, cx| {
        if e.keystroke.modifiers.modified() {
            return;
        }
        match e.keystroke.key.as_str() {
            "left" if !first => w.focus_prev(cx),
            "right" if !last => w.focus_next(cx),
            "left" | "right" => {}
            _ => return,
        }
        cx.stop_propagation();
    })
}
pub(crate) fn status(
    t: Theme,
    label: &'static str,
    hue: u32,
    state: State,
    first: bool,
    last: bool,
) -> Button {
    let on = state == State::On;
    let state_kind = docket_core::graph::State::DISPLAY_ORDER
        .into_iter()
        .find(|state| state.label() == label);
    let mark = if let Some(kind) = state_kind {
        t.state_mark_sized(kind, 11.).when(!on, |s| s.opacity(0.65))
    } else {
        Theme::spot(hue)
    };
    let d = control(t, label, label.into(), Kind::Status, hue, state)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .child(mark)
        .child(label);
    arrows(d, first, last)
}
pub(crate) fn choice(
    t: Theme,
    id: impl Into<ElementId>,
    label: &'static str,
    state: State,
    first: bool,
    last: bool,
) -> Button {
    arrows(
        control(t, id, label.into(), Kind::Sort, t.accent, state)
            .role(Role::RadioButton)
            .aria_toggled(if state == State::On {
                Toggled::True
            } else {
                Toggled::False
            }),
        first,
        last,
    )
}
pub(crate) fn checkbox(
    t: Theme,
    id: impl Into<ElementId>,
    name: String,
    state: State,
    inline: bool,
) -> Button {
    control(t, id, name, Kind::Check, t.accent, state)
        .size(px(26.))
        .px_0()
        .border_color(rgb(t.needs_you))
        // The inline step mark keeps a 24×20 layout slot and 26×26 hit area.
        .when(inline, |d| {
            d.mx(px(-1.))
                .my(px(-3.))
                .group("step-checkbox")
                .bg(gpui::transparent_black())
                .border_color(gpui::transparent_black())
                .child(
                    div()
                        .size(px(18.))
                        .rounded(px(5.))
                        .border_2()
                        .border_color(rgb(t.needs_you))
                        .bg(rgb(t.well))
                        .when(state != State::Disabled, |mark| {
                            mark.group_hover("step-checkbox", |s| {
                                s.bg(rgb(t.wash(t.needs_you, 20)))
                            })
                        })
                        .when(state == State::On, |mark| {
                            mark.child(Icon::Check.draw(14., t.accent))
                        }),
                )
        })
        .aria_toggled(if state == State::On {
            Toggled::True
        } else {
            Toggled::False
        })
        .when(!inline && state == State::On, |d| {
            d.child(Icon::Check.draw(16., t.accent))
        })
}
pub(crate) fn disclosure(
    d: Div,
    id: impl Into<ElementId>,
    label: &'static str,
    open: bool,
) -> Button {
    d.id(id)
        .role(Role::Button)
        .aria_label(label)
        .aria_expanded(open)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .hover(Styled::underline)
        .focus_visible(Styled::underline)
}
pub(crate) fn row_menu_trigger(
    t: Theme,
    id: impl Into<ElementId>,
    name: String,
    expanded: bool,
    focus: &FocusHandle,
) -> Button {
    div()
        .relative()
        .flex_none()
        .size(px(32.))
        .id(id)
        .map(crate::hit!(name.clone()))
        .role(Role::Button)
        .aria_label(name)
        .aria_expanded(expanded)
        .track_focus(focus)
        .tab_stop(true)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_md()
        .text_size(px(19.))
        .text_color(rgb(t.muted))
        .hover(|d| d.bg(rgb(t.wash(t.accent, 9))).text_color(rgb(t.foreground)))
        .focus_visible(|d| ring(d, t))
        .when(expanded, |d| {
            d.bg(rgb(t.wash(t.accent, 13))).text_color(rgb(t.accent))
        })
        .when(!expanded, |d| {
            d.tooltip(move |_, cx| {
                cx.new(|_| crate::connection::Tip("More actions".into(), t))
                    .into()
            })
        })
        .child("⋯")
}

pub(crate) fn menu_item(face: Div, id: impl Into<ElementId>, caption: String) -> Button {
    face.map(crate::hit!(caption.clone()))
        .id(id)
        .role(Role::MenuItem)
        .aria_label(caption)
}

pub(crate) fn menu_choice(
    t: Theme,
    label: &'static str,
    highlighted: bool,
    checked: bool,
) -> Button {
    let face = div()
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .h(px(32.))
        .rounded_md()
        .cursor_pointer()
        .when(highlighted, |d| d.bg(rgb(t.wash(t.accent, 15))))
        .child(
            div()
                .w(px(16.))
                .when(checked, |d| d.child(Icon::Check.draw(16., t.accent))),
        )
        .child(label);
    menu_item(face, label, label.into())
}

pub(crate) fn menu_panel(t: Theme) -> Div {
    div()
        .occlude()
        .flex()
        .flex_col()
        .p(px(5.))
        .rounded(px(8.))
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.chrome))
        .shadow_lg()
        .text_size(px(12.8))
}

fn menu_row_view(
    t: Theme,
    icon: Icon,
    label: String,
    selected: bool,
    disabled: bool,
    shortcut: Option<&str>,
) -> Div {
    let icon_color = if selected && !disabled {
        t.accent
    } else {
        t.muted
    };
    let hint_color = if selected && !disabled {
        t.foreground
    } else {
        t.muted
    };
    div()
        .map(crate::hit!(format!("menu {label}")))
        .flex()
        .items_center()
        .h(px(32.))
        .px(px(8.))
        .gap(px(9.))
        .rounded(px(5.))
        .when(disabled, |d| d.cursor_default().text_color(rgb(t.muted)))
        .when(!disabled, |d| {
            d.cursor_pointer().when(selected, |d| {
                d.bg(rgb(t.wash(t.accent, 15))).text_color(rgb(t.accent))
            })
        })
        .child(icon.draw(16., icon_color))
        .child(
            div()
                .map(crate::hit!(format!("menu label {label}")))
                .flex_1()
                .min_w_0()
                .truncate()
                .child(label),
        )
        .when_some(shortcut, |d, hint| {
            d.child(
                div()
                    .map(crate::hit!(format!("menu hint {hint}")))
                    .flex_none()
                    .text_size(px(11.))
                    .text_color(rgb(hint_color))
                    .child(hint.to_owned()),
            )
        })
}

// The invoking control retains focus. Pointer and keyboard share one highlight.
pub(crate) fn menu_row(
    t: Theme,
    icon: Icon,
    label: String,
    selected: bool,
    shortcut: Option<&str>,
) -> Div {
    menu_row_view(t, icon, label, selected, false, shortcut)
}

pub(crate) fn menu_row_disabled(
    t: Theme,
    icon: Icon,
    label: String,
    shortcut: Option<&str>,
) -> Div {
    menu_row_view(t, icon, label, false, true, shortcut)
}

/// A toolbar value picker. `label` is the visible prefix, including any punctuation.
pub(crate) fn dropdown(
    t: Theme,
    id: impl Into<ElementId>,
    label: Option<&str>,
    value: String,
    state: State,
) -> Button {
    let caption = label.map_or_else(|| value.clone(), |label| format!("{label} {value}"));
    control_body(t, id, caption, Kind::Menu, t.accent, state, |d, caption| {
        let open = state == State::On;
        let ink = if open {
            t.accent
        } else if state == State::Disabled {
            t.muted
        } else {
            t.foreground
        };
        d.aria_expanded(open)
            .when_some(
                label.filter(|_| !matches!(state, State::Busy(_))),
                |d, label| {
                    d.child(
                        div()
                            .font_weight(FontWeight::NORMAL)
                            .text_color(rgb(t.muted))
                            .child(label.to_owned()),
                    )
                },
            )
            .child(if matches!(state, State::Busy(_)) {
                caption
            } else {
                value
            })
            .child(Icon::Down.draw(14., ink))
    })
}

/// A value picker inside a form. The caller supplies the field's contents and existing focus handle.
pub(crate) fn form_dropdown(
    t: Theme,
    field: Div,
    id: impl Into<ElementId>,
    caption: String,
    state: State,
) -> Button {
    field
        .id(id)
        .role(Role::Button)
        .aria_label(caption)
        .aria_expanded(state == State::On)
        .bg(rgb(t.background))
        .rounded_md()
        .border_1()
        .border_color(rgb(t.control_border()))
        .child(Icon::Down.draw(14., t.muted))
        .when(state.accepts_input(), |d| {
            d.cursor_pointer()
                .hover(|d| d.border_color(rgb(t.accent)))
                .active(|d| d.bg(rgb(t.picker_fill(14))))
                .focus_visible(|d| ring(d, t))
        })
}

pub(crate) fn page_tab_track(t: Theme, row: Div) -> Div {
    row.relative().child(
        div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(px(1.))
            .bg(rgb(t.border)),
    )
}

pub(crate) fn page_tab(t: Theme, slot: Div, id: impl Into<ElementId>, selected: bool) -> Button {
    slot.relative()
        .when(selected, |d| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_t(px(7.))
                    .border_1()
                    .border_b_0()
                    .border_color(rgb(t.control_border()))
                    .bg(rgb(t.background)),
            )
        })
        .id(id)
        .role(Role::Tab)
        .aria_selected(selected)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(t.surface)))
        .active(|s| s.bg(rgb(t.wash(t.accent, 14))))
        .focus_visible(|s| ring(s, t))
}

pub(crate) fn underline_tab(t: Theme, label: &'static str, selected: bool, ink: u32) -> Button {
    div()
        .id(label)
        .flex_none()
        .flex()
        .items_center()
        .h(px(28.))
        .px_2()
        .border_b_2()
        .border_color(rgb(if selected { ink } else { t.chrome }))
        .text_color(rgb(if selected { t.foreground } else { t.muted }))
        .role(Role::Tab)
        .aria_selected(selected)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .focus_visible(move |d| ring(d, t))
        .hover(|d| d.text_color(rgb(t.foreground)))
        .map(crate::hit!(label))
        .child(label)
}

/// A composite tab can contain marks, counts and status text. Only the
/// selected tab participates in Tab traversal; its list handles arrows.
pub(crate) fn rail_tab(
    t: Theme,
    id: impl Into<ElementId>,
    label: String,
    selected: bool,
    enabled: bool,
    compact: bool,
) -> Button {
    let state = State::from(selected);
    let button = face(t, Kind::Tab, t.accent, state)
        .px(px(if compact { 4. } else { 10. }))
        .relative()
        // Drawn inside the tab, so selecting it never moves the label.
        // Selection keeps the old width (no side borders) and rise (one pixel up). The rise is an
        // offset, and the extra top padding keeps the label where the unselected tab puts it.
        .when(selected, |d| {
            d.bg(rgb(t.background))
                .text_color(rgb(t.foreground))
                .border_l_0()
                .border_r_0()
                .border_b_0()
                .h(px(31.))
                .relative()
                .top(px(-1.5))
                .left(px(1.))
                .pt(px(2.))
                .child(
                    // The old 2 px bottom border with its round corners, on the tab's outer box.
                    // Top and bottom offsets reach the 1 px top and bottom borders; sides have none.
                    div()
                        .absolute()
                        .top(px(-1.))
                        .bottom(px(-1.))
                        .left_0()
                        .right_0()
                        .rounded(px(5.))
                        .border_1()
                        .border_color(rgb(t.control_border()))
                        .child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_1()
                                .right_1()
                                .h(px(2.))
                                .bg(rgb(t.accent)),
                        ),
                )
        })
        .id(id)
        .role(Role::Tab)
        .aria_label(label)
        .aria_selected(selected);
    if !enabled {
        return button.cursor_default();
    }
    button
        .focusable()
        .tab_stop(selected)
        .cursor_pointer()
        .hover(|d| {
            if selected {
                d.bg(rgb(t.wash(t.accent, 22)))
            } else {
                hover(d, t, Kind::Tab, t.accent)
            }
        })
        .active(|d| pressed(d, t, Kind::Tab, t.accent))
        .focus_visible(|d| ring(d, t))
}

fn link(button: Button, t: Theme, state: State) -> Button {
    button.underline().when(state == State::On, |d| {
        d.child(Icon::Right.draw(14., t.accent))
    })
}

pub(crate) fn standalone_rail_button(
    t: Theme,
    id: impl Into<ElementId>,
    label: String,
    enabled: bool,
    compact: bool,
) -> Button {
    let button = rail_tab(t, id, label, false, enabled, compact);
    if enabled {
        button.role(Role::Button).tab_stop(true)
    } else {
        button.role(Role::Label)
    }
}

#[derive(IntoElement)]
pub(crate) struct TipAboveButton(pub(crate) Button, pub(crate) &'static str, pub(crate) Theme);

impl RenderOnce for TipAboveButton {
    fn render(self, w: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let Self(button, text, t) = self;
        let hover = w.use_keyed_state("tip-above-button", cx, |_, _| false);
        let shown = *hover.read(cx);
        button
            .relative()
            .on_hover(move |over, _, cx| {
                hover.update(cx, |shown, cx| {
                    *shown = *over;
                    cx.notify();
                });
            })
            .when(shown, |d| {
                d.child(gpui::deferred(
                    div()
                        .absolute()
                        .bottom_full()
                        .right_0()
                        .mb_3()
                        .child(cx.new(|_| crate::connection::Tip(text.into(), t))),
                ))
            })
    }
}

enum TipAnchor {
    Below,
    Offset(f32, f32),
    AboveEnd,
}

#[derive(IntoElement)]
pub(crate) struct Tool {
    id: ElementId,
    button: Button,
    name: &'static str,
    theme: Theme,
    state: State,
    icon: Icon,
    icon_size: f32,
    tip_anchor: Option<TipAnchor>,
}
impl Tool {
    /// Pin both pointer and keyboard tips relative to the button, clear of adjacent content.
    pub(crate) fn tip_at(mut self, left: f32, top: f32) -> Self {
        self.tip_anchor = Some(TipAnchor::Offset(left, top));
        self
    }
    pub(crate) fn tip_above_end(mut self) -> Self {
        self.tip_anchor = Some(TipAnchor::AboveEnd);
        self
    }
    pub(crate) fn tip_below(mut self) -> Self {
        self.tip_anchor = Some(TipAnchor::Below);
        self
    }
    pub(crate) fn trailing(mut self, icon_size: f32, badge: Option<Div>) -> Self {
        self.icon_size = icon_size;
        self.button = self
            .button
            .items_center()
            .justify_end()
            .gap_1()
            .children(badge);
        self
    }
}
impl RenderOnce for Tool {
    fn render(self, w: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let t = self.theme;
        let name = self.name;
        #[cfg(test)]
        {
            let mut node = gpui::accesskit::Node::new(Role::Button);
            self.button.write_a11y_info(&mut node);
            assert_eq!(node.label(), Some(name));
        }
        let focus = w
            .use_keyed_state(self.id.clone(), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let enabled = self.state.accepts_input();
        let focused = enabled && focus.is_focused(w) && w.last_input_was_keyboard();
        let mut square = face(t, Kind::Tool, t.accent, self.state)
            .w(px(32.))
            .px_0()
            .child(self.icon.draw(
                self.icon_size,
                if self.state == State::On {
                    t.accent
                } else {
                    t.foreground
                },
            ));
        if focused {
            square = ring(square, t);
        }
        let hovered = self
            .tip_anchor
            .as_ref()
            .map(|_| w.use_keyed_state(self.id, cx, |_, _| false));
        let show_tip = enabled && (focused || hovered.as_ref().is_some_and(|h| *h.read(cx)));
        self.button
            .when(enabled, |d| {
                d.track_focus(&focus)
                    .tab_stop(true)
                    .cursor_pointer()
                    .group("rail-tool")
                    .map(|d| {
                        if let Some(hover) = hovered {
                            d.on_hover(move |over, _, cx| {
                                hover.update(cx, |shown, cx| {
                                    *shown = *over;
                                    cx.notify();
                                });
                            })
                        } else {
                            d.tooltip(move |_, cx| {
                                cx.new(|_| crate::connection::Tip(name.into(), t)).into()
                            })
                        }
                    })
            })
            .child(square.id("tool-face").when(enabled, |s| {
                s.group_hover("rail-tool", |s| hover(s, t, Kind::Tool, t.accent))
                    .group_active("rail-tool", |s| down(s, t, Kind::Tool, t.accent))
            }))
            .when(show_tip, |d| {
                d.child(gpui::deferred(
                    div()
                        .absolute()
                        .map(|tip| match self.tip_anchor {
                            Some(TipAnchor::Offset(left, top)) => {
                                tip.left(px(left)).top(px(top)).w(px(144.))
                            }
                            Some(TipAnchor::AboveEnd) => tip.right_0().top(px(-42.)).w(px(108.)),
                            Some(TipAnchor::Below) | None => tip.right_0().top(px(34.)),
                        })
                        .child(cx.new(|_| crate::connection::Tip(name.into(), t))),
                ))
            })
    }
}
pub(crate) fn icon_button(
    t: Theme,
    id: impl Into<ElementId>,
    name: &'static str,
    icon: Icon,
    width: f32,
    state: State,
    click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> Tool {
    let id = id.into();
    let button = div()
        .id(id.clone())
        .role(Role::Button)
        .aria_label(name)
        .map(crate::hit!(name))
        .w(px(width))
        .h(px(32.))
        .flex_none()
        .flex()
        .justify_center()
        .when(state.accepts_input(), |d| d.on_click(click));
    Tool {
        tip_anchor: None,
        id,
        button,
        name,
        theme: t,
        state,
        icon,
        icon_size: 16.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_have_a_three_pixel_bottom_edge_without_growing() {
        let t = Theme::default();
        for mut button in [
            secondary(t, "key", "Refresh".into(), State::Rest),
            primary(t, "main", "Approve".into(), State::Rest),
        ] {
            assert_eq!(button.style().size.height, Some(px(32.).into()));
            assert_eq!(button.style().border_widths.bottom, Some(px(3.).into()));
        }
    }

    #[test]
    fn keys_depress_inside_their_fixed_slots() {
        let t = Theme::default();
        for kind in [Kind::Primary, Kind::Secondary] {
            let mut rest = face(t, kind, t.accent, State::Rest);
            let mut pressed = down(face(t, kind, t.accent, State::Rest), t, kind, t.accent);
            assert_eq!(pressed.style().size, rest.style().size);
            assert_eq!(pressed.style().border_widths.bottom, Some(px(1.).into()));
            assert_eq!(pressed.style().padding.top, Some(px(4.).into()));
        }
    }

    #[test]
    fn unavailable_keys_are_flat_and_busy_keys_keep_their_footprint() {
        let t = Theme::default();
        for kind in [Kind::Primary, Kind::Secondary] {
            let mut rest = face(t, kind, t.accent, State::Rest);
            let mut disabled = face(t, kind, t.accent, State::Disabled);
            assert_eq!(disabled.style().size, rest.style().size);
            assert_eq!(disabled.style().border_widths.bottom, Some(px(1.).into()));
            assert_eq!(
                disabled.style().border_style,
                Some(gpui::BorderStyle::Dashed)
            );
            assert_eq!(disabled.style().text.color, Some(rgb(t.muted).into()));
            let mut busy = face(t, kind, t.accent, State::Busy("Saving…"));
            assert_eq!(busy.style().size, rest.style().size);
            assert_eq!(busy.style().text.color, Some(rgb(t.foreground).into()));
        }
    }

    #[test]
    fn hover_and_focus_reveal_without_changing_borders_or_padding() {
        let t = Theme::default();
        for kind in [
            Kind::Primary,
            Kind::Secondary,
            Kind::Menu,
            Kind::Tab,
            Kind::Tool,
        ] {
            let mut rest = face(t, kind, t.accent, State::Rest);
            let mut hover = face(t, kind, t.accent, State::Hover);
            let mut focus = face(t, kind, t.accent, State::Focus);
            assert_ne!(rest.style().background, hover.style().background);
            assert!(focus.style().box_shadow.is_some());
            for reached in [&mut hover, &mut focus] {
                assert_eq!(reached.style().size, rest.style().size);
                assert_eq!(reached.style().border_widths, rest.style().border_widths);
                assert_eq!(reached.style().padding, rest.style().padding);
            }
        }
    }

    #[test]
    fn closed_dropdown_has_no_box() {
        let t = Theme::default();
        let mut picker = dropdown(t, "picker", None, "Projects".into(), State::Rest);
        assert_eq!(picker.style().size.height, Some(px(32.).into()));
        assert_eq!(picker.style().background, None);
        assert_eq!(picker.style().border_color, Some(gpui::transparent_black()));
    }

    #[test]
    fn dropdown_keeps_its_label_value_and_caret_state_accessible() {
        let t = Theme::default();
        let mut open = dropdown(t, "sort", Some("Sort"), "By kind".into(), State::On);
        let mut a11y = gpui::accesskit::Node::new(Role::Button);
        open.write_a11y_info(&mut a11y);
        assert_eq!(a11y.label(), Some("Sort By kind"));
        assert_eq!(a11y.is_expanded(), Some(true));
        assert!(open.style().background.is_some());
        assert_eq!(open.style().border_color, Some(gpui::transparent_black()));
    }

    #[test]
    fn form_dropdown_keeps_a_border_when_closed_and_open() {
        let t = Theme::default();
        for open in [false, true] {
            let mut field = form_dropdown(
                t,
                div().h(px(32.)),
                "pause",
                "Pause until".into(),
                open.into(),
            );
            assert_eq!(
                field.style().border_color,
                Some(rgb(t.control_border()).into())
            );
            assert_eq!(field.style().border_widths.bottom, Some(px(1.).into()));
            assert_eq!(field.style().size.height, Some(px(32.).into()));
        }
    }

    #[test]
    fn unselected_top_bar_tab_has_no_box() {
        let t = Theme::default();
        let mut tab = rail_tab(t, "local", "Local".into(), false, true, false);
        assert_eq!(tab.style().background, None);
        assert_eq!(tab.style().border_color, Some(gpui::transparent_black()));
    }

    #[test]
    fn icon_tool_is_quiet_in_its_full_size_target() {
        let t = Theme::default();
        let mut tool = face(t, Kind::Tool, t.accent, State::Rest);
        assert_eq!(tool.style().size.height, Some(px(32.).into()));
        assert_eq!(tool.style().background, None);
        assert_eq!(tool.style().border_color, Some(gpui::transparent_black()));
    }

    #[test]
    fn choices_show_only_the_selected_keys_on_the_track() {
        let t = Theme::default();
        let mut off = choice(t, "age", "Age", State::Rest, false, true);
        let mut on = choice(t, "priority", "Priority", State::On, true, false);
        assert_eq!(off.style().background, None);
        assert_eq!(
            on.style().background,
            Some(gpui::Fill::Color(rgb(t.surface).into()))
        );
        assert_eq!(
            on.style().border_color,
            Some(rgb(t.control_border()).into())
        );
    }

    #[test]
    fn result_is_flat_and_non_interactive() {
        let mut receipt = status_receipt("Sent back".into(), Theme::default().colors[2], None);
        assert_eq!(receipt.style().mouse_cursor, Some(gpui::CursorStyle::Arrow));
        assert_eq!(receipt.style().border_color, None);
        assert_eq!(receipt.style().background, None);
        assert!(receipt.interactivity().element_id.is_none());
        assert!(receipt.a11y_role().is_none());
    }

    #[test]
    fn waiting_count_tints_only_above_zero_and_brackets_plain_totals() {
        let t = Theme::default();
        assert_eq!(Theme::count_bracket(0), "(0)");
        assert_eq!(Theme::count_bracket(7), "(7)");
        let mut zero = t.waiting_count(0, "waiting");
        assert_eq!(zero.style().background, None);
        assert_eq!(zero.style().text.color, Some(rgb(t.muted).into()));
        let mut waiting = t.waiting_count(2, "waiting");
        assert_eq!(
            waiting.style().background,
            Some(gpui::Fill::Color(rgb(t.wash(t.needs_you, 15)).into()))
        );
        assert_eq!(waiting.style().text.color, Some(rgb(t.needs_you).into()));
    }
}
