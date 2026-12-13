use crate::{CliError, output, usage};
use docket_core::doc::{build_path, note_path};
use std::{env, process::Command};

pub(super) fn run(args: &[String], json: bool) -> Result<(), CliError> {
    let cwd = env::current_dir()?;
    let words: Vec<_> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| *arg != "--next")
        .collect();
    let next = words.len() != args.len();
    let path = match words.as_slice() {
        ["path", "note", kind, slug] if !next => {
            let date = Command::new("date").arg("+%F").output()?;
            if !date.status.success() {
                return Err(usage("cannot read local date").into());
            }
            note_path(
                &cwd,
                std::str::from_utf8(&date.stdout)
                    .map_err(|e| usage(&e.to_string()))?
                    .trim(),
                kind,
                slug,
            )?
        }
        ["path", kind, id] => build_path(&cwd, kind, id, next)?,
        _ => {
            return Err(usage(
                "expected doc path <kind> <ticket-id> [--next] or doc path note <kind> <slug>",
            )
            .into());
        }
    };
    Ok(output::path(&path, json)?)
}
