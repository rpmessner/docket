use crate::{CliError, output};
use docket_core::{Repository, check::check};
use std::{env, process::ExitCode};

pub(super) fn run(json: bool) -> Result<ExitCode, CliError> {
    let root = Repository::discover(&env::current_dir()?)?;
    let report = check(&root);
    output::check(&report, json)?;
    Ok(if report.valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}
