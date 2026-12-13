use docket_core::{Repository, graph};
use std::io;

pub(crate) fn run(repo: &Repository, epic: Option<&str>, json: bool) -> io::Result<()> {
    let data = match graph::live_tickets() {
        Ok(ids) => graph::build(repo, epic, Some(&ids)),
        Err(_unavailable) => graph::build(repo, epic, None),
    }?;
    super::output::graph(&data, json)
}
