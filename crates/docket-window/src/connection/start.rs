//! One in-flight owner request per main checkout, including linked worktrees.
use crate::Shell;
use docket_core::coordinator::{Config, Route, link::Link};
use gpui::{AppContext, Context};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(60);
const APPEARANCE_TIMEOUT: Duration = Duration::from_secs(15);

docket_fsm::machine! {
    states { Idle, Starting, Appeared, Failed }
    events { Click, Seen, Error }
    effects { Run, CatchUp, Explain }
    refusals { Busy, NotStarting }
    transitions {
        Idle | Failed | Appeared + Click => Starting / [Run];
        Starting + Seen => Appeared / [CatchUp];
        Starting + Error => Failed / [Explain];
    }
    refuse {
        Starting + Click => Busy;
        Idle | Failed | Appeared + Seen => NotStarting;
        Idle | Failed | Appeared + Error => NotStarting;
    }
}

pub(super) struct Request {
    state: State,
    pub(super) error: Option<String>,
}
impl Request {
    fn apply(&mut self, event: Event) -> Option<Effect> {
        let Ok(next) = step(self.state, event) else {
            return None;
        };
        self.state = next.to;
        next.effects.first().copied()
    }
}

fn run(command: &Path, root: &Path, timeout: Duration) -> Result<String, String> {
    let mut launcher = Command::new(command);
    launcher.arg(root);
    let (send, receive) = mpsc::channel();
    // A timeout doesn't prove the launcher hasn't started a terminal. Keep draining
    // and reaping it off the executor, but never apply a late result to a new request.
    std::thread::Builder::new()
        .spawn(move || {
            drop(send.send(launcher.output()));
        })
        .map_err(|e| e.to_string())?;
    let output = receive
        .recv_timeout(timeout)
        .map_err(|e| match e {
            RecvTimeoutError::Timeout => "The start command did not finish",
            RecvTimeoutError::Disconnected => "Could not read the start command result",
        })?
        .map_err(|e| format!("{}: {e}", command.display()))?;
    if !output.status.success() {
        let reason =
            std::str::from_utf8(&output.stderr).unwrap_or("Start command returned invalid UTF-8");
        return Err(if reason.trim().is_empty() {
            format!("Start command failed: {}", output.status)
        } else {
            reason.trim().to_owned()
        });
    }
    let reply = std::str::from_utf8(&output.stdout).map_err(|e| e.to_string())?;
    let line = reply.trim();
    ["started at ", "already running at "]
        .into_iter()
        .find_map(|phrase| {
            line.strip_prefix(phrase).or_else(|| {
                line.rsplit_once(&format!(": {phrase}"))
                    .map(|(_, address)| address)
            })
        })
        .filter(|a| !a.is_empty() && !a.contains(char::is_whitespace))
        .map(str::to_owned)
        .ok_or_else(|| "Start command did not report a terminal address. Check Herdr.".into())
}

fn launch(
    config: &Config,
    root: &Path,
    main: &Path,
    command: &Path,
) -> (Option<Link>, Result<(), String>) {
    let read = || config.link(root, &docket_core::herdr::snapshot());
    let Some(before) = read() else {
        return (None, Err(Route::NotConfigured.to_string()));
    };
    // A session that appeared between opening Go and clicking needs the normal
    // catch-up, not a launcher invocation or a second wake on the next poll.
    if before.main == main && before.route.address().is_some() {
        return (Some(before), Ok(()));
    }
    if !before.can_start() || before.main != main {
        return (
            Some(before),
            Err("Sessions changed. No start command ran.".into()),
        );
    }
    let address = match run(command, root, COMMAND_TIMEOUT) {
        Ok(a) => a,
        Err(e) => return (read(), Err(e)),
    };
    let started = Instant::now();
    loop {
        let Some(link) = read() else {
            return (None, Err(Route::NotConfigured.to_string()));
        };
        if matches!(&link.route, Route::Label { address: a } if a == &address) {
            return (Some(link), Ok(()));
        }
        if started.elapsed() >= APPEARANCE_TIMEOUT {
            return (
                Some(link),
                Err(format!(
                    "Herdr did not confirm {address} as coordinator within {} seconds. Check the terminal.",
                    APPEARANCE_TIMEOUT.as_secs()
                )),
            );
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

impl Shell {
    pub(crate) fn starting(&self, link: &Link) -> bool {
        self.connections
            .starts
            .get(&link.main)
            .is_some_and(|s| s.state == State::Starting)
    }
    pub(super) fn start_coordinator(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(model) = &self.model else { return };
        let Some(link) = model.routes.get(root).filter(|l| l.can_start()) else {
            return;
        };
        let Some(command) = model.routing.launcher(root) else {
            return;
        };
        let main = link.main.clone();
        let request = self
            .connections
            .starts
            .entry(main.clone())
            .or_insert(Request {
                state: State::Idle,
                error: None,
            });
        if request.apply(Event::Click) != Some(Effect::Run) {
            return;
        }
        request.error = None;
        let config = model.routing.clone();
        let root: PathBuf = root.to_owned();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (main, root, link, result) = cx
                .background_spawn(async move {
                    let (link, result) = launch(&config, &root, &main, &command);
                    (main, root, link, result)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                let Some(request) = shell.connections.starts.get_mut(&main) else {
                    return;
                };
                let event = if result.is_ok() {
                    Event::Seen
                } else {
                    Event::Error
                };
                let effect = request.apply(event);
                if effect == Some(Effect::Explain) {
                    request.error = result.err();
                }
                shell.replace_link(&root, link);
                if effect == Some(Effect::CatchUp) {
                    shell.wake_ready(false, cx);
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
    fn only_an_idle_click_runs_the_command() {
        for row in TABLE {
            for &from in row.from {
                let runs = step(from, row.event).is_ok_and(|n| n.effects.contains(&Effect::Run));
                assert_eq!(runs, row.event == Event::Click && from != State::Starting);
            }
        }
    }
    #[test]
    fn slow_launcher_releases_the_request_for_another_click() {
        let mut request = Request {
            state: State::Idle,
            error: None,
        };
        assert_eq!(request.apply(Event::Click), Some(Effect::Run));
        let reason = run(
            Path::new("/bin/sleep"),
            Path::new("0.5"),
            Duration::from_millis(20),
        )
        .expect_err("deadline");
        assert_eq!(reason, "The start command did not finish");
        assert_eq!(request.apply(Event::Error), Some(Effect::Explain));
        assert_eq!(request.state, State::Failed);
        assert_eq!(request.apply(Event::Click), Some(Effect::Run));
    }
    #[test]
    fn both_launcher_replies_identify_the_terminal() {
        for phrase in ["started", "already running"] {
            let line = format!("repo: {phrase} at t17");
            assert_eq!(
                run(Path::new("/bin/echo"), Path::new(&line), COMMAND_TIMEOUT).as_deref(),
                Ok("t17")
            );
        }
    }
}
