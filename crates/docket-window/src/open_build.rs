use crate::{
    Shell,
    connection::Tip,
    kit,
    theme::{Icon, Theme},
};
use docket_core::herdr::{BuildShortcut, LocalBuild, Snapshot};
use gpui::{Div, IntoElement, SharedString, Stateful, div, prelude::*, px, rgb};
use std::{collections::BTreeMap, path::Path, time::Duration};

docket_fsm::machine! {
    states { Idle, Focusing, Focused, Ended }
    events { Press, Opened, Gone, Failed, Expire }
    effects { Focus }
    refusals { Obsolete }
    transitions {
        Idle | Focused + Press => Focusing / [Focus];
        Focusing + Opened => Focused;
        Focusing + Gone => Ended;
        Focusing + Failed => Idle;
        Focused | Ended + Expire => Idle;
    }
    refuse {
        Focusing | Ended + Press => Obsolete;
        Idle | Focused | Ended + Opened => Obsolete;
        Idle | Focused | Ended + Gone => Obsolete;
        Idle | Focused | Ended + Failed => Obsolete;
        Idle | Focusing + Expire => Obsolete;
    }
}

pub(super) type Shortcuts = BTreeMap<String, BuildShortcut>;

pub(super) struct Observation {
    pub local: std::io::Result<Snapshot>,
    pub shortcuts: Shortcuts,
    pub home: BTreeMap<String, LocalBuild>,
    pub stops: BTreeMap<String, docket_core::board_evidence::Build>,
}

impl Observation {
    pub(super) fn read(local: std::io::Result<Snapshot>, terminals: &[(String, String)]) -> Self {
        let shortcuts = local
            .as_ref()
            .map_or_else(|_| Shortcuts::new(), Snapshot::build_shortcuts);
        let home = local
            .as_ref()
            .map_or_else(|_| BTreeMap::new(), Snapshot::live_build_shortcuts);
        let stops = local.as_ref().map_or_else(
            |_| BTreeMap::new(),
            |snapshot| {
                snapshot
                    .recorded_stops(
                        terminals
                            .iter()
                            .map(|(id, address)| (id.as_str(), address.as_str())),
                    )
                    .into_iter()
                    .map(|(id, stop)| (id, stop.into()))
                    .collect()
            },
        );
        Self {
            local,
            shortcuts,
            home,
            stops,
        }
    }
}

#[derive(Default)]
pub(super) struct Builds {
    shortcuts: Shortcuts,
    home: BTreeMap<String, LocalBuild>,
    requests: BTreeMap<String, State>,
}

impl Builds {
    pub(super) fn observe(&mut self, next: Shortcuts) -> bool {
        let changed = self.shortcuts != next;
        self.shortcuts = next;
        changed
    }

    pub(super) fn observe_home(&mut self, next: BTreeMap<String, LocalBuild>) -> bool {
        let changed = self.home != next;
        self.home = next;
        changed
    }

    pub(super) fn home_terminal(&self, id: &str) -> Option<&LocalBuild> {
        self.home.get(id)
    }

    pub(super) fn remote(&self, id: &str) -> bool {
        matches!(self.shortcuts.get(id), Some(BuildShortcut::Remote(_)))
    }

    fn phase(&self, id: &str) -> State {
        self.requests.get(id).copied().unwrap_or(State::Idle)
    }

    fn advance(&mut self, id: &str, event: Event) -> bool {
        let Ok(result) = step(self.phase(id), event) else {
            return false;
        };
        if result.to == State::Idle {
            self.requests.remove(id);
        } else {
            self.requests.insert(id.to_owned(), result.to);
        }
        result.effects.contains(&Effect::Focus)
    }

    pub(super) fn ended(&self, id: &str) -> bool {
        self.phase(id) == State::Ended
    }
}

pub(super) enum Action {
    Open(Div),
    Remote(Div),
    Ended(Div),
}

impl Action {
    pub(super) fn into_element(self) -> Div {
        match self {
            Self::Open(element) | Self::Remote(element) | Self::Ended(element) => element,
        }
    }
}

const OPEN: &str = "Open build in Herdr";

#[derive(IntoElement)]
struct OpenButton {
    key: SharedString,
    face: Stateful<Div>,
    theme: Theme,
}

impl RenderOnce for OpenButton {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let focus = window
            .use_keyed_state(self.key, cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let show_tip = focus.is_focused(window) && window.last_input_was_keyboard();
        self.face.track_focus(&focus).when(show_tip, |d| {
            let tip = cx.new(|_| Tip(OPEN.into(), self.theme));
            let overlay = div()
                .absolute()
                .right_0()
                .bottom_full()
                .mb_1()
                .w(px(168.))
                .child(tip);
            d.child(gpui::deferred(overlay))
        })
    }
}

