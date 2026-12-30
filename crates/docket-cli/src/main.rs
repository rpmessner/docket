mod ages;
mod args;
mod board_events;
mod capacity;
mod catalog;
mod check;
mod checkins;
mod column_preview;
mod connect;
mod consumer_contract;
mod doc;
mod graph;
mod guard;
mod help;
mod inbox;
mod install_receipt;
mod instruction;
mod message;
mod model_defaults;
mod output;
mod parked_hold;
mod pull;
mod question;
mod registry;
mod remote;
mod rules;
mod settings;
mod slots;
mod stalled;
mod steps;
mod ticket_rules;
mod ticket_state;
mod ui;
mod wait_report;
mod work_branch;
mod write;

use args::{Args, Request};
use catalog::Job;
use docket_core::{Repository, RepositoryError, consumer_contract::RefusalCode};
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
    /// A filing the one-ask rule refused. Printed as is, with its own exit code,
    /// the way dispatch's `ask.py` does.
    Refused {
        message: String,
        exit: u8,
        reason: RefusalCode,
    },
}
impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) | Self::Stdout(error) => error.fmt(f),
            Self::Repository(error) => error.fmt(f),
            Self::Refused { message, .. } => f.write_str(message),
        }
    }
}
impl CliError {
    fn refusal_code(&self) -> RefusalCode {
        match self {
            Self::Io(error) | Self::Repository(RepositoryError::Io { source: error, .. }) => {
                RefusalCode::from_error(error)
            }
            Self::Refused { reason, .. } => *reason,
            Self::Stdout(_) | Self::Repository(_) => RefusalCode::DocketFailed,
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
    RefusalCode::InvalidArguments.error(io::ErrorKind::InvalidInput, message)
}

fn refusal(code: RefusalCode, message: impl Into<String>) -> io::Error {
    code.error(io::ErrorKind::Other, message)
}

fn emit_refusal(code: RefusalCode, message: &impl fmt::Display) {
    #[derive(serde::Serialize)]
    struct Report {
        code: RefusalCode,
        message: String,
    }
    drop(output::json(&Report {
        code,
        message: message.to_string(),
    }));
}

fn updater_command(input: &[String]) -> io::Result<bool> {
    if let [group, verb, alias, format] = input
        && group == "updater"
        && verb == "check-in-forget"
        && format == "--json"
    {
        checkins::forget(alias)?;
        return Ok(true);
    }
    let [group, verb, format] = input else {
        return Ok(false);
    };
    if group != "updater" || format != "--json" {
        return Ok(false);
    }
    match verb.as_str() {
        "table" => output::updater_table()?,
        "schedule-table" => output::updater_schedule_table()?,
        "check-in-table" => output::updater_checkin_table()?,
        "identity" => output::updater_identity()?,
        "check-in" => checkins::record()?,
        "check-ins" => checkins::list()?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn require_config() -> io::Result<()> {
    let path = docket_platform::window_config()?;
    if !path.try_exists()? {
        return Err(refusal(
            RefusalCode::DocketFailed,
            format!(
                "No docket config at {}. As the owner, run docket repo add --owner in a checkout on this machine.",
                path.display()
            ),
        ));
    }
    Ok(())
}

/// Warns when the running window is older than this CLI. Commands that already
/// reach the window skip the probe: a second request is not a free check.
/// Review routing runs offline; the foreground inbox owns its whole terminal.
fn warns_about_window(path: &str) -> bool {
    !matches!(
        path,
        "ui" | "inbox"
            | "repo review-routing"
            | "contract"
            | "ticket-state"
            | "column preview"
            | "connect"
            | "connect end"
    ) && !path.starts_with("ui ")
}

fn needs_window(args: &Args<'_>) -> bool {
    matches!(
        args.cmd.path,
        "question new" | "step create" | "instruction abandon"
    ) || (args.cmd.path == "hold" && !args.options.contains_key("--list"))
}

fn agy_session_hook(input: &[String]) -> io::Result<bool> {
    use docket_core::herdr::{agy_coordinator, owner_chat};
    let [name] = input else {
        return Ok(false);
    };
    match name.as_str() {
        agy_coordinator::SESSION_HOOK => agy_coordinator::record_session(io::stdin().lock())?,
        owner_chat::SESSION_HOOK => owner_chat::record_session(io::stdin().lock())?,
        _ => return Ok(false),
    }
    io::stdout().lock().write_all(b"{}\n")?;
    Ok(true)
}

fn run(json_errors: &mut bool) -> Result<ExitCode, CliError> {
    let mut input = env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_arg| help::error(None, &"arguments must be valid UTF-8"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if docket_platform::launcher::defaults_to_ui(&input) {
        input.push(String::from("ui"));
    } else if input.is_empty() {
        require_config()?;
    }
    if let [group, args @ ..] = input.as_slice()
        && group == "install-receipt"
    {
        install_receipt::run(args)?;
        return Ok(ExitCode::SUCCESS);
    }
    if agy_session_hook(&input)? {
        return Ok(ExitCode::SUCCESS);
    }
    if updater_command(&input)? {
        return Ok(ExitCode::SUCCESS);
    }
    if input == ["guard", "paths", "--json"] {
        guard::paths()?;
        return Ok(ExitCode::SUCCESS);
    }
    if let [group, verb, url, format] = input.as_slice()
        && group == "pull"
        && verb == "checkout"
        && format == "--json"
    {
        pull::checkout(url).map_err(CliError::Stdout)?;
        return Ok(ExitCode::SUCCESS);
    }
    if let [_, verb, ..] = input.as_slice()
        && (input == ["remote", "snapshot", "--json"]
            || input == [remote::GROUP, remote::ACT, args::OWNER, "--json"]
            || input == ["remote", "notify", "--json"]
            || input == ["remote", "retire", "--json"]
            || input == ["remote", "pair", "--json"])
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
            *json_errors = args.explicit_json && !matches!(cmd.job, Job::Window | Job::Inbox);
            let needs_window = needs_window(&args);
            let needs_setup = matches!(cmd.job, Job::Questions | Job::Documents)
                || matches!(cmd.path, "repo request" | "new")
                || cmd.path.starts_with("step ")
                || (cmd.path == "init" && !args.options.contains_key("--adopt"))
                || (matches!(cmd.path, "build-limit" | "capacity set")
                    && args.options.contains_key("--repo")
                    && args.options.contains_key("--owner"));
            let warn = warns_about_window(cmd.path);
            let result = dispatch(args, &input);
            if warn {
                output::revision_warning();
            }
            if let Err(CliError::Repository(error)) = &result
                && let Some(problem) = error.incomplete()
            {
                output::repair(cmd.path, problem, &mut io::stderr().lock())?;
                if *json_errors {
                    emit_refusal(RefusalCode::DocketFailed, error);
                }
                return Ok(ExitCode::from(2));
            }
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
            return result.map_err(|error| command_error(cmd, needs_setup, error));
        }
    }
    .map_err(CliError::Stdout)?;
    Ok(ExitCode::SUCCESS)
}
fn command_error(cmd: &catalog::Command, needs_setup: bool, error: CliError) -> CliError {
    match error {
        CliError::Stdout(_) | CliError::Refused { .. } => error,
        CliError::Io(_) | CliError::Repository(_) => {
            if needs_setup
                && env::current_dir().is_ok_and(|cwd| {
                    Repository::discover(&cwd).is_ok_and(|root| {
                        root.join("tickets").is_dir() && !root.join("docket.toml").exists()
                    })
                })
            {
                return refusal(RefusalCode::DocketFailed, "run docket init --adopt").into();
            }
            error
                .refusal_code()
                .error(
                    io::ErrorKind::InvalidInput,
                    help::diagnostic(Some(cmd), &error),
                )
                .into()
        }
    }
}

/// After a command that can give Go or change ticket text, score what is due
/// for an opted-in project. Go has already succeeded; scoring never fails it.
fn dispatch(args: Args<'_>, input: &[String]) -> Result<ExitCode, CliError> {
    if args.cmd.path.starts_with("ticket-rules ") {
        return ticket_rules::run(&write::checkout(&args, input)?, &args);
    }
    if args.cmd.path == "pull record-gate" {
        pull::record_gate(&write::checkout(&args, input)?, &args)?;
        return Ok(ExitCode::SUCCESS);
    }
    let scores = matches!(args.cmd.path, "go" | "update" | "new" | "triage" | "check")
        && !args.options.contains_key("--migrate")
        && !args.options.contains_key("--clear");
    let go_queue = args.cmd.path == "ready" && args.options.contains_key("--go");
    let code = command(args, input)?;
    if go_queue && code == ExitCode::SUCCESS {
        consumer_contract::warn_once();
    }
    if scores && let Ok(root) = Repository::discover(&env::current_dir()?) {
        docket_core::jev::after_write(&root);
    }
    Ok(code)
}

fn command(args: Args<'_>, input: &[String]) -> Result<ExitCode, CliError> {
    let checkout = || write::checkout(&args, input);
    let json = args.json;
    match args.cmd.job {
        Job::Questions => {
            let words: Vec<_> = args.words.into_iter().map(str::to_owned).collect();
            return question::run(args.cmd.path, &words, json);
        }
        Job::Documents if args.cmd.path == "doc show" => doc::show(&args.words)?,
        Job::Documents => doc::run(&args.words, args.options.contains_key("--next"), json)?,
        Job::Inbox if json => return Err(usage("docket inbox does not support --json").into()),
        Job::Inbox => inbox::run()?,
        Job::Connect => connect::command(&args).map_err(CliError::Stdout)?,
        Job::Write if args.cmd.path == "connect end" => connect::end(&args)?,
        Job::Window => ui::run(&args)?,
        Job::Read | Job::Write if args.cmd.path.starts_with("instruction ") => {
            instruction::run(&checkout()?, &args)?;
        }
        Job::Read | Job::Write if args.cmd.path.starts_with("model-defaults ") => {
            return model_defaults::run(&args);
        }
        Job::Read | Job::Write if args.cmd.path.starts_with("settings") => {
            return settings::run(&write::checkout(&args, input)?, &args);
        }
        Job::Write if args.cmd.path.starts_with("message ") => message::run(&args)?,
        Job::Write if args.cmd.path.starts_with("step ") => steps::run(&args)?,
        Job::Write if args.cmd.path == "registry adopt" => registry::adopt(json)?,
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
        Job::Write if args.cmd.path == "pull unpair" => {
            pull::unpair(&args)?;
        }
        Job::Write if args.cmd.path == "column switch" => {
            column_preview::switch(&checkout()?, &args)?;
        }
        Job::Write if matches!(args.cmd.path, "column wait" | "column clear") => {
            board_events::command::run(&checkout()?, &args)?;
        }
        Job::Write if args.cmd.path == "triage" => {
            let root = checkout()?;
            if Repository::load(&root)?.board_active() {
                return Err(usage("this project uses the board; move the card instead").into());
            }
            ages::triage(&root, &args)?;
        }
        Job::Write if matches!(args.cmd.path, "build-limit" | "capacity set") => {
            capacity::set(&args)?;
        }
        Job::Write if args.cmd.path == "capacity order" => capacity::order(&args)?,
        Job::Write if args.cmd.path.starts_with("slot ") => capacity::slot(&args)?,
        Job::Write if args.cmd.path == "work-branch" => work_branch::set(&args)?,
        Job::Write if args.cmd.path == "doc takeover" => doc::takeover(&checkout()?, &args.words)?,
        Job::Write if args.cmd.path == "repo add" => return check::run(&checkout()?, &args),
        Job::Write => write::run(&checkout()?, args)?,
        Job::Read if args.cmd.path == "pull sent-back" => {
            let records = docket_core::pull::sent_back::list(args.words.first().copied())?;
            if json {
                output::json(&records).map_err(CliError::Stdout)?;
            } else {
                let mut out = io::stdout().lock();
                for record in records {
                    output::sent_back(&mut out, record).map_err(CliError::Stdout)?;
                }
            }
        }
        Job::Read if matches!(args.cmd.path, "pull verify-design" | "pull check-body") => {
            return pull::verify(&args.words, json);
        }
        Job::Read if args.cmd.path == "pull pair" => {
            return pull::pair(&args);
        }
        Job::Read if args.cmd.path == "pull show" => {
            let url = args
                .words
                .first()
                .ok_or_else(|| usage("missing pull URL"))?;
            return pull::show(url, json);
        }
        Job::Read if args.cmd.path == "check" => {
            return check::run(&checkout()?, &args);
        }
        Job::Read if args.cmd.path == "repo review-routing" => review_routing(json)?,
        Job::Read if args.cmd.path == "repo rules" => return rules::run(&args),
        Job::Read if args.cmd.path == "coordinator" => coordinator(json)?,
        Job::Read if args.cmd.path == "contract" => {
            if !json {
                return Err(usage("use docket contract --json").into());
            }
            consumer_contract::print().map_err(CliError::Stdout)?;
        }
        // Reads the machine's history only, so it works outside any repository.
        Job::Read if args.cmd.path == "capacity report" => {
            return wait_report::read(&args).map(|()| ExitCode::SUCCESS);
        }
        Job::Read if args.cmd.path == "column preview" => column_preview::run(&checkout()?, json)?,
        Job::Read if args.cmd.path == "ticket-state" => {
            ticket_state::run(args.options.contains_key("--all-projects"), json)?;
        }
        Job::Read => read(&args)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn coordinator(json: bool) -> Result<(), CliError> {
    require_config()?;
    let config = docket_core::coordinator::Config::read()?;
    let snapshot = docket_core::herdr::window_snapshot();
    let routes = config.routes(&snapshot);
    if json {
        #[derive(serde::Serialize)]
        #[serde(untagged)]
        enum GlobalReport {
            Observed(docket_core::coordinator::global::Global),
            Unavailable(docket_core::coordinator::Route),
        }
        #[derive(serde::Serialize)]
        struct Report {
            global: GlobalReport,
            #[serde(flatten)]
            repos: std::collections::BTreeMap<std::path::PathBuf, docket_core::coordinator::Route>,
        }
        output::json(&Report {
            global: match docket_core::herdr::missing_client(&snapshot) {
                Some(reason) => {
                    GlobalReport::Unavailable(docket_core::coordinator::Route::Unreachable {
                        reason,
                    })
                }
                None => GlobalReport::Observed(config.global(&snapshot)),
            },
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

fn queue_scope<'a>(args: &Args<'a>, repo: &Repository) -> io::Result<Option<&'a str>> {
    let scope = args.options.get("--scope").copied();
    if let Some(id) = scope {
        if args.cmd.path == "ready" && !args.options.contains_key("--go") {
            return Err(usage("--scope requires --go"));
        }
        if id != "repo" && repo.initiative(id) != Some(id) {
            return Err(usage("--scope requires a top-level epic ID or repo"));
        }
    }
    Ok(scope)
}

fn review_routing(json: bool) -> Result<(), CliError> {
    let root = Repository::discover(&env::current_dir()?)?;
    let routing = docket_core::pull::receipt::review_routing(&root);
    if json {
        return output::json(&routing).map_err(CliError::Stdout);
    }
    let review = match routing.needs_review {
        Some(true) => "required",
        Some(false) => "not required",
        None => "unknown",
    };
    writeln!(
        io::stdout().lock(),
        "Project type: {}\nReview: {review}",
        routing.project_type.as_deref().unwrap_or("unknown")
    )
    .map_err(CliError::Stdout)
}

fn read(args: &Args<'_>) -> Result<(), CliError> {
    let root = Repository::discover(&env::current_dir()?)?;
    if args.cmd.path == "branch" {
        return work_branch::show(&root, args.json);
    }
    if args.cmd.path == "repo status" {
        use docket_core::onboarding::{State, status};
        let state = status(&root)?;
        let next = (state == Some(State::Declined))
            .then_some("The owner can still add this repo by hand.");
        let label = state.map_or_else(|| "none".to_owned(), |s| format!("{s:?}"));
        return output::repo_status(&label, next, args.json).map_err(CliError::Stdout);
    }
    let repository = Repository::load(&root)?;
    if repository.board_active()
        && args.cmd.path == "ready"
        && ["--go", "--unmarked", "--unclaimed"]
            .iter()
            .any(|flag| args.options.contains_key(flag))
    {
        return Err(
            usage("this project uses the board; use docket ready or docket capacity").into(),
        );
    }
    let id = args.words.first().copied();
    let status = args.options.get("--status").copied();
    let ticket_type = args.options.get("--type").copied();
    let scope = queue_scope(args, &repository)?;
    match args.cmd.path {
        "capacity" => return capacity::read(&repository, args.json),
        "stalled" => return stalled::read(&repository, args.json, scope),
        "show" => {
            let ticket = id
                .and_then(|id| repository.get(id))
                .ok_or_else(|| refusal(RefusalCode::NotFound, "ticket not found"))?;
            output::show(&repository, ticket, args.json)
        }
        "ages" => return ages::run(&repository, args),
        "ls" if args.options.contains_key("--ages") => return ages::run(&repository, args),
        "ls" | "ready" => output::tickets(
            &repository,
            status,
            ticket_type,
            scope,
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
                    .ok_or_else(|| refusal(RefusalCode::NotFound, "ticket not found"))?;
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
    // A parse failure can occur before the parser reaches a trailing --json.
    // Once parsed, honor only a flag, not an option value or a literal word.
    let mut json_errors = env::args_os()
        .skip(1)
        .take_while(|arg| arg != "--")
        .any(|arg| arg == "--json");
    match run(&mut json_errors) {
        Ok(code) => code,
        Err(CliError::Stdout(error)) if error.kind() == io::ErrorKind::BrokenPipe => {
            ExitCode::SUCCESS
        }
        Err(CliError::Refused {
            message,
            exit,
            reason,
        }) => {
            if json_errors {
                emit_refusal(reason, &message);
            }
            match writeln!(io::stderr().lock(), "{message}") {
                Ok(()) | Err(_) => {}
            }
            ExitCode::from(exit)
        }
        Err(error) => {
            if json_errors && !matches!(error, CliError::Stdout(_)) {
                emit_refusal(error.refusal_code(), &error);
            }
            match output::error(&error) {
                Ok(()) => {}
                Err(_write_error) => return ExitCode::from(2),
            }
            ExitCode::from(2)
        }
    }
}
