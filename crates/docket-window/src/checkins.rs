//! Enrolled machine check-in footer trigger and upward popover panel.
use crate::{
    Shell, builds, kit,
    theme::{Icon, Theme, mono},
};
use docket_core::checkins::{EffectiveStatus, MachineCheckin, format_age, short_sha};
use gpui::{
    Bounds, Div, FontWeight, Pixels, Point, Stateful, Window, canvas, div, prelude::*, px, rgb,
};
use jiff::Timestamp;

docket_fsm::machine! {
    states { Closed, Open }
    events { Toggle, Close, Dismiss }
    effects { DismissLimits, RestoreFocus }
    refusals { AlreadyClosed }
    transitions {
        Closed + Toggle => Open / [DismissLimits];
        Open + Toggle => Closed / [RestoreFocus];
        Open + Close => Closed / [RestoreFocus];
        Open + Dismiss => Closed / [];
    }
    refuse {
        Closed + Close => AlreadyClosed;
        Closed + Dismiss => AlreadyClosed;
    }
}

pub(crate) struct Panel {
    state: State,
    trigger_focus: Option<gpui::FocusHandle>,
    trigger_bounds: Option<Bounds<Pixels>>,
    popover_bounds: Option<Bounds<Pixels>>,
    scroll: gpui::ScrollHandle,
    pub(crate) now: Option<Timestamp>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            state: State::Closed,
            trigger_focus: None,
            trigger_bounds: None,
            popover_bounds: None,
            scroll: gpui::ScrollHandle::default(),
            now: None,
        }
    }
}

impl Panel {
    pub(crate) fn open(&self) -> bool {
        self.state == State::Open
    }

    pub(crate) fn close(&mut self) {
        if let Ok(next) = step(self.state, Event::Dismiss) {
            self.state = next.to;
        }
    }

    pub(crate) fn frame(&mut self) {
        self.trigger_bounds = None;
        self.popover_bounds = None;
    }

    pub(crate) fn inside(&self, point: Point<Pixels>) -> bool {
        self.popover_bounds.is_some_and(|b| b.contains(&point))
            || self.trigger_bounds.is_some_and(|b| b.contains(&point))
    }

    pub(crate) fn snapshot(&self) -> Self {
        Self {
            state: self.state,
            now: self.now,
            ..Self::default()
        }
    }

    fn current_time(&self) -> Timestamp {
        self.now.unwrap_or_else(Timestamp::now)
    }

    #[cfg(test)]
    pub(crate) fn force_open(&mut self) {
        if self.state == State::Closed
            && let Ok(next) = step(self.state, Event::Toggle)
        {
            self.state = next.to;
        }
    }

    #[cfg(test)]
    pub(crate) fn has_focus_handle(&self) -> bool {
        self.trigger_focus.is_some()
    }

    /// The footer trigger only, so the Build limit menu can hand off to it.
    pub(crate) fn on_trigger(&self, point: Point<Pixels>) -> bool {
        self.trigger_bounds.is_some_and(|b| b.contains(&point))
    }

