use crate::{CliError, output};
use docket_core::{Repository, check};
use std::{env, process::ExitCode};

pub(super) fn run(args: &crate::Args<'_>) -> Result<ExitCode, CliError> {
    let root = Repository::discover(&env::current_dir()?)?;
    if args.options.contains_key("--clean-go") {
        Repository::clean_go(
            &root,
            args.options
                .contains_key("--owner")
                .then_some(docket_core::Role::Owner),
        )?;
    }
    let report = check::check_claims(&root, args.options.contains_key("--all"));
    output::check(&report, args.json)?;
    Ok(if report.valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}
