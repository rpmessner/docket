use crate::{Args, CliError, output, usage};
use docket_core::{Repository, Role};
use serde::Serialize;
use std::{
    env,
    io::{self, Write},
};

pub(super) fn set(args: &Args<'_>) -> Result<(), CliError> {
    if !args.options.contains_key("--owner") {
        return Err(usage("Only the owner may name the work branch. Use --owner.").into());
    }
    let branch = match (args.words.as_slice(), args.options.contains_key("--clear")) {
        ([], true) => None,
        ([name], false) => Some(*name),
        _ => return Err(usage("give one branch or --clear").into()),
    };
    let root = Repository::discover(&env::current_dir()?)?;
    Repository::register_work_branch(&root, branch, Some(Role::Owner))?;
    if args.json {
        #[derive(Serialize)]
        struct Registered<'a> {
            work_branch: Option<&'a str>,
        }
        output::json(&Registered {
            work_branch: branch,
        })
    } else {
        writeln!(
            io::stdout().lock(),
            "Registered work branch: {}",
            branch.unwrap_or("none")
        )
    }
    .map_err(CliError::Stdout)
}