    #[cfg(test)]
    pub(crate) fn trigger_focused(&self, window: &Window) -> bool {
        self.trigger_focus
            .as_ref()
            .is_some_and(|h| h.is_focused(window))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SummaryKind {
    Empty,
    Unavailable,
    Current,
    Updating,
    Stale,
    Failed,
}

impl SummaryKind {
    fn tone(self, t: Theme) -> u32 {
        match self {
            Self::Empty => t.muted,
            Self::Current => t.colors[1],
            Self::Updating => t.colors[0],
            Self::Stale | Self::Unavailable => t.needs_you,
            Self::Failed => t.colors[2],
        }
    }
}

fn summarize(
    registry: &Result<docket_core::checkins::Registry, String>,
    now: Timestamp,
) -> (String, SummaryKind, Option<Icon>) {
    let Ok(reg) = registry else {
        return (
            "unavailable".into(),
            SummaryKind::Unavailable,
            Some(Icon::Error),
        );
    };
    if reg.machines.is_empty() {
        return ("0 enrolled".into(), SummaryKind::Empty, Some(Icon::Server));
    }
    let statuses: Vec<_> = reg
        .machines
        .values()
        .map(|entry| entry.effective_status(now))
        .collect();
    let failed = statuses
        .iter()
        .filter(|&&s| s == EffectiveStatus::Failed)
        .count();
    if failed > 0 {
        return (
            format!("{failed} failed"),
            SummaryKind::Failed,
            Some(Icon::Error),
        );
    }
    let stale = statuses
        .iter()
        .filter(|&&s| s == EffectiveStatus::Stale)
        .count();
    if stale > 0 {
        return (format!("{stale} stale"), SummaryKind::Stale, None);
    }
    let updating = statuses
        .iter()
        .filter(|&&s| matches!(s, EffectiveStatus::Building | EffectiveStatus::Ready))
        .count();
    if updating > 0 {
        return (
            format!("{updating} updating"),
            SummaryKind::Updating,
            Some(Icon::Working),
        );
    }
    (
        format!("{} current", statuses.len()),
        SummaryKind::Current,
        Some(Icon::Approved),
    )
}

fn status_meta(status: EffectiveStatus, t: Theme) -> (&'static str, u32, Option<Icon>) {
    match status {
        EffectiveStatus::Current => ("Current", t.colors[1], Some(Icon::Approved)),
        EffectiveStatus::Building => ("Building", t.colors[0], Some(Icon::Working)),
        EffectiveStatus::Ready => ("Ready to relaunch", t.colors[1], Some(Icon::Refresh)),
        EffectiveStatus::Failed => ("Failed", t.colors[2], Some(Icon::Error)),
        EffectiveStatus::Stale => ("Stale", t.needs_you, None),
    }
}

fn detail_ink(status: EffectiveStatus, t: Theme) -> u32 {
    match status {
        EffectiveStatus::Failed => t.colors[2],
        EffectiveStatus::Stale => t.needs_you,
        EffectiveStatus::Current | EffectiveStatus::Building | EffectiveStatus::Ready => {
            t.foreground
        }
    }
}

fn mark(icon: Option<Icon>, color: u32) -> Div {
    let slot = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(14.));
    if let Some(icon) = icon {
        slot.child(icon.draw(13., color))
    } else {
        slot.child(Theme::spot(color))
    }
}

fn revision_line(entry: &MachineCheckin, t: Theme, mono_font: &'static str) -> Div {
    let target = short_sha(&entry.target_sha);
    let running = entry
        .running_sha
        .as_deref()
        .map_or_else(|| "unknown".to_owned(), short_sha);
    let text = if entry.running_sha.as_deref() == Some(entry.target_sha.as_str()) {
        format!(
            "Running {running} · Target {target} · gen {}",
            entry.generation
        )
    } else {
        format!(
            "Running {running} -> Target {target} · gen {}",
            entry.generation
        )
    };
    div()
        .font_family(mono_font)
        .text_size(px(11.5))
        .whitespace_nowrap()
        .text_color(rgb(t.muted))
        .child(text)
}

fn popover_row(
    entry: &MachineCheckin,
    now: Timestamp,
    t: Theme,
    mono_font: &'static str,
    first: bool,
) -> Div {
    let status = entry.effective_status(now);
    let (label, color, icon) = status_meta(status, t);
    let age = format_age(&entry.observed_at, now);
    let window_state = if entry.window_open {
        "Window open"
    } else {
        "Window closed"
    };
    let time_color = if status == EffectiveStatus::Stale {
        t.needs_you
    } else {
        t.muted
    };
    let mut row = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(10.))
        .py(px(8.))
        .when(!first, |d| d.border_t_1().border_color(rgb(t.border)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(mark(icon, color))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(12.5))
                        .text_color(rgb(t.foreground))
                        .map(crate::hit!(entry.alias.clone()))
                        .child(entry.alias.clone()),
                )
                .child(t.pill(color).child(label))
                .child(div().flex_grow(1.))
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(time_color))
                        .child(format!("{age} · {window_state}")),
                ),
        )
        .child(div().pl(px(20.)).child(revision_line(entry, t, mono_font)));
    if let Some(detail) = entry.detail_message(now) {
        row = row.child(
            div()
                .pl(px(20.))
                .text_size(px(12.))
                .text_color(rgb(detail_ink(status, t)))
                .map(crate::hit!(detail.clone()))
                .child(detail),
        );
    }
    if let Some(note) = entry.late_failure_note(now) {
        row = row.child(
            div()
                .pl(px(20.))
                .text_size(px(11.5))
                .text_color(rgb(t.muted))
                .map(crate::hit!(note.clone()))
                .child(note),
        );
    }
    row
}

