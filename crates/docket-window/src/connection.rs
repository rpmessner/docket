mod global;
mod initiative;
mod resume;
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
use crate::{
    Shell,
    selection::Pane::Coordinator as CoordinatorText,
    theme::Theme,
    view::{FooterDensity, FooterFit},
};
use docket_core::coordinator::link::{Event, Link, Session, State};
use gpui::{Div, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::SystemTime,
};

enum LaunchNotice {
    CoordinatorOnly,
    Diagnostic(String),
    GuardError(String),
    InlineError(String),
}

#[derive(Default)]
pub(super) struct Actions {
    global_pending: Option<docket_core::coordinator::global::State>,
    global_error: Option<String>,
    choosing: BTreeMap<PathBuf, Result<(), String>>,
    pending: BTreeMap<PathBuf, State>,
    scoped_pending: BTreeMap<(PathBuf, String), State>,
    scoped_errors: BTreeMap<(PathBuf, String), (docket_core::coordinator::Route, String)>,
    launch_notices: BTreeMap<PathBuf, (Event, LaunchNotice)>,
    visible: Option<PathBuf>,
    checking: Option<gpui::Task<()>>,
    pub(crate) resume: resume::Popover,
}

impl Actions {
    pub(super) fn observe(&mut self, routes: &BTreeMap<PathBuf, Link>) -> bool {
        let before = self.launch_notices.len();
        self.launch_notices.retain(|root, (event, _)| {
            *event != Event::Focus || routes.get(root).is_some_and(|l| !l.clears_focus_error())
        });
        before != self.launch_notices.len()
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
    message_with_detail(id, text.clone(), text, FooterFit::LEGACY, t, cx)
}

pub(super) fn message_with_detail(
    id: &'static str,
    text: String,
    detail: String,
    fit: FooterFit,
    t: Theme,
    cx: &Context<Shell>,
) -> gpui::Stateful<Div> {
    summary_label(id, text, fit, cx).tooltip(move |_, cx| cx.new(|_| Tip(detail.clone(), t)).into())
}

fn summary_label(
    id: &'static str,
    text: String,
    fit: FooterFit,
    cx: &Context<Shell>,
) -> gpui::Stateful<Div> {
    let label = div().id(id).min_w_0();
    if fit.measuring_action_floor() {
        return label.w(px(0.));
    }
    if matches!(fit.density, FooterDensity::WholeWords) {
        return label.child(whole_words(&text, cx.entity()));
    }
    let label = label.truncate().map(crate::hit!(text.clone()));
    // Selectable text registers with Shell in request_layout; the intrinsic
    // sizing probe runs during Shell::render, before that lease is released.
    if fit.measuring {
        label.child(text)
    } else {
        label.child(crate::selection::Pane::Status.plain(cx, text))
    }
}

fn chooser_text(text: String, measuring: bool, cx: &Context<Shell>) -> gpui::AnyElement {
    // The intrinsic width probe runs inside Shell::render, before selectable text can update Shell.
    if measuring {
        gpui::StyledText::new(text).into_any_element()
    } else {
        CoordinatorText.plain(cx, text)
    }
}

fn whole_words(text: &str, shell: gpui::Entity<Shell>) -> Div {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let reserve = div().opacity(0.).child(text.clone());
    let fitted = gpui::canvas(
        move |bounds, window, cx| {
            let style = window.text_style();
            let size = style.font_size.to_pixels(window.rem_size());
            let fits = |candidate: &str| {
                window
                    .text_system()
                    .shape_line(
                        candidate.to_owned().into(),
                        size,
                        &[style.to_run(candidate.len())],
                        None,
                    )
                    .width
                    <= bounds.size.width
            };
            let shown = std::iter::once(text.as_str())
                .chain(
                    text.rmatch_indices(char::is_whitespace)
                        .filter_map(|(end, _)| text.get(..end))
                        .map(|prefix| prefix.trim_end_matches([' ', '·', ':'])),
                )
                .find(|candidate| fits(candidate))
                .unwrap_or_default();
            let selectable = (!shown.is_empty()).then(|| {
                shell.update(cx, |_, cx| {
                    crate::selection::Pane::Status.plain(cx, shown.to_owned())
                })
            });
            let mut label = div()
                .w(bounds.size.width)
                .map(crate::hit!(shown.to_owned()))
                .children(selectable)
                .into_any_element();
            label.prepaint_as_root(
                bounds.origin,
                bounds.size.map(gpui::AvailableSpace::Definite),
                window,
                cx,
            );
            label
        },
        |_, mut label, window, cx| label.paint(window, cx),
    )
    .absolute()
    .inset_0();
    div()
        .relative()
        .overflow_hidden()
        .child(reserve)
        .child(fitted)
}

pub(crate) fn coordinator_row(t: Theme, compact: bool) -> Div {
    div()
        .flex()
        .items_center()
        .min_w(px(if compact { 80. } else { 222. }))
        .gap(px(if compact { 3. } else { 6. }))
        .when(!compact, |row| {
            row.child(crate::theme::Icon::Terminal.draw(16., t.muted))
        })
        .map(crate::hit!("coordinator group"))
}

fn footer_diagnostic<'a>(text: &'a str, link: &Link, density: FooterDensity) -> &'a str {
    let docket_core::coordinator::Route::Unreachable { reason } = link.route else {
        return text;
    };
    if !reason.starts_with("Herdr's hc not found ") || !text.starts_with(reason) {
        return text;
    }
    match density {
        FooterDensity::Legacy | FooterDensity::Full => text,
        FooterDensity::SearchPath => reason,
        FooterDensity::ShortHerdr
        | FooterDensity::ShortCapacity
        | FooterDensity::CheckinsIcon
        | FooterDensity::ShortSlots
        | FooterDensity::CountsOnly
        | FooterDensity::Condensed
        | FooterDensity::ShortTitle => "Herdr: hc not found",
        FooterDensity::WholeWords => "hc not found",
    }
}

