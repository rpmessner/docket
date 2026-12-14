mod start;
use crate::{Shell, selection::Pane::Go as GoText, theme::Theme};
use docket_core::coordinator::link::{Link, Session, State};
use gpui::{Div, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Default)]
pub(super) struct Actions {
    choosing: BTreeMap<PathBuf, Result<(), String>>,
    starts: BTreeMap<PathBuf, start::Request>,
    visible: Option<PathBuf>,
    checking: Option<gpui::Task<()>>,
}

pub(super) struct Tip(pub String, pub Theme);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(400.))
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(self.1.border))
            .bg(rgb(self.1.background))
            .text_color(rgb(self.1.foreground))
            .text_sm()
            .child(self.0.clone())
    }
}

fn age(s: &Session) -> String {
    let Some(start) = s.created_ms else {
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

pub(super) fn choice(name: &str, link: &Link) -> String {
    let addresses = link
        .sessions
        .iter()
        .map(|s| s.address.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    match link.sessions.len() {
        1 => format!("An agent session is running for {name} ({addresses}). Choose it in Go."),
        2 => format!("Two agent sessions are running for {name} ({addresses}). Choose one in Go."),
        n => format!("{n} agent sessions are running for {name} ({addresses}). Choose one in Go."),
    }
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
    fn replace_link(&mut self, root: &Path, link: Option<Link>) {
        let Some(model) = &mut self.model else { return };
        if let Some(link) = link {
            if let Some(current) = model.routes.get_mut(root) {
                *current = link;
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
        if self.starting(link) {
            return Some("Starting coordinator…".into());
        }
        let warning = if detail {
            None
        } else {
            self.coordinator_warning(root)
        };
        let mut text = match link.state(self.delivery_trouble(root)) {
            State::Connected | State::Trouble => {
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
            State::Choose => choice(&crate::model::name(root), link),
            State::Offline => warning.unwrap_or_else(|| "Cannot verify sessions in Herdr.".into()),
            State::None => warning.unwrap_or_else(|| absent(root)),
        };
        if !link.stale.is_empty() {
            text.push_str(" · Configured address unavailable: ");
            text.push_str(&link.stale.join(", "));
        }
        Some(text)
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
        if !model.routes.get(&root).is_some_and(Link::can_start)
            || model.routing.launcher(&root).is_none()
        {
            return;
        }
        let config = model.routing.clone();
        self.connections.checking = Some(cx.spawn(async move |this, cx| {
            let (root, link) = cx
                .background_spawn(async move {
                    let link = config.link(&root, &docket_core::herdr::snapshot());
                    (root, link)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.connections.checking = None;
                if shell.link(&root).is_some_and(Link::can_start) {
                    shell.replace_link(&root, link);
                    shell.wake_ready(false, cx);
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
        if self.starting(link) {
            return Some(panel.child(GoText.plain(cx, "Starting coordinator…")));
        }
        let error = self
            .connections
            .starts
            .get(&link.main)
            .and_then(|s| s.error.as_ref());
        if let Some(reason) = error {
            panel = panel.child(
                div()
                    .text_color(rgb(t.colors[2]))
                    .map(crate::hit!(reason.clone()))
                    .child(GoText.plain(cx, reason.clone())),
            );
        }
        if link.can_start() {
            if self.connections.checking.is_some() {
                return None;
            }
            let path = root.to_owned();
            let sentence = absent(root);
            panel = panel.child(
                div()
                    .map(crate::hit!(sentence.clone()))
                    .child(GoText.plain(cx, sentence)),
            );
            let launcher = self.model.as_ref()?.routing.launcher(root);
            return Some(
                if let Some(program) = launcher
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|p| p.to_str())
                {
                    let runs = format!("Runs {program}");
                    panel
                        .items_start()
                        .child(
                            t.button("start-coordinator", "Start coordinator".into(), false)
                                .on_click(cx.listener(move |shell, _, _, cx| {
                                    shell.start_coordinator(&path, cx);
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(t.muted))
                                .map(crate::hit!(runs.clone()))
                                .child(GoText.plain(cx, runs)),
                        )
                } else {
                    panel.child(GoText.plain(cx, "No coordinator start command is configured."))
                },
            );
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
        if link.state(false) != State::Choose {
            return error.is_some().then_some(panel);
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
            let label = format!("{} · {} · {} · {}", s.name, s.address, s.program, age(s));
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
                    let link = config.link(&path, &docket_core::herdr::snapshot());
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
                shell.replace_link(&root, link);
                shell.wake_ready(false, cx);
                cx.notify();
            }));
        })
        .detach();
    }
}
