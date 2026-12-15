mod global;
mod start;
use crate::{Shell, selection::Pane::Go as GoText, theme::Theme};
use docket_core::coordinator::link::{Event, Link, Session, State};
use gpui::{Div, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Default)]
pub(super) struct Actions {
    global_pending: Option<docket_core::coordinator::global::State>,
    global_error: Option<String>,
    choosing: BTreeMap<PathBuf, Result<(), String>>,
    pending: BTreeMap<PathBuf, State>,
    errors: BTreeMap<PathBuf, (Event, String)>,
    visible: Option<PathBuf>,
    checking: Option<gpui::Task<()>>,
}

impl Actions {
    pub(super) fn observe(&mut self, routes: &BTreeMap<PathBuf, Link>) -> bool {
        let before = self.errors.len();
        self.errors.retain(|root, (event, _)| {
            *event != Event::Focus || routes.get(root).is_some_and(|l| !l.clears_focus_error())
        });
        before != self.errors.len()
    }
}

pub(super) struct Tip(pub String, pub Theme);
impl Render for Tip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = self.1.for_window(window);
        div()
            .max_w(px(400.))
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.background))
            .text_color(rgb(t.foreground))
            .text_sm()
            .map(crate::hit!(format!("Tooltip {}", self.0)))
            .child(self.0.clone())
    }
}

pub(super) fn age(start: Option<u64>) -> String {
    let Some(start) = start else {
        return "age unknown".into();
    };
    let Ok(now) = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) else {
        return "age unknown".into();
    };
    let minutes = now.as_millis().saturating_sub(u128::from(start)) / 60_000;
    match minutes {
        0 => "<1 min".into(),
        1..60 => format!("{minutes} min"),
        _ => format!("{} h {} min", minutes / 60, minutes % 60),
    }
}