fn footer_action_row(narrow: bool, stacked: bool) -> Div {
    div()
        .flex()
        .items_center()
        .min_w_0()
        .max_w_full()
        .gap(px(if narrow { 4. } else { 10. }))
        .when(stacked, Styled::flex_wrap)
}

fn footer_button(
    t: Theme,
    id: &'static str,
    label: String,
    state: crate::kit::State,
    narrow: bool,
    stacked: bool,
) -> gpui::Stateful<Div> {
    crate::kit::secondary(t, id, label, state)
        .when(narrow, |b| b.px(px(4.)))
        .when(stacked, |b| {
            b.max_w_full()
                .whitespace_normal()
                .h_auto()
                .min_h(px(32.))
                .py(px(5.))
        })
}

fn connection_action(state: State) -> Option<(&'static str, &'static str, Event)> {
    if state.can_focus() {
        Some((
            "focus-coordinator",
            "Focus repo coordinator + chat",
            Event::Focus,
        ))
    } else if state.can_resume() {
        Some(("resume-coordinator", "Resume coordinator", Event::Resume))
    } else if state.can_start() {
        Some((
            "status-start",
            "Start repo coordinator + chat",
            Event::Start,
        ))
    } else {
        None
    }
}

fn absent(root: &Path) -> String {
    format!(
        "No coordinator is running for {}.",
        crate::model::name(root)
    )
}

