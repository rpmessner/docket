//! The Projects menu rows: two lines per project, tools on the hovered or keyboard-focused row,
//! a grip to drag a row to a new place, and parked projects under their own heading.

use super::{Choice, Menu, Shell, Theme, menu_machine, order::ProjectOrder, summaries::Summary};
use crate::theme::Icon;
use gpui::{ClickEvent, Div, DragMoveEvent, Role, Stateful, Window, div, prelude::*, px, rgb};
use std::path::PathBuf;

/// What a drag from a row's grip carries.
#[derive(Clone)]
struct Held {
    root: PathBuf,
}

/// The row as it looks lifted under the pointer.
struct Lifted {
    name: String,
    line: String,
    t: Theme,
}

impl Render for Lifted {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = self.t.for_window(window);
        div()
            .w(px(400.))
            .text_size(px(13.))
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(rgb(t.accent))
            .bg(rgb(t.chrome))
            .shadow_lg()
            .text_color(rgb(t.foreground))
            .child(self.name.clone())
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(t.muted))
                    .child(self.line.clone()),
            )
    }
}

/// A 28px icon button. `hit` is how tests find it; `tip` is its tooltip and accessible name.
fn tool(
    t: Theme,
    id: (&'static str, usize),
    hit: &str,
    tip: String,
    icon: Icon,
    on: bool,
    click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let text = tip.clone();
    // Only the test build reads `hit`; the release macro drops it.
    let _: &str = hit;
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(tip)
        .map(crate::hit!(hit))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(6.))
        .cursor_pointer()
        .when(on, |d| d.bg(rgb(t.wash(t.accent, 15))))
        .hover(|d| d.bg(rgb(t.wash(t.foreground, 10))))
        .child(icon.draw(16., if on { t.accent } else { t.foreground }))
        .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(text.clone(), t)).into())
        .on_click(click)
}

impl Shell {
    /// The hovered row shows its tools; leaving it hides them again.
    fn hover_row(&mut self, i: usize, hovered: bool, cx: &mut Context<Self>) {
        let Some(menu) = &mut self.picker.menu else {
            return;
        };
        let next = if hovered {
            Some(i)
        } else if menu.hovered == Some(i) {
            None
        } else {
            return;
        };
        if menu.hovered != next {
            menu.hovered = next;
            cx.notify();
        }
    }

    /// A held row is over row `i`.
    fn drag_over(&mut self, i: usize, root: &std::path::Path, cx: &mut Context<Self>) {
        let Some(menu) = &mut self.picker.menu else {
            return;
        };
        if menu.step(menu_machine::Event::Grab).is_none() {
            return;
        }
        if menu.over != Some(i) || menu.dragging.as_deref() != Some(root) {
            menu.over = Some(i);
            menu.dragging = Some(root.to_path_buf());
            cx.notify();
        }
    }

    /// The held row was let go over row `i`.
    fn drop_on(&mut self, i: usize, held: &Held, cx: &mut Context<Self>) {
        let (Some(model), Some(menu)) = (&self.model, &self.picker.menu) else {
            return;
        };
        let target = match self.picker.choices(model, menu).get(i) {
            Some(Choice::Project(root)) => root.clone(),
            _ => return,
        };
        let Some(to) = ProjectOrder::read(model).index(&target) else {
            return;
        };
        self.place_project(&held.root, to, menu_machine::Event::Drop, cx);
    }

    /// The "All projects" row.
    fn all_row(&self, i: usize, choice: &Choice, menu: &Menu, t: Theme, cx: &Context<Self>) -> Div {
        let select = choice.clone();
        div().child(
            div()
                .flex()
                .items_center()
                .h(px(40.))
                .px_2()
                .rounded_md()
                .when(i == menu.active, |d| {
                    d.bg(rgb(t.wash(t.accent, 15))).text_color(rgb(t.accent))
                })
                .child(
                    div()
                        .id(("choose", i))
                        .map(crate::hit!("Choose All projects"))
                        .map(crate::hit!("All projects"))
                        .flex_1()
                        .min_w_0()
                        .cursor_pointer()
                        .hover(|d| d.text_color(rgb(t.accent)))
                        .child(self.project_label(choice, t, Some(cx)))
                        .on_click(
                            cx.listener(move |s, _, w, cx| s.choose_menu_scope(&select, w, cx)),
                        ),
                ),
        )
    }

