//! Keep the copy target in the tab order even when the pointer is elsewhere.
use crate::theme::{Icon, Theme};
use gpui::{App, Div, IntoElement, SharedString, Stateful, Window, div, prelude::*, px, rgb};

mod epic;

#[derive(IntoElement)]
struct CopyIcon {
    id: String,
    theme: Theme,
    tip_left: f32,
}

#[derive(IntoElement)]
struct RailNumber {
    id: String,
    theme: Theme,
    with_id: bool,
}

pub(super) fn beside_number(id: &str, theme: Theme) -> impl IntoElement + use<> {
    RailNumber {
        id: id.to_owned(),
        theme,
        with_id: false,
    }
}

pub(super) fn rail_reveal(row: Stateful<Div>, id: &str, theme: Theme) -> Stateful<Div> {
    row.group("rail-number")
        .map(crate::hit!(format!("Reveal number {id}")))
        .child(RailNumber {
            id: id.to_owned(),
            theme,
            with_id: true,
        })
}

pub(super) fn rail_line(content: Div, source: &str, id: &str, t: Theme) -> Div {
    let row = div()
        .id(SharedString::from(format!("number-{source}-{id}")))
        .map(crate::hit!(format!("rail {source}")))
        .flex()
        .items_center()
        .child(content.flex_1().min_w_0());
    div().child(rail_reveal(row, id, t))
}

impl RenderOnce for RailNumber {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, theme, with_id } = self;
        let focus = w.use_state(cx, |_, cx| cx.focus_handle()).read(cx).clone();
        let group = if with_id {
            "rail-number"
        } else {
            "board-number"
        };
        div()
            .id(SharedString::from(format!("rail-number-{id}")))
            .track_focus(&focus)
            // As before, let primary row actions precede Copy in the tab order.
            .tab_group()
            .tab_index(1)
            .tab_stop(false)
            .map(crate::hit!(format!("Number area {id}")))
            .flex()
            .items_center()
            .flex_none()
            .gap_1()
            // The 32 px target centres on the 18 px line. Hidden is opacity only: the slot keeps its width.
            .h(px(18.))
            .when(!focus.contains_focused(w, cx), |d| {
                d.opacity(0.).group_hover(group, |s| s.opacity(1.))
            })
            .when(with_id, |d| {
                d.child(
                    div()
                        .pl_1()
                        .text_xs()
                        .whitespace_nowrap()
                        .text_color(rgb(theme.muted))
                        .child(id.clone()),
                )
            })
            .child(CopyIcon {
                id,
                theme,
                tip_left: if with_id { -112. } else { 0. },
            })
    }
}

pub(super) fn timeline_copy(id: &str, shown: bool, theme: Theme) -> Div {
    div()
        .flex_none()
        .map(crate::hit!(format!("Number area {id}")))
        .when(!shown, |d| d.opacity(0.))
        .child(CopyIcon {
            id: id.to_owned(),
            theme,
            tip_left: 0.,
        })
}

impl RenderOnce for CopyIcon {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let copied = w.use_state(cx, |_, _| None::<gpui::Task<()>>);
        let done = copied.read(cx).is_some();
        let (label, icon) = if done {
            ("Copied", Icon::Check)
        } else {
            ("Copy number", Icon::Files)
        };
        let id = self.id;
        let target = SharedString::from(format!("copy-icon-{id}"));
        #[cfg(test)]
        let hit = format!("{label} {id}");
        let copy = move |cx: &mut App| {
            cx.stop_propagation();
            docket_platform::copy_text(cx, &id);
            copied.update(cx, |reset, cx| {
                *reset = Some(cx.spawn(async move |state, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1500))
                        .await;
                    drop(state.update(cx, |task, cx| {
                        *task = None;
                        cx.notify();
                    }));
                }));
                cx.notify();
            });
        };
        let keyboard = copy.clone();
        div()
            .id(target)
            .flex_none()
            .on_key_down(move |e, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") && !e.is_held {
                    keyboard(cx);
                }
            })
            .map(crate::hit!(hit))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                crate::kit::icon_button(
                    self.theme,
                    "copy-ticket",
                    label,
                    icon,
                    32.,
                    crate::kit::State::Rest,
                    move |_, _, cx| copy(cx),
                )
                .tip_at(self.tip_left, -42.),
            )
    }
}

