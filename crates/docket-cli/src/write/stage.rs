use super::existing;
use docket_core::{Repository, Ticket};
use std::io;

pub(super) fn edit(repo: &Repository, id: &str, name: Option<&str>) -> io::Result<Ticket> {
    let mut ticket = existing(repo, id)?;
    ticket.stage = name.map(str::to_owned);
    Ok(ticket)
}
