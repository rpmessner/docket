//! Floating actions beside an approval row. Pointer and keyboard share the
//! context menu's navigation model; the trigger keeps keyboard focus.
use super::{Input, Menu};
use crate::{
    Shell, kit,
    theme::{Icon, Theme},
};
use gpui::{
    Anchor, AnchoredPositionMode, App, Bounds, DispatchPhase, Div, Entity, FocusHandle, Pixels,
    Role, ScrollDelta, ScrollEvent, SharedString, Stateful, WeakEntity, Window, anchored, canvas,
    deferred, div, point, prelude::*, px, rgb, size,
};

type Run = Box<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

pub(crate) struct Item {
    label: &'static str,
    icon: Icon,
    choice: Choice,
    danger: bool,
}

enum Choice {
    Available(Run),
    Refused(&'static str),
}

impl Item {
    pub(crate) fn action(
        label: &'static str,
        icon: Icon,
        run: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
    ) -> Self {
        Self {
            label,
            icon,
            choice: Choice::Available(Box::new(run)),
            danger: false,
        }
    }

    pub(crate) fn refused(label: &'static str, icon: Icon, reason: &'static str) -> Self {
        Self {
            label,
            icon,
            choice: Choice::Refused(reason),
            danger: false,
        }
    }

    pub(crate) fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub(crate) fn copy(id: &str) -> Self {
        let id = id.to_owned();
        Self::action("Copy number", Icon::Clipboard, move |_, _, cx| {
            docket_platform::copy_text(cx, &id);
        })
    }
}

struct Local {
    focus: FocusHandle,
    menu: Menu<(), &'static str>,
    trigger: Bounds<Pixels>,
}

type Change = Input<(), &'static str>;

#[derive(IntoElement)]
struct Trigger {
    key: SharedString,
    ticket: String,
    items: Vec<Item>,
    theme: Theme,
    shell: WeakEntity<Shell>,
    placement: Placement,
}

#[derive(Clone, Copy)]
enum Placement {
    Below,
    Above,
    AboveLeft,
    AboveRight,
}

pub(crate) fn desk_footer(
    scope: &str,
    id: &str,
    primary: impl IntoElement,
    items: Vec<Item>,
    chat: Option<(Div, Option<Div>)>,
    t: Theme,
    shell: WeakEntity<Shell>,
) -> Div {
    desk_footer_at(
        (scope, id),
        primary,
        items,
        chat,
        t,
        shell,
        Placement::AboveLeft,
    )
}

pub(crate) fn trailing_desk_footer(
    scope: &str,
    id: &str,
    primary: impl IntoElement,
    items: Vec<Item>,
    chat: Option<(Div, Option<Div>)>,
    t: Theme,
    shell: WeakEntity<Shell>,
) -> Div {
    desk_footer_at(
        (scope, id),
        primary,
        items,
        chat,
        t,
        shell,
        Placement::AboveRight,
    )
}

fn desk_footer_at(
    (scope, id): (&str, &str),
    primary: impl IntoElement,
    items: Vec<Item>,
    chat: Option<(Div, Option<Div>)>,
    t: Theme,
    shell: WeakEntity<Shell>,
    placement: Placement,
) -> Div {
    let (chat, error) = chat.map_or((None, None), |(button, error)| (Some(button), error));
    let tools = div()
        .flex()
        .items_center()
        .gap_1()
        .children(chat)
        .children(trigger(scope, id, items, t, placement, shell));
    let line = if matches!(placement, Placement::AboveRight) {
        div()
            .flex()
            .items_center()
            .gap_2()
            .justify_end()
            .child(primary)
            .child(tools)
    } else {
        footer_line(tools, primary)
    };
    footer_frame(format!("desk-footer-{scope}-{id}"), line, error)
}

pub(crate) fn card_footer(
    id: &str,
    primary: Div,
    items: Vec<Item>,
    chat: Option<(Div, Option<Div>)>,
    t: Theme,
    shell: WeakEntity<Shell>,
) -> Div {
    let (chat, error) = chat.map_or((None, None), |(button, error)| (Some(button), error));
    footer_frame(
        format!("question-card-footer-{id}"),
        CardLine {
            chat,
            primary,
            trigger: trigger("question-card", id, items, t, Placement::AboveLeft, shell),
        },
        error,
    )
}

fn footer_frame(key: String, line: impl IntoElement, error: Option<Div>) -> Div {
    // Paired lists can show several cards at once. Scope each tool's keyed focus here.
    div().child(
        div()
            .id(SharedString::from(key))
            .flex()
            .flex_col()
            .gap_1()
            .on_key_down(kit::tab_key)
            .child(line)
            .children(error),
    )
}

fn footer_line(tools: Div, primary: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(tools)
        .child(primary)
}

#[derive(IntoElement)]
struct CardLine {
    chat: Option<Div>,
    primary: Div,
    trigger: Option<Trigger>,
}

impl RenderOnce for CardLine {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        // The inset matches Chat and the tool gap. It yields on the narrowest split
        // so the menu can use the whole card rather than spilling past its edge.
        let inset = self.chat.is_some().then(|| div().w(px(36.)));
        let mut tools = div().flex().items_center().gap_1().children(self.chat);
        let mut popup = None;
        if let Some(trigger) = self.trigger {
            let (id, t) = (trigger.ticket.clone(), trigger.theme);
            let (button, actions) = trigger.button(w, cx);
            tools = tools.child(button.when_some(actions.as_ref(), |d, a| {
                d.child(track_trigger(a.state.clone()))
            }));
            popup = actions.map(|a| {
                div()
                    .absolute()
                    .bottom_full()
                    .left_0()
                    .right_0()
                    .mb(px(2.))
                    .flex()
                    .children(inset)
                    .child(
                        deferred(panel(&a, &id, t, cx).w(px(246.)).max_w_full().flex_none())
                            .with_priority(2),
                    )
            });
        }
        footer_line(tools, self.primary).relative().children(popup)
    }
}

