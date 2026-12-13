use super::{Options, usage};
use docket_core::{
    Ticket,
    status::{Event, today},
};
use std::io;

pub(super) fn edit(mut ticket: Ticket, options: &Options<'_>) -> io::Result<Ticket> {
    let reason = options
        .get("--reason")
        .filter(|reason| options.len() == 1 && !reason.trim().is_empty())
        .ok_or_else(|| usage("close requires --reason"))?;
    ticket.transition(Event::Close, &today());
    ticket.close_reason = Some((*reason).into());
    Ok(ticket)
}