fn empty_state(t: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .px(px(12.))
        .py(px(14.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(12.5))
                .text_color(rgb(t.foreground))
                .map(crate::hit!("No enrolled machines yet."))
                .child("No enrolled machines yet."),
        )
        .child(div().text_size(px(12.)).text_color(rgb(t.muted)).child(
            "Run ./scripts/bootstrap on another machine to follow desktop installs automatically.",
        ))
}

fn error_state(t: Theme, message: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .px(px(12.))
        .py(px(14.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(12.5))
                .text_color(rgb(t.needs_you))
                .map(crate::hit!(message.to_owned()))
                .child(message.to_owned()),
        )
        .child(div().text_size(px(12.)).text_color(rgb(t.muted)).child(
            "Check the local check-ins file permissions and JSON format. Retries on refresh.",
        ))
}

fn trigger_button(
    t: Theme,
    label: Option<&str>,
    aria: String,
    kind: SummaryKind,
    icon: Option<Icon>,
    open: bool,
    pad_x: f32,
) -> Stateful<Div> {
    let tone = kind.tone(t);
    let emphasized = matches!(
        kind,
        SummaryKind::Failed | SummaryKind::Stale | SummaryKind::Unavailable
    );
    let active_hue = if emphasized { tone } else { t.accent };
    let chevron_color = if open {
        active_hue
    } else if emphasized {
        tone
    } else {
        t.foreground
    };
    kit::control(
        t,
        "checkins-footer",
        String::new(),
        kit::Kind::Tool,
        active_hue,
        open.into(),
    )
    .aria_label(aria.clone())
    .aria_expanded(open)
    .px(px(pad_x))
    .when(open, |b| b.border_color(rgb(active_hue)))
    .when(emphasized && !open, |b| {
        b.border_color(rgb(t.wash(tone, 50))).text_color(rgb(tone))
    })
    .when(kind == SummaryKind::Empty && !open, |b| {
        b.text_color(rgb(t.muted))
    })
    .child(mark(icon, tone))
    .when_some(label, |b, text| b.child(text.to_owned()))
    .child(Icon::Down.draw(14., chevron_color))
    .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(aria.clone(), t)).into())
}

fn popover_header(
    t: Theme,
    mono_font: &'static str,
    receipt: Option<&docket_core::checkins::InstallReceipt>,
) -> Div {
    let mut header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .px(px(10.))
        .py(px(7.))
        .border_b_1()
        .border_color(rgb(t.border))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(Icon::Server.draw(13., t.muted))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(12.5))
                        .text_color(rgb(t.foreground))
                        .child("Enrolled machines"),
                ),
        );
    if let Some(receipt) = receipt {
        header = header.child(
            div()
                .font_family(mono_font)
                .text_size(px(11.5))
                .text_color(rgb(t.muted))
                .child(format!(
                    "Desktop gen {} · {}",
                    receipt.generation,
                    receipt.short_sha()
                )),
        );
    }
    header
}

impl Shell {
    pub(crate) fn prepare_checkins(&mut self, cx: &mut Context<Self>) {
        self.checkins.frame();
        if self.checkins.trigger_focus.is_none() {
            self.checkins.trigger_focus = Some(cx.focus_handle().tab_stop(true));
        }
    }

    fn apply_checkins(
        &mut self,
        event: Event,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Ok(next) = step(self.checkins.state, event) else {
            return false;
        };
        self.checkins.state = next.to;
        for &effect in next.effects {
            match effect {
                Effect::DismissLimits => {
                    self.limits = builds::State::Closed;
                    self.connections.resume.close();
                }
                Effect::RestoreFocus => {
                    if let Some(handle) = &self.checkins.trigger_focus {
                        handle.focus(window, cx);
                    }
                }
            }
        }
        cx.notify();
        true
    }

    pub(crate) fn toggle_checkins(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.click(Some("Check-ins"));
        self.apply_checkins(Event::Toggle, window, cx);
    }

    pub(crate) fn close_checkins(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.apply_checkins(Event::Close, window, cx)
    }

