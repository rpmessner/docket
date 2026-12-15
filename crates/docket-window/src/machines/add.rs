use super::{Machine, Shell, transport};
use crate::{editor::Editor, theme::Theme};
use gpui::{Entity, FocusHandle, KeyDownEvent, Window, prelude::*};
use std::{io, time::Duration};

mod row;
#[cfg(test)]
mod tests;

docket_fsm::machine! {
    states { Closed, Editing, Checking, Failed, Added }
    events { Open, Close, Edit, Submit, Connected, Rejected }
    effects { Reset, Check, Confirm }
    refusals { Inactive }
    transitions {
        Closed | Added + Open => Editing / [Reset];
        Editing | Checking | Failed | Added + Close => Closed / [Reset];
        Editing | Failed + Edit => Editing;
        Editing | Failed + Submit => Checking / [Check];
        Checking + Connected => Added / [Confirm];
        Checking + Rejected => Failed;
    }
    refuse {
        Editing | Checking | Failed + Open => Inactive;
        Closed + Close => Inactive;
        Closed | Checking | Added + Edit => Inactive;
        Closed | Checking | Added + Submit => Inactive;
        Closed | Editing | Failed | Added + Connected => Inactive;
        Closed | Editing | Failed | Added + Rejected => Inactive;
    }
}

impl Default for Form {
    fn default() -> Self {
        Self {
            state: State::Closed,
            name: String::new(),
            address: String::new(),
            reason: String::new(),
            pending: false,
            controls: None,
        }
    }
}

#[derive(Clone)]
pub(super) struct Controls {
    name: Entity<Editor>,
    address: Entity<Editor>,
    cancel: FocusHandle,
    submit: FocusHandle,
}

#[derive(Clone)]
pub(super) struct Form {
    state: State,
    name: String,
    address: String,
    reason: String,
    pending: bool,
    pub(super) controls: Option<Controls>,
}

impl Form {
    fn open(&self) -> bool {
        matches!(self.state, State::Editing | State::Failed | State::Checking)
    }
    fn ready(&self) -> bool {
        !self.pending
            && matches!(self.state, State::Editing | State::Failed)
            && !self.name.trim().is_empty()
            && !self.address.trim().is_empty()
    }
}

fn outcome(
    name: &str,
    existing: bool,
    result: io::Result<()>,
    list: Option<&[Machine]>,
) -> Result<(), String> {
    let error = result.err().map(|e| {
        if e.kind() == io::ErrorKind::TimedOut {
            "Couldn’t connect. No reply. Check the address.".into()
        } else if e.kind() == io::ErrorKind::NotFound {
            "Herdr is unavailable. Check that hc is installed.".into()
        } else {
            let text = e.to_string();
            let mut chars = text.chars().map(|c| if c.is_control() { ' ' } else { c });
            let mut message: String = chars.by_ref().take(240).collect();
            if chars.next().is_some() {
                message.push('…');
            }
            message
        }
    });
    let route = list.and_then(|routes| routes.iter().find(|m| m.name == name));
    match route.map(|m| m.state.as_str()) {
        Some("connected") if !existing => Ok(()),
        Some("connected") => {
            Err(error.unwrap_or_else(|| format!("{name} is already listed. Choose another name.")))
        }
        Some(state) => {
            let action = if state == "needs_login" {
                format!("Run hc machine login {name} in a terminal.")
            } else {
                "Check the address and SSH access.".into()
            };
            let detail = error.map_or_else(String::new, |e| format!(" {e}"));
            Err(format!(
                "{name} is listed but not connected. {action}{detail}"
            ))
        }
        None => Err(error.unwrap_or_else(|| {
            if list.is_none() {
                "Couldn’t read Herdr’s machine list. Check Herdr.".into()
            } else {
                "Couldn’t connect. No reply. Check the address.".into()
            }
        })),
    }
}

#[cfg(test)]
impl Shell {
    pub(crate) fn add_editor(&self, address: bool) -> Entity<Editor> {
        let c = self.machines.add.controls.as_ref().unwrap();
        if address {
            c.address.clone()
        } else {
            c.name.clone()
        }
    }

    pub(crate) fn add_reply_fixture(&mut self, connected: bool, cx: &mut Context<Self>) {
        let mut routes = self.machines.routes.clone();
        if connected {
            routes.push(Machine {
                name: "studio".into(),
                key: super::Identity {
                    id: "studio".into(),
                    session: None,
                },
                state: "connected".into(),
                since_ms: None,
            });
        }
        self.finish_add(
            false,
            if connected {
                Ok(())
            } else {
                Err(io::ErrorKind::TimedOut.into())
            },
            Some(routes),
            cx,
        );
    }
}

