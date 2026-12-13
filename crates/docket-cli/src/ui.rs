mod summary;
use crate::{Args, CliError, usage};
use docket_wire::{Action, Reply, Request};
use std::{
    env, fs,
    io::{self, Read, Write},
    os::unix::{fs::OpenOptionsExt, net::UnixStream},
    time::Duration,
};

fn connect(pid: Option<u32>) -> io::Result<(u32, UnixStream)> {
    let missing = || io::Error::other("no running docket window; start docket ui");
    let dir = docket_wire::runtime()?;
    let mut found = Vec::new();
    if !dir.is_dir() {
        return Err(missing());
    }
    for file in fs::read_dir(dir)? {
        let file = file?;
        if let Some(name) = file
            .file_name()
            .to_str()
            .and_then(|name| name.strip_suffix(".sock"))
            && let Ok(id) = name.parse::<u32>()
            && pid.is_none_or(|p| p == id)
            && !file.file_type()?.is_symlink()
        {
            match UnixStream::connect(file.path()) {
                Ok(socket) => found.push((id, socket)),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
                    ) => {}
                Err(e) => return Err(e),
            }
        }
    }
    if found.len() > 1 {
        return Err(io::Error::other(format!(
            "multiple windows; set DOCKET_WINDOW_PID to one of {:?}",
            found.iter().map(|(id, _)| id).collect::<Vec<_>>()
        )));
    }
    found.pop().ok_or_else(missing)
}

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
        ["graph"] => Action::Graph(None),
        ["graph", id] => Action::Graph(Some((*id).into())),
        ["questions"] => Action::Questions,
        ["timeline"] => Action::Timeline,
        ["pulls"] => Action::Pulls,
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
        let (id, socket) = connect(pid)?;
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
                let mut file = fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .mode(0o600)
                    .open(path)?;
                file.write_all(&png)?;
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
