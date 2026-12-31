//! One in-flight owner request per main checkout and scope, including linked worktrees.
use docket_core::coordinator::{
    Config, Route,
    link::{Effect, Event, Link, State, step},
};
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

fn run_launcher(
    command: &Path,
    root: &Path,
    expected: Option<&str>,
    fresh: bool,
    initiative: &str,
) -> Result<String, String> {
    let output = launcher_output(command, root, expected, fresh, initiative)?;
    checked_reply(command, output, expected, fresh)
}

fn launcher_output(
    command: &Path,
    root: &Path,
    expected: Option<&str>,
    fresh: bool,
    initiative: &str,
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
    launcher.arg(root).args(["--scope", initiative, "--focus"]);
    if let Some(address) = expected {
        launcher.args(["--expect", address]);
    } else if fresh {
        launcher.arg("--fresh");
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

fn checked_reply(
    command: &Path,
    output: std::process::Output,
    expected: Option<&str>,
    fresh: bool,
) -> Result<String, String> {
    let stderr = std::str::from_utf8(&output.stderr).unwrap_or("Launcher returned invalid UTF-8");
    if !output.status.success() {
        if output.status.code() == Some(2) {
            return Err("Update coordinator-start to manage initiatives.".into());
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
    let address = if let Some(history) = detail.strip_prefix("last coordinator ") {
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

fn changed_route(before: &Link, original: &Link, expected: Option<&str>) -> Result<(), String> {
    // A coordinator appearing before Start gets the normal catch-up, not a launch.
    if let Some(address) = expected {
        Err(format!(
            "Terminal {address} is gone or no longer coordinator."
        ))
    } else if before.main == original.main && before.route.own_address().is_some() {
        Ok(())
    } else {
        Err("Sessions changed. No start command ran.".into())
    }
}

fn unconfirmed(address: &str, before: &Link, after: &Link) -> String {
    if before.stopped.is_some() && before.stopped == after.stopped {
        "Herdr didn’t confirm that the coordinator started. Try again.".into()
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
    initiative: &str,
    original: &Link,
    command: &Path,
    event: Event,
) -> (Option<Link>, Result<(), String>) {
    let expected = original
        .route
        .own_address()
        .filter(|_| event == Event::Focus);
    let read = || {
        config.link_for(
            root,
            Some(initiative),
            &docket_core::herdr::window_snapshot(),
        )
    };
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
    let address = match run_launcher(command, root, expected, fresh, initiative)
        .and_then(|reply| initiative_reply(&reply, expected).map(str::to_owned))
    {
        Ok(address) => address,
        Err(reason) => return (read(), Err(reason)),
    };
    let started = Instant::now();
    loop {
        let Some(link) = read() else {
            return (None, Err(Route::NotConfigured.to_string()));
        };
        if link.main == before.main
            && link.route.own_address() == Some(address.as_str())
            && (expected.is_some() || matches!(link.route, Route::Label { .. }))
        {
            return (Some(link), Ok(()));
        }
        if link.state(false) == State::Offline {
            return (Some(link), Err("Herdr is offline.".into()));
        }
        if expected.is_some() && link.route.own_address().is_none() {
            return (Some(link), Err(format!("Terminal {address} is gone.")));
        }
        if started.elapsed() >= APPEARANCE_TIMEOUT {
            let reason = unconfirmed(&address, &before, &link);
            return (Some(link), Err(reason));
        }
        std::thread::sleep(Duration::from_millis(500));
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
                Path::new("demo repo"),
                expected,
                false,
                id,
            )
            .unwrap();
            assert_eq!(initiative_reply(&reply, expected).unwrap(), address);
            assert_eq!(probe.exists(), desktop && expected.is_some());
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
