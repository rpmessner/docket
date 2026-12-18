use crate::CliError;
use docket_core::{Repository, graph};

pub(crate) fn run(repo: &Repository, epic: Option<&str>, json: bool) -> Result<(), CliError> {
    let live = super::output::live_labels(repo)?;
    let data = graph::build(repo, epic, live.as_ref())?;
    super::output::graph(&data, json).map_err(CliError::Stdout)
}
