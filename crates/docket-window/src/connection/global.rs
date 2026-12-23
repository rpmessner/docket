use super::{
    Shell, Theme,
    resume::{Phase, Slot, UNCONFIRMED},
    start,
};
use docket_core::{
    coordinator::{
        Config,
        global::{Effect, Event, Global, GlobalLink, State, step},
    },
    herdr,
};
use gpui::{Div, prelude::*, px, rgb};
use std::time::{Duration, Instant};

fn launch(config: &Config, original: &GlobalLink, event: Event) -> Result<(), String> {
    let read = || config.global_link(&herdr::window_snapshot());
    let before = read();
    if &before != original {
        return Err("Global coordinator changed. Check Herdr and try again.".into());
    }
    let action = step(before.state(), event).map_err(|_refusal| "Global coordinator changed.")?;
    let command = config
        .coordinator_start
        .clone()
        .map_or_else(|| "coordinator-start".into(), docket_platform::expand_home);
    if command.as_os_str().is_empty() {
        return Err("Set coordinator_start to a launcher or remove the empty setting.".into());
    }
    let expected = before.route.address();
    let address = start::invoke(
        &command,
        None,
        expected,
        action.effects.contains(&Effect::LaunchFresh),
    )?;
    let started = Instant::now();
    loop {
        let current = read();
        if current.route.address() == Some(&address)
            && (expected.is_some() || matches!(current.route, Global::Global { .. }))
        {
            return Ok(());
        }
        if expected.is_some()
            || matches!(current.route, Global::Offline)
            || (matches!(current.route, Global::Conflict { .. }) && current.stopped.is_none())
            || started.elapsed() >= start::APPEARANCE_TIMEOUT
        {
            return Err(
                if before.stopped.is_some() && current.stopped == before.stopped {
                    UNCONFIRMED.into()
                } else {
                    format!("Herdr did not confirm {address} as global coordinator.")
                },
            );
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

impl Shell {
    pub(super) fn global_action(
        &mut self,
        original: &GlobalLink,
        event: Event,
        cx: &mut Context<Self>,
    ) {
        let Some(model) = &self.model else { return };
        if self.connections.global_pending.is_some() || &model.global != original {
            return;
        }
        let Ok(action) = step(self.global_coordinator_state(original), event) else {
            return;
        };
        let original = original.clone();
        let config = model.routing.clone();
        self.connections.global_pending = Some(action.to);
        self.connections.global_error = None;
        self.connections.resume.clear_failure(&Slot::Global);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (error, global, routes, scopes, contacts, config, stopped) = cx
                .background_spawn(async move {
                    let error = launch(&config, &original, event).err();
                    let snapshot = herdr::window_snapshot();
                    (
                        error,
                        config.global_link(&snapshot),
                        config.links(&snapshot),
                        config.notice_scopes(&snapshot),
                        config.watched_contacts(&snapshot),
                        config,
                        original.stopped,
                    )
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.connections.global_pending = None;
                if let Some(model) = &mut shell.model
                    && model.routing == config
                {
                    if let Some(reason) = error {
                        if let Some(address) =
                            stopped.filter(|a| global.stopped.as_ref() == Some(a))
                        {
                            shell.connections.resume.fail(Slot::Global, address, reason);
                        } else {
                            shell.connections.global_error = Some(reason);
                        }
                    }
                    model.global = global;
                    model.routes = routes;
                    model.scopes = scopes;
                    model.watched_contacts = contacts;
                    shell.wake_ready(cx);
                }
                cx.notify();
            }));
        })
        .detach();
    }

    pub(crate) fn global_control(
        &self,
        fit: crate::view::FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let model = self.model.as_ref()?;
        let global = &model.global;
        let state = self.global_coordinator_state(global);
        if let Some(phase) = Phase::global(state) {
            return Some(
                super::coordinator_row(t, self.compact_footer()).child(self.resume_trigger(
                    Slot::Global,
                    phase,
                    t,
                    cx,
                )),
            );
        }
        let text = match state {
            State::Stopped | State::Resuming | State::ResumeFailed => return None,
            State::Present => "Global coordinator · Live".into(),
            State::Missing => "No global coordinator".into(),
            State::Ended => "Global coordinator ended".into(),
            State::Several => {
                if let Global::Conflict { fix } = &global.route {
                    fix.clone()
                } else {
                    return None;
                }
            }
            State::Offline => "Global coordinator: Herdr offline".into(),
            State::Starting => "Starting global coordinator…".into(),
            State::Focusing => "Focusing global coordinator…".into(),
        };
        let detail = if state == State::Present {
            format!("{text} · {}", global.route.address()?)
        } else {
            text.clone()
        };
        let condensed = fit.condensed();
        let compact = self.narrow_window() || condensed;
        let mut row = super::coordinator_row(t, compact)
            .when(condensed, Styled::min_w_0)
            .child(
                super::message_with_detail("global-status", text, detail, fit, t, cx).text_color(
                    rgb(match state {
                        State::Offline | State::Several => t.colors[0],
                        State::Stopped
                        | State::Resuming
                        | State::ResumeFailed
                        | State::Starting
                        | State::Focusing
                        | State::Present
                        | State::Missing
                        | State::Ended => t.foreground,
                    }),
                ),
            );
        for (id, label, event) in [
            ("global-start", "Start global coordinator", Event::Start),
            ("global-focus", "Focus", Event::Focus),
            ("global-resume", "Resume", Event::Resume),
        ] {
            if step(state, event).is_err() {
                continue;
            }
            let observed = global.clone();
            row = row.child(
                crate::kit::secondary(t, id, label.into(), crate::kit::State::Rest)
                    .when(compact, |b| b.px(px(5.)))
                    .when(condensed, Styled::flex_none)
                    .map(crate::hit!(id))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.global_action(&observed, event, cx);
                    })),
            );
        }
        if let Some(reason) = &self.connections.global_error {
            row = row.child(
                super::message_with_detail(
                    "global-error",
                    reason.clone(),
                    reason.clone(),
                    fit,
                    t,
                    cx,
                )
                .text_color(rgb(t.colors[2])),
            );
        }
        Some(row)
    }
}
