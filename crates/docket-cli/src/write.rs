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
    let ticket = Repository::write(root, |repo| match (args.cmd.path, args.words.as_slice()) {
        ("close", [id]) => close::edit(existing(repo, id)?, &options),
        ("dep add", [id, blocker]) => dep::edit(existing(repo, id)?, "add", blocker),
        ("dep rm", [id, blocker]) => dep::edit(existing(repo, id)?, "rm", blocker),
        ("note", [id, text]) => note::edit(existing(repo, id)?, text, &options),
        ("go", [id]) => {
            let mut ticket = existing(repo, id)?;
            ticket.set_go(
                !options.contains_key("--clear"),
                options
                    .contains_key("--owner")
                    .then_some(docket_core::Role::Owner),
            )?;
            Ok(ticket)
        }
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
