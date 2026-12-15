use crate::{CliError, output, usage};
use docket_core::doc::{build_path, note_path};
use std::env;

pub(super) fn show(words: &[&str]) -> Result<(), CliError> {
    let ["loop", ticket] = words else {
        return Err(usage("expected doc show loop <ticket-id>").into());
    };
    let record = docket_core::doc::read_loop(&env::current_dir()?, ticket)?;
    output::json(&record).map_err(CliError::Stdout)
}

pub(super) fn run(words: &[&str], next: bool, json: bool) -> Result<(), CliError> {
    let cwd = env::current_dir()?;
    let path = match words {
        ["note", kind, slug] if !next => {
            let date =
                docket_platform::local_date()?.ok_or_else(|| usage("cannot read local date"))?;
            note_path(
                &cwd,
                std::str::from_utf8(&date)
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
