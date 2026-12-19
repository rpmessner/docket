mod close;
mod dep;
mod new;
mod note;
mod reopen;
mod stage;
mod update;

use crate::{CliError, args::Args, output, usage};
use docket_core::{Repository, Ticket};
use std::{
    collections::BTreeMap,
    io::{self, Write as _},
    path::Path,
};

type Options<'a> = BTreeMap<&'a str, &'a str>;

// Go records are shared, but only the checkout being edited gets status changes.
pub(super) fn checkout(args: &Args<'_>, input: &[String]) -> Result<std::path::PathBuf, CliError> {
    let root = Repository::discover(&std::env::current_dir()?)?;
    let owner = args.options.contains_key("--owner");
    let needs_main = match args.cmd.path {
        "go" | "triage" => owner,
        "check" => owner && args.options.contains_key("--clean-go"),
        "park-unmarked" => true,
        _ => false,
    };
    if needs_main {
        let main = Repository::main_checkout(&root)?;
        if main != root {
            let command = input
                .iter()
                .map(|arg| shell_word(arg))
                .collect::<Vec<_>>()
                .join(" ");
            return Err(usage(&format!(
                "Run this in the main checkout ({}): docket {command}",
                main.display()
            ))
            .into());
        }
    }
    Ok(root)
}

fn shell_word(arg: &str) -> String {
    if !arg.is_empty()
        && arg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_./:=-".contains(&b))
    {
        arg.to_owned()
    } else {
        format!("'{}'", arg.replace('\'', "'\"'\"'"))
    }
}

pub(super) fn run(root: &Path, mut args: Args<'_>) -> Result<(), CliError> {
    if args.cmd.path == "new"
        && let Some(quote) = args.options.remove("--owner-request")
    {
        let ticket = Repository::file_request(root, quote, |repo| {
            new::create(repo, &args.words, args.options)
        })?;
        return output::ticket(&ticket, args.json).map_err(CliError::Stdout);
    }
    if args.cmd.path == "new"
        && let Some(source) = args
            .options
            .get("--discovered-from")
            .and_then(|value| update::nullable(value))
        && let Ok(store) = docket_core::question::Questions::open(root)
    {
        let questions = store.list()?;
        if docket_core::question::review::waiting_review(&questions, &source).is_some() {
            return Err(usage(&docket_core::question::review::refusal(&source)).into());
        }
    }
    if matches!(args.cmd.path, "park" | "unpark") {
        use docket_core::coordinator::parking::{self, Event};
        if !args.options.contains_key("--owner") {
            return Err(
                usage("Only the owner may park or bring back projects. Use --owner.").into(),
            );
        }
        let park = args.cmd.path == "park";
        let change = parking::change(
            &docket_platform::window_config()?,
            root,
            if park { Event::Park } else { Event::BringBack },
        )?;
        if change.unparked {
            let route = change.config.resolve(root, &docket_core::herdr::snapshot());
            drop(docket_core::question::delivery::Wake::Unparked(change.project()).attempt(&route));
        }
        return if args.json {
            output::json(&park)
        } else if park {
            writeln!(io::stdout().lock(), "Project parked")
        } else {
            writeln!(io::stdout().lock(), "Project active")
        }
        .map_err(CliError::Stdout);
    }
    if let ("note", [id, text]) = (args.cmd.path, args.words.as_slice()) {
        let ticket = Repository::note(root, id, &note::actor(&args.options)?, text)?;
        return output::ticket(&ticket, args.json).map_err(CliError::Stdout);
    }
    if args.cmd.path == "park-unmarked" {
        return output::json(&Repository::park_unmarked(root)?).map_err(CliError::Stdout);
    }
    if !matches!(args.cmd.path, "init" | "repo request" | "repo withdraw") {
        return change(root, args);
    }
    let options = args.options;
    if matches!(args.cmd.path, "repo request" | "repo withdraw") {
        let withdraw = args.cmd.path == "repo withdraw";
        let main = docket_core::onboarding::submit(root, withdraw)?;
        if !withdraw {
            let name = main
                .file_name()
                .unwrap_or(main.as_os_str())
                .to_string_lossy();
            let next = format!(
                "The owner sees 'Review {name}' in the docket window, right of the machine tabs on the Local tab. Check with docket repo status."
            );
            return output::repo_status("Requested", Some(&next), args.json)
                .map_err(CliError::Stdout);
        }
        return if args.json {
            output::json(&"Withdrawn")
        } else {
            writeln!(io::stdout().lock(), "Withdrawn")
        }
        .map_err(CliError::Stdout);
    }
    if options.contains_key("--adopt") {
        if options.contains_key("--prefix") {
            return Err(usage("choose --adopt or --prefix").into());
        }
        let prefix = Repository::adopt(root)?;
        let next = "Run docket check, then docket repo request.";
        return if args.json {
            #[derive(serde::Serialize)]
            struct Adopted {
                prefix: String,
                next: &'static str,
            }
            output::json(&Adopted { prefix, next })
        } else {
            writeln!(
                io::stdout().lock(),
                "Created docket.toml (prefix {prefix}). {next}"
            )
        }
        .map_err(CliError::Stdout);
    }
    let prefix = options.get("--prefix").copied().unwrap_or("app");
    Repository::init(root, prefix)?;
    output::initialized(prefix, args.json).map_err(CliError::Stdout)
}
fn list_holds(
    repo: &Repository,
    holds: &BTreeMap<String, docket_core::pickup::Hold>,
) -> Result<(), CliError> {
    #[derive(serde::Serialize)]
    struct Listed<'a> {
        #[serde(flatten)]
        hold: &'a docket_core::pickup::Hold,
        #[serde(skip_serializing_if = "Option::is_none")]
        other_open_ask: Option<&'a String>,
    }
    let others = repo.other_open_asks(holds)?;
    let rows: BTreeMap<_, _> = holds
        .iter()
        .map(|(id, hold)| {
            (
                id,
                Listed {
                    hold,
                    other_open_ask: others.get(id),
                },
            )
        })
        .collect();
    output::json(&rows).map_err(CliError::Stdout)
}
fn hold_or_release(root: &Path, args: &Args<'_>) -> Result<(), CliError> {
    let options = &args.options;
    let repo = Repository::load(root)?;
    if args.cmd.path == "hold" && options.contains_key("--list") {
        if !args.words.is_empty() || options.len() != 1 {
            return Err(usage("use hold --list without a ticket or reason").into());
        }
        let holds = repo.active_holds(&docket_core::coordinator::Config::read()?.repos)?;
        return list_holds(&repo, &holds);
    }
    let [id] = args.words.as_slice() else {
        return Err(usage("give one ticket id").into());
    };
    if args.cmd.path == "release" {
        repo.release(id)?;
        return output::json(id).map_err(CliError::Stdout);
    }
    let reason = options
        .get("--reason")
        .ok_or_else(|| usage("hold requires --reason"))?;
    let by = std::env::var("HC_TERMINAL_ID")
        .map_err(|_missing| usage("run hold in a Herdr terminal"))?;
    let target = options.get("--waits-on").copied().unwrap_or("rescope");
    if target == "owner" {
        crate::pull::wording::check_instruction(reason, None)?;
    }
    let command = options.get("--recheck").map(|s| (*s).to_owned());
    let reset_at = options.get("--reset-at").map(|s| (*s).to_owned());
    let recheck = (command.is_some() || reset_at.is_some())
        .then_some(docket_core::pickup::Recheck { command, reset_at });
    let hold = repo.hold_with_recheck(
        id,
        reason,
        target,
        &by,
        recheck,
        &docket_core::coordinator::Config::read()?.repos,
    )?;
    output::json(&hold).map_err(CliError::Stdout)
}

