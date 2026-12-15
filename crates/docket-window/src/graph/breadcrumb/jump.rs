use super::*;
use crate::menu::{self, Event as MenuEvent};
use gpui::{FocusHandle, KeyDownEvent, ScrollHandle, Window};

#[derive(Default)]
pub(in crate::graph) struct Jump {
    focus: Option<FocusHandle>,
    open: Option<(usize, String)>,
    scroll: ScrollHandle,
}

impl Jump {
    fn change(&mut self, event: MenuEvent, choice: Option<(usize, String)>) -> bool {
        let state = if self.open.is_some() {
            menu::State::Open
        } else {
            menu::State::Closed
        };
        let Ok(next) = menu::step(state, event) else {
            return false;
        };
        self.open = if next.to == menu::State::Open {
            choice
        } else {
            None
        };
        for effect in next.effects {
            match effect {
                menu::Effect::Replace | menu::Effect::Highlight => {
                    if let Some((cursor, _)) = &self.open {
                        self.scroll.scroll_to_item(*cursor);
                    }
                }
                menu::Effect::Invoke => return true,
            }
        }
        false
    }

    pub(in crate::graph) fn dismiss(&mut self) {
        self.change(MenuEvent::Dismiss, None);
    }

    pub(in crate::graph) fn prepare(&mut self, visible: bool, w: &Window, cx: &Context<Shell>) {
        if !visible || !self.focus.as_ref().is_some_and(|f| f.is_focused(w)) {
            self.dismiss();
        }
        if visible {
            self.focus
                .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        }
    }
}

impl Shell {
    fn choose_epic(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.graph.jump.change(MenuEvent::Activate, None)
            && let Some(d) = self.graph.diagram()
            && d.id != id
            && self.graph.peers(d).any(|(_, peer)| peer.id == id)
        {
            drop(self.epic_map(None, Some(id)));
        }
        cx.notify();
    }

    fn jump_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some((at, ref highlighted)) = self.graph.jump.open else {
            return;
        };
        let Some(d) = self.graph.diagram() else {
            return;
        };
        let last = self.graph.peers(d).count().saturating_sub(1);
        match e.keystroke.key.as_str() {
            key @ ("up" | "left" | "down" | "right") => {
                let index = if matches!(key, "up" | "left") {
                    at.checked_sub(1).unwrap_or(last)
                } else if at == last {
                    0
                } else {
                    at.saturating_add(1)
                };
                let choice = self
                    .graph
                    .peers(d)
                    .nth(index)
                    .map(|(_, peer)| (index, peer.id.clone()));
                self.graph.jump.change(MenuEvent::Move, choice);
            }
            "escape" => self.graph.jump.dismiss(),
            "enter" | "space" => {
                if !e.is_held {
                    let id = highlighted.clone();
                    self.choose_epic(&id, cx);
                }
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }
}

impl Viewport {
    // A live snapshot can reorder peers. Never let Enter select a different epic.
    pub(in crate::graph) fn refresh_jump(&mut self) {
        let Some((at, id)) = &self.jump.open else {
            return;
        };
        let position = self
            .diagram()
            .and_then(|d| self.peers(d).position(|(_, peer)| peer.id == *id));
        match position {
            None => self.jump.dismiss(),
            Some(i) if i != *at => {
                self.jump.change(MenuEvent::Move, Some((i, id.clone())));
            }
            Some(_) => (),
        }
    }

    // A reload can move the focused epic outside the saved filter. In that
    // case the current epic alone is reachable, including in the jump menu.
    pub(in crate::graph) fn peers<'a>(
        &'a self,
        d: &'a Diagram,
    ) -> impl DoubleEndedIterator<Item = (usize, &'a Diagram)> {
        let mut items = self.map.group_items(self.diagrams(), d.summary.group);
        let first = items.next().unwrap_or((self.current, d));
        std::iter::once(first).chain(items)
    }

