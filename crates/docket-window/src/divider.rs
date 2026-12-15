//! Split preference in basis points. A drag previews a new share until release.
use crate::{Shell, journal::Journal, theme::Theme};
use gpui::{
    CursorStyle, DispatchPhase, KeyDownEvent, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Window, canvas, div, prelude::*, px, rgb,
};
use std::io::{Read, Write};

// Clamp the divider in viewport coordinates, not the framed content widths.
const TICKETS: u32 = 548;
// Allow for list and row padding, pull metadata and the fixed Approve button.
const DECISIONS: u32 = 300;
const FULL: u32 = 10_000;
const DEFAULT: u32 = 6500;
const FILE: &str = "window-split";

docket_fsm::machine! {
    states { Idle, Hover, Dragging }
    events { Press, Move, Leave, Release, Cancel, DoubleClick }
    effects { Remember, Preview, Commit, Restore, Reset }
    refusals { NoPress, Busy }
    transitions {
        Idle | Hover + Move => Hover;
        Idle | Hover + Leave => Idle;
        Idle | Hover + Press => Dragging / [Remember];
        Dragging + Move => Dragging / [Preview];
        Dragging + Leave => Dragging;
        Dragging + Release => Idle / [Preview, Commit];
        Dragging + Cancel => Idle / [Restore];
        Idle | Hover + Cancel => Idle;
        Idle | Hover + DoubleClick => Idle / [Reset, Commit];
    }
    refuse {
        Idle | Hover + Release => NoPress;
        Dragging + Press => Busy;
        Dragging + DoubleClick => Busy;
    }
}

#[derive(Clone)]
pub(super) struct Divider {
    state: State,
    pub share: u32,
    start: u32,
    grab: i64,
}

fn clamp(width: u32, total: u32) -> u32 {
    width.min(total.saturating_sub(DECISIONS)).max(TICKETS)
}

impl Divider {
    pub(super) fn load(journal: Option<&Journal>) -> Self {
        let share = journal.map_or(DEFAULT, |j| {
            let mut value = String::new();
            let read = docket_platform::journal_options()
                .read(true)
                .open(j.0.join(FILE))
                .and_then(|file| file.take(16).read_to_string(&mut value));
            match read {
                Ok(_) => match value.trim().parse() {
                    Ok(n) if (1..FULL).contains(&n) => n,
                    _ => DEFAULT,
                },
                Err(_) => DEFAULT,
            }
        });
        Self {
            state: State::Idle,
            share,
            start: share,
            grab: 0,
        }
    }
    pub(super) fn dragging(&self) -> bool {
        self.state == State::Dragging
    }
    pub(super) fn width(&self, total: u32) -> u32 {
        clamp(
            total.saturating_mul(self.share).saturating_add(FULL / 2) / FULL,
            total,
        )
    }
}

