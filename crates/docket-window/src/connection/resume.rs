use crate::{Shell, builds::Edges, kit, theme::Theme};
use docket_core::coordinator::{global, link};
use gpui::{Div, FocusHandle, FontWeight, Pixels, Point, Window, canvas, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(super) const UNCONFIRMED: &str =
    "Herdr didn’t confirm that the coordinator started. Try again.";

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Slot {
    Repo(PathBuf),
    Global,
}

impl Slot {
    fn name(&self) -> &'static str {
        match self {
            Self::Repo(_) => "Coordinator",
            Self::Global => "Global coordinator",
        }
    }

    fn stopped<'a>(&self, model: &'a crate::model::Model) -> Option<&'a str> {
        match self {
            Self::Repo(root) => model.routes.get(root)?.stopped.as_deref(),
            Self::Global => model.global.stopped.as_deref(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Phase {
    Stopped,
    Running,
    Failed,
}

impl Phase {
    pub(super) fn repo(state: link::State) -> Option<Self> {
        use link::State::{
            Choose, Covered, Ended, Focusing, Offline, Own, ResumeFailed, Resuming, Starting,
            Stopped, Trouble, Uncovered,
        };
        match state {
            Stopped => Some(Self::Stopped),
            Resuming => Some(Self::Running),
            ResumeFailed => Some(Self::Failed),
            Offline | Own | Covered | Choose | Trouble | Uncovered | Ended | Starting
            | Focusing => None,
        }
    }

    pub(super) fn global(state: global::State) -> Option<Self> {
        use global::State::{
            Ended, Focusing, Missing, Offline, Present, ResumeFailed, Resuming, Several, Starting,
            Stopped,
        };
        match state {
            Stopped => Some(Self::Stopped),
            Resuming => Some(Self::Running),
            ResumeFailed => Some(Self::Failed),
            Offline | Present | Missing | Several | Ended | Starting | Focusing => None,
        }
    }
}

#[derive(Default)]
pub(crate) struct Popover {
    open: Option<Slot>,
    focus: Option<FocusHandle>,
    edges: Edges,
    failures: BTreeMap<Slot, (String, String)>,
}

impl Popover {
    pub(crate) fn close(&mut self) {
        self.open = None;
    }

    pub(crate) fn open(&self) -> bool {
        self.open.is_some()
    }

    pub(crate) fn on_trigger(&self, point: Point<Pixels>) -> bool {
        self.edges.on_trigger(point)
    }

    pub(crate) fn inside(&self, point: Point<Pixels>) -> bool {
        self.edges.inside(point)
    }

    pub(super) fn clear_failure(&mut self, slot: &Slot) {
        self.failures.remove(slot);
    }

    pub(super) fn fail(&mut self, slot: Slot, address: String, reason: String) {
        self.failures.insert(slot, (address, reason));
    }

    fn failure(&self, slot: &Slot, stopped: Option<&str>) -> Option<&str> {
        let (address, reason) = self.failures.get(slot)?;
        (Some(address.as_str()) == stopped).then_some(reason.as_str())
    }
}

impl Shell {
    pub(super) fn repo_coordinator_state(&self, root: &Path, link: &link::Link) -> link::State {
        if let Some(&pending) = self.connections.pending.get(&link.main) {
            return pending;
        }
        let state = link.window_state(self.delivery_trouble(root));
        let slot = Slot::Repo(root.to_owned());
        if self
            .connections
            .resume
            .failure(&slot, link.stopped.as_deref())
            .is_some()
            && let Ok(next) = link::step(state, link::Event::Failed)
        {
            return next.to;
        }
        state
    }

    pub(super) fn global_coordinator_state(&self, global: &global::GlobalLink) -> global::State {
        if let Some(pending) = self.connections.global_pending {
            return pending;
        }
        let state = global.state();
        if self
            .connections
            .resume
            .failure(&Slot::Global, global.stopped.as_deref())
            .is_some()
            && let Ok(next) = global::step(state, global::Event::Failed)
        {
            return next.to;
        }
        state
    }

    fn resume_slot(&self) -> Option<(Slot, Phase)> {
        if self.machines.selected.is_some() || self.watched() {
            return None;
        }
        if self.all_projects() || self.checkout_root().is_none() {
            let global = &self.model.as_ref()?.global;
            Some((
                Slot::Global,
                Phase::global(self.global_coordinator_state(global))?,
            ))
        } else {
            let root = self.checkout_root()?;
            if self.has_scoped_footer(root) {
                return None;
            }
            let phase = Phase::repo(self.repo_coordinator_state(root, self.link(root)?))?;
            Some((Slot::Repo(root.to_owned()), phase))
        }
    }

    pub(crate) fn prepare_resume(&mut self, cx: &Context<Self>) {
        let slot = self.resume_slot().map(|(slot, _)| slot);
        let menu = &mut self.connections.resume;
        if let Some(model) = &self.model {
            menu.failures
                .retain(|slot, (address, _)| slot.stopped(model) == Some(address));
        }
        if menu.open != slot {
            menu.close();
        }
        // Only the active slot's footer trigger can participate in outside-click hit testing.
        menu.edges.trigger = None;
        if slot.is_some() && menu.focus.is_none() {
            menu.focus = Some(cx.focus_handle().tab_stop(true));
        }
    }

    pub(super) fn resume_trigger(
        &self,
        slot: Slot,
        phase: Phase,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let open = self.connections.resume.open.as_ref() == Some(&slot);
        let state = match phase {
            Phase::Stopped => "stopped",
            Phase::Running => "resuming…",
            Phase::Failed => "resume failed",
        };
        let status = format!("{}: {state}", slot.name());
        let shell = cx.entity();
        let button = kit::secondary(
            t,
            "coordinator-stopped",
            format!("{status}  {}", if open { '▾' } else { '▴' }),
            open.into(),
        )
        .map(crate::hit!(status.clone()))
        .aria_expanded(open)
        .aria_label(if matches!(phase, Phase::Failed) {
            format!("Couldn’t resume {}", slot.name().to_lowercase())
        } else {
            status
        })
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), _, cx| {
                    shell.update(cx, |shell, _| {
                        shell.connections.resume.edges.trigger = Some(bounds);
                    });
                },
            )
            .absolute()
            .inset_0(),
        )
        .on_click(cx.listener(move |shell, _, _, cx| {
            if shell
                .resume_slot()
                .is_none_or(|(current, _)| current != slot)
            {
                return;
            }
            let menu = &mut shell.connections.resume;
            if menu.open.as_ref() == Some(&slot) {
                menu.close();
            } else {
                menu.open = Some(slot.clone());
                shell.checkins.close();
                shell.limits = crate::builds::State::Closed;
            }
            cx.notify();
        }));
        if let Some(focus) = &self.connections.resume.focus {
            button.track_focus(focus)
        } else {
            button
        }
    }

    pub(crate) fn resume_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.connections.resume.open() && e.keystroke.key == "escape" && !self.divider.dragging()
        {
            self.connections.resume.close();
            if let Some(focus) = &self.connections.resume.focus {
                focus.focus(window, cx);
            }
            cx.stop_propagation();
            window.prevent_default();
            cx.notify();
        }
    }

    pub(crate) fn resume_popover(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let (slot, phase) = self.resume_slot()?;
        let menu = &self.connections.resume;
        if menu.open.as_ref() != Some(&slot) {
            return None;
        }
        let name = slot.name();
        let stopped = slot.stopped(self.model.as_ref()?);
        let (description, action, state) = match phase {
            Phase::Stopped => (
                "The terminal is open, but the coordinator isn’t running.",
                "Resume",
                kit::State::Rest,
            ),
            Phase::Running => (
                "Waiting for Herdr to confirm the coordinator is running.",
                "Resuming…",
                kit::State::Disabled,
            ),
            Phase::Failed => (menu.failure(&slot, stopped)?, "Retry", kit::State::Rest),
        };
        let mut button = kit::secondary(t, "resume-stopped-coordinator", action.into(), state);
        if matches!(phase, Phase::Running) {
            button = button.map(crate::hit!(action));
        } else {
            let address = stopped?.to_owned();
            button = button.on_click(cx.listener(move |shell, _, _, cx| {
                if shell.connections.resume.open.as_ref() != Some(&slot)
                    || shell
                        .resume_slot()
                        .is_none_or(|(current, _)| current != slot)
                    || shell.model.as_ref().and_then(|m| slot.stopped(m)) != Some(&address)
                {
                    return;
                }
                match &slot {
                    Slot::Repo(root) => shell.coordinator_action(root, link::Event::Resume, cx),
                    Slot::Global => {
                        if let Some(global) = shell.model.as_ref().map(|m| m.global.clone()) {
                            shell.global_action(&global, global::Event::Resume, cx);
                        }
                    }
                }
            }));
        }
        let shell = cx.entity();
        Some(
            div()
                .absolute()
                .left(Theme::inset())
                .bottom(px(52.))
                .w(px(304.))
                .max_w_full()
                .child(
                    kit::menu_panel(t)
                        .gap(px(8.))
                        .p(px(12.))
                        .text_size(px(12.5))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
                        .child(
                            div()
                                .whitespace_normal()
                                .text_color(rgb(t.foreground))
                                .map(crate::hit!(description.to_owned()))
                                .child(description.to_owned()),
                        )
                        .child(div().flex().child(button))
                        .relative()
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, (), _, cx| {
                                    shell.update(cx, |shell, _| {
                                        shell.connections.resume.edges.panel = Some(bounds);
                                    });
                                },
                            )
                            .absolute()
                            .inset_0(),
                        ),
                ),
        )
    }
}
