mod ages;
mod args;
mod capacity;
mod catalog;
mod check;
mod doc;
mod graph;
mod help;
mod output;
mod question;
mod remote;
mod stalled;
mod steps;
mod ui;
mod write;

use args::{Args, Request};
use catalog::Job;
use docket_core::{Repository, RepositoryError};
use std::{
    env, fmt,
    io::{self, Write},
    process::ExitCode,
};

#[derive(Debug)]
enum CliError {
    Io(io::Error),
    Stdout(io::Error),
    Repository(RepositoryError),
}
impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) | Self::Stdout(error) => error.fmt(f),
            Self::Repository(error) => error.fmt(f),
        }
    }
}
impl From<io::Error> for CliError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<RepositoryError> for CliError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}
fn usage(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn require_config() -> io::Result<()> {
    let path = docket_platform::window_config()?;
    if !path.try_exists()? {
        return Err(usage(&format!(
            "No docket config at {}. As the owner, run docket repo add --owner in a checkout on this machine.",
            path.display()
        )));
    }
    Ok(())
}

fn run() -> Result<ExitCode, CliError> {
    let input = env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_arg| help::error(None, &"arguments must be valid UTF-8"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if input.is_empty() {
        require_config()?;
    }
    if let [_, verb, ..] = input.as_slice()
        && (input == ["remote", "snapshot", "--json"]
            || input == ["remote", "act", "--owner", "--json"]
            || input == ["remote", "retire", "--json"])
    {
        remote::run(verb)?;
        return Ok(ExitCode::SUCCESS);
    }
    match args::parse(&input)? {
        Request::Help(None) => help::root(),
        Request::MigrationHelp => help::migration(&mut io::stdout().lock()),
        Request::Help(Some(cmd)) => help::page(cmd, &mut io::stdout().lock()),
        Request::Skill => io::stdout().lock().write_all(include_bytes!("skill.txt")),
        Request::Version => output::version(),
        Request::Run(args) => {
            let cmd = args.cmd;
            let needs_window = matches!(cmd.path, "question new" | "step create")
                || (cmd.path == "hold" && !args.options.contains_key("--list"));
            let needs_setup = matches!(cmd.job, Job::Questions | Job::Documents)
                || matches!(cmd.path, "repo request" | "new")
                || cmd.path.starts_with("step ")
                || (cmd.path == "init" && !args.options.contains_key("--adopt"))
                || (cmd.path == "build-limit"
                    && args.options.contains_key("--repo")
                    && args.options.contains_key("--owner"));
            let result = dispatch(args, &input);
            if result.is_ok()
                && needs_window
                && let Ok(root) = Repository::discover(&env::current_dir()?)
                && let Ok(config) = docket_core::coordinator::Config::read()
                && !config.contains(&root)
            {
                writeln!(
                    io::stderr().lock(),
                    "{}",
                    docket_core::coordinator::Route::NotConfigured
                )?;
            }
            return result.map_err(|e| match e {
                CliError::Stdout(_) => e,
                _ if needs_setup
                    && env::current_dir().is_ok_and(|cwd| {
                        Repository::discover(&cwd).is_ok_and(|root| {
                            root.join("tickets").is_dir() && !root.join("docket.toml").exists()
                        })
                    }) =>
                {
                    usage("run docket init --adopt").into()
                }
                CliError::Io(_) | CliError::Repository(_) => help::error(Some(cmd), &e).into(),
            });
        }
    }
    .map_err(CliError::Stdout)?;
    Ok(ExitCode::SUCCESS)
}
fn dispatch(args: Args<'_>, input: &[String]) -> Result<ExitCode, CliError> {
    let checkout = || write::checkout(&args, input);
    let json = args.json;
    match args.cmd.job {
        Job::Questions => {
            let words: Vec<_> = args.words.into_iter().map(str::to_owned).collect();
            return question::run(args.cmd.path, &words, json);
        }
        Job::Documents => doc::run(&args.words, args.options.contains_key("--next"), json)?,
        Job::Window => ui::run(&args)?,
        Job::Write if args.cmd.path.starts_with("step ") => steps::run(&args)?,
        Job::Write if args.cmd.path == "copy-records" => {
            let copied = Repository::copy_records(&env::current_dir()?)?;
            if json {
                output::json(&copied).map_err(CliError::Stdout)?;
            } else {
                let mut out = io::stdout().lock();
                for file in &copied {
                    writeln!(out, "Copied {file}").map_err(CliError::Stdout)?;
                }
                writeln!(out, "Copied {} records.", copied.len()).map_err(CliError::Stdout)?;
            }
        }
        Job::Write if args.cmd.path == "triage" => {
            ages::triage(&checkout()?, &args)?;
        }
        Job::Write if args.cmd.path == "build-limit" => capacity::set(&args)?,
        Job::Write if args.cmd.path == "repo add" => return check::run(&checkout()?, &args),
        Job::Write => write::run(&checkout()?, args)?,
        Job::Read if args.cmd.path == "pull sent-back" => {
            let records = docket_core::pull::sent_back::list(args.words.first().copied())?;
            if json {
                output::json(&records).map_err(CliError::Stdout)?;
            } else {
                let mut out = io::stdout().lock();
                for r in records {
                    writeln!(out, "{} {} at {} · {:?}", r.at, r.pull, r.head, r.delivery)
                        .map_err(CliError::Stdout)?;
                    if let Some(base) = r.conflicts_with {
                        writeln!(out, "  conflicts with {base:?}").map_err(CliError::Stdout)?;
                    }
                    for check in r.checks {
                        writeln!(
                            out,
                            "  {:?}: {:?} {:?}",
                            check.name,
                            check.conclusion,
                            check.link.unwrap_or_default()
                        )
                        .map_err(CliError::Stdout)?;
                    }
                }
            }
        }
        Job::Read if args.cmd.path == "pull show" => {
            #[derive(serde::Serialize)]
            struct Missing<'a> {
                pull: &'a str,
                approved: bool,
            }
            let url = args
                .words
                .first()
                .ok_or_else(|| usage("missing pull URL"))?;
            let record = docket_core::pull::Approval::read(url)?;
            match (json, record) {
                (true, Some(record)) => watch_json(record),
                (true, None) => watch_json(Missing {
                    pull: url,
                    approved: false,
                }),
                (false, Some(record)) => writeln!(
                    io::stdout().lock(),
                    "{url}: approved by owner in window at {}",
                    record.at
                ),
                (false, None) => writeln!(io::stdout().lock(), "{url}: not approved"),
            }
            .map_err(CliError::Stdout)?;
        }
        Job::Read if args.cmd.path == "check" => {
            return check::run(&checkout()?, &args);
        }
        Job::Read if args.cmd.path == "coordinator" => coordinator(json)?,
        Job::Read => read(&args)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn watch_json<T: serde::Serialize>(decision: T) -> io::Result<()> {
    #[derive(serde::Serialize)]
    struct Report<T> {
        approval_store: &'static str,
        #[serde(flatten)]
        decision: T,
    }
    output::json(&Report {
        approval_store: "watch",
        decision,
    })
}

fn coordinator(json: bool) -> Result<(), CliError> {
    require_config()?;
    let config = docket_core::coordinator::Config::read()?;
    let snapshot = docket_core::herdr::window_snapshot();
    let routes = config.routes(&snapshot);
    if json {
        #[derive(serde::Serialize)]
        struct Report {
            global: docket_core::coordinator::global::Global,
            #[serde(flatten)]
            repos: std::collections::BTreeMap<std::path::PathBuf, docket_core::coordinator::Route>,
        }
        output::json(&Report {
            global: config.global(&snapshot),
            repos: routes,
        })
        .map_err(CliError::Stdout)?;
    } else {
        for (root, route) in routes {
            writeln!(io::stdout().lock(), "{}: {route}", root.display())
                .map_err(CliError::Stdout)?;
        }
    }
    Ok(())
}

fn read(args: &Args<'_>) -> Result<(), CliError> {
    let root = Repository::discover(&env::current_dir()?)?;
    if args.cmd.path == "repo status" {
        use docket_core::onboarding::{State, status};
        let state = status(&root)?;
        let next = (state == Some(State::Declined))
            .then_some("The owner can still add this repo by hand.");
        let label = state.map_or_else(|| "none".to_owned(), |s| format!("{s:?}"));
        return output::repo_status(&label, next, args.json).map_err(CliError::Stdout);
    }
    let repository = Repository::load(&root)?;
    let id = args.words.first().copied();
    let status = args.options.get("--status").copied();
    let ticket_type = args.options.get("--type").copied();
    match args.cmd.path {
        "capacity" => return capacity::read(&repository, args.json),
        "stalled" => return stalled::read(&repository, args.json),
        "show" => {
            let ticket = id
                .and_then(|id| repository.get(id))
                .ok_or_else(|| usage("ticket not found"))?;
            output::ticket(ticket, args.json)
        }
        "ages" => return ages::run(&repository, args),
        "ls" if args.options.contains_key("--ages") => return ages::run(&repository, args),
        "ls" | "ready" => output::tickets(
            &repository,
            status,
            ticket_type,
            match args.cmd.path {
                "ready"
                    if args.options.contains_key("--unclaimed")
                        && !args.options.contains_key("--go") =>
                {
                    return Err(usage("--unclaimed requires --go").into());
                }
                "ready" if args.options.contains_key("--unmarked") => {
                    if args.options.contains_key("--go") {
                        return Err(usage("Choose either --go or --unmarked").into());
                    }
                    output::List::Unmarked
                }
                "ready" if args.options.contains_key("--go") => output::List::Go {
                    unclaimed: args.options.contains_key("--unclaimed"),
                },
                "ready" => output::List::Ready,
                _ => output::List::All,
            },
            args.json,
        ),
        "graph" => return graph::run(&repository, id, args.json),
        "tree" => {
            if let Some(id) = id {
                let tree = repository
                    .tree(id)
                    .ok_or_else(|| usage("ticket not found"))?;
                output::tree(&tree, args.json)
            } else {
                output::trees(&repository.roots(), args.json)
            }
        }
        _ => return Err(usage("unknown command").into()),
    }
    .map_err(CliError::Stdout)
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(CliError::Stdout(error)) if error.kind() == io::ErrorKind::BrokenPipe => {
            ExitCode::SUCCESS
        }
        Err(error) => {
            match output::error(&error) {
                Ok(()) => {}
                Err(_write_error) => return ExitCode::from(2),
            }
            ExitCode::from(2)
        }
    }
}