fn focus(ticket: &str, target: &LocalBuild) -> Event {
    match target.still_live(ticket) {
        Ok(true) => {}
        Ok(false) => return Event::Gone,
        Err(_) => return Event::Failed,
    }
    let focused = docket_platform::herdr::desktop_path().is_ok_and(|path| {
        docket_platform::checkout::run(
            Path::new("."),
            path.as_deref(),
            Duration::from_secs(5),
            65_536,
            docket_platform::herdr::focus_command(target.address()),
        )
        .is_ok_and(|output| output.status.success())
    });
    if focused {
        Event::Opened
    } else if matches!(target.still_live(ticket), Ok(false)) {
        Event::Gone
    } else {
        Event::Failed
    }
}

impl Shell {
    fn focus_build(&mut self, id: String, target: LocalBuild, cx: &mut Context<Self>) {
        if !self.open_build.advance(&id, Event::Press) {
            return;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (id, outcome) = cx
                .background_spawn(async move {
                    let outcome = focus(&id, &target);
                    (id, outcome)
                })
                .await;
            if this
                .update(cx, |shell, cx| {
                    shell.open_build.advance(&id, outcome);
                    if outcome == Event::Opened {
                        shell.open_build.advance(&id, Event::Expire);
                    }
                    cx.notify();
                })
                .is_ok()
                && outcome == Event::Gone
            {
                cx.background_executor().timer(Duration::from_secs(8)).await;
                drop(this.update(cx, |shell, cx| {
                    shell.open_build.advance(&id, Event::Expire);
                    cx.notify();
                }));
            }
        })
        .detach();
    }

    pub(super) fn build_action(&self, id: &str, t: Theme, cx: &Context<Self>) -> Option<Action> {
        self.build_action_for(id, self.open_build.shortcuts.get(id), t, cx)
    }

    pub(super) fn home_build_action(
        &self,
        id: &str,
        local: &LocalBuild,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.build_action_for(id, Some(&BuildShortcut::Local(local.clone())), t, cx)
            .map(Action::into_element)
    }

    fn build_action_for(
        &self,
        id: &str,
        shortcut: Option<&BuildShortcut>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Action> {
        if self.open_build.ended(id) {
            return Some(Action::Ended(notice(id, "This build ended.".into(), t)));
        }
        match shortcut? {
            BuildShortcut::Remote(machine) => {
                Some(Action::Remote(notice(id, format!("Runs on {machine}"), t)))
            }
            BuildShortcut::Local(target) => {
                let key = SharedString::from(format!("home-build {id}"));
                #[cfg(test)]
                let target_label = format!("{OPEN} {id}");
                let busy = self.open_build.phase(id) == State::Focusing;
                let id = id.to_owned();
                let target = target.clone();
                let face = div()
                    .id(key.clone())
                    .map(crate::hit!(target_label))
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(21.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(t.control_border()))
                    .bg(rgb(t.surface))
                    .role(gpui::Role::Button)
                    .aria_label(OPEN)
                    .key_context("OpenBuild")
                    .tab_stop(true)
                    .focus_visible(|d| kit::ring(d, t))
                    .tooltip(move |_, cx| cx.new(|_| Tip(OPEN.into(), t)).into())
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_key_down(cx.listener(move |_, e: &gpui::KeyDownEvent, w, cx| {
                        if matches!(e.keystroke.key.as_str(), "enter" | "space")
                            && !e.keystroke.modifiers.modified()
                        {
                            w.prevent_default();
                            cx.stop_propagation();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        if !busy {
                            s.focus_build(id.clone(), target.clone(), cx);
                        }
                    }))
                    .when(!busy, |d| {
                        d.cursor_pointer()
                            .hover(|d| d.bg(rgb(t.wash(t.accent, 15))))
                    })
                    .child(Icon::Terminal.draw(13., if busy { t.muted } else { t.accent }));
                Some(Action::Open(div().flex_none().cursor_default().child(
                    OpenButton {
                        key,
                        face,
                        theme: t,
                    },
                )))
            }
        }
    }
}

fn notice(id: &str, label: String, t: Theme) -> Div {
    let tip = label.clone();
    div().min_w_0().child(
        div()
            .id(SharedString::from(format!("build notice {id}")))
            .map(crate::hit!(label.clone()))
            .cursor_default()
            .min_w_0()
            .max_w(px(116.))
            .text_xs()
            .text_color(rgb(t.muted))
            .truncate()
            .tooltip(move |_, cx| cx.new(|_| Tip(tip.clone(), t)).into())
            .child(label),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_new_press_can_request_focus() {
        for row in TABLE {
            for &from in row.from {
                let effect =
                    step(from, row.event).is_ok_and(|next| next.effects.contains(&Effect::Focus));
                assert_eq!(
                    effect,
                    row.event == Event::Press && matches!(from, State::Idle | State::Focused)
                );
            }
        }
    }
}