pub(crate) fn rail(
    scope: &str,
    ticket: &str,
    primary: Div,
    items: Vec<Item>,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    let line = div()
        .flex()
        .items_center()
        .justify_end()
        .gap_1()
        .child(primary);
    line.children(trigger(
        scope,
        ticket,
        items,
        t,
        Placement::Below,
        cx.weak_entity(),
    ))
}

pub(crate) fn footer_menu(
    scope: &str,
    ticket: &str,
    items: Vec<Item>,
    t: Theme,
    cx: &Context<Shell>,
) -> Option<impl IntoElement> {
    trigger(scope, ticket, items, t, Placement::Above, cx.weak_entity())
}

fn trigger(
    scope: &str,
    ticket: &str,
    items: Vec<Item>,
    t: Theme,
    placement: Placement,
    shell: WeakEntity<Shell>,
) -> Option<Trigger> {
    (!items.is_empty()).then(|| Trigger {
        key: format!("row-menu-{scope}-{ticket}").into(),
        ticket: ticket.into(),
        items,
        theme: t,
        shell,
        placement,
    })
}

fn change(
    state: &Entity<Local>,
    input: Change,
    w: &mut Window,
    cx: &mut App,
) -> Option<&'static str> {
    let action = state.update(cx, |state, _| state.menu.handle(input));
    w.refresh();
    action.map(|((), label)| label)
}

#[derive(Clone)]
struct Actions {
    state: Entity<Local>,
    items: Entity<Vec<Item>>,
    shell: WeakEntity<Shell>,
}

impl Actions {
    fn activate(&self, w: &mut Window, cx: &mut App) {
        if let Some(label) = change(&self.state, Input::Activate, w, cx) {
            self.items.update(cx, |items, cx| {
                if let Some(item) = items.iter().find(|item| item.label == label)
                    && let Choice::Available(run) = &item.choice
                {
                    drop(self.shell.update(cx, |shell, cx| run(shell, w, cx)));
                }
            });
        }
    }
}

impl RenderOnce for Trigger {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ticket, t, placement) = (self.ticket.clone(), self.theme, self.placement);
        let (button, actions) = self.button(w, cx);
        button.when_some(actions, |d, actions| {
            overlay(d, &actions, &ticket, t, placement, cx)
        })
    }
}

impl Trigger {
    fn button(self, w: &mut Window, cx: &mut App) -> (Stateful<Div>, Option<Actions>) {
        let state = w.use_keyed_state(self.key.clone(), cx, |_, cx| Local {
            focus: cx.focus_handle().tab_stop(true),
            menu: Menu::Closed,
            trigger: Bounds::default(),
        });
        let focus = state.read(cx).focus.clone();
        let rows: Vec<_> = self
            .items
            .iter()
            .map(|item| super::Item {
                action: item.label,
                enabled: matches!(item.choice, Choice::Available(_)),
            })
            .collect();
        let expanded = focus.is_focused(w)
            && matches!(&state.read(cx).menu, Menu::Open { rows: shown, .. } if *shown == rows);
        let close_preview = matches!(self.placement, Placement::Above).then(|| self.shell.clone());
        let mouse_preview = close_preview.clone();
        let actions = expanded.then(|| Actions {
            state: state.clone(),
            items: cx.new(|_| self.items),
            shell: self.shell,
        });
        let keyboard = actions.clone();
        let mouse = state.clone();
        let click_rows = rows.clone();
        let button = kit::row_menu_trigger(
            self.theme,
            self.key,
            format!("More actions for {}", self.ticket),
            expanded,
            &focus,
        )
        .key_context("RowMoreActions")
        .on_click(move |_, w, cx| {
            focus.focus(w, cx);
            let event = if expanded {
                Input::Dismiss
            } else {
                close_first_preview(mouse_preview.as_ref(), cx);
                Input::Open((), click_rows.clone())
            };
            change(&mouse, event, w, cx);
            cx.stop_propagation();
        })
        .on_key_down(move |e, w, cx| {
            let key = e.keystroke.key.as_str();
            if e.is_held && matches!(key, "enter" | "space") {
                w.prevent_default();
                cx.stop_propagation();
                return;
            }
            let event = match (expanded, key) {
                (false, "enter" | "space" | "down") => {
                    close_first_preview(close_preview.as_ref(), cx);
                    Input::Open((), rows.clone())
                }
                (true, "escape") => Input::Dismiss,
                (true, "down") => Input::Next,
                (true, "up") => Input::Previous,
                (true, "enter" | "space") => Input::Activate,
                (true, "tab") => {
                    change(&state, Input::Dismiss, w, cx);
                    return;
                }
                _ => return,
            };
            if matches!(event, Input::Activate) {
                if let Some(actions) = &keyboard {
                    actions.activate(w, cx);
                }
            } else {
                change(&state, event, w, cx);
            }
            w.prevent_default();
            cx.stop_propagation();
        });
        (button, actions)
    }
}

