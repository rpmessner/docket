use crate::{
    Shell, kit,
    theme::{Icon, Theme},
};
use docket_core::{
    herdr,
    issue_chat::{self, Chat},
};
use gpui::{Div, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

docket_fsm::machine! {
    states { Ready, Starting, Failed }
    events { Press, Opened, Error }
    effects { Open }
    refusals { Obsolete }
    transitions {
        Ready | Failed + Press => Starting / [Open];
        Starting + Opened => Ready;
        Starting + Error => Failed;
    }
    refuse {
        Starting + Press => Obsolete;
        Ready | Failed + Opened => Obsolete;
        Ready | Failed + Error => Obsolete;
    }
}

type Key = (PathBuf, String);
#[derive(Clone, Default)]
pub(super) struct Chats {
    live: BTreeMap<Key, Chat>,
    requests: BTreeMap<Key, Request>,
}
impl Chats {
    pub(super) fn observe(&mut self, snapshot: Option<&herdr::Snapshot>) -> bool {
        let next = snapshot.map_or_else(BTreeMap::new, herdr::Snapshot::issue_chats);
        let changed = next != self.live;
        self.live = next;
        changed
    }
    fn advance(&mut self, key: &Key, event: Event, error: Option<String>) -> bool {
        let open = self
            .requests
            .entry(key.clone())
            .or_default()
            .advance(event, error);
        if event == Event::Opened {
            self.requests.remove(key);
        }
        open
    }
}
#[derive(Clone)]
pub(crate) struct Request {
    phase: State,
    error: Option<String>,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            phase: State::Ready,
            error: None,
        }
    }
}
impl Request {
    pub(crate) fn advance(&mut self, event: Event, error: Option<String>) -> bool {
        let Ok(result) = step(self.phase, event) else {
            return false;
        };
        self.phase = result.to;
        self.error = error;
        result.effects.contains(&Effect::Open)
    }
}
pub(crate) fn focus(address: &str) -> Result<(), String> {
    let mut cmd = Command::new("herdr-app");
    cmd.args(["do", "agent.focus", "--terminal", address]);
    if docket_platform::checkout::run(Path::new("."), None, Duration::from_secs(5), 65536, cmd)
        .is_ok_and(|o| o.status.success())
    {
        Ok(())
    } else {
        Err("Could not focus the chat. Open Herdr and try again.".into())
    }
}
impl Shell {
    fn open_chat(&mut self, key: Key, cx: &mut Context<Self>) {
        if !self.chats.advance(&key, Event::Press, None) {
            return;
        }
        let launcher = self.model.as_ref().and_then(|m| m.routing.launcher(&key.0));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (key, result) = cx
                .background_spawn(async move {
                    let result = issue_chat::open(&key.0, &key.1, launcher.as_deref())
                        .map_err(String::from)
                        .and_then(|chat| focus(&chat.address).map(|()| chat));
                    (key, result)
                })
                .await;
            drop(this.update(cx, |s, cx| {
                match result {
                    Ok(chat) => {
                        s.chats.advance(&key, Event::Opened, None);
                        s.chats.live.insert(key, chat);
                    }
                    Err(error) => {
                        s.chats.advance(&key, Event::Error, Some(error));
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }
    pub(crate) fn local_chat(&self, id: &str, t: Theme, cx: &Context<Self>) -> Option<Div> {
        self.reader_chat(id, t, cx).map(inline)
    }
    pub(crate) fn reader_chat(
        &self,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, Option<Div>)> {
        let repo = self.repo()?;
        repo.get(id)
            .filter(|ticket| ticket.status() != docket_core::Status::Closed)?;
        let key = (repo.root.clone(), id.to_owned());
        Some(control(
            self.chats.requests.get(&key),
            self.chats.live.get(&key),
            t,
            cx,
            move |s, cx| s.open_chat(key.clone(), cx),
        ))
    }
}
pub(crate) fn inline((button, error): (Div, Option<Div>)) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(button)
        .children(error)
}
pub(crate) fn control(
    request: Option<&Request>,
    live: Option<&Chat>,
    t: Theme,
    cx: &Context<Shell>,
    open: impl Fn(&mut Shell, &mut Context<Shell>) + 'static,
) -> (Div, Option<Div>) {
    let row = div().flex().flex_none().items_center().gap_2();
    if request.is_some_and(|r| r.phase == State::Starting) {
        return (
            row.child(kit::secondary(
                t,
                "chat-start",
                String::new(),
                kit::State::Busy("Starting chat…"),
            )),
            None,
        );
    }
    let error = request.and_then(|r| r.error.clone());
    let (label, color, badge) = match live {
        _ if error.is_some() => ("Retry chat", t.accent, None),
        Some(chat) if chat.idle => ("Open chat", t.identity, Some("Idle")),
        Some(_) => ("Open chat", t.colors[1], Some("Live")),
        None => ("Chat about this", t.accent, None),
    };
    let button = div()
        .id("issue-chat")
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_2()
        .h(px(32.))
        .px_2()
        .rounded(px(5.))
        .border_1()
        .border_color(rgb(t.wash(color, 45)))
        .bg(rgb(t.wash(color, 10)))
        .text_color(rgb(color))
        .text_size(px(12.5))
        .child(Icon::Question.draw(16., color))
        .child(label)
        .hover(move |b| b.bg(rgb(t.wash(color, 20))))
        .focus_visible(move |b| kit::ring(b, t))
        .map(crate::hit!(label))
        .on_click(cx.listener(move |s, _, _, cx| {
            cx.stop_propagation();
            open(s, cx);
        }));
    let row = row
        .child(button)
        .when_some(badge, |r, b| r.child(t.pill(color).child(b)));
    (
        row,
        error.map(|reason| {
            div()
                .text_color(rgb(t.colors[2]))
                .map(crate::hit!(reason.clone()))
                .child(reason)
        }),
    )
}
impl Shell {
    #[cfg(test)]
    pub(crate) fn chat_fixture(&mut self, id: &str, page: &str) {
        let key = (self.repo().unwrap().root.clone(), id.to_owned());
        match page {
            "starting-658" | "failed-658" => {
                self.chats.advance(&key, Event::Press, None);
                if page == "failed-658" {
                    self.chats
                        .advance(&key, Event::Error, Some(issue_chat::OFFLINE.into()));
                }
            }
            "reader-1198" | "step-1198" => {
                self.chats.live.insert(
                    key,
                    Chat {
                        address: "t7".into(),
                        idle: page == "step-1198",
                    },
                );
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn issue_chat_double_press() {
        let mut chats = Chats::default();
        let key = (PathBuf::from("repo"), "test-1".into());
        assert!(chats.advance(&key, Event::Press, None));
        assert!(!chats.advance(&key, Event::Press, None));
        for row in TABLE {
            for from in row.from {
                assert_eq!(step(*from, row.event), row.result);
            }
        }
    }
}
