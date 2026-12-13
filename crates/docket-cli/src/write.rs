mod close;
mod dep;
mod new;
mod note;
mod reopen;
mod stage;
mod update;

use crate::{CliError, output, usage};
use docket_core::{Repository, Ticket};
use std::{collections::BTreeMap, io, path::Path};

pub(super) const VERBS: &[&str] = &["close", "dep", "new", "note", "reopen", "stage", "update"];

type Options<'a> = BTreeMap<&'a str, &'a str>;

pub(super) fn run(
    root: &Path,
    verb: &str,
    args: &[String],
    mut json: bool,
) -> Result<(), CliError> {
    let mut options = Options::new();
    let mut positional = Vec::new();
    let mut clear = false;
    let mut args = args.iter().map(String::as_str);
    while let Some(arg) = args.next() {
        match arg {
            "--json" => json = true,
            "--" => {
                positional.extend(args);
                break;
            }
            "--clear" if verb == "stage" && !clear => clear = true,
            flag if flag.starts_with("--") => {
                let (key, value) = match flag.split_once('=') {
                    Some(pair) => pair,
                    None => (
                        flag,
                        args.next()
                            .filter(|v| !v.starts_with("--") || v.starts_with("---"))
                            .ok_or_else(|| usage("option needs a value"))?,
                    ),
                };
                if options.insert(key, value).is_some() {
                    return Err(usage("duplicate option").into());
                }
            }
            value => positional.push(value),
        }
    }
    let ticket = Repository::write(root, |repo| match (verb, positional.as_slice()) {
        ("close", [id]) => close::edit(existing(repo, id)?, &options),
        ("dep", [operation, id, blocker]) if options.is_empty() => {
            dep::edit(existing(repo, id)?, operation, blocker)
        }
        ("note", [id, text]) => note::edit(existing(repo, id)?, text, &options),
        ("reopen", [id]) if options.is_empty() => Ok(reopen::edit(existing(repo, id)?)),
        ("stage", [id, name]) if options.is_empty() && !clear => stage::edit(repo, id, Some(name)),
        ("stage", [id]) if options.is_empty() && clear => stage::edit(repo, id, None),
        ("new", args) if args.len() <= 1 => new::create(repo, args, options),
        ("update", [id]) => update::apply(existing(repo, id)?, options),
        _ => Err(usage("invalid write arguments")),
    })?;
    Ok(output::ticket(&ticket, json)?)
}

fn existing(repo: &Repository, id: &str) -> io::Result<Ticket> {
    repo.get(id)
        .cloned()
        .ok_or_else(|| usage("ticket not found"))
}
