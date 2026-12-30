mod relaunch;
mod summary;
use crate::{Args, CliError, usage};
use docket_wire::{Action, Reply, Request};
use std::{
    env,
    io::{self, Read, Write},
    time::Duration,
};

const ANSWER: &str = "answer";
const GO: &str = "go";
const UNGO: &str = "ungo";
pub(super) const OWNER_ACTIONS: &[&str] = &[ANSWER, GO, UNGO];

fn action(words: &[&str]) -> io::Result<Action> {
    use docket_wire::Response;
    let index = |s: &str| {
        s.parse::<usize>()
            .map_err(|_e| usage("expected a number starting at 1"))?
            .checked_sub(1)
            .ok_or_else(|| usage("expected a number starting at 1"))
    };
    Ok(match words {
        ["question", id] => Action::Question((*id).into()),
        ["evidence", id, n] => Action::Evidence((*id).into(), index(n)?),
        [ANSWER, id, tail @ ..] => Action::Answer(
            (*id).into(),
            match tail {
                ["accept"] => Response::Accept,
                ["pick", options @ ..] if !options.is_empty() => {
                    Response::Pick(options.iter().map(|s| (*s).to_owned()).collect())
                }
                ["mark", n] => Response::Mark(index(n)?),
                ["text", text] => Response::Write((*text).to_owned()),
                ["needs-evidence"] => Response::RequestEvidence,
                ["not-now"] => Response::SetAside,
                ["reopen"] => Response::Reopen,
                ["resend"] => Response::Resend,
                _ => return Err(usage("expected a question response")),
            },
        ),
        ["viewer", "next"] => Action::ViewerNext,
        ["viewer", "previous"] => Action::ViewerPrevious,
        ["viewer", "close"] => Action::ViewerClose,
        ["board"] => Action::Board,
        ["home"] => Action::Home,
        ["list"] => Action::List,
        ["focus"] => Action::Focus,
        ["split", "reset"] => Action::Split(None),
        ["split", percent] => match percent.parse() {
            Ok(p @ 1..=99) => Action::Split(Some(p)),
            _ => return Err(usage("expected split 1-99 or split reset")),
        },
        ["tickets"] => Action::Tickets,
        ["decisions"] => Action::Decisions,
        ["graph"] => Action::Graph(None),
        ["graph", "map"] => Action::EpicMap(None),
        ["graph", "map", filter] => Action::EpicMap(Some((*filter).into())),
        ["graph", "focus", id] => Action::FocusEpic((*id).into()),
        ["graph", "follow", epic, ticket] => Action::FollowBlocker {
            epic: (*epic).into(),
            ticket: (*ticket).into(),
        },
        ["graph", "back"] => Action::GraphBack,
        ["graph", id] => Action::Graph(Some((*id).into())),
        ["questions"] => Action::Questions,
        ["triage"] => Action::Triage,
        ["backlog"] => Action::Backlog,
        ["pulls"] => Action::Pulls,
        ["all-projects"] => Action::AllProjects,
        ["repo", name] => Action::Repo((*name).into()),
        ["select", id] => Action::Select((*id).into()),
        [GO, id] => Action::Go((*id).into()),
        [UNGO, id] => Action::Ungo((*id).into()),
        ["document", name] => Action::Document((*name).into()),
        ["back"] => Action::Back,
        ["close"] => Action::Close,
        ["next"] => Action::Next,
        ["previous"] => Action::Previous,
        ["zoom", "in"] => Action::ZoomIn,
        ["zoom", "out"] => Action::ZoomOut,
        ["reset"] => Action::Reset,
        _ => return Err(usage("invalid window event or arguments")),
    })
}

fn print_swipes() -> Result<(), CliError> {
    #[cfg(feature = "window")]
    {
        io::stdout()
            .write_all(docket_platform::swipe_log()?.as_bytes())
            .map_err(CliError::Stdout)
    }
    #[cfg(not(feature = "window"))]
    Err(usage("--swipe-log requires the window feature").into())
}

