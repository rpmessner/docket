//! Reviewed navigation: one owner press, one receipt, never a fallback target.
use super::{Identity, Machine, Machines, Shell, transport};
use crate::{
    issue_chat::{self, Event},
    theme::Theme,
};
use docket_core::{
    herdr::Far,
    remote::{self, Overview, Receipt},
};
use gpui::{Div, prelude::*};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Key {
    machine: Identity,
    store: String,
    project: String,
    ticket: String,
}
const CHANGED: &str = "The project changed. Refresh and try again.";
const LOST: &str = "Could not confirm the chat. Check Herdr on that machine and try again.";

impl Key {
    fn destination(
        &self,
        machine: &Machine,
        version: &str,
        data: &Overview,
        send: impl FnOnce(&remote::Request) -> Option<Receipt>,
    ) -> Result<String, String> {
        let c = data.coordinator(&self.project).ok_or(CHANGED)?;
        if machine.key != self.machine
            || machine.state != "connected"
            || machine.name.contains('/')
            || data.config != remote::Config::Ok
            || data.store != self.store
            || c.version != version
            || c.issue_chats.is_none()
        {
            return Err(CHANGED.into());
        }
        let req = remote::Request {
            v: 1,
            id: remote::random_id().map_err(|_error| LOST)?,
            store: self.store.clone(),
            project: self.project.clone(),
            target: self.ticket.clone(),
            op: "issue_chat".into(),
            args: remote::Args::Empty {},
            version: version.into(),
        };
        let receipt = send(&req).ok_or(LOST)?;
        if receipt.v != req.v || receipt.store != req.store || receipt.id != req.id {
            return Err(LOST.into());
        }
        match receipt.outcome {
            remote::Outcome::Confirmed {
                address: Some(a),
                version: seen,
                ..
            } if seen == version
                && remote::terminal_id(&a)
                && c.chat.as_ref() != Some(&a)
                && !matches!(&c.presence,remote::Presence::Live{address} if address==&a) =>
            {
                Ok(format!("{}/{a}", machine.name))
            }
            remote::Outcome::Refused { reason } | remote::Outcome::Changed { reason } => {
                Err(reason)
            }
            remote::Outcome::Confirmed { .. }
            | remote::Outcome::Pending
            | remote::Outcome::Absent
            | remote::Outcome::Duplicate { .. } => Err(LOST.into()),
        }
    }
}
impl Machines {
    pub(crate) fn reader_chat(
        &self,
        id: &str,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<(Div, Option<Div>)> {
        self.issue_control(
            self.session()?.prefs.page.project.as_deref()?,
            id,
            false,
            t,
            cx,
        )
    }
    pub(super) fn desk_chat(
        &self,
        project: &str,
        id: Option<&str>,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<(Div, Option<Div>)> {
        self.issue_control(project, id?, true, t, cx)
    }
    fn issue_control(
        &self,
        project: &str,
        id: &str,
        desk: bool,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<(Div, Option<Div>)> {
        let data = self.session()?.data.as_ref()?;
        let c = data.coordinator(project)?;
        let key = Key {
            machine: self.current()?.clone(),
            store: data.store.clone(),
            project: project.into(),
            ticket: id.into(),
        };
        let version = c.version.clone();
        let request = self.chats.get(&key);
        let live = c.issue_chats.as_ref()?.get(id);
        let open = move |s: &mut Shell, cx: &mut Context<Shell>| {
            s.open_far_chat(key.clone(), version.clone(), cx);
        };
        Some(if desk {
            issue_chat::desk_control(request, t, cx, open)
        } else {
            issue_chat::control(request, live, true, t, cx, open)
        })
    }
}
impl Shell {
    fn open_far_chat(&mut self, key: Key, version: String, cx: &mut Context<Self>) {
        let m = &mut self.machines;
        if m.current() != Some(&key.machine)
            || !m
                .chats
                .entry(key.clone())
                .or_default()
                .advance(Event::Press, None)
        {
            return;
        }
        let machine = m
            .routes
            .iter()
            .find(|r| r.key == key.machine && r.state == "connected")
            .cloned();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let target = key.clone();
            let result = cx
                .background_spawn(async move {
                    let machine = machine.ok_or(LOST)?;
                    let data = transport::fetch(&machine, &[]).map_err(|_error| LOST)?;
                    let address = target.destination(&machine, &version, &data, |req| {
                        transport::send(&machine, Far::Act(req))
                    })?;
                    issue_chat::focus(&address)
                })
                .await;
            drop(this.update(cx, |s, cx| {
                let m = &mut s.machines;
                if let Some(request) = m.chats.get_mut(&key) {
                    match result {
                        Ok(()) => {
                            request.advance(Event::Opened, None);
                            m.chats.remove(&key);
                        }
                        Err(reason) => {
                            request.advance(Event::Error, Some(reason));
                        }
                    }
                }
                if let Some(session) = m.sessions.get_mut(&key.machine) {
                    session.next = std::time::Instant::now();
                }
                s.discover(cx);
                cx.notify();
            }));
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn far_issue_chat_only_focuses_a_matching_machine_receipt() {
        let mut m = Machines::default();
        m.fixture("list", vec![]);
        m.selected = Some("work_mac".into());
        m.visit();
        m.fixture("connected", vec![]);
        m.coordinator_fixture(
            remote::Presence::Live {
                address: "t7".into(),
            },
            None,
        );
        let machine = m.routes.first().unwrap();
        let data = m.session().unwrap().data.as_ref().unwrap();
        let key = Key {
            machine: machine.key.clone(),
            project: "project-a".into(),
            ticket: "app-1".into(),
            store: data.store.clone(),
        };
        let version = &data.coordinator(&key.project).unwrap().version;
        assert!(
            key.destination(machine, "old", data, |_| panic!("stale"))
                .is_err()
        );
        for address in ["t9", "t7", "other/t9"] {
            let result = key.destination(machine, version, data, |r| {
                assert_eq!(r.op, "issue_chat");
                assert_eq!(r.target, "app-1");
                assert_eq!(r.project, "project-a");
                Some(Receipt {
                    v: r.v,
                    store: r.store.clone(),
                    id: r.id.clone(),
                    outcome: remote::Outcome::Confirmed {
                        address: Some(address.into()),
                        version: r.version.clone(),
                        at: String::new(),
                        notice: remote::Notice::None,
                    },
                })
            });
            if address == "t9" {
                assert_eq!(result.unwrap(), "work_mac/t9");
            } else {
                assert!(result.is_err());
            }
        }
    }
}