impl Shell {
    pub(crate) fn machine_form_focused(&self, w: &Window, cx: &Context<Self>) -> bool {
        let form = &self.machines.add;
        form.open()
            && form.controls.as_ref().is_none_or(|c| {
                c.name.read(cx).focus.is_focused(w)
                    || c.address.read(cx).focus.is_focused(w)
                    || c.cancel.is_focused(w)
                    || c.submit.is_focused(w)
            })
    }

    fn machine_input(text: String, t: Theme, cx: &mut Context<Self>) -> Entity<Editor> {
        let editor = cx.new(|cx| {
            Editor::search(
                Theme {
                    background: t.well,
                    ..t
                },
                text,
                cx,
            )
        });
        cx.observe(&editor, |s, editor, cx| {
            let form = &mut s.machines.add;
            let Some(controls) = &form.controls else {
                return;
            };
            let field = if editor == controls.name {
                &mut form.name
            } else if editor == controls.address {
                &mut form.address
            } else {
                return;
            };
            if *field != editor.read(cx).text && form.state != State::Checking {
                field.clone_from(&editor.read(cx).text);
                s.add_event(Event::Edit, cx);
            }
        })
        .detach();
        editor
    }

    fn add_event(&mut self, event: Event, cx: &mut Context<Self>) {
        let form = &mut self.machines.add;
        if event == Event::Submit && (!form.ready() || !self.machines.available) {
            return;
        }
        let Ok(change) = step(form.state, event) else {
            return;
        };
        form.state = change.to;
        for effect in change.effects {
            match effect {
                Effect::Reset => {
                    form.controls = None;
                    form.name.clear();
                    form.address.clear();
                    form.reason.clear();
                }
                Effect::Check => {
                    form.pending = true;
                    let name = form.name.trim().to_owned();
                    let target = form.address.trim().to_owned();
                    let existing = self
                        .machines
                        .routes
                        .iter()
                        .any(|r| r.name == name && r.state == "connected");
                    if !cfg!(test) {
                        cx.spawn(async move |this, cx| {
                            let (result, routes) = cx
                                .background_spawn(async move {
                                    let result = docket_core::herdr::add_machine(&name, &target);
                                    (result, transport::directory())
                                })
                                .await;
                            drop(
                                this.update(cx, |s, cx| s.finish_add(existing, result, routes, cx)),
                            );
                        })
                        .detach();
                    }
                }
                Effect::Confirm => {
                    form.controls = None;
                    let epoch = self.machines.directory_epoch;
                    if !cfg!(test) {
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(Duration::from_secs(4)).await;
                            drop(this.update(cx, |s, cx| {
                                if s.machines.directory_epoch == epoch
                                    && s.machines.add.state == State::Added
                                {
                                    s.add_event(Event::Close, cx);
                                }
                            }));
                        })
                        .detach();
                    }
                }
            }
        }
        cx.notify();
    }

    fn finish_add(
        &mut self,
        existing: bool,
        result: io::Result<()>,
        routes: Option<Vec<Machine>>,
        cx: &mut Context<Self>,
    ) {
        // A poll started before this reply must not undo the fresh directory.
        self.machines.directory_epoch = self.machines.directory_epoch.wrapping_add(1);
        let form = &mut self.machines.add;
        form.pending = false;
        if form.state == State::Checking {
            match outcome(form.name.trim(), existing, result, routes.as_deref()) {
                Ok(()) => self.add_event(Event::Connected, cx),
                Err(reason) => {
                    form.reason = reason;
                    self.add_event(Event::Rejected, cx);
                }
            }
        }
        self.install_directory(routes, cx);
    }

    fn add_key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = &self.machines.add.controls else {
            return;
        };
        let name = &c.name.read(cx).focus;
        let address = &c.address.read(cx).focus;
        match event.keystroke.key.as_str() {
            "escape" => self.add_event(Event::Close, cx),
            "enter" if c.cancel.is_focused(w) => self.add_event(Event::Close, cx),
            "enter" => self.add_event(Event::Submit, cx),
            "tab" => {
                let order = [name, address, &c.cancel, &c.submit];
                let next = if event.keystroke.modifiers.shift {
                    3
                } else {
                    1
                };
                let index = order
                    .iter()
                    .position(|f| f.is_focused(w))
                    .unwrap_or_default();
                if let Some(handle) = order.get(index.wrapping_add(next) % 4).copied().cloned() {
                    handle.focus(w, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}