pub(super) fn choice(name: &str, link: &Link, tab: &str) -> String {
    let addresses = link
        .sessions
        .iter()
        .map(|s| s.address.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    match link.sessions.len() {
        1 => format!("An agent session is running for {name} ({addresses}). Choose it in {tab}."),
        2 => {
            format!("Two agent sessions are running for {name} ({addresses}). Choose one in {tab}.")
        }
        n => {
            format!("{n} agent sessions are running for {name} ({addresses}). Choose one in {tab}.")
        }
    }
}

fn coordinator_button(t: Theme, id: &'static str, name: &str) -> gpui::Stateful<Div> {
    let text = gpui::StyledText::new(name.to_owned());
    // Only the name participates in truncation. GPUI measures the glyphs
    // against both the available space and the normal button's name budget.
    let project = div()
        .min_w_0()
        .max_w(px(94.))
        .text_ellipsis_middle()
        .map(crate::hit!("coordinator name"));
    #[cfg(test)]
    let project = project.child(crate::input_tests::text_target(
        "coordinator name",
        text.layout().clone(),
    ));
    t.button_frame(id, false)
        .map(crate::hit!(format!("Coordinator: {name}")))
        .flex_none()
        .h(px(24.))
        .rounded(px(6.))
        .px(px(10.))
        .max_w_full()
        .gap(px(3.))
        .child(
            div()
                .flex_none()
                .map(crate::hit!("coordinator prefix"))
                .child("Coordinator:"),
        )
        .child(project.child(text))
}

fn absent(root: &Path) -> String {
    format!(
        "No coordinator is running for {}.",
        crate::model::name(root)
    )
}

impl Shell {
    fn link(&self, root: &Path) -> Option<&Link> {
        self.model.as_ref()?.routes.get(root)
    }

    // A late observation must never reinsert a checkout removed by a config reload.
    fn replace_link(&mut self, root: &Path, link: Option<Link>, cx: &Context<Self>) {
        let Some(model) = &mut self.model else { return };
        if let Some(link) = link {
            if let Some(current) = model.routes.get_mut(root) {
                *current = link;
                if current.clears_focus_error()
                    && matches!(self.connections.errors.get(root), Some((Event::Focus, _)))
                {
                    self.connections.errors.remove(root);
                }
                self.check_ended(cx);
            }
        } else {
            model.routes.remove(root);
        }
    }

    pub(super) fn connection_text(&self, root: &Path, detail: bool) -> Option<String> {
        if let Some(contact) = self.model.as_ref()?.watched_contacts.get(root) {
            return contact
                .name
                .as_ref()
                .map(|name| format!("Coordinator: {name}"));
        }
        let link = self.link(root)?;
        if let Some(progress) = self.progress(link) {
            return Some(progress.into());
        }
        let warning = if detail {
            None
        } else {
            self.window_warning(root)
        };
        let mut text = match link.state(self.delivery_trouble(root)) {
            State::Starting | State::Focusing => return None,
            State::Covered => format!(
                "Global coordinator {} covers {}",
                link.route.address()?,
                crate::model::name(root)
            ),
            State::Trouble if link.route.address().is_none() => link.route.to_string(),
            State::Own | State::Trouble => {
                let address = link.route.address()?;
                let name = link.name.as_deref().unwrap_or(address);
                if detail {
                    format!("Coordinator: {name} · {}", link.route)
                } else if let Some(message) = warning {
                    format!("{name} · {message}")
                } else {
                    format!("Coordinator: {name}")
                }
            }
            State::Ended => {
                let mut summary = format!(
                    "Coordinator ended {} ago",
                    age(Some(link.ended.as_ref()?.when))
                );
                if let Some(address) = link.route.address() {
                    summary.push_str(" · ");
                    summary.push_str(link.name.as_deref().unwrap_or(address));
                    summary.push_str(" (global)");
                }
                if let Some(message) = warning {
                    summary.push_str(" · ");
                    summary.push_str(&message);
                }
                summary
            }
            State::Choose => choice(&crate::model::name(root), link, "Work approvals"),
            State::Offline => warning.unwrap_or_else(|| "Cannot verify sessions in Herdr.".into()),
            State::Uncovered => warning.unwrap_or_else(|| absent(root)),
        };
        if let Some(message) = link.route.label_warning() {
            text.push_str(" · ");
            text.push_str(message);
        }
        if !link.stale.is_empty() {
            text.push_str(" · Configured address unavailable: ");
            text.push_str(&link.stale.join(", "));
        }
        Some(text)
    }

    fn progress(&self, link: &Link) -> Option<&'static str> {
        match self.connections.pending.get(&link.main)? {
            State::Starting => Some("Starting coordinator…"),
            State::Focusing => Some("Focusing coordinator…"),
            State::Offline
            | State::Own
            | State::Covered
            | State::Ended
            | State::Choose
            | State::Trouble
            | State::Uncovered => None,
        }
    }

    pub(super) fn connection_controls(
        &self,
        root: &Path,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, bool)> {
        let link = self.link(root)?;
        let status = crate::selection::Pane::Status;
        let mut group = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_sm()
            .max_w_full();
        if let Some((_, reason)) = self.connections.errors.get(root) {
            group = group.child(
                div()
                    .map(crate::hit!(reason.clone()))
                    .text_color(rgb(t.colors[2]))
                    .child(status.plain(cx, reason.clone())),
            );
        }
        let text = self.connection_text(root, false)?;
        if self.progress(link).is_some() {
            return Some((group.child(status.plain(cx, text)), false));
        }
        let state = link.state(self.delivery_trouble(root));
        let focus = state.can_focus();
        let warning = self.coordinator_warning(root).is_some();
        let launcher = self.model.as_ref()?.routing.launcher(root);
        let show_status = !focus || warning || !link.stale.is_empty() || launcher.is_none();
        if show_status {
            group = group.child(
                div()
                    .max_w_full()
                    .map(crate::hit!(text.clone()))
                    .when(warning, |d| {
                        d.map(crate::hit!("coordinator warning"))
                            .text_color(rgb(t.needs_you))
                    })
                    .child(status.plain(cx, text.clone())),
            );
        }
        let (id, label, event) = if focus {
            let label = if show_status { "Focus".into() } else { text };
            ("focus-coordinator", label, Event::Focus)
        } else if state.can_resume() {
            (
                "resume-coordinator",
                "Resume coordinator".into(),
                Event::Resume,
            )
        } else if state.can_start() {
            ("status-start", "Start coordinator".into(), Event::Start)
        } else {
            return Some((group, false));
        };
        let Some(launcher) = launcher else {
            return Some((
                group.child(status.plain(cx, "Launcher needed. Set coordinator_start.")),
                false,
            ));
        };
        if event == Event::Start && self.connections.visible.as_deref() == Some(root) {
            if self.connections.checking.is_some() {
                return Some((group, false));
            }
            if let Some(program) = launcher.file_name().and_then(|p| p.to_str()) {
                let runs = format!("Runs {program}");
                group = group.child(
                    div()
                        .map(crate::hit!(runs.clone()))
                        .text_xs()
                        .child(status.plain(cx, runs)),
                );
            }
        }
        let named = focus && !show_status;
        let button = if named {
            coordinator_button(t, id, link.name.as_deref().or(link.route.address())?)
        } else {
            t.button(id, label, false).max_w_full().truncate()
        };
        let address = link.route.own_address().map(str::to_owned);
        let path = root.to_owned();
        Some((
            group.child(button.on_click(cx.listener(move |shell, _, _, cx| {
                if !focus
                    || shell.link(&path).and_then(|l| l.route.own_address()) == address.as_deref()
                {
                    shell.coordinator_action(&path, event, cx);
                }
            }))),
            named,
        ))
    }

    // Opening Go must not expose a Start button from an earlier poll. Leaving
    // the tab drops the check, so an old response cannot authorize a new visit.
    pub(super) fn check_start(&mut self, cx: &Context<Self>) {
        let visible = self.decisions_visible() && self.desk.decision == crate::State::Go;
        let root = self.checkout_root().filter(|_| visible).map(Path::to_owned);
        if self.connections.visible == root {
            return;
        }
        self.connections.visible.clone_from(&root);
        self.connections.checking = None;
        let Some(root) = root else { return };
        let Some(model) = &self.model else { return };
        if !model
            .routes
            .get(&root)
            .is_some_and(|l| l.state(false) == State::Uncovered)
            || model.routing.launcher(&root).is_none()
        {
            return;
        }
        let config = model.routing.clone();
        self.connections.checking = Some(cx.spawn(async move |this, cx| {
            let (root, link) = cx
                .background_spawn(async move {
                    let link = config.link(&root, &docket_core::herdr::window_snapshot());
                    (root, link)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.connections.checking = None;
                if shell
                    .link(&root)
                    .is_some_and(|l| l.state(false) == State::Uncovered)
                {
                    shell.replace_link(&root, link, cx);
                    shell.wake_ready(cx);
                }
                cx.notify();
            }));
        }));
    }

    pub(super) fn connection_panel(
        &self,
        root: &Path,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let link = self.link(root)?;
        let mut panel = div().flex().flex_col().flex_none().px_3().py_2().gap_1();
        if self.progress(link).is_some() {
            return None;
        }
        if let Some(result) = self.connections.choosing.get(root) {
            match result {
                Ok(()) => return Some(panel.child(GoText.plain(cx, "Updating Herdr…"))),
                Err(reason) => {
                    panel = panel
                        .child(GoText.plain(cx, format!("Could not change coordinator: {reason}")));
                }
            }
        }
        if link.sessions.is_empty()
            || docket_core::coordinator::link::step(link.state(false), Event::Select).is_err()
        {
            return None;
        }
        Some(
            panel
                .child(GoText.plain(cx, "Choose a coordinator"))
                .child(Self::candidate_rows(root, link, t, cx)),
        )
    }

    fn candidate_rows(
        root: &Path,
        link: &Link,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let mut rows = div()
            .id("coordinator-sessions")
            .max_h(px(140.))
            .overflow_y_scroll();
        for (i, s) in link.sessions.iter().enumerate() {
            let session = s.clone();
            let path = root.to_owned();
            let label = format!(
                "{} · {} · {} · {}",
                s.name,
                s.address,
                s.program,
                age(s.created_ms)
            );
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .py_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(GoText.plain(cx, label)),
                    )
                    .child(
                        t.button(("choose", i), "Use this one".into(), false)
                            .flex_none()
                            .map(crate::hit!(format!("choose {}", s.address)))
                            .on_click(cx.listener(move |shell, _, _, cx| {
                                shell.choose(&path, session.clone(), cx);
                            })),
                    ),
            );
        }
        rows
    }

    fn choose(&mut self, root: &Path, selected: Session, cx: &mut Context<Self>) {
        let Some(model) = &self.model else { return };
        let config = model.routing.clone();
        let path = root.to_owned();
        if matches!(self.connections.choosing.get(root), Some(Ok(()))) {
            return;
        }
        self.connections.choosing.insert(path.clone(), Ok(()));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (root, result, link) = cx
                .background_spawn(async move {
                    let result = config.choose(&path, &selected);
                    let link = config.link(&path, &docket_core::herdr::window_snapshot());
                    (path, result, link)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.connections.choosing.remove(&root);
                if let Err(e) = result {
                    shell
                        .connections
                        .choosing
                        .insert(root.clone(), Err(e.to_string()));
                }
                shell.replace_link(&root, link, cx);
                shell.wake_ready(cx);
                cx.notify();
            }));
        })
        .detach();
    }
}
