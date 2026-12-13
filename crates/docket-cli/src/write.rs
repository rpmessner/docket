mod stage;

use crate::{CliError, output, usage};
use docket_core::{Repository, Ticket};
use std::{io, path::Path};

pub(super) const VERBS: &[&str] = &["stage"];

pub(super) fn run(
    root: &Path,
    verb: &str,
    mut args: Vec<String>,
    json: bool,
) -> Result<(), CliError> {
    let json = json || args.iter().any(|arg| arg == "--json");
    args.retain(|arg| arg != "--json");
    let ticket = Repository::write(root, |repo| match verb {
        "stage" => stage::edit(repo, &args),
        _ => Err(usage("unknown command")),
    })?;
    Ok(output::ticket(&ticket, json)?)
}

fn existing(repo: &Repository, id: &str) -> io::Result<Ticket> {
    repo.get(id)
        .cloned()
        .ok_or_else(|| usage("ticket not found"))
}