    pub(crate) fn checkins_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.checkins.open() && e.keystroke.key == "escape" && !self.divider.dragging() {
            cx.stop_propagation();
            window.prevent_default();
            self.close_checkins(window, cx);
        }
    }

    pub(crate) fn checkins_footer_trigger(
        &self,
        fit: crate::view::FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if self.machines.selected.is_some() || self.single_width() < 360 {
            return None;
        }
        let model = self.model.as_ref()?;
        let now = self.checkins.current_time();
        let (summary, kind, icon) = summarize(&model.checkins.registry, now);
        let legacy_warning = matches!(fit.density, crate::view::FooterDensity::Legacy)
            && !self.all_projects()
            && self.single_width() < 1060
            && self
                .checkout_root()
                .is_some_and(|root| self.coordinator_warning(root).is_some());
        let icon_only = self.compact_footer() || fit.checkins_icon() || legacy_warning;
        let narrow = self.single_width() < 760;
        let aria = format!("Check-ins: {summary}");
        let label = if narrow { summary } else { aria.clone() };
        let pad_x = if icon_only {
            3.
        } else if narrow {
            8.
        } else {
            10.
        };
        let shell = cx.entity();
        let bounds_probe = canvas(
            |_, _, _| (),
            move |bounds, (), _, cx| {
                shell.update(cx, |s, _| s.checkins.trigger_bounds = Some(bounds));
            },
        )
        .absolute()
        .inset_0();
        let mut button = trigger_button(
            t,
            (!icon_only).then_some(label.as_str()),
            aria,
            kind,
            icon,
            self.checkins.open(),
            pad_x,
        )
        .map(crate::hit!("checkins trigger"))
        .when(icon_only, |b| b.aria_label("Check-ins"))
        .when(!icon_only, |b| b.map(crate::hit!(label)))
        .child(bounds_probe)
        .on_click(cx.listener(|shell, _, window, cx| {
            shell.toggle_checkins(window, cx);
        }));
        if let Some(handle) = &self.checkins.trigger_focus {
            button = button.track_focus(handle);
        }
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(if icon_only {
                    3.
                } else if narrow {
                    6.
                } else {
                    10.
                }))
                .child(button)
                .child(div().w(px(1.)).h(px(18.)).bg(rgb(t.border))),
        )
    }

    pub(crate) fn checkins_footer_popover(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if self.machines.selected.is_some() || !self.checkins.open() {
            return None;
        }
        let model = self.model.as_ref()?;
        let now = self.checkins.current_time();
        let mono_font = mono(cx);
        let single = self.single_width();
        let width = single.saturating_sub(12).min(480);
        let right = if single >= 760 {
            px(232.)
        } else {
            Theme::inset()
        };
        let header = popover_header(t, mono_font, model.checkins.receipt.as_ref());
        let mut body = div()
            .flex()
            .flex_col()
            .rounded(px(6.))
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(t.border))
            .child(header);
        match &model.checkins.registry {
            Err(message) => {
                body = body.child(error_state(t, message));
            }
            Ok(registry) if registry.machines.is_empty() => {
                body = body.child(empty_state(t));
            }
            Ok(registry) => {
                let mut list = div()
                    .id("checkins-list")
                    .flex()
                    .flex_col()
                    .max_h(px(320.))
                    .overflow_y_scroll()
                    .track_scroll(&self.checkins.scroll)
                    .map(crate::hit!("checkins list"));
                for (i, entry) in registry.machines.values().enumerate() {
                    list = list.child(popover_row(entry, now, t, mono_font, i == 0));
                }
                body = body.child(list);
            }
        }
        let shell = cx.entity();
        let bounds_probe = canvas(
            |_, _, _| (),
            move |bounds, (), _, cx| {
                shell.update(cx, |s, _| s.checkins.popover_bounds = Some(bounds));
            },
        )
        .absolute()
        .inset_0();
        Some(
            div()
                .absolute()
                .right(right)
                .bottom(px(52.))
                .w(Pixels::from(f64::from(width)))
                .child(
                    kit::menu_panel(t)
                        .p(px(6.))
                        .map(crate::hit!("checkins popover"))
                        .child(bounds_probe)
                        .child(body),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_and_close_cover_every_state_event_pair() {
        for row in TABLE {
            for &from in row.from {
                let res = step(from, row.event);
                assert_eq!(res, row.result);
                assert_eq!(
                    res.is_ok_and(|s| s.effects == [Effect::DismissLimits]),
                    from == State::Closed && row.event == Event::Toggle
                );
                assert_eq!(
                    res.is_ok_and(|s| s.effects == [Effect::RestoreFocus]),
                    from == State::Open && matches!(row.event, Event::Toggle | Event::Close)
                );
            }
        }
    }
}
