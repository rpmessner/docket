use super::{existing, usage};
use docket_core::{Repository, Ticket};
use std::io;

pub(super) fn edit(repo: &Repository, args: &[String]) -> io::Result<Ticket> {
    let [id, name] = args else {
        return Err(usage("stage <id> <name> | --clear"));
    };
    let mut ticket = existing(repo, id)?;
    ticket.stage = (name != "--clear").then(|| name.clone());
    Ok(ticket)
}
