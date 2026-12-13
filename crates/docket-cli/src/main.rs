mod check;
mod doc;
mod graph;
mod output;
mod question;
mod ui;
mod write;

use std::{
    env, fmt,
    io::{self, IsTerminal},
    process::ExitCode,
};

use docket_core::{Repository, RepositoryError};

#[derive(Debug)]
enum CliError {
    Io(io::Error),
    Repository(RepositoryError),
}
impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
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

#[derive(Debug)]
struct Arguments {
    verb: String,
    id: Option<String>,
    status: Option<String>,
    ticket_type: Option<String>,
    json: bool,
    write_args: Option<Vec<String>>,
    doc: Vec<String>,
}

fn arguments() -> Result<Arguments, io::Error> {
    let mut args = env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_argument| usage("arguments must be valid UTF-8"))
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter();
    let mut result = Arguments {
        verb: String::new(),
        doc: Vec::new(),
        id: None,
        status: None,
        ticket_type: None,
        json: false,
        write_args: None,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--json" => result.json = true,
            _ if matches!(result.verb.as_str(), "doc" | "question") => result.doc.push(arg),
            value if value.starts_with("--status=") => {
                result.status = value.strip_prefix("--status=").map(str::to_owned);
            }
            value if value.starts_with("--type=") => {
                result.ticket_type = value.strip_prefix("--type=").map(str::to_owned);
            }
            "--status" | "--type" => {
                let value = args.next().ok_or_else(|| usage("filter needs a value"))?;
                if arg == "--status" {
                    result.status = Some(value);
                } else {
                    result.ticket_type = Some(value);
                }
            }
            _ if result.verb.is_empty() && write::VERBS.contains(&arg.as_str()) => {
                if result.status.is_some() || result.ticket_type.is_some() {
                    return Err(usage("write options follow the verb"));
                }
                result.verb = arg;
                result.json = result.json || !io::stdout().is_terminal();
                result.write_args = Some(args.collect());
                return Ok(result);
            }
            _ if result.verb.is_empty() => result.verb = arg,
            _ if !arg.starts_with('-') && result.id.is_none() => result.id = Some(arg),
            _ => return Err(usage("unexpected argument")),
        }
    }
    match result.verb.as_str() {
        "show" if result.id.is_some() => {}
        "tree" | "doc" | "graph" | "question" => {}
        "check" | "ls" | "ready" | "ui" | "--version" if result.id.is_none() => {}
        _ => {
            return Err(usage(
                "expected show <id>, ls, ready, tree [id], graph [epic], check, doc path, question, new, update, note, close, reopen, dep, stage, ui or --version",
            ));
        }
    }
    if !["ls", "ready"].contains(&result.verb.as_str())
        && (result.status.is_some() || result.ticket_type.is_some())
    {
        return Err(usage("filters are supported by ls and ready only"));
    }
    // `doc path` is used in $(...) like Foreman's: only explicit --json wraps the path.
    if !matches!(result.verb.as_str(), "doc" | "ui") && !io::stdout().is_terminal() {
        result.json = true;
    }
    Ok(result)
}
fn usage(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn run() -> Result<ExitCode, CliError> {
    let args = arguments()?;
    if args.verb == "check" {
        return check::run(args.json);
    }
    if args.verb == "question" {
        return question::run(&args.doc, args.json);
    }
    dispatch(args)?;
    Ok(ExitCode::SUCCESS)
}
fn dispatch(args: Arguments) -> Result<(), CliError> {
    if args.verb == "ui" {
        return ui::run(args.json);
    }
    if args.verb == "--version" {
        return Ok(output::version()?);
    }
    if args.verb == "doc" {
        return doc::run(&args.doc, args.json);
    }
    let root = Repository::discover(&env::current_dir()?)?;
    if let Some(tail) = args.write_args {
        return write::run(&root, &args.verb, &tail, args.json);
    }
    let repository = Repository::load(&root)?;
    match args.verb.as_str() {
        "show" => {
            let ticket = args
                .id
                .as_deref()
                .and_then(|id| repository.get(id))
                .ok_or_else(|| usage("ticket not found"))?;
            output::ticket(ticket, args.json)?;
        }
        "ls" => output::tickets(
            &repository.list(args.status.as_deref(), args.ticket_type.as_deref()),
            args.json,
        )?,
        "ready" => output::tickets(
            &repository.ready(args.status.as_deref(), args.ticket_type.as_deref()),
            args.json,
        )?,
        "graph" => graph::run(&repository, args.id.as_deref(), args.json)?,
        "tree" => {
            if let Some(id) = args.id {
                let tree = repository
                    .tree(&id)
                    .ok_or_else(|| usage("ticket not found"))?;
                output::tree(&tree, args.json)?;
            } else {
                output::trees(&repository.roots(), args.json)?;
            }
        }
        _ => return Err(usage("unknown command").into()),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            match output::error(&error) {
                Ok(()) => {}
                Err(_write_error) => return ExitCode::from(2),
            }
            ExitCode::from(2)
        }
    }
}
