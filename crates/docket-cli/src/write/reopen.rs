use docket_core::{
    Ticket,
    status::{Event, today},
};

pub(super) fn edit(mut ticket: Ticket) -> Ticket {
    ticket.transition(Event::Reopen, &today());
    ticket
}