fn change(root: &Path, args: Args<'_>) -> Result<(), CliError> {
    let options = args.options;
    if matches!(args.cmd.path, "hold" | "release") {
        return hold_or_release(root, &Args { options, ..args });
    }
    if args.cmd.path == "go" {
        let role = options
            .contains_key("--owner")
            .then_some(docket_core::Role::Owner);
        if options.contains_key("--migrate") {
            let files = Repository::migrate_go(root, role)?;
            if args.json {
                return output::json(&files).map_err(CliError::Stdout);
            }
            for file in files {
                output::path(Path::new(&file), false).map_err(CliError::Stdout)?;
            }
            return Ok(());
        }
        let [id] = args.words.as_slice() else {
            return Err(usage("give one ticket id").into());
        };
        let mut repo = Repository::load(root)?;
        repo.edit_go(id, !options.contains_key("--clear"), role)?;
        return output::ticket(&existing(&repo, id)?, args.json).map_err(CliError::Stdout);
    }
    let mut removed = None;
    let mut finished = None;
    let ticket = Repository::write(root, |repo| match (args.cmd.path, args.words.as_slice()) {
        ("close", [id]) => {
            finished = repo
                .epic_finished_by(id)
                .map(|(epic, count)| docket_core::check::finished_notice(epic, count));
            close::edit(existing(repo, id)?, &options)
        }
        ("dep add", [id, blocker]) => dep::edit(existing(repo, id)?, "add", blocker),
        ("dep rm", [id, blocker]) => {
            let ticket = existing(repo, id)?;
            removed = ticket.foreign_blockers.get(*blocker).cloned();
            dep::edit(ticket, "rm", blocker)
        }
        ("reopen", [id]) => Ok(reopen::edit(existing(repo, id)?)),
        ("stage", [id, name]) => stage::edit(repo, id, Some(name)),
        ("stage", [id]) if options.contains_key("--clear") => stage::edit(repo, id, None),
        ("new", args) => new::create(repo, args, options),
        ("update", [id]) => update::apply(existing(repo, id)?, options),
        _ => Err(usage("invalid write arguments")),
    })?;
    if args.json
        && let Some(removed_blocker) = removed
    {
        #[derive(serde::Serialize)]
        struct Removal {
            #[serde(flatten)]
            ticket: Ticket,
            removed_blocker: docket_core::ForeignBlocker,
        }
        return output::json(&Removal {
            ticket,
            removed_blocker,
        })
        .map_err(CliError::Stdout);
    }
    if let Some(notice) = finished {
        writeln!(io::stderr().lock(), "{notice}")?;
    }
    output::ticket(&ticket, args.json).map_err(CliError::Stdout)
}

fn existing(repo: &Repository, id: &str) -> io::Result<Ticket> {
    repo.get(id)
        .cloned()
        .ok_or_else(|| usage("ticket not found"))
}
