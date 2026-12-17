//! A fresh, matching read can open only a qualified terminal.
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
struct Focus {
    machine: Machine,
    project: String,
    store: String,
    version: String,
    group: String,
    expected: (String, String),
}
impl Focus {
    fn command(
        &self,
        observed: &Overview,
        send: impl FnOnce(&remote::Request) -> Option<remote::Receipt>,
    ) -> Option<Command> {
        let address = qualified(
            &self.machine,
            observed,
            &self.project,
            &self.store,
            &self.version,
        )?;
        if address != self.expected {
            return None;
        }
        let coordinator = observed.coordinator(&self.project)?;
        if !self.project.is_empty()
            && coordinator.chat.is_none()
            && coordinator.launch_enabled
            && let Some(chat) = self.start_chat(send)
        {
            return Some(show(&format!("{}/{chat}", self.machine.name)));
        }
        Some(show(&address.1))
    }

    // A lost receipt is not permission to retry. Keep the verified coordinator
    // and its missing-chat warning until the next snapshot.
    fn start_chat(
        &self,
        send: impl FnOnce(&remote::Request) -> Option<remote::Receipt>,
    ) -> Option<String> {
        let Ok(id) = remote::random_id() else {
            return None;
        };
        let request = remote::Request {
            v: 1,
            id,
            store: self.store.clone(),
            project: self.project.clone(),
            target: "coordinator".into(),
            version: self.version.clone(),
            op: "start_chat".into(),
            args: remote::Args::Address {
                address: self.expected.0.clone(),
            },
        };
        let receipt = send(&request)?;
        let remote::Outcome::Confirmed {
            address: Some(chat),
            ..
        } = receipt.outcome
        else {
            return None;
        };
        (receipt.v == request.v
            && receipt.store == request.store
            && receipt.id == request.id
            && remote::terminal_id(&chat)
            && chat != self.expected.0)
            .then_some(chat)
    }
}
impl Machines {
    fn begin_focus(&mut self, key: &Target, reviewed: &Reviewed) -> Option<Focus> {
        let Reviewed::Coordinator {
            coordinator_version,
            group,
        } = reviewed
        else {
            return None;
        };
        if self.current() != Some(&key.machine) || self.busy_coordinator(key, group) {
            return None;
        }
        let machine = self
            .routes
            .iter()
            .find(|r| r.key == key.machine && r.state == "connected")?
            .clone();
        let s = self
            .session_mut()
            .filter(|s| s.fresh(key, coordinator_version))?;
        let data = s.data.as_ref()?;
        let store = data.store.clone();
        let project = key.project.clone();
        let version = coordinator_version.clone();
        let group = group.clone();
        let expected = qualified(&machine, data, &project, &store, &version)?;
        let Ok(action) = action::step(State::Draft, Event::Focus) else {
            return None;
        };
        if !action.effects.contains(&Effect::Navigate) {
            return None;
        }
        s.navigation.insert(group.clone(), action.to);
        Some(Focus {
            machine,
            project,
            store,
            version,
            group,
            expected,
        })
    }
}
impl Shell {
    pub(super) fn focus_far(&mut self, key: &Target, reviewed: &Reviewed, cx: &mut Context<Self>) {
        let m = &mut self.machines;
        let Some(focus) = m.begin_focus(key, reviewed) else {
            return;
        };
        let group = focus.group.clone();
        cx.notify();
        #[cfg(test)]
        if cfg!(test) {
            let s = m.session_mut().unwrap();
            let command = focus.command(
                s.focus_observed.as_ref().or(s.data.as_ref()).unwrap(),
                |_| None,
            );
            let ok = command.is_some() && !s.focus_failure;
            if let Some(command) = command {
                s.focus_calls
                    .extend(command.get_args().map(|a| a.to_string_lossy().into_owned()));
            }
            m.focused(&key.machine, &group, ok);
            return;
        }
        cx.spawn(async move |this, cx| {
            let identity = focus.machine.key.clone();
            let ok = cx
                .background_spawn(async move {
                    let Ok(data) = super::transport::fetch(&focus.machine, &[]) else {
                        return false;
                    };
                    let Ok(path) = docket_platform::herdr::desktop_path() else {
                        return false;
                    };
                    if path
                        .as_deref()
                        .is_some_and(|p| !crate::connection::app_running(p))
                    {
                        return false;
                    }
                    let Some(command) = focus.command(&data, |req| {
                        super::transport::send(&focus.machine, docket_core::herdr::Far::Act(req))
                    }) else {
                        return false;
                    };
                    docket_platform::checkout::run(
                        std::path::Path::new("."),
                        path.as_deref(),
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