fn repo_summary<'a>(
    text: &'a str,
    root: &Path,
    link: &Link,
    state: State,
    compact: bool,
    warning: bool,
    density: FooterDensity,
) -> &'a str {
    if state == State::Offline && text == "Cannot verify sessions in Herdr." {
        "Herdr offline"
    } else if state == State::Uncovered && text == absent(root) {
        "No coordinator"
    } else if compact && state.can_focus() && !warning {
        text.strip_prefix("Coordinator: ").unwrap_or(text)
    } else {
        footer_diagnostic(text, link, density)
    }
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
                    && matches!(
                        self.connections.launch_notices.get(root),
                        Some((Event::Focus, _))
                    )
                {
                    self.connections.launch_notices.remove(root);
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
                if detail {
                    format!("Coordinator: {name} · {}", link.route)
                } else if let Some(message) = warning {
                    if message.starts_with('“') && self.answer_names(root, name) {
                        message
                    } else {
                        format!("{name} · {message}")
                    }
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
            State::Choose => warning.unwrap_or_else(|| Self::window_coordinator_choice(root)),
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
            State::Starting => Some("Starting repo coordinator + chat…"),
            State::Focusing => Some("Focusing repo coordinator + chat…"),
            State::Offline
            | State::Own
            | State::Covered
            | State::Ended
            | State::Choose
            | State::Trouble
            | State::Uncovered
            | State::Stopped
            | State::Resuming
            | State::ResumeFailed => None,
        }
    }

    pub(super) fn launch_notice(
        &self,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        if self.all_projects() {
            return None;
        }
        let (_, notice) = self.connections.launch_notices.get(self.checkout_root()?)?;
        let (text, color) = match notice {
            LaunchNotice::CoordinatorOnly => (
                "Chat not started: update coordinator-start for paired sessions.",
                t.muted,
            ),
            LaunchNotice::Diagnostic(reason) => (reason.as_str(), t.colors[2]),
            LaunchNotice::GuardError(_) | LaunchNotice::InlineError(_) => return None,
        };
        Some(message("launch-result", text.into(), t, cx).text_color(rgb(color)))
    }

    pub(super) fn coordinator_guard_error(&self) -> Option<&str> {
        if self.all_projects() {
            return None;
        }
        let (_, LaunchNotice::GuardError(reason)) =
            self.connections.launch_notices.get(self.checkout_root()?)?
        else {
            return None;
        };
        Some(reason)
    }

    pub(super) fn fit_offline_footer(&self, root: &Path) -> bool {
        self.link(root).is_some_and(|link| {
            link.state(self.delivery_trouble(root)) == State::Offline
                && self.progress(link).is_none()
        }) && !matches!(
            self.connections.launch_notices.get(root),
            Some((_, LaunchNotice::InlineError(_)))
        )
    }

    pub(super) fn connection_controls(
        &self,
        root: &Path,
        fit: FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let message = |id, text: String| message_with_detail(id, text.clone(), text, fit, t, cx);
        let link = self.link(root)?;
        let compact = self.compact_footer();
        let state = self.repo_coordinator_state(root, link);
        if let Some(phase) = resume::Phase::repo(state) {
            return Some(coordinator_row(t, compact).child(self.resume_trigger(
                resume::Slot::Repo(root.to_owned()),
                phase,
                t,
                cx,
            )));
        }
        let narrow = self.narrow_window();
        let action_row = || footer_action_row(narrow, fit.stacked);
        let button = |id, label: &str, state| {
            footer_button(t, id, label.to_owned(), state, narrow, fit.stacked)
        };
        if let Some(progress) = self.progress(link) {
            return Some(action_row().child(button(
                "repo-progress",
                progress,
                crate::kit::State::Busy(progress),
            )));
        }
        let text = self.connection_text(root, false)?;
        let warning = self.window_warning(root).is_some()
            || link.route.label_warning().is_some()
            || !link.stale.is_empty();
        let launcher = self.model.as_ref()?.routing.launcher(root);
        let action = connection_action(state);
        let checking_start =
            state == State::Uncovered && self.connections.visible.as_deref() == Some(root);
        let error = || match self.connections.launch_notices.get(root) {
            Some((_, LaunchNotice::InlineError(reason))) => {
                Some(message("connection-error", reason.clone()).text_color(rgb(t.colors[2])))
            }
            _ => None,
        };
        let summary = repo_summary(&text, root, link, state, compact, warning, fit.density);
        let status = || {
            let text = text.clone();
            summary_label("connection", summary.to_owned(), fit, cx)
                .map(crate::hit!("coordinator status"))
                .when(warning, |d| d.map(crate::hit!("coordinator warning")))
                .when(warning || state == State::Offline, |d| {
                    d.text_color(rgb(t.colors[0]))
                })
                .tooltip(move |_, cx| cx.new(|_| Tip(text.clone(), t)).into())
        };
        let fallback = || {
            let compact_layout = narrow || fit.short_capacity();
            coordinator_row(t, compact_layout)
                .when(state == State::Offline && !compact_layout, |row| {
                    row.gap(px(10.)).min_w_0()
                })
                .children(error())
                .child(status())
        };
        let chooser = || self.footer_chooser(root, fit, t, cx);
        let Some((id, label, event)) = action else {
            return Some(fallback().children(chooser()));
        };
        let Some(launcher) = launcher else {
            return Some(
                fallback()
                    .child(
                        message(
                            "launcher-needed",
                            "Launcher needed. Set coordinator_start.".into(),
                        )
                        .text_color(rgb(t.colors[0])),
                    )
                    .children(chooser()),
            );
        };
        if checking_start && self.connections.checking.is_some() {
            return Some(fallback().children(chooser()));
        }
        let runs = launcher
            .file_name()
            .and_then(|p| p.to_str())
            .filter(|_| checking_start);
        let detail = text.clone();
        let button = button(id, label, crate::kit::State::Rest)
            .tooltip(move |_, cx| cx.new(|_| Tip(detail.clone(), t)).into());
        let button = Self::bind_repo_action(button, root, link, event, cx);
        Some(
            action_row()
                .child(button)
                .when(
                    warning || checking_start || state == State::Covered,
                    |row| row.child(status()),
                )
                .when_some(runs, |row, program| {
                    row.child(message("launcher", format!("Runs {program}")).text_xs())
                })
                .children(error())
                .children(chooser()),
        )
    }

    fn bind_repo_action(
        button: gpui::Stateful<Div>,
        root: &Path,
        link: &Link,
        event: Event,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let address = link.route.own_address().map(str::to_owned);
        let path = root.to_owned();
        button.on_click(cx.listener(move |shell, _, _, cx| {
            if event != Event::Focus
                || shell.link(&path).and_then(|l| l.route.own_address()) == address.as_deref()
            {
                shell.coordinator_action(&path, event, cx);
            }
        }))
    }

    // Recheck the selected project's uncovered route before showing Start.
    pub(super) fn check_start(&mut self, cx: &Context<Self>) {
        let visible = !self.all_projects() && !self.watched();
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
                    shell.refresh_notices(cx);
                }
                cx.notify();
            }));
        }));
    }

    fn footer_chooser(
        &self,
        root: &Path,
        fit: FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if fit.measuring {
            self.coordinator_chooser(root, true, t, cx)
        } else {
            self.connection_panel(root, t, cx)
        }
    }

    pub(super) fn connection_panel(
        &self,
        root: &Path,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.coordinator_chooser(root, false, t, cx)
    }

    fn coordinator_chooser(
        &self,
        root: &Path,
        measuring: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let link = self.link(root)?;
        let text = |text: String| chooser_text(text, measuring, cx);
        let mut panel = div().flex().flex_col().flex_none().px_3().py_2().gap_1();
        if self.progress(link).is_some() {
            return None;
        }
        if let Some(result) = self.connections.choosing.get(root) {
            match result {
                Ok(()) => return Some(panel.child(text("Updating Herdr…".into()))),
                Err(reason) => {
                    panel = panel.child(text(format!("Could not change coordinator: {reason}")));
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
                .child(text("Choose a coordinator".into()))
                .child(Self::candidate_rows(root, link, measuring, t, cx)),
        )
    }

    fn candidate_rows(
        root: &Path,
        link: &Link,
        measuring: bool,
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
                            .child(chooser_text(label, measuring, cx)),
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
        if self
            .link(root)
            .is_some_and(|link| self.connections.pending.get(&link.main) == Some(&State::Resuming))
        {
            return;
        }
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
                shell.refresh_notices(cx);
                cx.notify();
            }));
        })
        .detach();
    }
}
