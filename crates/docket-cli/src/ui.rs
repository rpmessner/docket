mod summary;
use crate::{Args, CliError, usage};
use docket_wire::{Action, Reply, Request};
use std::{
    env,
    io::{self, Read, Write},
    time::Duration,
};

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
        ["answer", id, tail @ ..] => Action::Answer(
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
        ["timeline"] => Action::Timeline,
        ["backlog"] => Action::Backlog,
        ["pulls"] => Action::Pulls,
        ["all-projects"] => Action::AllProjects,
        ["repo", name] => Action::Repo((*name).into()),
        ["select", id] => Action::Select((*id).into()),
        ["go", id] => Action::Go((*id).into()),
        ["ungo", id] => Action::Ungo((*id).into()),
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

pub(super) fn run(args: &Args<'_>) -> Result<(), CliError> {
    if args.json {
        return Err(usage("ui does not support --json").into());
    }
    let mut request = match args.cmd.path {
        "ui" => return launch(),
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
    let mut pid = env::var_os("DOCKET_WINDOW_PID")
        .map(|p| {
            p.to_string_lossy()
                .parse()
                .map_err(|_e| usage("invalid DOCKET_WINDOW_PID"))
        })
        .transpose()?;
    loop {
        let (id, socket) = docket_platform::control::connect(pid)?;
        pid = Some(id);
        docket_wire::write(&socket, &request, &[])?;
        let (reply, mut body) = docket_wire::read::<Reply>(&socket)?;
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
                if args.options.contains_key("--summary") {
                    summary::print(body)?;
                } else {
                    io::copy(&mut body, &mut io::stdout().lock()).map_err(CliError::Stdout)?;
                }
                if args.options.contains_key("--follow") {
                    *cursor = Some(next);
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }
            }
            (Request::State | Request::Send(_), Reply::State(state)) => writeln!(
                io::stdout().lock(),
                "{}",
                serde_json::to_string(&state).map_err(io::Error::other)?
            )
            .map_err(CliError::Stdout)?,
            _ => return Err(io::Error::other("unexpected window reply").into()),
        }
        return Ok(());
    }
}

fn launch() -> Result<(), CliError> {
    #[cfg(feature = "window")]
    {
        Ok(docket_window::run()?)
    }
    #[cfg(not(feature = "window"))]
    {
        Err(usage("ui requires the window feature; rebuild with default features").into())
    }
}
