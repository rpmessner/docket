use crate::{CliError, output, usage};
use docket_core::doc::{build_path, note_path};
use std::{env, process::Command};

pub(super) fn run(words: &[&str], next: bool, json: bool) -> Result<(), CliError> {
    let cwd = env::current_dir()?;
    let path = match words {
        ["note", kind, slug] if !next => {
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
        [kind, id] => build_path(&cwd, kind, id, next)?,
        _ => {
            return Err(usage(
                "expected doc path <kind> <ticket-id> [--next] or doc path note <kind> <slug>",
            )
            .into());
        }
    };
    output::path(&path, json).map_err(CliError::Stdout)
}
