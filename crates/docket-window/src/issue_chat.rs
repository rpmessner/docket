use crate::{
    Shell, kit,
    model::Model,
    theme::{Icon, Theme},
};
use docket_core::{
    herdr,
    issue_chat::{self, Chat, LaunchSupport, LauncherCheck},
};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    io::ErrorKind,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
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

#[derive(Clone)]
enum Launcher {
    Checking,
    Unsupported,
    Supported(PathBuf),
}

impl Launcher {
    fn executable(self) -> Option<PathBuf> {
        match self {
            Self::Supported(path) => Some(path),
            Self::Checking | Self::Unsupported => None,
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Chats {
    live: BTreeMap<Key, Chat>,
    requests: BTreeMap<Key, Request>,
    support: Option<LaunchSupport>,
    executables: BTreeMap<PathBuf, Option<PathBuf>>,
    launcher_checks: BTreeMap<PathBuf, Launcher>,
    #[cfg(test)]
    assume_supported: bool,
}
impl Chats {
    pub(super) fn startup(home: &Path) -> Self {
        Self {
            support: LaunchSupport::read(home),
            ..Self::default()
        }
    }

    pub(super) fn for_empty_shell() -> Self {
        Self {
            live: BTreeMap::new(),
            requests: BTreeMap::new(),
            support: None,
            executables: BTreeMap::new(),
            launcher_checks: BTreeMap::new(),
            #[cfg(test)]
            assume_supported: true,
        }
    }

    pub(super) fn configure(&mut self, model: &Model, cx: &mut Context<Shell>) {
        use std::collections::btree_map::Entry::Vacant;
        let Some(support) = &self.support else {
            return;
        };
        for program in model
            .repos
            .iter()
            .filter_map(|repo| model.routing.launcher(&repo.root))
        {
            let Vacant(route) = self.executables.entry(program) else {
                continue;
            };
            let check = support.resolve(route.key());
            route.insert(check.as_ref().map(|check| check.executable().to_owned()));
            let Some(check) = check else {
                continue;
            };
            let path = check.executable().to_owned();
            let Vacant(cached) = self.launcher_checks.entry(path.clone()) else {
                continue;
            };
            match check {
                LauncherCheck::Declared(executable) => {
                    cached.insert(Launcher::Supported(executable));
                }
                LauncherCheck::Probe(probe) => {
                    cached.insert(Launcher::Checking);
                    cx.spawn(async move |this, cx| {
                        let supported = cx
                            .background_spawn(async move { probe.supports_issue_chat() })
                            .await;
                        drop(this.update(cx, |shell, cx| {
                            let checks = &mut shell.chats.launcher_checks;
                            if matches!(checks.get(&path), Some(Launcher::Checking)) {
                                let result = if supported {
                                    Launcher::Supported(path.clone())
                                } else {
                                    Launcher::Unsupported
                                };
                                checks.insert(path, result);
                                cx.notify();
                            }
                        }));
                    })
                    .detach();
                }
            }
        }
    }

    fn launcher(&self, model: &Model, root: &Path) -> Launcher {
        let Some(program) = model.routing.launcher(root) else {
            return Launcher::Unsupported;
        };
        #[cfg(test)]
        if self.assume_supported {
            return Launcher::Supported(program);
        }
        self.executables
            .get(&program)
            .and_then(Option::as_ref)
            .and_then(|path| self.launcher_checks.get(path))
            .cloned()
            .unwrap_or(Launcher::Unsupported)
    }

    pub(super) fn observe(&mut self, snapshot: Option<&herdr::Snapshot>) -> bool {
        let next = snapshot.map_or_else(BTreeMap::new, herdr::Snapshot::issue_chats);
        let changed = next != self.live;
        self.live = next;
        changed
    }
    pub(crate) fn advance(&mut self, key: &Key, event: Event, error: Option<Reason>) -> bool {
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
/// Why a chat request failed: a short line for the card and, when the cause is
/// known, the longer reason the card's info icon shows in a tooltip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reason {
    pub(crate) line: String,
    pub(crate) why: Option<String>,
}
impl From<String> for Reason {
    fn from(line: String) -> Self {
        Self { line, why: None }
    }
}
impl From<&str> for Reason {
    fn from(line: &str) -> Self {
        line.to_owned().into()
    }
}

#[derive(Clone)]
pub(crate) struct Request {
    phase: State,
    error: Option<Reason>,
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
    pub(crate) fn advance(&mut self, event: Event, error: Option<Reason>) -> bool {
        let Ok(result) = step(self.phase, event) else {
            return false;
        };
        self.phase = result.to;
        self.error = error;
        result.effects.contains(&Effect::Open)
    }
}
const FOCUS_LINE: &str = "Could not bring the chat forward.";
const APP_NOT_FOUND: &str = "Could not find herdr-app. Check that Herdr is installed.";
/// Herdr adopts a terminal hc just started a few hundred ms later.
const FOCUS_WAIT: Duration = Duration::from_secs(5);
const FOCUS_PAUSE: Duration = Duration::from_millis(200);

#[derive(Debug, PartialEq, Eq)]
enum Attempt {
    Focused,
    /// Exit 1: Herdr doesn't have the terminal yet.
    NotAdopted,
    /// Exit 1 and `hc` says the chat's terminal has finished.
    Exited,
    AppNotFound,
    /// Herdr refused; carries what it said.
    Failed(String),
}

fn forward_failed(why: String) -> Reason {
    Reason {
        line: FOCUS_LINE.into(),
        why: Some(why),
    }
}

#[derive(serde::Deserialize)]
struct Said {
    error: String,
}
#[derive(serde::Deserialize)]
struct Terminal {
    state: String,
}

/// What `herdr-app` said, from its `{"error": ...}` reply, stderr or exit code.
fn said(output: &std::process::Output) -> String {
    let text = |bytes: &[u8]| match std::str::from_utf8(bytes) {
        Ok(t) => t.trim().to_owned(),
        Err(_) => String::new(),
    };
    let (out, err) = (text(&output.stdout), text(&output.stderr));
    let reported = match serde_json::from_str::<Said>(&out) {
        Ok(said) => Some(said.error),
        Err(_) => None,
    };
    let said = reported
        .or_else(|| Some(err).filter(|t| !t.is_empty()))
        .or_else(|| Some(out).filter(|t| !t.is_empty()));
    let said = said.unwrap_or_else(|| match output.status.code() {
        Some(code) => format!("herdr-app exited with code {code}"),
        None => "herdr-app was stopped".into(),
    });
    said.trim_end_matches('.').to_owned()
}

fn terminal_exited(address: &str, path: Option<&OsStr>) -> bool {
    let mut command = std::process::Command::new("hc");
    command.args(["get", address]);
    let Ok(output) = docket_platform::checkout::run(
        Path::new("."),
        path,
        Duration::from_secs(5),
        65_536,
        command,
    ) else {
        return false;
    };
    output.status.success()
        && matches!(
            serde_json::from_slice::<Terminal>(&output.stdout),
            Ok(Terminal { state }) if state == "finished"
        )
}

fn focus_once(address: &str, path: Option<&OsStr>) -> Attempt {
    match docket_platform::checkout::run(
        Path::new("."),
        path,
        Duration::from_secs(5),
        65_536,
        docket_platform::herdr::focus_command(address),
    ) {
        Ok(o) if o.status.success() => Attempt::Focused,
        Ok(o) if o.status.code() == Some(1) => {
            if terminal_exited(address, path) {
                Attempt::Exited
            } else {
                Attempt::NotAdopted
            }
        }
        Ok(o) => Attempt::Failed(said(&o)),
        Err(error) if error.kind() == ErrorKind::NotFound => Attempt::AppNotFound,
        Err(error) => Attempt::Failed(error.to_string()),
    }
}

fn focus_until(
    wait: Duration,
    pause: Duration,
    mut attempt: impl FnMut() -> Attempt,
) -> Result<(), Reason> {
    // An unrepresentable deadline gives up at once rather than retrying forever.
    let deadline = Instant::now().checked_add(wait);
    loop {
        match attempt() {
            Attempt::Focused => return Ok(()),
            Attempt::NotAdopted | Attempt::Exited
                if deadline.is_some_and(|d| Instant::now() < d) =>
            {
                thread::sleep(pause);
            }
            Attempt::AppNotFound => return Err(APP_NOT_FOUND.into()),
            Attempt::NotAdopted => {
                return Err(forward_failed(format!(
                    "Herdr is still opening the chat. It had not opened the terminal after {} seconds. Wait a moment, then press Retry chat.",
                    FOCUS_WAIT.as_secs()
                )));
            }
            Attempt::Exited => {
                return Err(forward_failed(
                    "The chat's terminal exited before Docket could bring it forward. Press Retry chat to start it again.".into(),
                ));
            }
            Attempt::Failed(said) => {
                return Err(forward_failed(format!(
                    "Herdr said: {said}. Open Herdr, then press Retry chat."
                )));
            }
        }
    }
}

/// Runs on the background thread, never the UI thread.
pub(crate) fn focus(address: &str) -> Result<(), Reason> {
    let path =
        docket_platform::herdr::desktop_path().map_err(|error| Reason::from(error.to_string()))?;
    focus_with_path(address, path.as_deref())
}

fn focus_with_path(address: &str, path: Option<&OsStr>) -> Result<(), Reason> {
    focus_until(FOCUS_WAIT, FOCUS_PAUSE, || focus_once(address, path))
}
impl Shell {
    fn open_chat(&mut self, key: Key, cx: &mut Context<Self>) {
        let launcher = self
            .model
            .as_ref()
            .and_then(|m| self.chats.launcher(m, &key.0).executable());
        if (launcher.is_none() && !self.chats.live.contains_key(&key))
            || !self.chats.advance(&key, Event::Press, None)
        {
            return;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (key, result) = cx
                .background_spawn(async move {
                    let result = match launcher.as_deref() {
                        Some(program) => issue_chat::open(&key.0, &key.1, Some(program)),
                        None => issue_chat::reuse(&key.0, &key.1),
                    }
                    .map_err(|error| Reason::from(String::from(error)))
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
    pub(crate) fn pull_chat(
        &self,
        repo: &docket_core::Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.chat_for(repo, id, false, t, cx).map(inline)
    }
    pub(crate) fn reader_chat(
        &self,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, Option<Div>)> {
        self.chat_for(self.repo()?, id, false, t, cx)
    }
    pub(crate) fn desk_chat(
        &self,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, Option<Div>)> {
        self.desk_chat_for(self.repo()?, id, t, cx)
    }
    pub(crate) fn desk_chat_for(
        &self,
        repo: &docket_core::Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, Option<Div>)> {
        self.chat_for(repo, id, true, t, cx)
    }
    fn chat_for(
        &self,
        repo: &docket_core::Repository,
        id: &str,
        desk: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, Option<Div>)> {
        repo.get(id)
            .filter(|ticket| ticket.status() != docket_core::Status::Closed)?;
        let key = (repo.root.clone(), id.to_owned());
        let can_start = matches!(
            self.chats.launcher(self.model.as_ref()?, &key.0),
            Launcher::Supported(_)
        );
        let live = self.chats.live.get(&key);
        if !can_start && live.is_none() {
            return None;
        }
        let request = self.chats.requests.get(&key);
        let open = move |s: &mut Self, cx: &mut Context<Self>| s.open_chat(key.clone(), cx);
        Some(if desk {
            desk_control(request, live.is_some(), t, cx, open)
        } else {
            control(request, live, can_start, t, cx, open)
        })
    }

    pub(super) fn issue_chat_notice(&self, t: Theme) -> Option<Div> {
        const TITLE: &str = "Issue chat unavailable.";
        const ACTION: &str = "Install coordinator-start with --issue support, then reopen Docket.";
        let model = self.model.as_ref()?;
        let unavailable = |root| matches!(self.chats.launcher(model, root), Launcher::Unsupported);
        let show = if self.all_projects() {
            model
                .active_projects()
                .any(|(_, repo)| unavailable(&repo.root))
        } else {
            self.repo().is_some_and(|repo| unavailable(&repo.root))
        };
        show.then(|| {
            div()
                .mx(Theme::inset())
                .my_2()
                .px_3()
                .py_2()
                .flex_none()
                .border_l(px(2.))
                .border_color(rgb(t.needs_you))
                .bg(rgb(t.wash(t.needs_you, 9)))
                .flex()
                .flex_wrap()
                .gap_x_2()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .map(crate::hit!(TITLE))
                        .child(TITLE),
                )
                .child(div().map(crate::hit!(ACTION)).child(ACTION))
        })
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
/// The red line; with a reason, an info icon whose tooltip opens above the line.
#[derive(IntoElement)]
struct Failure {
    line: String,
    why: Option<String>,
    t: Theme,
}
impl RenderOnce for Failure {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let Self { line, why, t } = self;
        let hovered = window.use_keyed_state("issue-chat-why", cx, |_, _| false);
        let open = *hovered.read(cx);
        let text = div()
            .text_color(rgb(t.colors[2]))
            .map(crate::hit!(line.clone()))
            .child(line);
        div()
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .child(text)
            .when_some(why, |row, why| {
                row.child(
                    div()
                        .id("issue-chat-why")
                        .flex()
                        .items_center()
                        .p(px(2.))
                        .rounded_sm()
                        .cursor_pointer()
                        .hover(|d| d.bg(rgb(t.wash(t.foreground, 12))))
                        .on_hover(move |over, _, cx| {
                            hovered.update(cx, |shown, cx| {
                                *shown = *over;
                                cx.notify();
                            });
                        })
                        .map(crate::hit!("Why this happened"))
                        .child(Icon::Info.draw(14., t.muted)),
                )
                .when(open, |row| {
                    row.child(gpui::deferred(
                        div()
                            .absolute()
                            .left_0()
                            .bottom(px(26.))
                            .child(cx.new(|_| crate::connection::Tip(why, t))),
                    ))
                })
            })
    }
}

pub(crate) fn control(
    request: Option<&Request>,
    live: Option<&Chat>,
    can_start: bool,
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
        _ if can_start && error.is_some() => ("Retry chat", t.accent, None),
        Some(chat) if chat.idle => ("Open chat", t.identity, Some("Idle")),
        Some(_) => ("Open chat", t.colors[1], Some("Live")),
        None => ("Chat about this", t.accent, None),
    };
    let button = kit::secondary(t, "issue-chat", label.into(), kit::State::Rest)
        .px_2()
        .flex_row_reverse()
        .child(Icon::Question.draw(15., t.foreground))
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
        error.map(|Reason { line, why }| div().child(Failure { line, why, t })),
    )
}
fn desk_control(
    request: Option<&Request>,
    live: bool,
    t: Theme,
    cx: &Context<Shell>,
    open: impl Fn(&mut Shell, &mut Context<Shell>) + Clone + 'static,
) -> (Div, Option<Div>) {
    let busy = request.is_some_and(|r| r.phase == State::Starting);
    let error = request.and_then(|r| r.error.clone());
    let retry = open.clone();
    let (label, state) = if busy {
        ("Starting chat…", kit::State::Disabled)
    } else if live {
        ("Open chat", kit::State::Rest)
    } else {
        ("Chat about this", kit::State::Rest)
    };
    let button = kit::secondary(t, "desk-chat", label.into(), state)
        .px_2()
        .when(!busy, |button| {
            button.on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                open(s, cx);
            }))
        });
    let failure = error.map(|Reason { line, why }| {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_xs()
            .child(Failure {
                line,
                why: why.map(|why| why.replace("Retry chat", "Try again")),
                t,
            })
            .child(
                kit::secondary(t, "desk-chat-retry", "Try again".into(), kit::State::Rest)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        retry(s, cx);
                    })),
            )
    });
    (div().child(button), failure)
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
    use std::process::Command;

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn dock_launch_focuses_the_chat_using_the_desktop_path() {
        const CHILD: &str = "DOCKET_TEST_DOCK_CHAT_FOCUS";
        if std::env::var_os(CHILD).is_some() {
            // Linux's desktop path is None; client_path builds the Mac's search path.
            #[cfg(target_os = "linux")]
            let result = focus_with_path(
                "t7",
                docket_platform::herdr::client_path().unwrap().as_deref(),
            );
            #[cfg(target_os = "macos")]
            let result = focus("t7");
            assert_eq!(result, Ok(()));
            return;
        }
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().join(".local/bin");
        std::fs::create_dir_all(&bin).unwrap();
        crate::pulls::tests::stub(
            &bin,
            r#"test "$*" = 'do agent.focus --terminal t7' || exit 2"#,
        );
        std::fs::rename(bin.join("gh"), bin.join("herdr-app")).unwrap();
        let mut path = OsStr::new("/usr/bin:/bin");
        // Never focus a real terminal if Herdr was installed system-wide.
        if std::env::split_paths(path).any(|dir| dir.join("herdr-app").exists()) {
            path = home.path().as_os_str();
        }
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "issue_chat::tests::dock_launch_focuses_the_chat_using_the_desktop_path",
            ])
            .env(CHILD, "1")
            .env("HOME", home.path())
            .env("PATH", path)
            .output()
            .unwrap();
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        let stderr = std::str::from_utf8(&output.stderr).unwrap();
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "{stdout}\n{stderr}"
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn focus_reports_a_missing_herdr_executable() {
        let bin = tempfile::tempdir().unwrap();
        assert_eq!(
            focus_with_path("t7", Some(bin.path().as_os_str())),
            Err("Could not find herdr-app. Check that Herdr is installed.".into())
        );
    }

    #[test]
    fn focus_waits_for_a_fresh_terminal_to_be_adopted() {
        // Herdr adopts a new terminal a few hundred ms after hc starts it.
        let mut tries = Vec::new();
        let result = focus_until(Duration::from_secs(5), Duration::from_millis(1), || {
            tries.push(());
            if tries.len() <= 3 {
                Attempt::NotAdopted
            } else {
                Attempt::Focused
            }
        });
        assert_eq!(result, Ok(()));
        assert_eq!(tries.len(), 4);
    }

    const SHORT: &str = "Could not bring the chat forward.";
    fn gives_up(attempt: impl Fn() -> Attempt) -> (Reason, usize) {
        let mut tries = Vec::new();
        let result = focus_until(Duration::from_millis(30), Duration::from_millis(1), || {
            tries.push(());
            attempt()
        });
        (result.unwrap_err(), tries.len())
    }

    #[test]
    fn focus_that_times_out_while_herdr_is_still_opening_says_so() {
        let (reason, tries) = gives_up(|| Attempt::NotAdopted);
        assert!(tries > 1);
        assert_eq!(reason, Reason {
            line: SHORT.into(),
            why: Some("Herdr is still opening the chat. It had not opened the terminal after 5 seconds. Wait a moment, then press Retry chat.".into()),
        });
    }

    #[test]
    fn focus_of_an_exited_terminal_says_it_exited() {
        let (reason, tries) = gives_up(|| Attempt::Exited);
        assert!(tries > 1);
        assert_eq!(reason, Reason {
            line: SHORT.into(),
            why: Some("The chat's terminal exited before Docket could bring it forward. Press Retry chat to start it again.".into()),
        });
    }

    #[test]
    fn focus_does_not_retry_a_herdr_error_and_quotes_it() {
        let mut tries = Vec::new();
        let result = focus_until(Duration::from_secs(5), Duration::from_millis(1), || {
            tries.push(());
            Attempt::Failed("herdr-app exited with code 3: socket closed".into())
        });
        assert_eq!(tries.len(), 1);
        assert_eq!(result, Err(Reason {
            line: SHORT.into(),
            why: Some("Herdr said: herdr-app exited with code 3: socket closed. Open Herdr, then press Retry chat.".into()),
        }));
    }

    #[test]
    fn a_focus_that_works_reports_nothing() {
        assert_eq!(
            focus_until(Duration::ZERO, Duration::ZERO, || Attempt::Focused),
            Ok(())
        );
    }

    /// `herdr-app` and `hc` stubs on a private PATH, run through `focus_once`.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn attempt(herdr_app: &str, hc: &str) -> Attempt {
        let bin = tempfile::tempdir().unwrap();
        for (name, body) in [("herdr-app", herdr_app), ("hc", hc)] {
            crate::pulls::tests::stub(bin.path(), body);
            std::fs::rename(bin.path().join("gh"), bin.path().join(name)).unwrap();
        }
        focus_once("t7", Some(bin.path().as_os_str()))
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn focus_once_tells_an_exited_terminal_from_one_not_yet_adopted() {
        let no_terminal = r#"echo '{"error": "no running terminal \"t7\""}'; exit 1"#;
        assert_eq!(
            attempt(no_terminal, r#"echo '{"address":"t7","state":"finished"}'"#),
            Attempt::Exited
        );
        assert_eq!(
            attempt(no_terminal, r#"echo '{"address":"t7","state":"live"}'"#),
            Attempt::NotAdopted
        );
        assert_eq!(attempt(no_terminal, "exit 3"), Attempt::NotAdopted);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn focus_once_reports_what_herdr_said() {
        let hc = "exit 3";
        assert_eq!(
            attempt("echo 'socket closed' >&2; exit 3", hc),
            Attempt::Failed("socket closed".into())
        );
        assert_eq!(
            attempt(r#"echo '{"error": "bad terminal."}'; exit 2"#, hc),
            Attempt::Failed("bad terminal".into())
        );
        assert_eq!(
            attempt("exit 3", hc),
            Attempt::Failed("herdr-app exited with code 3".into())
        );
    }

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
