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
const FOCUS_FAILED: &str = "Could not focus the chat. Open Herdr and try again.";
const APP_NOT_FOUND: &str = "Could not find herdr-app. Check that Herdr is installed.";
/// Herdr adopts a terminal hc just started a few hundred ms later.
const FOCUS_WAIT: Duration = Duration::from_secs(5);
const FOCUS_PAUSE: Duration = Duration::from_millis(200);

#[derive(Debug, PartialEq, Eq)]
enum Attempt {
    Focused,
    /// Exit 1: Herdr doesn't have the terminal yet.
    NotAdopted,
    AppNotFound,
    Failed,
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
        Ok(o) if o.status.code() == Some(1) => Attempt::NotAdopted,
        Err(error) if error.kind() == ErrorKind::NotFound => Attempt::AppNotFound,
        _ => Attempt::Failed,
    }
}

fn focus_until(
    wait: Duration,
    pause: Duration,
    mut attempt: impl FnMut() -> Attempt,
) -> Result<(), String> {
    // An unrepresentable deadline gives up at once rather than retrying forever.
    let deadline = Instant::now().checked_add(wait);
    loop {
        match attempt() {
            Attempt::Focused => return Ok(()),
            Attempt::NotAdopted if deadline.is_some_and(|d| Instant::now() < d) => {
                thread::sleep(pause);
            }
            Attempt::AppNotFound => return Err(APP_NOT_FOUND.into()),
            Attempt::NotAdopted | Attempt::Failed => return Err(FOCUS_FAILED.into()),
        }
    }
}

/// Runs on the background thread, never the UI thread.
pub(crate) fn focus(address: &str) -> Result<(), String> {
    let path = docket_platform::herdr::desktop_path().map_err(|error| error.to_string())?;
    focus_with_path(address, path.as_deref())
}

fn focus_with_path(address: &str, path: Option<&OsStr>) -> Result<(), String> {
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
    pub(crate) fn pull_chat(
        &self,
        repo: &docket_core::Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.chat_for(repo, id, t, cx).map(inline)
    }
    pub(crate) fn reader_chat(
        &self,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, Option<Div>)> {
        self.chat_for(self.repo()?, id, t, cx)
    }
    fn chat_for(
        &self,
        repo: &docket_core::Repository,
        id: &str,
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
        Some(control(
            self.chats.requests.get(&key),
            live,
            can_start,
            t,
            cx,
            move |s, cx| s.open_chat(key.clone(), cx),
        ))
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

    #[test]
    fn focus_gives_up_after_the_bounded_wait() {
        let mut tries = Vec::new();
        let result = focus_until(Duration::from_millis(30), Duration::from_millis(1), || {
            tries.push(());
            Attempt::NotAdopted
        });
        assert_eq!(result, Err(FOCUS_FAILED.into()));
        assert!(tries.len() > 1);
    }

    #[test]
    fn focus_does_not_retry_a_real_failure() {
        let mut tries = Vec::new();
        let result = focus_until(Duration::from_secs(5), Duration::from_millis(1), || {
            tries.push(());
            Attempt::Failed
        });
        assert_eq!(result, Err(FOCUS_FAILED.into()));
        assert_eq!(tries.len(), 1);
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