fn close_first_preview(shell: Option<&WeakEntity<Shell>>, cx: &mut App) {
    if let Some(shell) = shell {
        drop(shell.update(cx, |shell, cx| {
            shell.close_first_preview();
            cx.notify();
        }));
    }
}

fn overlay(
    anchor: Stateful<Div>,
    actions: &Actions,
    ticket: &str,
    t: Theme,
    placement: Placement,
    cx: &App,
) -> Stateful<Div> {
    let (edge, attach, offset, width) = match placement {
        Placement::Below => (Anchor::TopRight, Anchor::BottomRight, px(2.), px(202.)),
        Placement::Above => (Anchor::BottomRight, Anchor::TopRight, px(-2.), px(202.)),
        Placement::AboveLeft => (Anchor::BottomLeft, Anchor::TopLeft, px(-2.), px(246.)),
        Placement::AboveRight => (Anchor::BottomRight, Anchor::TopRight, px(-2.), px(246.)),
    };
    let measure = actions.state.clone();
    let panel = panel(actions, ticket, t, cx).w(width);
    anchor.child(track_trigger(measure)).child(
        div().absolute().top_0().left_0().w_0().h_0().child(
            deferred(
                anchored()
                    .anchor(edge)
                    .position_mode(AnchoredPositionMode::Local)
                    .attach(
                        Bounds::new(point(px(0.), px(0.)), size(px(32.), px(32.))),
                        attach,
                    )
                    .offset(point(px(0.), offset))
                    .child(panel),
            )
            .with_priority(2),
        ),
    )
}

fn track_trigger(measure: Entity<Local>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), w, cx| {
            measure.update(cx, |state, _| state.trigger = bounds);
            w.on_mouse_event(move |e: &ScrollEvent, phase, w, cx| {
                if phase == DispatchPhase::Capture
                    && !matches!(e.delta,
                        ScrollDelta::Pixels(delta) if delta.x.abs() < px(1.) && delta.y.abs() < px(1.))
                {
                    change(&measure, Input::Dismiss, w, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

fn panel(actions: &Actions, ticket: &str, t: Theme, cx: &App) -> Stateful<Div> {
    let outside = actions.state.clone();
    let selected = outside.read(cx).menu.highlight();
    let surface = kit::menu_panel(t)
        .map(crate::hit!(format!("row menu {ticket}")))
        .id("row-menu-panel")
        .role(Role::Menu)
        .aria_label(format!("Actions for {ticket}"))
        .on_mouse_down_out(move |e, w, cx| {
            if !outside.read(cx).trigger.contains(&e.position) {
                change(&outside, Input::Dismiss, w, cx);
            }
        });
    actions
        .items
        .read(cx)
        .iter()
        .enumerate()
        .fold(surface, |panel, (i, item)| {
            let label = item.label;
            let active = selected == Some(label);
            let face = match item.choice {
                Choice::Available(_) => kit::menu_row(t, item.icon, label.into(), active, None),
                Choice::Refused(_) => kit::menu_row_disabled(t, item.icon, label.into(), None),
            }
            .when(item.danger, |d| d.text_color(rgb(t.colors[2])));
            let row = kit::menu_item(face, label, format!("{label} {ticket}"));
            let row = if let Choice::Refused(reason) = item.choice {
                div()
                    .child(row.aria_description(format!("Unavailable: {reason}")))
                    .child(
                        div()
                            .ml(px(33.))
                            .pr_2()
                            .pb_1()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .map(crate::hit!(reason))
                            .child(reason),
                    )
            } else {
                let hover = actions.state.clone();
                let click = actions.clone();
                div().child(
                    row.when(active, StatefulInteractiveElement::aria_active_descendant)
                        .on_mouse_move(move |_, w, cx| {
                            if hover.read(cx).menu.highlight() != Some(label) {
                                change(&hover, Input::Hover(i), w, cx);
                            }
                        })
                        .on_click(move |_, w, cx| {
                            change(&click.state, Input::Hover(i), w, cx);
                            click.activate(w, cx);
                            cx.stop_propagation();
                        }),
                )
            };
            panel
                .when(item.danger && i > 0, |d| {
                    d.child(div().mx_1().my_1().h(px(1.)).bg(rgb(t.border)))
                })
                .child(row)
        })
}