fn relaunch_window(words: &[&str]) -> io::Result<()> {
    if !cfg!(feature = "window") {
        return Err(usage("ui relaunch requires the window feature"));
    }
    let [sha] = words else {
        return Err(usage("expected ui relaunch SHA"));
    };
    relaunch::run(sha)
}

pub(super) fn run(args: &Args<'_>) -> Result<(), CliError> {
    if args.json {
        return Err(usage("ui does not support --json").into());
    }
    let mut request = match args.cmd.path {
        "ui" if args.options.contains_key("--swipe-log") => return print_swipes(),
        "ui" => {
            crate::require_config()?;
            return launch();
        }
        "ui install-launcher" => {
            let message = if let Some(hint) = docket_platform::launcher::install_hint() {
                String::from(hint)
            } else if cfg!(feature = "window") {
                format!(
                    "Installed {}",
                    docket_platform::launcher::install()?.display()
                )
            } else {
                return Err(
                    usage("ui requires the window feature; rebuild with default features").into(),
                );
            };
            return writeln!(io::stdout().lock(), "{message}").map_err(CliError::Stdout);
        }
        "ui relaunch" => return relaunch_window(&args.words).map_err(Into::into),
        "ui send" => Request::Send(action(&args.words)?),
        "ui events" => Request::Events {
            since: args.options.get("--since").map_or(Ok(0), |s| {
                s.parse()
                    .map_err(|_e| usage("--since requires Unix milliseconds"))
            })?,
            cursor: None,
        },
        "ui shot" => Request::Shot,
        _ => Request::State,
    };
    let mut pid = selected_pid()?;
    loop {
        let (id, socket) = docket_platform::control::connect(pid)?;
        pid = Some(id);
        let (reply, body) = docket_wire::exchange(&socket, &request)?;
        match (&mut request, reply) {
            (_, Reply::Error(e)) => return Err(io::Error::other(e).into()),
            (Request::Shot, Reply::Shot(size)) => {
                let mut png = Vec::new();
                body.take(256 * 1024 * 1024).read_to_end(&mut png)?;
                if u64::try_from(png.len()) != Ok(size) || !png.starts_with(b"\x89PNG\r\n\x1a\n") {
                    return Err(io::Error::other("incomplete or invalid window PNG").into());
                }
                let path = args
                    .words
                    .first()
                    .ok_or_else(|| usage("missing PNG path"))?;
                docket_platform::save_capture(std::path::Path::new(path), &png)?;
            }
            (Request::Events { cursor, .. }, Reply::Events(next)) => {
                // The journal returns at most the current and previous 4 MiB segments.
                let mut bounded = body.take(8 * 1024 * 1024 + 1);
                let mut events = Vec::new();
                bounded.read_to_end(&mut events)?;
                if bounded.limit() == 0 {
                    return Err(io::Error::other("oversized window events").into());
                }
                if args.options.contains_key("--summary") {
                    summary::print(events.as_slice())?;
                } else {
                    io::stdout()
                        .lock()
                        .write_all(&events)
                        .map_err(CliError::Stdout)?;
                }
                if args.options.contains_key("--follow") {
                    *cursor = Some(next);
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }
            }
            (Request::State | Request::Send(_), Reply::State(state)) if state.pid == id => {
                writeln!(
                    io::stdout().lock(),
                    "{}",
                    serde_json::to_string(&state).map_err(io::Error::other)?
                )
                .map_err(CliError::Stdout)?;
            }
            _ => return Err(io::Error::other("unexpected window reply").into()),
        }
        return Ok(());
    }
}

#[cfg(any(feature = "window", test))]
#[derive(Debug, PartialEq, Eq)]
enum Launch {
    Start,
    Reuse(u32),
    Opening,
}

#[cfg(any(feature = "window", test))]
fn decide(answer: Option<u32>, claimed: bool) -> Launch {
    match answer {
        Some(pid) => Launch::Reuse(pid),
        None if claimed => Launch::Start,
        None => Launch::Opening,
    }
}

