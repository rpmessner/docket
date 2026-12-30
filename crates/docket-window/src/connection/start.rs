//! One in-flight owner request per main checkout and scope, including linked worktrees.
use super::{
    LaunchNotice,
    resume::{Slot, UNCONFIRMED},
};
use crate::Shell;
use docket_core::coordinator::{
    Config, Route,
    link::{Effect, Event, Link, State, step},
};
use docket_core::herdr::{
    agy_coordinator::{self, Start},
    owner_chat::{self, Mode},
};
use gpui::{AppContext, Context};
use std::{
    path::Path,
    process::Command,
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(60);
pub(super) const APPEARANCE_TIMEOUT: Duration = Duration::from_secs(15);
const APP_UNAVAILABLE: &str = "Herdr app unavailable. Check the terminal in Herdr.";
const UPDATE: &str = "This launcher cannot focus: update coordinator-start";

fn run(mut launcher: Command, timeout: Duration) -> Result<std::process::Output, String> {
    let (send, receive) = mpsc::channel();
    // Timeout doesn't prove the terminal wasn't started. Drain and reap off the
    // executor, but never apply a late reply to another request.
    std::thread::Builder::new()
        .spawn(move || drop(send.send(launcher.output())))
        .map_err(|e| e.to_string())?;
    receive
        .recv_timeout(timeout)
        .map_err(|e| match e {
            RecvTimeoutError::Timeout => "The coordinator launcher did not finish",
            RecvTimeoutError::Disconnected => "Could not read the launcher result",
        })?
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "Launcher not found. Install coordinator-start or set coordinator_start.".into()
            } else {
                format!("Could not run coordinator_start: {e}")
            }
        })
}

fn focus_reply(reply: &str, target: &str) -> Result<String, String> {
    let mut lines = reply.lines();
    let Some((repo, message)) = lines.next().and_then(|line| line.rsplit_once(": ")) else {
        return Err(UPDATE.into());
    };
    if repo.trim().is_empty() || lines.next().is_some() {
        return Err(UPDATE.into());
    }
    match message
        .strip_prefix("focused ")
        .or_else(|| message.strip_prefix("already running at "))
    {
        Some(address) if address == target => Ok(address.into()),
        Some(_) => Err("Coordinator changed. Check Herdr.".into()),
        None => Err(UPDATE.into()),
    }
}

fn start_reply(reply: &str) -> Option<&str> {
    let mut lines = reply.lines();
    let first = lines.next()?;
    let address = if let Some(second) = lines.next() {
        let (repo, detail) = first.rsplit_once(": last coordinator ")?;
        let (old, time) = detail.split_once(" ended by hang-up at ")?;
        if lines.next().is_some()
            || repo.trim().is_empty()
            || old.is_empty()
            || old.contains(char::is_whitespace)
            || time.trim().is_empty()
        {
            return None;
        }
        second.strip_prefix(&format!("{repo}: resumed {old} at "))?
    } else {
        let message = first
            .trim()
            .rsplit_once(": ")
            .map_or(first.trim(), |(_, m)| m);
        message
            .strip_prefix("already running at ")
            .or_else(|| message.strip_prefix("started at "))?
    };
    (!address.is_empty() && !address.contains(char::is_whitespace)).then_some(address)
}

pub(super) fn invoke(
    command: &Path,
    root: Option<&Path>,
    expected: Option<&str>,
    fresh: bool,
) -> Result<String, String> {
    let reply = run_launcher(command, root, expected, fresh, Target::Single)?;
    if root.is_none() && !reply.starts_with("global: ") {
        return Err("Launcher did not confirm the global coordinator.".into());
    }
    if let Some(target) = expected {
        return focus_reply(&reply, target);
    }
    start_reply(&reply)
        .filter(|_| !fresh || reply.lines().count() == 1)
        .map(str::to_owned)
        .ok_or_else(|| "Start command did not report a terminal address. Check Herdr.".into())
}

