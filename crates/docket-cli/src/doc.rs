use crate::{CliError, output, usage};
use docket_core::doc::{build_path, note_path};
use std::{env, io::Write as _};

pub(super) fn show(words: &[&str]) -> Result<(), CliError> {
    let ["loop", ticket] = words else {
        return Err(usage("expected doc show loop <ticket-id>").into());
    };
    let record = docket_core::doc::read_loop(&env::current_dir()?, ticket)?;
    output::json(&record).map_err(CliError::Stdout)
}

pub(super) fn takeover(root: &std::path::Path, words: &[&str]) -> Result<(), CliError> {
    let [ticket] = words else {
        return Err(usage("expected doc takeover <ticket-id>").into());
    };
    let address = match env::var("HC_TERMINAL_ID") {
        Ok(address) if !address.is_empty() => address,
        _ => {
            return Err(usage(
                "doc takeover requires HC_TERMINAL_ID: run it in the coordinator terminal",
            )
            .into());
        }
    };
    let snapshot = docket_core::herdr::snapshot()?;
    if !snapshot.is_live_coordinator(&address) {
        return Err(usage("doc takeover must run in a live coordinator terminal").into());
    }
    let main = docket_core::Repository::main_checkout(root)?;
    let repo = docket_core::Repository::load(&main)?;
    if repo
        .get(ticket)
        .is_none_or(|t| t.status() != docket_core::Status::InProgress)
    {
        return Err(usage("doc takeover needs an in_progress ticket").into());
    }
    docket_core::doc::take_over(&main, ticket, &address)?;
    writeln!(std::io::stdout().lock(), "Took over {ticket}")?;
    Ok(())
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
        [kind, id] => {
            // Briefs start builds and design rounds; plans start specs and wayfinding.
            if matches!(*kind, "brief" | "plan")
                && let Some(drawn) = docket_core::question::review::document_holder(&cwd, id)?
            {
                return Err(usage(&docket_core::question::review::drawn_refusal(
                    id,
                    &drawn,
                    "Briefs and design rounds",
                ))
                .into());
            }
            build_path(&cwd, kind, id, next)?
        }
        _ => {
            return Err(usage(
                "expected doc path <kind> <ticket-id> [--next] or doc path note <kind> <slug>",
            )
            .into());
        }
    };
    output::path(&path, json).map_err(CliError::Stdout)
}
