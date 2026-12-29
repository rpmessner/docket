use super::{Lane, Page, Selection};
use crate::{
    Shell,
    theme::{Icon, Theme},
};
use docket_core::first::{Move, Placement};
use gpui::{
    Div, DragMoveEvent, FocusHandle, FontWeight, MouseButton, Stateful, WeakEntity, Window, div,
    prelude::*, px, rgb,
};
use jiff::Timestamp;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Landing {
    Lane(Lane),
    FirstEdge { anchor: Selection, after: bool },
}

impl Landing {
    fn same_zone(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::FirstEdge { anchor: a, .. }, Self::FirstEdge { anchor: b, .. }) => a == b,
            _ => self == other,
        }
    }
}

#[derive(Clone)]
struct Held(Selection);

#[derive(Clone, Default)]
pub(super) struct Gesture {
    held: Option<Selection>,
    landing: Option<Landing>,
    focus: Option<FocusHandle>,
}

impl Gesture {
    pub(super) fn carrying(&self, target: &Selection) -> bool {
        self.held.as_ref() == Some(target)
    }

    pub(super) fn at(&self, spot: &Landing) -> bool {
        self.landing.as_ref() == Some(spot)
    }
}

struct Ghost {
    name: String,
    theme: Theme,
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        div()
            .flex()
            .items_center()
            .gap_2()
            .max_w(px(290.))
            .px_3()
            .py_2()
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(t.foreground))
            .bg(rgb(t.surface))
            .rounded_md()
            .border_1()
            .border_color(rgb(t.accent))
            .shadow_md()
            .child(Icon::Grip.draw(16., t.accent))
            .child(self.name.clone())
    }
}

pub(super) fn grip(
    target: Selection,
    name: String,
    t: Theme,
    shell: WeakEntity<Shell>,
) -> Stateful<Div> {
    div()
        .id("triage-grip")
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.))
        .cursor_grab()
        .aria_label(format!("Drag {name}"))
        .map(crate::hit!(format!("Drag {}", target.id)))
        .child(Icon::Grip.draw(16., t.muted))
        .on_drag(Held(target), move |held, _, w, cx| {
            drop(shell.update(cx, |s, cx| {
                let focus = cx.focus_handle();
                focus.focus(w, cx);
                s.select_triage(held.0.clone(), cx);
                s.triage_page.drag = Gesture {
                    held: Some(held.0.clone()),
                    landing: None,
                    focus: Some(focus),
                };
            }));
            cx.new(|_| Ghost {
                name: name.clone(),
                theme: t,
            })
        })
}

pub(super) fn zone(row: Stateful<Div>, spot: Landing, cx: &Context<Shell>) -> Stateful<Div> {
    let over = spot.clone();
    row.on_drag_move::<Held>(cx.listener(move |s, e: &DragMoveEvent<Held>, _, cx| {
        if !e.bounds.contains(&e.event.position) {
            return;
        }
        let mut spot = over.clone();
        if let Landing::FirstEdge { anchor, after } = &mut spot {
            if *anchor == e.drag(cx).0 {
                return;
            }
            *after = e.event.position.y >= e.bounds.center().y;
        }
        s.triage_page.drag.landing = Some(spot);
        cx.notify();
    }))
    .on_drop(cx.listener(move |s, held: &Held, w, cx| {
        let gesture = std::mem::take(&mut s.triage_page.drag);
        if let Some(at) = gesture.landing.filter(|at| at.same_zone(&spot)) {
            s.drop_triage_card(held.0.clone(), at, w, cx);
        }
        cx.stop_propagation();
        cx.notify();
    }))
}

pub(super) fn track(board: Div, gesture: &Gesture, cx: &Context<Shell>) -> Div {
    board
        .when_some(gesture.focus.as_ref(), InteractiveElement::track_focus)
        .on_drag_move::<Held>(cx.listener(|s, _, _, cx| {
            if s.triage_page.drag.landing.take().is_some() {
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|s, _, _, cx| s.clear_triage_drag(cx)),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|s, _, _, cx| s.clear_triage_drag(cx)),
        )
        .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
            if e.keystroke.key == "escape"
                && s.triage_page.drag.held.is_some()
                && cx.stop_active_drag(w)
            {
                s.clear_triage_drag(cx);
                cx.stop_propagation();
            }
        }))
}

pub(super) fn marker(t: Theme, label: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(t.accent))
        .child(div().size(px(6.)).rounded_full().bg(rgb(t.accent)))
        .child(div().flex_1().h(px(2.)).bg(rgb(t.accent)))
        .when(!label.is_empty(), |d| {
            d.map(crate::hit!(label)).child(label)
        })
}

impl Shell {
    fn clear_triage_drag(&mut self, cx: &mut Context<Self>) {
        if self.triage_page.drag.held.is_some() {
            self.triage_page.drag = Gesture::default();
            cx.notify();
        }
    }

    fn drop_triage_card(
        &mut self,
        target: Selection,
        at: Landing,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = Page::read(self, Timestamp::now());
        let key = target.key();
        let first = page.order(key);
        let paused = page.paused_by(key) == Some(key);
        let movement = match at {
            Landing::Lane(Lane::Paused) if !paused => {
                self.triage_pause_for(&target, w, cx);
                return;
            }
            Landing::Lane(Lane::InTurn) if paused => {
                self.triage_resume_for(target, cx);
                return;
            }
            Landing::Lane(Lane::InTurn) if first.is_some() => Move::Remove,
            Landing::Lane(Lane::First) => {
                if first.is_some_and(|index| index.saturating_add(1) == page.first.len()) {
                    return;
                }
                Move::Place(Placement::End)
            }
            Landing::FirstEdge { anchor, after } => {
                let Some(edge) = page
                    .order(anchor.key())
                    .map(|index| index.saturating_add(usize::from(after)))
                else {
                    return;
                };
                if first
                    .is_some_and(|index| index == edge.saturating_sub(usize::from(index < edge)))
                {
                    return;
                }
                Move::Place(if after {
                    Placement::After(anchor.id)
                } else {
                    Placement::Before(anchor.id)
                })
            }
            Landing::Lane(Lane::Paused | Lane::InTurn) => return,
        };
        self.triage_move_first(target, movement, cx);
    }
}