    pub(super) fn trigger(
        &self,
        t: Theme,
        d: &Diagram,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let mut peers = self.peers(d);
        let at = peers
            .position(|(i, _)| i == self.current)
            .unwrap_or_default();
        let position = at.saturating_add(1);
        let count = position.saturating_add(peers.count());
        let counter = format!("{position} of {count}");
        let hint = if count == 1 {
            "Only epic in this category"
        } else {
            "Jump to epic"
        };
        let open = self.jump.open.is_some();
        let id = d.id.clone();
        kit::control(
            t,
            "jump-epic",
            counter.clone(),
            Kind::Menu,
            t.accent,
            open.into(),
        )
        .px_2()
        .aria_label(format!("{hint}: {counter}"))
        .when_some(self.jump.focus.as_ref(), InteractiveElement::track_focus)
        .tooltip(move |_, cx| cx.new(|_| Tip(hint.into(), t)).into())
        .capture_key_down(cx.listener(Shell::jump_key))
        .on_click(cx.listener(move |s, _, w, cx| {
            let jump = &mut s.graph.jump;
            if let Some(focus) = &jump.focus {
                focus.focus(w, cx);
            }
            if open {
                jump.dismiss();
            } else {
                jump.change(MenuEvent::Show, Some((at, id.clone())));
            }
            cx.notify();
        }))
    }

    pub(super) fn menu(
        &self,
        t: Theme,
        d: &Diagram,
        width: u32,
        cx: &Context<Shell>,
    ) -> Option<impl IntoElement + use<>> {
        let (at, _) = self.jump.open.as_ref()?;
        let mut list = div()
            .id("epic-choices")
            .role(gpui::Role::Menu)
            .overflow_y_scroll()
            .track_scroll(&self.jump.scroll)
            .max_h(px(300.));
        for (i, (index, peer)) in self.peers(d).enumerate() {
            let current = index == self.current;
            let id = peer.id.clone();
            let title = peer.title.clone();
            let row = div()
                .id(("epic-choice", i))
                .role(gpui::Role::MenuItem)
                .aria_selected(current)
                .map(crate::hit!(format!("Jump to {id}")))
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .h(px(40.))
                .rounded_md()
                .cursor_pointer()
                .when(*at == i, |row| row.bg(rgb(t.border)))
                .hover(|row| row.bg(rgb(t.wash(t.accent, 18))))
                .child(
                    div()
                        .flex_none()
                        .w(px(14.))
                        .when(current, |d| d.child(Icon::Check.draw(14., t.accent))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .truncate()
                                .text_xs()
                                .text_color(rgb(t.muted))
                                .map(crate::hit!(format!("Menu number {id}")))
                                .child(id.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .map(crate::hit!(format!("Menu title {id}")))
                                .child(title.clone()),
                        ),
                )
                .child(counts(t, peer, true).map(crate::hit!(format!("Menu counts {id}"))))
                .tooltip(move |_, cx| cx.new(|_| Tip(title.clone(), t)).into())
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.choose_epic(&id, cx);
                    cx.stop_propagation();
                }));
            list = list.child(row);
        }
        let only = self.peers(d).count() == 1;
        let panel = div()
            .id("epic-jump-menu")
            .occlude()
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(t.border))
            .rounded_lg()
            .shadow_lg()
            .p_1()
            .text_size(px(12.5))
            .when(only, |p| {
                p.child(
                    div()
                        .map(crate::hit!("Only epic in this category"))
                        .px_2()
                        .text_xs()
                        .child("Only epic in this category"),
                )
            })
            .child(div().map(crate::hit!("Epic menu")).child(list));
        Some(gpui::deferred(
            div()
                .absolute()
                .top_0()
                .pt(px(40.))
                .when(width >= SINGLE_ROW, |p| {
                    p.right_0()
                        .w(pixels(i64::from(width.saturating_sub(190).min(460))))
                })
                .when(width < SINGLE_ROW, |p| {
                    p.left_0().w(pixels(i64::from(width.saturating_sub(24))))
                })
                .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                    s.graph.jump.dismiss();
                    cx.notify();
                }))
                .child(panel),
        ))
    }
}