#[derive(Clone, Copy)]
enum Target<'a> {
    Single,
    Pair { after_agy: bool },
    Initiative(&'a str),
}

fn run_launcher(
    command: &Path,
    root: Option<&Path>,
    expected: Option<&str>,
    fresh: bool,
    target: Target<'_>,
) -> Result<String, String> {
    let output = launcher_output(command, root, expected, fresh, target)?;
    checked_reply(command, output, root, expected, fresh, target)
}

fn launcher_output(
    command: &Path,
    root: Option<&Path>,
    expected: Option<&str>,
    fresh: bool,
    target: Target<'_>,
) -> Result<std::process::Output, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let directory = executable
        .parent()
        .ok_or("Cannot locate the running docket")?;
    let desktop = docket_platform::herdr::desktop_path().map_err(|e| e.to_string())?;
    if expected.is_some()
        && desktop
            .as_deref()
            .is_some_and(|path| !super::app_running(path))
    {
        return Err(APP_UNAVAILABLE.into());
    }
    let inherited = desktop.or_else(|| std::env::var_os("PATH"));
    let paths = std::iter::once(directory.to_owned())
        .chain(inherited.iter().flat_map(std::env::split_paths));
    let mut launcher = Command::new(command);
    launcher.env(
        "PATH",
        std::env::join_paths(paths).map_err(|e| e.to_string())?,
    );
    if let Some(repo) = root {
        match target {
            Target::Single => (),
            Target::Pair { after_agy } => {
                launcher.arg("--pair");
                if after_agy {
                    launcher.args(["--chat-agent", "claude"]);
                }
            }
            Target::Initiative(id) => {
                launcher.arg(repo).args(["--scope", id]);
            }
        }
    } else {
        launcher.arg("--global");
    }
    launcher.arg("--focus");
    if let Some(address) = expected {
        launcher.args(["--expect", address]);
    } else if fresh {
        launcher.arg("--fresh");
    }
    if let Some(repo) = root
        && !matches!(target, Target::Initiative(_))
    {
        launcher.arg(repo);
    }
    run(launcher, COMMAND_TIMEOUT)
}

fn diagnostic<'a>(command: &Path, stderr: &'a str) -> Option<&'a str> {
    let name = command.file_name().and_then(|name| name.to_str());
    let mut lines = stderr.lines().map(str::trim);
    lines
        .clone()
        .rev()
        .find(|line| {
            line.split_once(':').is_some_and(|(prefix, _)| {
                matches!(prefix, "error" | "coordinator-start") || Some(prefix) == name
            })
        })
        .or_else(|| lines.find(|line| !line.is_empty() && !line.starts_with("usage:")))
}

enum PairAttempt {
    Unsupported,
    Confirmed(String, String),
}

fn invoke_pair(
    command: &Path,
    root: &Path,
    expected: Option<&str>,
    fresh: bool,
    after_agy: bool,
) -> Result<PairAttempt, String> {
    let target = Target::Pair { after_agy };
    let output = launcher_output(command, Some(root), expected, fresh, target)?;
    // Usage can mention supported options. Only retry an explicit rejection.
    if output.status.code() == Some(2)
        && let Ok(stderr) = std::str::from_utf8(&output.stderr)
        && let Some(line) = diagnostic(command, stderr)
        && matches!(
            line.split_once(": error: ")
                .map_or(line, |(_, detail)| detail),
            "unrecognized arguments: --pair" | "error: unrecognized arguments: --pair"
        )
    {
        return Ok(PairAttempt::Unsupported);
    }
    let reply = checked_reply(command, output, Some(root), expected, fresh, target)?;
    let (address, chat) = pair_reply(&reply).ok_or(UPDATE)?;
    Ok(PairAttempt::Confirmed(address.into(), chat.into()))
}

