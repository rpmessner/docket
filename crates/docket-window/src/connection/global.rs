use super::{Shell, Theme, start};
use docket_core::{
    coordinator::{
        Config,
        global::{Effect, Event, Global, State, step},
    },
    herdr,
};
use gpui::{Div, prelude::*, px, rgb};
use std::time::{Duration, Instant};

fn launch(config: &Config, original: &Global, event: Event) -> Result<(), String> {
    let read = || config.global(&herdr::window_snapshot());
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
    let expected = before.address();
    let address = start::invoke(
        &command,
        None,
        expected,
        action.effects.contains(&Effect::LaunchFresh),
    )?;
    let started = Instant::now();
    loop {
        let current = read();
        if current.address() == Some(&address)
            && (expected.is_some() || matches!(current, Global::Global { .. }))
        {
            return Ok(());
        }
        if expected.is_some()
            || matches!(current, Global::Offline | Global::Conflict { .. })
            || started.elapsed() >= start::APPEARANCE_TIMEOUT
        {
            return Err(format!(
                "Herdr did not confirm {address} as global coordinator."
            ));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

impl Shell {
    fn global_action(&mut self, original: &Global, event: Event, cx: &mut Context<Self>) {
        let Some(model) = &self.model else { return };
        if self.connections.global_pending.is_some() || &model.global != original {
            return;
        }
        let Ok(action) = step(original.state(), event) else {
            return;
        };
        let original = original.clone();
        let config = model.routing.clone();
        self.connections.global_pending = Some(action.to);
        self.connections.global_error = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (error, global, routes, scopes, contacts, config) = cx
                .background_spawn(async move {
                    let error = launch(&config, &original, event).err();
                    let snapshot = herdr::window_snapshot();
                    (
                        error,
                        config.global(&snapshot),
                        config.links(&snapshot),
                        config.notice_scopes(&snapshot),
                        config.watched_contacts(&snapshot),
                        config,
                    )
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.connections.global_pending = None;
                if let Some(model) = &mut shell.model
                    && model.routing == config
                {
                    shell.connections.global_error = error;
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

    pub(crate) fn global_control(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let model = self.model.as_ref()?;
        let global = &model.global;
        let state = self
            .connections
            .global_pending
            .unwrap_or_else(|| global.state());
        let text = match state {
            State::Present => "Global coordinator · Live".into(),
            State::Missing => "No global coordinator".into(),
            State::Ended => "Global coordinator ended".into(),
            State::Several => {
                if let Global::Conflict { fix } = global {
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
            format!("{text} · {}", global.address()?)
        } else {
            text.clone()
        };
        let compact = self.narrow_window();
        let mut row = super::coordinator_row(t, compact).child(
            super::message_with_detail(
                "global-status",
                text,
                detail,
                crate::view::FooterFit::LEGACY,
                t,
                cx,
            )
            .text_color(rgb(match state {
                State::Offline | State::Several => t.colors[0],
                State::Starting
                | State::Focusing
                | State::Present
                | State::Missing
                | State::Ended => t.foreground,
            })),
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
                    .map(crate::hit!(id))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.global_action(&observed, event, cx);
                    })),
            );
        }
        if let Some(reason) = &self.connections.global_error {
            row = row.child(
                super::message("global-error", reason.clone(), t, cx).text_color(rgb(t.colors[2])),
            );
        }
        Some(row)
    }
}
