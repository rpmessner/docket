//! Focus is navigation. A fresh, matching read can open only a qualified terminal.
use super::{
    Identity, Machine, Machines, Shell,
    action::{self, Effect, Event, State},
    decisions::{Reviewed, Target},
};
use docket_core::remote::{self, Overview, Presence};
use gpui::prelude::*;
use std::{process::Command, time::Instant};

#[cfg(test)]
mod paired;

fn qualified(
    machine: &Machine,
    data: &Overview,
    project: &str,
    store: &str,
    version: &str,
) -> Option<(String, String)> {
    let c = data.coordinator(project)?;
    let Presence::Live { address } = &c.presence else {
        return None;
    };
    let target = c.chat.as_deref().unwrap_or(address);
    (data.config == remote::Config::Ok
        && remote::terminal_id(target)
        && (!project.is_empty() || c.chat.is_none())
        && data.store == store
        && c.version == version
        && remote::terminal_id(address)
        && !machine.name.contains('/'))
    .then(|| (address.clone(), format!("{}/{target}", machine.name)))
}
fn show(address: &str) -> Command {
    let mut cmd = Command::new("herdr-app");
    cmd.args(["do", "agent.focus", "--terminal", address]);
    cmd
}
impl Machines {
    pub(super) fn busy_coordinator(&self, key: &Target, group: &str) -> bool {
        let focusing = self
            .sessions
            .get(&key.machine)
            .is_some_and(|s| s.navigation.get(group) == Some(&State::Sent));
        focusing
            || self.answers.rows.iter().any(|d| {
                let Reviewed::Coordinator { group: other, .. } = &d.reviewed else {
                    return false;
                };
                d.target.machine == key.machine
                    && d.pending()
                    && (other == group || d.target == *key)
            })
    }
    fn focused(&mut self, key: &Identity, group: &str, ok: bool) {
        if let Some(s) = self.sessions.get_mut(key)
            && let Some(phase) = s.navigation.get_mut(group)
            && let Ok(result) = action::step(
                *phase,
                if ok {
                    Event::Focused
                } else {
                    Event::FocusFailed
                },
            )
        {
            *phase = result.to;
            if !ok {
                s.next = Instant::now();
            }
        }
    }
}
impl Shell {
    pub(super) fn focus_far(&mut self, key: &Target, reviewed: &Reviewed, cx: &mut Context<Self>) {
        let Reviewed::Coordinator {
            coordinator_version,
            group,
        } = reviewed
        else {
            return;
        };
        let m = &mut self.machines;
        if m.current() != Some(&key.machine) || m.busy_coordinator(key, group) {
            return;
        }
        let Some(machine) = m
            .routes
            .iter()
            .find(|r| r.key == key.machine && r.state == "connected")
            .cloned()
        else {
            return;
        };
        let Some(s) = m
            .session_mut()
            .filter(|s| s.fresh(key, coordinator_version))
        else {
            return;
        };
        let Some(data) = &s.data else { return };
        let store = data.store.clone();
        let project = key.project.clone();
        let version = coordinator_version.clone();
        let group = group.clone();
        let Some(expected) = qualified(&machine, data, &project, &store, &version) else {
            return;
        };
        let verify = move |route: &Machine, observed: &Overview| {
            let address = qualified(route, observed, &project, &store, &version)?;
            (address == expected).then(|| show(&address.1))
        };
        let Ok(action) = action::step(State::Draft, Event::Focus) else {
            return;
        };
        if !action.effects.contains(&Effect::Navigate) {
            return;
        }
        s.navigation.insert(group.clone(), action.to);
        cx.notify();
        #[cfg(test)]
        if cfg!(test) {
            let command = verify(&machine, s.focus_observed.as_ref().unwrap_or(data));
            let ok = command.is_some() && !s.focus_failure;
            if let Some(command) = command {
                s.focus_calls
                    .extend(command.get_args().map(|a| a.to_string_lossy().into_owned()));
            }
            m.focused(&key.machine, &group, ok);
            return;
        }
        cx.spawn(async move |this, cx| {
            let identity = machine.key.clone();
            let ok = cx
                .background_spawn(async move {
                    let Ok(data) = super::transport::fetch(&machine, &[]) else {
                        return false;
                    };
                    let Some(command) = verify(&machine, &data) else {
                        return false;
                    };
                    docket_platform::checkout::run(
                        std::path::Path::new("."),
                        None,
                        std::time::Duration::from_secs(5),
                        65_536,
                        command,
                    )
                    .is_ok_and(|o| o.status.success())
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.machines.focused(&identity, &group, ok);
                if !ok {
                    shell.discover(cx);
                }
                cx.notify();
            }));
        })
        .detach();
    }
}
