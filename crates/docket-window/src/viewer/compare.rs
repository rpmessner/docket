use super::{Event, Gallery, Shell, Theme, Viewer};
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
    fn current(&self) -> Option<(usize, &Change)> {
        self.changes
            .iter()
            .enumerate()
            .find(|(_, c)| c.first == self.index || c.after == Some(self.index))
    }
    fn after_only(&self) -> bool {
        self.grid_option.is_some()
            && self
                .current()
                .is_some_and(|(_, c)| c.after == Some(c.first))
    }
    fn mode(&self, preferred: State) -> State {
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
        if !matches!(v.gallery, Gallery::Screenshots(_)) {
            return None;
        }
        let active = v.mode(self.screenshot_mode);
        let enabled = !v.changes.is_empty() && !v.after_only();
        let choice = |label: &'static str, state| {
            t.compact_button(label, label.into(), active == state)
                .flex_none()
                .when(!enabled && state == State::Paired, |b| {
                    b.opacity(0.5).cursor_default()
                })
                .when(enabled && active != state, |b| {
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
                })
        };
        Some(
            div()
                .flex()
                .gap_1()
                .child(choice("Single", State::Single))
                .child(choice("Paired", State::Paired)),
        )
    }
    pub(super) fn change_toolbar(
        &self,
        v: &Viewer,
        options: Option<Div>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let (i, change) = v.current()?;
        let caption = if v.after_only() {
            change.caption.clone()
        } else if change.after.is_none() {
            "No matching screenshot. Showing this image alone.".into()
        } else if change.after == Some(change.first) {
            if change.caption.is_empty() {
                "New".into()
            } else {
                format!("New · {}", change.caption)
            }
        } else {
            change.caption.clone()
        };
        let button = |id: &'static str, label: &str, event| {
            t.compact_button(id, label.into(), false)
                .flex_none()
                .on_click(cx.listener(move |s, _, _, cx| s.viewer_input(event, cx)))
        };
        let controls = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_1()
            .children(self.mode_switch(v, t, cx))
            .child(div().flex_1())
            .child(button("prev-image", "←", Event::Previous))
            .child(format!("{} of {}", i.saturating_add(1), v.changes.len()))
            .child(button("next-image", "→", Event::Next))
            .child(div().flex_1())
            .child(button("smaller", "−", Event::Reduce))
            .child(button("fit", "Fit", Event::Reset))
            .child(button("larger", "+", Event::Enlarge))
            .child(button("dismiss", "Close", Event::Close));
        Some(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .bg(rgb(t.chrome))
                .children(options)
                .child(controls)
                .when(!caption.is_empty(), |bar| {
                    bar.child(
                        div()
                            .flex()
                            .justify_between()
                            .px_2()
                            .child(div().line_clamp(2).child(caption))
                            .when(v.after_only(), |line| {
                                line.child(div().map(crate::hit!("After only")).child("After only"))
                            }),
                    )
                })
                .when(v.after_only(), |bar| {
                    bar.child(
                        div()
                            .p_2()
                            .rounded(px(7.))
                            .text_color(rgb(t.colors[0]))
                            .bg(rgb(t.wash(t.colors[0], 10)))
                            .child(format!(
                                "No Before for {}. Only the After is available for each option.",
                                change.caption
                            )),
                    )
                }),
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
            let open = t
                .button(("original", index), "Open in browser ↗".into(), false)
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some(path) = s.viewer.as_ref().and_then(|v| v.paths.get(index)) {
                        s.evidence.external(path.into());
                        s.evidence.launch(cx);
                        cx.notify();
                    }
                }));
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
                        .map(crate::hit!(text.clone()))
                        .when(v.grid_option.is_some(), |d| {
                            d.text_color(rgb(if before { t.identity } else { t.accent }))
                        })
                        .child(text),
                )
                .when(v.grid_option.is_some(), |line| {
                    if let Gallery::Screenshots(images) = &v.gallery
                        && let Some(image) = images.get(index)
                    {
                        let size = image.size(0);
                        line.child(
                            div()
                                .flex_1()
                                .pl_2()
                                .text_color(rgb(t.muted))
                                .child(format!("{} × {}", size.width.0, size.height.0)),
                        )
                    } else {
                        line
                    }
                })
                .child(open);
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .gap_1()
                .child(title)
                .child(Self::image_area(v, index, w, cx))
        };
        let mut area = div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap_3()
            .when(self.size.width < px(860.), Styled::flex_col);
        if v.grid_option.is_some() && !self.showing_pairs() {
            area = area.child(pane("Single screenshot", v.index));
        } else if let Some(after) = change.after {
            if after != change.first {
                area = area.child(pane("Before", change.first));
            }
            area = area.child(pane("After", after));
        } else {
            area = area.child(pane("Single screenshot", change.first));
        }
        Some(area)
    }
}