#[derive(IntoElement)]
struct Number {
    id: String,
    presentation: Presentation,
    theme: Theme,
}

pub(super) fn board_copy(id: &str, theme: Theme) -> impl IntoElement + use<> {
    Number {
        id: id.to_owned(),
        presentation: Presentation::Board,
        theme,
    }
}

enum Presentation {
    Board,
    Tile {
        selected: bool,
    },
    Inline {
        selected: bool,
    },
    PullHeader,
    PullHeaderIcon,
    ListOverlay {
        compact: bool,
        focus: gpui::FocusHandle,
    },
}

pub(crate) fn list_overlay(line: Div, id: &str, parent: &docket_core::Ticket, theme: Theme) -> Div {
    line.relative().child(epic::Reveal {
        id_len: id.len(),
        prefix: format!("{id} · "),
        name: parent.title.clone(),
        parent: parent.id.clone(),
        theme,
    })
}

// The copy icon for a Graph card; the caller draws the ID beside it.
pub(crate) fn tile_copy(id: &str, selected: bool, theme: Theme) -> impl IntoElement + use<> {
    Number {
        id: id.to_owned(),
        presentation: Presentation::Tile { selected },
        theme,
    }
}

pub(crate) fn reveal(row: Stateful<Div>, id: &str, selected: bool, theme: Theme) -> Stateful<Div> {
    if id.is_empty() || id == crate::board::UNASSIGNED {
        return row;
    }
    row.group("ticket-number").child(Number {
        id: id.to_owned(),
        presentation: Presentation::Inline { selected },
        theme,
    })
}

// Reserve width beside the header label, but let the existing line set its height.
pub(crate) fn pull_header_copy(id: &str, theme: Theme) -> Div {
    div()
        .relative()
        .flex_none()
        .w(px(160.))
        .max_w(gpui::relative(0.42))
        .h(px(20.))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_end()
                .whitespace_nowrap()
                .child(Number {
                    id: id.to_owned(),
                    presentation: Presentation::PullHeader,
                    theme,
                }),
        )
}

pub(crate) fn pull_header_copy_icon(id: &str, theme: Theme) -> Div {
    div().flex_none().child(Number {
        id: id.to_owned(),
        presentation: Presentation::PullHeaderIcon,
        theme,
    })
}

pub(crate) fn pull_header_copy_probe() -> Div {
    div()
        .flex()
        .text_xs()
        .gap_2()
        .whitespace_nowrap()
        .child(div().w_0())
        .child(copy_outline(div()).child("Copy number"))
}

fn copy_outline<D: Styled>(d: D) -> D {
    d.rounded_md().border_1().px_1()
}

pub(crate) fn named_line(content: Div, source: &str, id: &str, t: Theme) -> Div {
    let row = div()
        .id(SharedString::from(format!("number-{source}-{id}")))
        .flex()
        .items_center()
        .gap_2()
        .child(content.flex_1().min_w_0());
    div().child(reveal(row, id, false, t))
}

impl Presentation {
    fn uses_icon(&self) -> bool {
        matches!(
            self,
            Self::Board
                | Self::Tile { .. }
                | Self::PullHeaderIcon
                | Self::ListOverlay { compact: true, .. }
        )
    }

