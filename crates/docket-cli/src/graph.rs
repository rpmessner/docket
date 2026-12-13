use crate::CliError;
use docket_core::{Repository, graph};

pub(crate) fn run(repo: &Repository, epic: Option<&str>, json: bool) -> Result<(), CliError> {
    let data = match graph::live_tickets() {
        Ok(ids) => graph::build(repo, epic, Some(&ids)),
        Err(_unavailable) => graph::build(repo, epic, None),
    }?;
    super::output::graph(&data, json).map_err(CliError::Stdout)
}
