use super::{Gallery, Shell, Theme, Viewer, segment};
use crate::kit;
use crate::paired::{
    Change,
    mode::{self, State},
};
use gpui::{Div, Window, div, prelude::*, px, rgb};

fn previous(index: usize, len: usize) -> usize {
    index
        .checked_sub(1)
        .unwrap_or_else(|| len.saturating_sub(1))
}
fn next(index: usize, len: usize) -> usize {
    index.saturating_add(1).checked_rem(len).unwrap_or_default()
}

impl Viewer {
    pub(super) fn current(&self) -> Option<(usize, &Change)> {
        self.changes
            .iter()
            .enumerate()
            .find(|(_, c)| c.first == self.index || c.after == Some(self.index))
    }
    pub(super) fn after_only(&self) -> bool {
        self.grid_option.is_some()
            && self
                .current()
                .is_some_and(|(_, c)| c.after == Some(c.first))
    }
    fn mode(&self, preferred: State) -> State {
        if self.comparison.is_some() {
            return State::Paired;
        }
        if self.after_only() {
            return State::Single;
        }
        // Anchor on the selected image, even if it was the After thumbnail.
        let Ok(open) = mode::step(preferred, mode::Event::OpenAt);
        if open.effects.contains(&mode::Effect::FindChange) && self.current().is_none() {
            return State::Single;
        }
        open.to
    }
    pub(super) fn destination(&self, preferred: State, forward: bool) -> usize {
        use mode::{Effect, Event as Move};
        let event = if forward { Move::Next } else { Move::Previous };
        let Ok(action) = mode::step(self.mode(preferred), event);
        let change = |f: fn(usize, usize) -> usize| {
            self.current()
                .and_then(|(i, _)| self.changes.get(f(i, self.changes.len())))
                .map_or(self.index, |c| c.first)
        };
        if self.grid_option.is_some() && !self.changes.is_empty() {
            let at = change(if forward { next } else { previous });
            let before = self
                .current()
                .is_some_and(|(_, c)| !self.after_only() && self.index == c.first);
            if before && self.mode(preferred) == State::Single {
                return at;
            }
            return self
                .changes
                .iter()
                .find(|c| c.first == at)
                .and_then(|c| c.after)
                .unwrap_or(at);
        }
        match action.effects {
            [Effect::NextImage] => next(self.index, self.paths.len()),
            [Effect::PreviousImage] => previous(self.index, self.paths.len()),
            [Effect::NextChange] => change(next),
            [Effect::PreviousChange] => change(previous),
            _ => self.index,
        }
    }
}

impl Shell {
    pub(crate) fn showing_pairs(&self) -> bool {
        self.viewer
            .as_ref()
            .is_some_and(|v| v.mode(self.screenshot_mode) == State::Paired)
    }
    pub(super) fn mode_switch(&self, v: &Viewer, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if v.comparison.is_some()
            || !matches!(v.gallery, Gallery::Screenshots { .. } | Gallery::Stream(_))
        {
            return None;
        }
        let active = v.mode(self.screenshot_mode);
        let reason = v.pair_reason();
        let choice = |label: &'static str, state| {
            if state == State::Paired
                && let Some(why) = reason
            {
                return kit::choice(
                    t,
                    "compare-mode-paired",
                    label,
                    kit::State::Disabled,
                    false,
                    true,
                )
                .map(crate::hit!(label))
                .cursor_default()
                .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(why.into(), t)).into());
            }
            segment(t, label, label.into(), active == state).when(
                reason.is_none() && active != state,
                |b| {
                    b.on_click(cx.listener(|s, _, _, cx| {
                        let Ok(action) = mode::step(s.screenshot_mode, mode::Event::Toggle);
                        s.screenshot_mode = action.to;
                        if action.effects.contains(&mode::Effect::ResetZoom)
                            && let Some(v) = &mut s.viewer
                        {
                            v.reset();
                        }
                        if action.effects.contains(&mode::Effect::Remember) {
                            mode::save(s.journal.as_ref(), action.to);
                        }
                        cx.notify();
                    }))
                },
            )
        };
        Some(
            kit::group(t)
                .flex_none()
                .child(choice("Single", State::Single))
                .child(choice("Paired", State::Paired)),
        )
    }
    pub(super) fn side_switch(v: &Viewer, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let (_, change) = v.current()?;
        let after = change.after.filter(|i| *i != change.first)?;
        let side = |label: &'static str, index| {
            segment(t, ("viewer-side", index), label.into(), v.index == index)
                .map(crate::hit!(format!("Select {label}")))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some(v) = &mut s.viewer
                        && v.index != index
                    {
                        v.error = v.change(index).err();
                        cx.notify();
                    }
                }))
        };
        Some(
            kit::group(t)
                .flex_none()
                .child(side("Before", change.first))
                .child(side("After", after)),
        )
    }
    pub(super) fn change_canvas(
        &self,
        v: &Viewer,
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let (_, change) = v.current()?;
        let mut pane = |label: &'static str, index: usize| {
            let open = v.external_button(index, t, cx);
            let before = index == change.first && !v.after_only();
            let text = match &v.grid_option {
                Some(_) if before => "Shared Before".to_owned(),
                Some(option) => format!("After · {option}"),
                None => label.to_owned(),
            };
            let title = div()
                .flex()
                .items_center()
                .justify_between()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .map(crate::hit!(format!("Pane {text}")))
                        .map(crate::hit!(text.clone()))
                        .when(v.grid_option.is_some(), |d| {
                            d.text_color(rgb(if before { t.identity } else { t.accent }))
                        })
                        .child(text),
                )
                .when(v.grid_option.is_some(), |line| {
                    if let Gallery::Screenshots { images, .. } = &v.gallery
                        && let Some(image) = images.get(index)
                    {
                        let size = image.size(0);
                        line.child(
                            div()
                                .flex_none()
                                .pl_2()
                                .mr_auto()
                                .text_color(rgb(t.muted))
                                .child(format!("{} × {}", size.width.0, size.height.0)),
                        )
                    } else {
                        line
                    }
                })
                .children(open);
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .gap_1()
                .child(title)
                .child(self.image_area(v, t, index, w, cx))
        };
        let mut area = div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap_3()
            .when(self.size.width < px(860.), Styled::flex_col);
        if v.grid_option.is_some() && !self.showing_pairs() {
            area = area.child(pane("Single picture", v.index));
        } else if let Some(after) = change.after {
            if after != change.first {
                area = area.child(pane("Before", change.first));
            }
            area = area.child(pane("After", after));
        } else {
            area = area.child(pane("Single picture", change.first));
        }
        Some(area)
    }
}
