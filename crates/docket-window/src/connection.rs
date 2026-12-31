mod initiative;
mod start;

/// `status` only talks to an existing desktop. Never gate hc reads or sends on it.
pub(crate) fn app_running(path: &std::ffi::OsStr) -> bool {
    let mut command = std::process::Command::new("herdr-app");
    command.arg("status");
    docket_platform::checkout::run(
        Path::new("."),
        Some(path),
        std::time::Duration::from_secs(5),
        1_048_576,
        command,
    )
    .is_ok_and(|output| output.status.success())
}
use crate::{Shell, theme::Theme};
use docket_core::coordinator::link::{Link, State};
use gpui::{Div, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Default)]
pub(super) struct Actions {
    scoped_pending: BTreeMap<(PathBuf, String), State>,
    scoped_errors: BTreeMap<(PathBuf, String), (docket_core::coordinator::Route, String)>,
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
    age_at(start, SystemTime::now())
}

pub(super) fn age_at(start: Option<u64>, now: SystemTime) -> String {
    let Some(start) = start else {
        return "age unknown".into();
    };
    let Ok(now) = now.duration_since(SystemTime::UNIX_EPOCH) else {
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

pub(super) fn message(
    id: &'static str,
    text: String,
    t: Theme,
    cx: &Context<Shell>,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .min_w_0()
        .truncate()
        .map(crate::hit!(text.clone()))
        .child(crate::selection::Pane::Status.plain(cx, text.clone()))
        .tooltip(move |_, cx| cx.new(|_| Tip(text.clone(), t)).into())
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

    pub(super) fn connection_text(&self, root: &Path) -> Option<String> {
        if let Some(contact) = self.model.as_ref()?.watched_contacts.get(root) {
            return contact
                .name
                .as_ref()
                .map(|name| format!("Coordinator: {name}"));
        }
        let link = self.link(root)?;
        let mut text = match link.state(self.delivery_trouble(root)) {
            State::Starting
            | State::Focusing
            | State::Stopped
            | State::Resuming
            | State::ResumeFailed => {
                return None;
            }
            State::Covered => format!(
                "Global coordinator {} covers {}",
                link.route.address()?,
                crate::model::name(root)
            ),
            State::Trouble if link.route.address().is_none() => link.route.to_string(),
            State::Own | State::Trouble => {
                let address = link.route.address()?;
                let name = link.name.as_deref().unwrap_or(address);
                format!("Coordinator: {name} · {}", link.route)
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
                summary
            }
            State::Choose => Self::window_coordinator_choice(root),
            State::Offline => "Cannot verify sessions in Herdr.".into(),
            State::Uncovered => absent(root),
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
}
