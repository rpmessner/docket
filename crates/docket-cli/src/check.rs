use crate::{CliError, output};
use docket_core::{Repository, check};
use std::{env, process::ExitCode};

pub(super) fn run(json: bool, all: bool) -> Result<ExitCode, CliError> {
    let root = Repository::discover(&env::current_dir()?)?;
    let report = if all {
        check::check_all(&root)
    } else {
        check::check(&root)
    };
    output::check(&report, json)?;
    Ok(if report.valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}