fn checked_reply(
    command: &Path,
    output: std::process::Output,
    root: Option<&Path>,
    expected: Option<&str>,
    fresh: bool,
    target: Target<'_>,
) -> Result<String, String> {
    let stderr = std::str::from_utf8(&output.stderr).unwrap_or("Launcher returned invalid UTF-8");
    if !output.status.success() {
        if matches!(target, Target::Initiative(_)) && output.status.code() == Some(2) {
            return Err("Update coordinator-start to manage initiatives.".into());
        }
        if root.is_none() && output.status.code() == Some(2) {
            return Err("Update coordinator-start to manage the global coordinator.".into());
        }
        // argparse prints usage *before* the unknown-option diagnostic.
        if fresh && (output.status.code() == Some(2) || stderr.contains("--fresh")) {
            return Err("this launcher cannot start fresh: update coordinator-start".into());
        }
        if expected.is_some() && (output.status.code() == Some(2) || stderr.contains("--expect")) {
            return Err(UPDATE.into());
        }
        return Err(diagnostic(command, stderr).map_or_else(
            || format!("Coordinator launcher failed: {}", output.status),
            str::to_owned,
        ));
    }
    if stderr.contains("herdr-app unavailable") {
        return Err(APP_UNAVAILABLE.into());
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

fn confirmation<'a>(lines: &mut std::str::Lines<'a>) -> Option<(&'a str, &'a str)> {
    let line = lines.next()?;
    let (name, detail) = line.rsplit_once(": ")?;
    let address = if let Some(history) = detail
        .strip_prefix("last coordinator ")
        .or_else(|| detail.strip_prefix("last chat "))
    {
        let (old, ended) = history.split_once(" ended by ")?;
        if !ended.starts_with("hang-up at ") && !ended.starts_with("termination at ") {
            return None;
        }
        let next = lines.next()?.strip_prefix(name)?.strip_prefix(": ")?;
        next.strip_prefix(&format!("resumed {old} at "))
            .or_else(|| next.strip_prefix("started at "))?
    } else {
        start_reply(line)?
    };
    (!name.is_empty() && docket_core::herdr::terminal_id(address)).then_some((name, address))
}

fn initiative_reply<'a>(reply: &'a str, expected: Option<&'a str>) -> Result<&'a str, String> {
    if let Some(address) = expected {
        focus_reply(reply, address)?;
        return Ok(address);
    }
    let mut lines = reply.lines();
    confirmation(&mut lines)
        .filter(|_| lines.next().is_none())
        .map(|(_, address)| address)
        .ok_or_else(|| "Launcher did not confirm the initiative coordinator.".to_owned())
}

// Live roles are printed before newly launched ones, so chat may come first.
fn pair_reply(reply: &str) -> Option<(&str, &str)> {
    let mut lines = reply.lines();
    let (a, first) = confirmation(&mut lines)?;
    let (b, second) = confirmation(&mut lines)?;
    if lines.next().is_some() || first == second {
        return None;
    }
    if b.strip_suffix("-chat") == Some(a) {
        Some((first, second))
    } else {
        (a.strip_suffix("-chat") == Some(b)).then_some((second, first))
    }
}

pub(super) enum Outcome {
    Connected,
    CoordinatorOnly,
}

struct Launched {
    coordinator: String,
    chat: Option<String>,
    outcome: Outcome,
}

enum PairError {
    Report(String),
    FocusCoordinator(String),
}

fn launch_pair(
    command: &Path,
    root: &Path,
    before: &Link,
    expected: Option<&str>,
    event: Event,
    fresh: bool,
) -> Result<Launched, PairError> {
    if let Some(coordinator) = launch_agy_coordinator(before, expected, event)? {
        return pair_with_agy_coordinator(before, coordinator, expected.is_none());
    }
    let mode = owner_chat::mode(&before.main, before.chat.as_deref())
        .map_err(|error| PairError::Report(error.to_string()))?;
    match mode {
        Mode::Agy { model } => {
            let coordinator = if let Some(address) = expected {
                address.to_owned()
            } else {
                let reply = run_launcher(command, Some(root), None, fresh, Target::Single)
                    .map_err(PairError::Report)?;
                let mut lines = reply.lines();
                confirmation(&mut lines)
                    .filter(|_| lines.next().is_none())
                    .map(|(_, address)| address.to_owned())
                    .ok_or_else(|| {
                        PairError::Report("Launcher did not confirm the coordinator.".into())
                    })?
            };
            let chat = owner_chat::ensure(
                &before.main,
                &coordinator,
                model.as_deref(),
                expected.is_none(),
            )
            .map_err(|error| {
                PairError::Report(format!("Antigravity chat did not start: {error}"))
            })?;
            owner_chat::focus(&chat).map_err(|error| PairError::Report(error.to_string()))?;
            Ok(Launched {
                coordinator,
                chat: Some(chat),
                outcome: Outcome::Connected,
            })
        }
        Mode::Legacy { after_agy } => {
            match invoke_pair(command, root, expected, fresh, after_agy)
                .map_err(PairError::FocusCoordinator)?
            {
                PairAttempt::Confirmed(coordinator, chat) => Ok(Launched {
                    coordinator,
                    chat: Some(chat),
                    outcome: Outcome::Connected,
                }),
                // The plain invocation retains --fresh/--expect and cannot retry again.
                PairAttempt::Unsupported => {
                    let coordinator =
                        invoke(command, Some(root), expected, fresh).map_err(PairError::Report)?;
                    Ok(Launched {
                        coordinator,
                        chat: None,
                        outcome: Outcome::CoordinatorOnly,
                    })
                }
            }
        }
    }
}

fn launch_agy_coordinator(
    before: &Link,
    expected: Option<&str>,
    event: Event,
) -> std::io::Result<Option<String>> {
    let start = |request| agy_coordinator::start(&before.main, request, before.chat.as_deref());
    match event {
        Event::Focus if before.agy => Ok(expected.map(str::to_owned)),
        Event::Resume if before.agy => {
            let stopped = before.stopped.as_deref();
            let address = stopped
                .or_else(|| before.ended.as_ref().map(|ended| ended.address.as_str()))
                .ok_or_else(|| std::io::Error::other("The coordinator changed."))?;
            start(Start::Resume {
                address,
                stopped: stopped.is_some(),
            })
            .map(Some)
        }
        Event::Start | Event::Fresh => agy_coordinator::choice()?
            .map(|model| {
                agy_coordinator::start(
                    &before.main,
                    Start::New { model: &model },
                    before.chat.as_deref(),
                )
            })
            .transpose(),
        Event::Unavailable
        | Event::Found
        | Event::Fallback
        | Event::Candidates
        | Event::DeliveryProblem
        | Event::Empty
        | Event::Hangup
        | Event::BareShell
        | Event::Failed
        | Event::Resume
        | Event::Focus
        | Event::Select => Ok(None),
    }
}

impl From<std::io::Error> for PairError {
    fn from(error: std::io::Error) -> Self {
        Self::Report(error.to_string())
    }
}

fn pair_with_agy_coordinator(
    before: &Link,
    coordinator: String,
    new_coordinator: bool,
) -> Result<Launched, PairError> {
    let pair = if let Some(chat) = &before.chat {
        Ok(chat.clone())
    } else {
        match owner_chat::mode(&before.main, before.chat.as_deref()).map_err(PairError::from) {
            Ok(Mode::Agy { model }) => owner_chat::ensure(
                &before.main,
                &coordinator,
                model.as_deref(),
                new_coordinator,
            )
            .map_err(PairError::from),
            Ok(Mode::Legacy { .. }) => {
                owner_chat::ensure_claude(&before.main, &coordinator).map_err(PairError::from)
            }
            Err(reason) => Err(reason),
        }
    };
    agy_coordinator::focus(&before.main, &coordinator)?;
    Ok(Launched {
        coordinator,
        chat: Some(pair?),
        outcome: Outcome::Connected,
    })
}

fn changed_route(
    before: &Link,
    original: &Link,
    expected: Option<&str>,
) -> Result<Outcome, String> {
    // A coordinator appearing before Start gets the normal catch-up, not a launch.
    if let Some(address) = expected {
        Err(format!(
            "Terminal {address} is gone or no longer coordinator."
        ))
    } else if before.main == original.main && before.route.own_address().is_some() {
        Ok(Outcome::Connected)
    } else {
        Err("Sessions changed. No start command ran.".into())
    }
}

fn unconfirmed(address: &str, before: &Link, after: &Link) -> String {
    if before.stopped.is_some() && before.stopped == after.stopped {
        UNCONFIRMED.into()
    } else {
        format!(
            "Herdr did not confirm {address} as coordinator within {} seconds. Check the terminal.",
            APPEARANCE_TIMEOUT.as_secs()
        )
    }
}

pub(super) fn launch(
    config: &Config,
    root: &Path,
    initiative: Option<&str>,
    original: &Link,
    command: &Path,
    event: Event,
) -> (Option<Link>, Result<Outcome, String>) {
    let expected = original
        .route
        .own_address()
        .filter(|_| event == Event::Focus);
    let read = || config.link_for(root, initiative, &docket_core::herdr::window_snapshot());
    let Some(before) = read() else {
        return (None, Err(Route::NotConfigured.to_string()));
    };
    if before.state(false) == State::Offline {
        return (Some(before), Err("Herdr is offline.".into()));
    }
    if original.stopped.is_some() && before.stopped != original.stopped {
        return (
            Some(before),
            Err("Sessions changed. No start command ran.".into()),
        );
    }
    if before.main != original.main || before.route != original.route {
        let result = changed_route(&before, original, expected);
        return (Some(before), result);
    }
    let fresh = match step(before.window_state(false), event) {
        Ok(step) if before.ended == original.ended => step.effects.contains(&Effect::LaunchFresh),
        Ok(_) | Err(_) => {
            return (
                Some(before),
                Err("Sessions changed. No start command ran.".into()),
            );
        }
    };
    // A partial launch may have left a usable coordinator. Never start a
    // second one or follow a replacement for the one the owner selected.
    let fallback = |reason: String| {
        let observed = read();
        if let Some(link) = &observed
            && link.main == before.main
            && let Some(address) = link.route.own_address()
            && expected.is_none_or(|target| target == address)
            && let Err(error) = invoke(command, Some(root), Some(address), false)
            && error != reason
        {
            return (read(), Err(format!("{reason} · {error}")));
        }
        (observed, Err(reason))
    };
    let result = if let Some(id) = initiative {
        run_launcher(command, Some(root), expected, fresh, Target::Initiative(id))
            .and_then(|reply| {
                initiative_reply(&reply, expected).map(|address| Launched {
                    coordinator: address.to_owned(),
                    chat: None,
                    outcome: Outcome::Connected,
                })
            })
            .map_err(PairError::Report)
    } else {
        launch_pair(command, root, &before, expected, event, fresh)
    };
    let Launched {
        coordinator,
        chat,
        outcome,
    } = match result {
        Ok(launched) => launched,
        Err(PairError::Report(reason)) => return (read(), Err(reason)),
        Err(PairError::FocusCoordinator(reason)) => return fallback(reason),
    };
    let (address, chat) = (coordinator.as_str(), chat.as_deref());
    if expected.is_some_and(|target| target != address) {
        return (read(), Err("Coordinator changed. Check Herdr.".into()));
    }
    let started = Instant::now();
    loop {
        let Some(link) = read() else {
            return (None, Err(Route::NotConfigured.to_string()));
        };
        if link.main == before.main
            && link.route.own_address() == Some(address)
            && (matches!(outcome, Outcome::CoordinatorOnly) || link.chat.as_deref() == chat)
            && (expected.is_some() || matches!(link.route, Route::Label { .. }))
        {
            return (Some(link), Ok(outcome));
        }
        if link.state(false) == State::Offline {
            return (Some(link), Err("Herdr is offline.".into()));
        }
        if expected.is_some() && link.route.own_address().is_none() {
            return (Some(link), Err(format!("Terminal {address} is gone.")));
        }
        if started.elapsed() >= APPEARANCE_TIMEOUT {
            if let Some(chat) = chat
                && link.route.own_address() == Some(address)
                && link.chat.as_deref() != Some(chat)
            {
                return fallback(format!("Terminal {chat} is gone."));
            }
            let reason = unconfirmed(address, &before, &link);
            return (Some(link), Err(reason));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

impl Shell {
    pub(crate) fn starting(&self, link: &Link) -> bool {
        matches!(
            self.connections.pending.get(&link.main),
            Some(State::Starting | State::Resuming)
        )
    }

    pub(super) fn coordinator_action(&mut self, root: &Path, event: Event, cx: &mut Context<Self>) {
        let Some(model) = &self.model else { return };
        let Some(link) = model.routes.get(root) else {
            return;
        };
        let state = self.repo_coordinator_state(root, link);
        let Ok(next) = step(state, event) else { return };
        if next.to == State::Resuming && matches!(self.connections.choosing.get(root), Some(Ok(())))
        {
            return;
        }
        if !matches!(
            next.effects,
            [Effect::FocusTerminal | Effect::Launch | Effect::LaunchFresh]
        ) {
            return;
        }
        let slot = Slot::Repo(root.to_owned());
        let Some(command) = model.routing.launcher(root) else {
            if next.to == State::Resuming
                && let Some(address) = &link.stopped
            {
                self.connections.resume.fail(
                    slot,
                    address.clone(),
                    "Launcher needed. Set coordinator_start.".into(),
                );
                cx.notify();
            }
            return;
        };
        let original = link.clone();
        self.connections.pending.insert(link.main.clone(), next.to);
        self.connections.launch_notices.remove(root);
        self.connections.resume.clear_failure(&slot);
        let config = model.routing.clone();
        let root = root.to_owned();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (main, root, link, result, config, stopped) = cx
                .background_spawn(async move {
                    let (link, result) = launch(&config, &root, None, &original, &command, event);
                    let stopped = original
                        .stopped
                        .filter(|a| link.as_ref().and_then(|l| l.stopped.as_ref()) == Some(a));
                    (original.main, root, link, result, config, stopped)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.connections.pending.remove(&main);
                if next.to == State::Resuming
                    && shell.model.as_ref().is_none_or(|m| m.routing != config)
                {
                    cx.notify();
                    return;
                }
                shell.replace_link(&root, link, cx);
                if result.is_ok() && matches!(next.to, State::Starting | State::Resuming) {
                    shell.refresh_notices(cx);
                }
                let notice = match result {
                    Ok(Outcome::Connected) => None,
                    Ok(Outcome::CoordinatorOnly) => Some(LaunchNotice::CoordinatorOnly),
                    Err(reason) if agy_coordinator::is_guard_error(&reason) => {
                        Some(LaunchNotice::GuardError(reason))
                    }
                    Err(reason) if let Some(address) = stopped => {
                        shell.connections.resume.fail(slot, address, reason);
                        None
                    }
                    Err(reason) if reason.starts_with("error:") || reason.contains(": error:") => {
                        Some(LaunchNotice::Diagnostic(reason))
                    }
                    Err(reason) => Some(LaunchNotice::InlineError(reason)),
                };
                if let Some(notice) = notice {
                    shell
                        .connections
                        .launch_notices
                        .insert(root, (event, notice));
                }
                cx.notify();
            }));
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn start_accepts_only_matching_resume_lines_or_a_single_confirmation() {
        let first = "alpha: last coordinator t1 ended by hang-up at 10:30";
        for reply in [
            "alpha: started at t2",
            "already running at t2",
            &format!("{first}\nalpha: resumed t1 at t2\n"),
        ] {
            assert_eq!(start_reply(reply), Some("t2"));
        }
        for suffix in [
            "beta: resumed t1 at t2",
            "alpha: resumed t3 at t2",
            "alpha: resumed t1 at ",
            "alpha: started at t2",
            "alpha: resumed t1 at t2\nextra",
            "alpha: resumed t1 at t2 extra",
        ] {
            assert_eq!(start_reply(&format!("{first}\n{suffix}")), None);
        }
        assert_eq!(start_reply("noise\nalpha: started at t2"), None);
    }

    #[test]
    fn scoped_window_launcher_uses_interactive_start_resume_and_pinned_focus() {
        if !crate::input_tests::isolated_herdr_case(
            "scoped_launcher",
            "connection::start::tests::scoped_window_launcher_uses_interactive_start_resume_and_pinned_focus",
        ) {
            return;
        }
        let probe = std::env::temp_dir().join("app-status");
        let desktop = docket_platform::herdr::desktop_path().unwrap().is_some();
        let dir = tempfile::tempdir().unwrap();
        crate::pulls::tests::stub(
            dir.path(),
            r#"
[ "$1" = 'demo repo' ] && [ "$2" = --scope ] && [ "$4" = --focus ] || exit 1
case "$3:$#" in
  demo-a:4) echo 'demo repo-demo-a: started at t1' ;;
  demo-b:4) echo 'demo repo-demo-b: last coordinator t4 ended by termination at 2026-12-16T21:22:00-05:00'
            echo 'demo repo-demo-b: resumed t4 at t2' ;;
  demo-c:6) [ "$5" = --expect ] && [ "$6" = t3 ] || exit 1
            echo 'demo repo-demo-c: focused t3' ;;
  *) exit 1 ;;
esac"#,
        );
        for (id, expected, address) in [
            ("demo-a", None, "t1"),
            ("demo-b", None, "t2"),
            ("demo-c", Some("t3"), "t3"),
        ] {
            let reply = run_launcher(
                &dir.path().join("gh"),
                Some(Path::new("demo repo")),
                expected,
                false,
                Target::Initiative(id),
            )
            .unwrap();
            assert_eq!(initiative_reply(&reply, expected).unwrap(), address);
            assert_eq!(probe.exists(), desktop && expected.is_some());
        }
    }

    #[test]
    fn pair_matches_roles_even_when_only_chat_survived() {
        for reply in [
            "alpha-chat: already running at t2\nalpha: started at t1",
            "alpha: already running at t1\nalpha-chat: last chat t8 ended by termination at 12:34\nalpha-chat: resumed t8 at t2",
        ] {
            assert_eq!(pair_reply(reply), Some(("t1", "t2")));
        }
        for suffix in [
            "",
            "beta-chat: started at t2",
            "alpha-chat: started at t1",
            "alpha-chat: started at peer/t2",
            "alpha-chat: started at t2\nextra",
        ] {
            assert_eq!(pair_reply(&format!("alpha: started at t1\n{suffix}")), None);
        }
    }

    #[test]
    fn focus_accepts_only_one_confirmation_for_the_requested_terminal() {
        for reply in ["alpha: focused t42\n", "alpha: already running at t42"] {
            assert_eq!(focus_reply(reply, "t42").as_deref(), Ok("t42"));
        }
        for reply in [
            "alpha: started at t42",
            "alpha: focused t43",
            "alpha: already running at t43",
            "focused t42",
            "already running at t42",
            ": focused t42",
            "alpha: focused t42 extra",
            "alpha: started at t42\nalpha: focused t42",
        ] {
            assert!(focus_reply(reply, "t42").is_err(), "{reply}");
        }
    }

    #[test]
    fn slow_launcher_releases_the_request_for_another_click() {
        let mut launcher = Command::new("/bin/sleep");
        launcher.arg("0.5");
        assert_eq!(
            run(launcher, Duration::from_millis(20)).expect_err("deadline"),
            "The coordinator launcher did not finish"
        );
    }
}
