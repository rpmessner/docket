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

pub(super) fn checkout(args: &Args<'_>, input: &[String]) -> Result<std::path::PathBuf, CliError> {
    let root = Repository::discover(&std::env::current_dir()?)?;
    let owner = args.options.contains_key("--owner");
    let needs_main = match args.cmd.path {
        "check" => owner && args.options.contains_key("--clean-go"),
        "instruction abandon" | "instruction list" | "instruction outcome" => true,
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

#[derive(serde::Serialize)]
struct TypeChange<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    changed: bool,
}

fn set_project_type(root: &Path, kind: &str, args: &Args<'_>) -> Result<(), CliError> {
    if !args.options.contains_key("--owner") {
        return Err(usage("Only the owner may change a project's type. Use --owner.").into());
    }
    let main = Repository::main_checkout(root)?.canonicalize()?;
    let repos = docket_core::coordinator::Config::read()?.repos;
    let offered = docket_core::project_type::types(&repos);
    let dir = docket_platform::registry_dir()
        .ok_or_else(|| usage("Cannot find Docket's settings folder. Set DOCKET_CONFIG_DIR."))?;
    let changed = docket_core::project_type::set(&main, kind, &offered, &dir)?;
    if args.json {
        output::json(&TypeChange { kind, changed })
    } else if changed {
        writeln!(io::stdout().lock(), "Project type is now {kind}")
    } else {
        writeln!(io::stdout().lock(), "Project type was already {kind}")
    }
    .map_err(CliError::Stdout)
}

pub(super) fn run(root: &Path, args: Args<'_>) -> Result<(), CliError> {
    if let ("close" | "reopen", [id]) = (args.cmd.path, args.words.as_slice()) {
        crate::board_events::verify_manual_status(root, id, args.cmd.path == "close")?;
    }
    if let ("project-type", [kind]) = (args.cmd.path, args.words.as_slice()) {
        return set_project_type(root, kind, &args);
    }
    if let ("score", [id]) = (args.cmd.path, args.words.as_slice()) {
        return score(root, id, &args.options, args.json);
    }
    if let ("note", [id, text]) = (args.cmd.path, args.words.as_slice()) {
        let ticket = Repository::note(root, id, &note::actor(&args.options)?, text)?;
        return output::ticket(&ticket, args.json).map_err(CliError::Stdout);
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
                "The owner sees 'Review {name}' in the docket window's top bar. Check with docket repo status."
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
fn change(root: &Path, args: Args<'_>) -> Result<(), CliError> {
    let options = args.options;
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
        ("new", words) => new::create(repo, words, options, &args.pictures),
        ("attach", [id]) => {
            let mut ticket = existing(repo, id)?;
            docket_core::ticket_pictures::append(root, &mut ticket, &args.pictures)?;
            Ok(ticket)
        }
        ("update", [id]) => {
            if repo.board_active() && options.contains_key("--status") {
                return Err(usage("this project uses the board; move the card instead"));
            }
            let starts = options.get("--status").is_some_and(|v| *v == "in_progress");
            let mut ticket = update::apply(existing(repo, id)?, options)?;
            if starts && repo.record_started_alone(id)? {
                ticket.add_note("docket", "Started by settings, not by the owner's Go");
            }
            Ok(ticket)
        }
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
    if args.cmd.path == "close" {
        crate::board_events::complete(root, &ticket.id, false)?;
    } else if args.cmd.path == "reopen" {
        crate::board_events::reopen(root, &ticket.id)?;
    }
    if let Some(notice) = finished {
        writeln!(io::stderr().lock(), "{notice}")?;
    }
    if args.cmd.path == "new" {
        filed(&ticket, args.json)
    } else {
        output::ticket(&ticket, args.json).map_err(CliError::Stdout)
    }
}

fn filed(ticket: &Ticket, json: bool) -> Result<(), CliError> {
    use docket_core::{ticket_pictures, work_approval};
    if ticket_pictures::is_visual_bug(ticket, work_approval::check(ticket).visual.as_ref())
        && ticket_pictures::references(ticket).is_empty()
    {
        writeln!(
            io::stderr().lock(),
            "warning: This visual bug has no picture attached. Run docket attach {} --picture REF",
            ticket.id
        )?;
    }
    output::ticket(ticket, json).map_err(CliError::Stdout)
}

/// Show a ticket's stored Jev record, or set or clear its override.
fn score(root: &Path, id: &str, options: &Options<'_>, json: bool) -> Result<(), CliError> {
    use docket_core::jev::{self, JevScore, Model, Override, parse_size};
    #[derive(serde::Serialize)]
    struct Shown<'a> {
        id: &'a str,
        size: docket_core::slots::Size,
        model: Option<Model>,
        #[serde(flatten)]
        record: &'a JevScore,
    }
    let size = options.get("--size").map(|s| parse_size(s)).transpose();
    let model = options.get("--model").map(|s| Model::parse(s)).transpose();
    let (size, model) = (size.map_err(|e| usage(&e))?, model.map_err(|e| usage(&e))?);
    let reason = options.get("--reason").copied();
    let record = if options.contains_key("--clear") {
        if size.is_some() || model.is_some() || reason.is_some() {
            return Err(usage("use --clear alone").into());
        }
        jev::set_override(root, id, None)?
    } else if size.is_some() || model.is_some() || reason.is_some() {
        let reason = reason.ok_or_else(|| usage("an override requires --reason"))?;
        let by = std::env::var("HC_TERMINAL_ID")
            .map_err(|_missing| usage("run score overrides in a Herdr terminal"))?;
        let value = Override::new(size, model, reason, &by).map_err(|e| usage(&e))?;
        jev::set_override(root, id, Some(value))?
    } else {
        Repository::load(root)?
            .get(id)
            .ok_or_else(|| usage("ticket not found"))?;
        jev::load(root)?.remove(id).unwrap_or_default()
    };
    let shown = Shown {
        id,
        size: record.size(),
        model: record.model(),
        record: &record,
    };
    if json {
        return output::json(&shown).map_err(CliError::Stdout);
    }
    print_score(&mut io::stdout().lock(), id, &record).map_err(CliError::Stdout)
}

fn print_score(
    out: &mut impl io::Write,
    id: &str,
    record: &docket_core::jev::JevScore,
) -> io::Result<()> {
    use docket_core::jev::Model;
    writeln!(
        out,
        "{id}: ranks {}, {}.",
        record.size().as_str(),
        record.model().map_or("default builder", Model::as_str)
    )?;
    match &record.score {
        Some(s) => writeln!(
            out,
            "Jev {} at {}: size {} ({:.2}), model {} ({:.2}).",
            s.jev_model,
            s.at,
            s.size_pick.as_str(),
            s.size_confidence,
            s.model_pick.as_str(),
            s.model_confidence
        )?,
        None => writeln!(out, "No Jev score.")?,
    }
    if let Some(o) = &record.r#override {
        writeln!(out, "Override by {} at {}: {}", o.by, o.at, o.reason)?;
    }
    Ok(())
}

fn existing(repo: &Repository, id: &str) -> io::Result<Ticket> {
    repo.get(id)
        .cloned()
        .ok_or_else(|| crate::refusal(crate::RefusalCode::NotFound, "ticket not found"))
}
