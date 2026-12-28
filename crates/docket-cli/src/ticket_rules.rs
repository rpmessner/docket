use crate::{CliError, args::Args, output, usage};
use docket_core::{
    Repository,
    rules::exception::{Actor, Exception, Field},
    settings::{
        Direction,
        store::{RuleChange, Store},
    },
};
use serde::Serialize;
use std::{
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

#[derive(Serialize)]
struct Report<'a> {
    version: u8,
    project: &'a str,
    ticket: &'a str,
    exceptions: &'a [Exception],
}

pub(super) fn run(root: &Path, args: &Args<'_>) -> Result<ExitCode, CliError> {
    let (id, argument) = match (args.cmd.path, args.words.as_slice()) {
        ("ticket-rules show", [id]) => (*id, None),
        ("ticket-rules set" | "ticket-rules clear", [id, arg]) => (*id, Some(*arg)),
        _ => return Err(usage("wrong number of arguments").into()),
    };
    let main = Repository::main_checkout(root)?;
    let repo = Repository::load(&main)?;
    let ticket = repo.get(id).ok_or_else(|| usage("ticket not found"))?;
    let store = Store::following(&main)
        .ok_or_else(|| usage("This project does not follow project settings."))?;
    let invalid = |error: docket_core::settings::Error| usage(&error.to_string());
    let rules = if let Some(argument) = argument {
        let change = if args.cmd.path == "ticket-rules clear" {
            RuleChange::Clear(Field::parse(argument).ok_or_else(|| usage("unknown ticket rule"))?)
        } else {
            let (key, value) = argument
                .split_once('=')
                .ok_or_else(|| usage("use setting=value"))?;
            let choice = Field::parse(key)
                .and_then(|field| {
                    field
                        .options()
                        .into_iter()
                        .find(|choice| choice.word() == value)
                })
                .ok_or_else(|| usage("unknown ticket rule or value"))?;
            RuleChange::Set(choice)
        };
        let by = if args.options.contains_key("--owner") {
            Actor::Owner
        } else {
            Actor::Agent
        };
        let now = jiff::Timestamp::now();
        let preview = store
            .preview_ticket_rule(&ticket.id, change, by, now)
            .map_err(invalid)?;
        store.save_ticket_rule(&preview, now).map_err(invalid)?
    } else {
        store.ticket_rules(&ticket.id).map_err(invalid)?
    };
    let report = Report {
        version: 1,
        project: store.project(),
        ticket: &ticket.id,
        exceptions: rules.entries(),
    };
    if args.json {
        output::json(&report).map_err(CliError::Stdout)?;
    } else {
        text(&report).map_err(CliError::Stdout)?;
    }
    Ok(ExitCode::SUCCESS)
}

fn text(report: &Report<'_>) -> io::Result<()> {
    let mut out = io::stdout().lock();
    if report.exceptions.is_empty() {
        return writeln!(
            out,
            "{} follows project settings. No ticket exceptions.",
            report.ticket
        );
    }
    for exception in report.exceptions {
        let choice = exception.choice;
        let direction = match exception.direction {
            Direction::Stricter => "stricter",
            Direction::Looser => "looser",
        };
        let actor = match exception.by {
            Actor::Agent => "an agent",
            Actor::Owner => "the owner",
        };
        writeln!(
            out,
            "{}: {}={} ({direction}; set by {actor})",
            report.ticket,
            choice.field().key(),
            choice.word()
        )?;
    }
    Ok(())
}
