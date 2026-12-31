use docket_core::{Repository, Ticket, TicketType};
use std::iter;

pub(super) fn parents<'a>(
    repo: &'a Repository,
    ticket: &'a Ticket,
) -> impl Iterator<Item = &'a Ticket> {
    iter::successors(
        ticket.parent.as_deref().and_then(|id| repo.get(id)),
        |row| repo.get(row.parent.as_deref()?),
    )
    .filter(|row| row.ticket_type == TicketType::Epic)
}