    fn style(&self, d: Stateful<Div>, t: Theme) -> Stateful<Div> {
        match self {
            Self::Board => d
                .focusable()
                .opacity(0.)
                .group_hover("board-number", |d| d.opacity(1.)),
            Self::Tile { selected } => d.focusable().when(!selected, |d| {
                d.opacity(0.)
                    .group_hover("ticket-number", |d| d.opacity(1.))
            }),
            Self::Inline { selected } => d.focusable().when(!selected, |d| {
                d.opacity(0.)
                    .group_hover("ticket-number", |d| d.opacity(1.))
            }),
            Self::PullHeader | Self::PullHeaderIcon => d
                .max_w_full()
                .focusable()
                .opacity(0.)
                .group_hover("ticket-number", |d| d.opacity(1.)),
            // Keep both button borders inside the clipped second line.
            Self::ListOverlay { compact, focus } => d
                .track_focus(focus)
                .size_full()
                .justify_start()
                .when(*compact, Styled::gap_1)
                .bg(rgb(t.surface))
                .line_height(px(16.)),
        }
    }
}

fn parent_id(id: String, overlay: bool) -> Div {
    div()
        .map(|d| {
            if overlay {
                d.flex_none().whitespace_nowrap()
            } else {
                d.min_w_0().truncate()
            }
        })
        .map(crate::hit!(format!("Parent ID {id}")))
        .child(id)
}

impl RenderOnce for Number {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let t = self.theme;
        let copied = w.use_state(cx, |_, _| false);
        let label = if *copied.read(cx) {
            "Copied"
        } else {
            "Copy number"
        };
        let reset = copied.clone();
        let value = id.clone();
        #[cfg(test)]
        let hit = format!("{label} {id}");
        let copy = move |cx: &mut App| {
            docket_platform::copy_text(cx, &value);
            copied.update(cx, |done, cx| {
                *done = true;
                cx.notify();
            });
            cx.stop_propagation();
        };
        let key = copy.clone();
        let header_icon = matches!(self.presentation, Presentation::PullHeaderIcon);
        let compact = self.presentation.uses_icon();
        div()
            .id(SharedString::from(format!("copy-number-{id}")))
            .flex()
            .items_center()
            .justify_end()
            .flex_none()
            .gap_2()
            .text_xs()
            .min_w_0()
            .text_color(rgb(t.muted))
            .cursor_pointer()
            .map(|d| self.presentation.style(d, t))
            .map(crate::hit!(format!("Number area {id}")))
            .tab_stop(true)
            .tab_index(1)
            .focus(|d| d.opacity(1.).text_color(rgb(t.accent)))
            .when(header_icon, |d| {
                d.role(gpui::Role::Button).aria_label(label)
            })
            .when(
                !header_icon
                    && !matches!(
                        self.presentation,
                        Presentation::Board | Presentation::Tile { .. }
                    ),
                |row| {
                    let overlay = matches!(self.presentation, Presentation::ListOverlay { .. });
                    row.child(parent_id(id, overlay))
                },
            )
            .child(
                div()
                    .id("copy-ticket")
                    .map(crate::hit!(hit))
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| copy(cx))
                    .flex_none()
                    .map(copy_outline)
                    .border_color(rgb(t.border))
                    .text_color(rgb(t.accent))
                    .when(!compact, |d| d.child(label))
                    .when(compact, |d| {
                        d.px(px(2.))
                            .when(!header_icon, |d| {
                                d.role(gpui::Role::Button).aria_label(label)
                            })
                            .tooltip(move |_, cx| {
                                cx.new(|_| crate::connection::Tip(label.into(), t)).into()
                            })
                            .child(
                                if label == "Copied" {
                                    Icon::Check
                                } else {
                                    Icon::Files
                                }
                                .draw(14., t.accent),
                            )
                    }),
            )
            .on_hover(move |over, _, cx| {
                if !over {
                    reset.update(cx, |done, cx| {
                        *done = false;
                        cx.notify();
                    });
                }
            })
            .on_key_down(move |e, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") && !e.is_held {
                    key(cx);
                }
            })
    }
}