fn selected_pid() -> io::Result<Option<u32>> {
    env::var_os("DOCKET_WINDOW_PID")
        .map(|p| {
            p.to_string_lossy()
                .parse()
                .map_err(|_e| usage("invalid DOCKET_WINDOW_PID"))
        })
        .transpose()
}

/// Whether a window answers, and the build SHA it reports (absent in builds without one).
pub(super) enum Window {
    Closed,
    Open(Option<String>),
}

impl Window {
    pub(super) fn sha(&self) -> Option<&str> {
        match self {
            Self::Closed | Self::Open(None) => None,
            Self::Open(Some(sha)) => Some(sha),
        }
    }
}

pub(super) fn running_sha() -> io::Result<Window> {
    Ok(match answering_window(selected_pid()?)? {
        None => Window::Closed,
        Some(state) => Window::Open(state.source_sha),
    })
}

/// The running window's state for the CLI's revision warning: bounded to a
/// short wait, and `None` when no window socket exists.
pub(super) fn probe_state() -> io::Result<Option<Box<docket_wire::WindowState>>> {
    const PROBE_WAIT: Duration = Duration::from_millis(100);
    let Some((pid, socket)) = docket_platform::control::discover(selected_pid()?)? else {
        return Ok(None);
    };
    let socket = socket.with_read_cap(PROBE_WAIT);
    match docket_wire::exchange(&socket, &Request::State)?.0 {
        Reply::State(state) if state.pid == pid => Ok(Some(state)),
        Reply::State(_) | Reply::Shot(_) | Reply::Events(_) | Reply::Error(_) => Ok(None),
    }
}

fn answering_window(selected: Option<u32>) -> io::Result<Option<Box<docket_wire::WindowState>>> {
    let Some((pid, socket)) = docket_platform::control::discover(selected)? else {
        return Ok(None);
    };
    match docket_wire::exchange(&socket, &Request::State)?.0 {
        Reply::State(state) if state.pid == pid => Ok(Some(state)),
        Reply::Error(message) => Err(io::Error::other(message)),
        Reply::State(_) | Reply::Shot(_) | Reply::Events(_) => {
            Err(io::Error::other("unexpected window reply"))
        }
    }
}

#[cfg(feature = "window")]
pub(super) fn start_replacement() -> io::Result<()> {
    docket_platform::window_process::relaunch_runtime()?;
    crate::require_config()?;
    let path = env::var_os(docket_platform::window_process::PID_FILE)
        .ok_or_else(|| usage("missing replacement handshake"))?;
    let mut file = std::fs::File::create_new(path)?;
    file.write_all(format!("{}\n", std::process::id()).as_bytes())?;
    docket_window::run_replacement(crate::slots::window::reader())
}

fn launch() -> Result<(), CliError> {
    #[cfg(feature = "window")]
    {
        use docket_platform::launcher;
        let claim = launcher::claim()?;
        let message = match decide(answering_window(None)?.map(|s| s.pid), claim.is_some()) {
            Launch::Start => {
                return Ok(docket_window::run_with_slots(
                    crate::slots::window::reader(),
                )?);
            }
            Launch::Reuse(pid) if launcher::focus(pid) => return Ok(()),
            Launch::Reuse(_) => "A docket window is already open.",
            Launch::Opening => "A docket window is already opening.",
        };
        writeln!(io::stdout().lock(), "{message}").map_err(CliError::Stdout)
    }
    #[cfg(not(feature = "window"))]
    Err(usage("ui requires the window feature; rebuild with default features").into())
}

#[cfg(test)]
mod tests {
    use super::{Launch, decide};

    #[test]
    fn only_start_when_no_window_answers() {
        assert_eq!(decide(Some(42), false), Launch::Reuse(42));
        assert_eq!(decide(Some(42), true), Launch::Reuse(42));
        assert_eq!(decide(None, true), Launch::Start);
        assert_eq!(decide(None, false), Launch::Opening);
    }
}