    /// The grip a row is dragged by; it only shows (`grabbable`) on a row that can be moved.
    fn grip(
        i: usize,
        root: &std::path::Path,
        name: &str,
        line: &str,
        (grabbable, t): (bool, Theme),
    ) -> Stateful<Div> {
        let grip = div()
            .id(("grip", i))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .w(px(18.))
            .h(px(26.));
        if !grabbable {
            return grip;
        }
        let held = Held {
            root: root.to_path_buf(),
        };
        let (ghost_name, ghost_line) = (name.to_owned(), line.to_owned());
        grip.cursor_grab()
            .map(crate::hit!(format!("Reorder {name}")))
            .child(Icon::Grip.draw(16., t.muted))
            .on_drag(held, move |_, _, _, cx| {
                cx.new(|_| Lifted {
                    name: ghost_name.clone(),
                    line: ghost_line.clone(),
                    t,
                })
            })
    }

    /// A pinned row that isn't hovered keeps its filled pin mark.
    fn tools(
        i: usize,
        root: &std::path::Path,
        name: &str,
        (shown, _parked, pinned): (bool, bool, bool),
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let tools = div().flex().flex_none().items_center().gap(px(2.));
        if shown {
            let settings = root.to_path_buf();
            let pin = root.to_path_buf();
            let verb = if pinned { "Unpin" } else { "Pin" };
            tools
                .child(tool(
                    t,
                    ("settings", i),
                    &format!("Settings {name}"),
                    "Project settings".into(),
                    Icon::Settings,
                    false,
                    cx.listener(move |s, _, _, cx| s.open_settings(&settings, cx)),
                ))
                .child(tool(
                    t,
                    ("pin", i),
                    &format!("{verb} {name}"),
                    format!("{verb} {name}"),
                    if pinned { Icon::PinFilled } else { Icon::Pin },
                    pinned,
                    cx.listener(move |s, _, _, cx| s.pin(&pin, cx)),
                ))
        } else if pinned {
            tools.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(28.))
                    .map(crate::hit!(format!("Pinned {name}")))
                    .child(Icon::PinFilled.draw(14., t.accent)),
            )
        } else {
            tools
        }
    }

    fn project_chat_button(
        &self,
        i: usize,
        root: &std::path::Path,
        name: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let opening = self.picker.chat_opening.contains(root);
        let chat_root = root.to_path_buf();
        crate::kit::secondary(
            t,
            ("project-chat", i),
            if opening { "Opening…" } else { "Chat" }.into(),
            if opening {
                crate::kit::State::Busy("Opening chat")
            } else {
                crate::kit::State::Rest
            },
        )
        .aria_label(format!("Chat {name}"))
        .map(crate::hit!(format!("Chat {name}")))
        .flex_none()
        .when(!opening, |button| {
            button.on_click(
                cx.listener(move |s, _, _, cx| s.open_project_chat(chat_root.clone(), cx)),
            )
        })
    }

    /// Makes a row something a dragged project can be moved over and dropped on.
    fn drop_target(
        line: Stateful<Div>,
        i: usize,
        root: &std::path::Path,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let over = root.to_path_buf();
        line.on_drag_move::<Held>(cx.listener(move |s, e: &DragMoveEvent<Held>, _, cx| {
            if e.bounds.contains(&e.event.position) {
                let held = e.drag(cx).root.clone();
                if held != over {
                    s.drag_over(i, &held, cx);
                }
            }
        }))
        .on_drop(cx.listener(move |s, held: &Held, _, cx| s.drop_on(i, held, cx)))
    }

    /// The row for choice `i`, with the line a drop would land on drawn above or below it.
    pub(super) fn menu_row(
        &self,
        i: usize,
        choice: &Choice,
        menu: &Menu,
        order: Option<&ProjectOrder>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let Choice::Project(root) = choice else {
            return self.all_row(i, choice, menu, t, cx);
        };
        let name = choice.label();
        let parked = self.model.as_ref().is_some_and(|m| m.parked.contains(root));
        let active = i == menu.active;
        let shown = active || menu.hovered == Some(i);
        let pinned = self.picker.pins.contains(root);
        let line = menu
            .summaries
            .get(root)
            .map_or_else(|| Summary::none().line(parked), |s| s.line(parked));
        let index = order.and_then(|o| o.index(root));
        let draggable =
            !parked && menu.first.is_empty() && menu.query.is_empty() && index.is_some();
        let dragging = menu.state == menu_machine::State::Dragging && cx.has_active_drag();
        let source = menu
            .dragging
            .as_ref()
            .and_then(|r| order.and_then(|o| o.index(r)));
        let landing = (dragging && menu.over == Some(i) && menu.dragging.as_ref() != Some(root))
            .then(|| index.zip(source).map(|(here, from)| from > here))
            .flatten();
        let drop_line = || div().h(px(2.)).mx_2().rounded_full().bg(rgb(t.accent));

        let grip = Self::grip(i, root, &name, &line, (draggable && shown, t));

        let choose_root = root.clone();
        let choose = div()
            .id(("choose", i))
            .map(crate::hit!(format!("Choose {name}")))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .justify_center()
            .cursor_pointer()
            .when(parked, |d| d.opacity(0.7))
            .hover(|d| d.text_color(rgb(t.accent)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(26.))
                    .child(self.project_label(choice, t, Some(cx)))
                    .children(self.running_tag(menu, choice, t)),
            )
            .child(
                div()
                    .pl(px(31.))
                    .truncate()
                    .text_size(px(11.5))
                    .text_color(rgb(t.muted))
                    .map(crate::hit!(format!("Summary {name}: {line}")))
                    .child(line),
            )
            .on_click(cx.listener(move |s, _, w, cx| {
                s.choose_menu_scope(&Choice::Project(choose_root.clone()), w, cx);
            }));

        let tools = Self::tools(i, root, &name, (shown, parked, pinned), t, cx)
            .child(self.project_chat_button(i, root, &name, t, cx));

        let mut line = div()
            .id(("row", i))
            .flex()
            .items_center()
            .h(px(52.))
            .px_1()
            .gap_1()
            .rounded_md()
            .when(active, |d| {
                d.bg(rgb(t.wash(t.accent, 15))).text_color(rgb(t.accent))
            })
            .when(!active && menu.hovered == Some(i), |d| {
                d.bg(rgb(t.wash(t.foreground, 6)))
            })
            .on_hover(cx.listener(move |s, hovered, _, cx| s.hover_row(i, *hovered, cx)))
            .child(grip)
            .child(choose)
            .child(tools);
        if !parked {
            line = Self::drop_target(line, i, root, cx);
        }
        let error = menu
            .order_error
            .as_ref()
            .filter(|(path, _)| path == root)
            .map(|(_, text)| text);
        let chat_error = menu
            .chat_error
            .as_ref()
            .filter(|(path, _)| path == root)
            .map(|(_, text)| text);
        let line = super::order::with_error(div().child(line), chat_error, t);
        let line = super::order::with_error(line, error, t);
        div()
            .flex()
            .flex_col()
            .when(landing == Some(true), |d| d.child(drop_line()))
            .child(line)
            .when(landing == Some(false), |d| d.child(drop_line()))
    }
}
