use crate::{Shell, theme::Theme};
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

impl Shell {
    fn link(&self, root: &Path) -> Option<&Link> {
        self.model.as_ref()?.routes.get(root)
    }

    pub(super) fn connection_text(&self, root: &Path, detail: bool) -> Option<String> {
        let link = self.link(root)?;
        let warning = self.coordinator_warning(root);
        let mut text = match link.state(warning.is_some()) {
            State::Connected | State::Trouble => {
                let address = link.route.address()?;
                let name = link.name.as_deref().unwrap_or(address);
                if detail {
                    format!("Coordinator: {name} · {}", link.route)
                } else {
                    format!("Coordinator: {name}")
                }
            }
            State::Choose => "Choose a coordinator in Go".into(),
            State::Offline => "Cannot verify sessions in Herdr".into(),
            State::None => "No coordinator running".into(),
        };
        if !link.stale.is_empty() {
            text.push_str(" · Configured address unavailable: ");
            text.push_str(&link.stale.join(", "));
        }
        Some(text)
    }

    pub(super) fn connection_panel(
        &self,
        root: &Path,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let link = self.link(root)?;
        let mut panel = div().flex().flex_col().flex_none().px_3().py_2().gap_1();
        if let Some(result) = self.connections.choosing.get(root) {
            match result {
                Ok(()) => return Some(panel.child("Updating Herdr…")),
                Err(reason) => {
                    panel = panel.child(format!("Could not change coordinator: {reason}"));
                }
            }
        }
        if link.state(false) != State::Choose {
            return None;
        }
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
                    .child(div().flex_1().min_w_0().truncate().child(label))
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
        Some(panel.child("Choose a coordinator").child(rows))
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
                if let Some(model) = &mut shell.model {
                    model.routes.insert(root, link);
                }
                shell.wake_ready(false, cx);
                cx.notify();
            }));
        })
        .detach();
    }
}