impl Shell {
    pub(super) fn prepare_divider(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.split_visible() {
            self.divider_focus
                .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        }
        // Root keyboard navigation needs a focus path even without a divider.
        if window.focused(cx).is_none() {
            self.desk_focus
                .get_or_insert_with(|| cx.focus_handle())
                .focus(window, cx);
        }
    }
    fn set_width(&mut self, width: u32) {
        let total = u32::from(self.size.width);
        let width = clamp(width, total);
        if width != self.split_x() {
            self.divider.share = width
                .saturating_mul(FULL)
                .saturating_add(total / 2)
                .checked_div(total)
                .unwrap_or(DEFAULT);
        }
    }
    pub(super) fn set_split(&mut self, percent: Option<u8>) -> Result<(), String> {
        if self.watched() {
            return Err("Watched for pull requests only.".into());
        }
        let share = match percent {
            None => DEFAULT,
            Some(p @ 1..=99) => u32::from(p).saturating_mul(100),
            Some(_) => return Err("expected a ticket share from 1 to 99 percent".into()),
        };
        self.cancel_divider();
        self.divider.share = share;
        self.save_split();
        Ok(())
    }
    fn save_split(&self) {
        if let Some(j) = &self.journal {
            let result = docket_platform::journal_options()
                .write(true)
                .create(true)
                .truncate(true)
                .open(j.0.join(FILE))
                .and_then(|mut file| writeln!(file, "{}", self.divider.share));
            if let Err(e) = result {
                drop(writeln!(std::io::stderr(), "docket split preference: {e}"));
            }
        }
    }
    pub(super) fn cancel_divider(&mut self) {
        self.divider_event(Event::Cancel, px(0.));
    }
    fn divider_event(&mut self, event: Event, x: Pixels) {
        let Ok(next) = step(self.divider.state, event) else {
            return;
        };
        self.divider.state = next.to;
        for effect in next.effects {
            match effect {
                Effect::Remember => {
                    self.divider.start = self.divider.share;
                    self.divider.grab =
                        i64::from(u32::from(x)).saturating_sub(i64::from(self.split_x()));
                }
                Effect::Preview => {
                    let width = i64::from(u32::from(x)).saturating_sub(self.divider.grab);
                    self.set_width(u32::try_from(width).unwrap_or(TICKETS));
                }
                Effect::Restore => self.divider.share = self.divider.start,
                Effect::Reset => self.divider.share = DEFAULT,
                Effect::Commit => self.save_split(),
            }
        }
    }
    pub(super) fn divider_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(focus) = self.divider_focus.as_ref().filter(|_| self.split_visible()) else {
            return;
        };
        match e.keystroke.key.as_str() {
            "f6" => focus.focus(w, cx),
            "tab" if self.desk_focus.as_ref().is_some_and(|h| h.is_focused(w)) => w.focus_next(cx),
            "escape" if self.divider.dragging() => self.cancel_divider(),
            "tab" if focus.is_focused(w) => {
                if e.keystroke.modifiers.shift {
                    w.focus_prev(cx);
                } else {
                    w.focus_next(cx);
                }
            }
            "left" | "right"
                if !e.keystroke.modifiers.alt
                    && focus.is_focused(w)
                    && !self.divider.dragging() =>
            {
                let width = self.split_x();
                self.set_width(if e.keystroke.key == "left" {
                    width.saturating_sub(10)
                } else {
                    width.saturating_add(10)
                });
                self.save_split();
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
    fn divider_ink(&self, t: Theme) -> Option<u32> {
        match self.divider.state {
            State::Idle => None,
            State::Hover => Some(t.accent),
            State::Dragging => Some(t.foreground),
        }
    }
    pub(super) fn divider_view(&self, t: Theme, cx: &Context<Self>) -> impl IntoElement + use<> {
        let shell = cx.entity();
        // Observe the entire window: the pointer can outrun the moving hitbox.
        let monitor = canvas(
            |_, _, _| (),
            move |_, (), window, app| {
                if shell.read(app).divider.dragging() {
                    window.set_window_cursor_style(CursorStyle::ResizeColumn);
                }
                let moving = shell.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && moving.read(cx).divider.dragging() {
                        moving.update(cx, |s, cx| {
                            s.divider_event(
                                if e.dragging() {
                                    Event::Move
                                } else {
                                    Event::Cancel
                                },
                                e.position.x,
                            );
                            cx.stop_propagation();
                            cx.notify();
                        });
                    }
                });
                let releasing = shell.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture
                        && e.button == MouseButton::Left
                        && releasing.read(cx).divider.dragging()
                    {
                        releasing.update(cx, |s, cx| {
                            s.divider_event(Event::Release, e.position.x);
                            cx.stop_propagation();
                            cx.notify();
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        shell.update(cx, |s, cx| {
                            s.cancel_divider();
                            cx.notify();
                        });
                    }
                });
            },
        )
        .absolute();
        div()
            .id("split-divider")
            .absolute()
            .top_0()
            .bottom_0()
            .left(Pixels::from(f64::from(
                self.split_x().saturating_sub(Theme::HALF_GAP),
            )))
            .w(Theme::gap())
            .occlude()
            .cursor(CursorStyle::ResizeColumn)
            .when_some(self.divider_focus.as_ref(), InteractiveElement::track_focus)
            .focus(|style| crate::kit::ring(style.border_1(), t))
            .map(crate::hit!("Divider"))
            .on_hover(cx.listener(|s, over: &bool, _, cx| {
                if !s.divider.dragging() {
                    s.divider_event(if *over { Event::Move } else { Event::Leave }, px(0.));
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, w, cx| {
                    if let Some(focus) = &s.divider_focus {
                        focus.focus(w, cx);
                    }
                    s.divider_event(
                        if e.click_count == 2 {
                            Event::DoubleClick
                        } else {
                            Event::Press
                        },
                        e.position.x,
                    );
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(
                div()
                    .absolute()
                    .left(Pixels::from(f64::from(Theme::HALF_GAP)))
                    .top_0()
                    .bottom_0()
                    .w_px()
                    .when_some(self.divider_ink(t), |d, ink| d.bg(rgb(ink))),
            )
            .child(monitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_release_and_reset_commit_the_split() {
        for row in TABLE {
            for from in row.from {
                let result = step(*from, row.event);
                assert_eq!(result, row.result);
                if let Ok(next) = result {
                    assert_eq!(
                        next.effects.contains(&Effect::Commit),
                        matches!(row.event, Event::Release | Event::DoubleClick)
                    );
                }
            }
        }
    }
}
