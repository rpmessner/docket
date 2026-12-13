use super::usage;
use docket_core::Ticket;
use std::io;

pub(super) fn edit(mut ticket: Ticket, operation: &str, blocker: &str) -> io::Result<Ticket> {
    let refs = &mut ticket.blocked_by;
    match operation {
        "add" => {
            refs.push(blocker.into());
            refs.sort();
            refs.dedup();
        }
        "rm" => {
            if let Some(index) = refs.iter().position(|id| id == blocker) {
                refs.remove(index);
            }
        }
        _ => return Err(usage("dep add|rm <id> <blocker>")),
    }
    Ok(ticket)
}
