mod close;
mod dep;
mod new;
mod note;
mod reopen;
mod stage;
mod update;

use crate::{CliError, args::Args, output, usage};
use docket_core::{Repository, Ticket};
use std::{collections::BTreeMap, io, path::Path};

type Options<'a> = BTreeMap<&'a str, &'a str>;

pub(super) fn run(root: &Path, args: Args<'_>) -> Result<(), CliError> {
    let options = args.options;
    if args.cmd.path == "init" {
        let prefix = options.get("--prefix").copied().unwrap_or("app");
        Repository::init(root, prefix)?;
        return output::initialized(prefix, args.json).map_err(CliError::Stdout);
    }
    if matches!(args.cmd.path, "hold" | "release") {
        let repo = Repository::load(root)?;
        if args.cmd.path == "hold" && options.contains_key("--list") {
            if !args.words.is_empty() || options.len() != 1 {
                return Err(usage("use hold --list without a ticket or reason").into());
            }
            let holds = repo.active_holds(&docket_core::coordinator::Config::read()?.repos)?;
            return output::json(&holds).map_err(CliError::Stdout);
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
        let hold = repo.hold(
            id,
            reason,
            target,
            &by,
            &docket_core::coordinator::Config::read()?.repos,
        )?;
        return output::json(&hold).map_err(CliError::Stdout);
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
    let ticket = Repository::write(root, |repo| match (args.cmd.path, args.words.as_slice()) {
        ("close", [id]) => close::edit(existing(repo, id)?, &options),
        ("dep add", [id, blocker]) => dep::edit(existing(repo, id)?, "add", blocker),
        ("dep rm", [id, blocker]) => dep::edit(existing(repo, id)?, "rm", blocker),
        ("note", [id, text]) => note::edit(existing(repo, id)?, text, &options),
        ("reopen", [id]) => Ok(reopen::edit(existing(repo, id)?)),
        ("stage", [id, name]) => stage::edit(repo, id, Some(name)),
        ("stage", [id]) if options.contains_key("--clear") => stage::edit(repo, id, None),
        ("new", args) => new::create(repo, args, options),
        ("update", [id]) => update::apply(existing(repo, id)?, options),
        _ => Err(usage("invalid write arguments")),
    })?;
    output::ticket(&ticket, args.json).map_err(CliError::Stdout)
}

fn existing(repo: &Repository, id: &str) -> io::Result<Ticket> {
    repo.get(id)
        .cloned()
        .ok_or_else(|| usage("ticket not found"))
}
