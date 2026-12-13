use docket_core::{Repository, graph};
use std::io;

pub(crate) fn run(repo: &Repository, epic: Option<&str>, json: bool) -> io::Result<()> {
    super::output::graph(&graph::build(repo, epic, None)?, json)
}
