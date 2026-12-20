use crate::theme::Theme;
use docket_core::graph::State;
use gpui::{AnyElement, Div, div, prelude::*, px, rgb};

#[derive(Clone, Copy, Default)]
pub(super) struct EpicProgress {
    total: usize,
    done: usize,
    blocked: usize,
}

impl EpicProgress {
    pub(super) fn add(&mut self, child: State) {
        self.total = self.total.saturating_add(1);
        match child {
            State::Closed => self.done = self.done.saturating_add(1),
            State::Blocked => self.blocked = self.blocked.saturating_add(1),
            State::Building | State::Ready | State::Stalled => (),
        }
    }

    fn all_open_children_blocked(self) -> bool {
        let open = self.total.saturating_sub(self.done);
        open > 0 && self.blocked == open
    }

    pub(super) fn render(self, t: Theme, id: &str, text: impl FnOnce(String) -> AnyElement) -> Div {
        let label = format!("{} of {} done", self.done, self.total);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .whitespace_nowrap()
            .text_xs()
            .text_color(rgb(t.muted))
            .when(self.total > 0, |line| line.child(self.meter(t, id)))
            .child(
                div()
                    .map(crate::hit!(format!("{id} {label}")))
                    .child(text(label)),
            )
            .when(self.all_open_children_blocked(), |line| {
                let state = State::Blocked;
                line.child(
                    t.pill(t.color(state))
                        .gap(px(4.))
                        .map(crate::hit!(format!("{id} children Blocked")))
                        .child(t.state_mark_sized(state, 11.))
                        .child(state.label()),
                )
            })
    }

    fn meter(self, t: Theme, id: &str) -> Div {
        const WIDTH: u16 = 42;
        let _: &str = id;
        let filled = self
            .done
            .saturating_mul(usize::from(WIDTH))
            .checked_div(self.total)
            .unwrap_or_default();
        let filled = u16::try_from(filled).unwrap_or(WIDTH);
        div()
            .flex_none()
            .w(px(f32::from(WIDTH)))
            .h(px(5.))
            .rounded_full()
            .overflow_hidden()
            .bg(rgb(t.control_border()))
            .map(crate::hit!(format!("{id} progress meter")))
            .child(
                div()
                    .h_full()
                    .w(px(f32::from(filled)))
                    .bg(rgb(t.closed))
                    .map(crate::hit!(format!("{id} progress fill"))),
            )
    }
}
