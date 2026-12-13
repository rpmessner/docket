use super::{Options, update, usage};
use docket_core::{Repository, Status, Ticket, TicketType, status::today};
use std::io;

pub(super) fn create(repo: &Repository, args: &[&str], options: Options<'_>) -> io::Result<Ticket> {
    let title = options
        .get("--title")
        .or_else(|| args.first())
        .ok_or_else(|| usage("new requires a title"))?;
    let parent = options
        .get("--parent")
        .and_then(|value| update::nullable(value));
    let ticket = Ticket {
        id: repo.next_id(parent.as_deref())?,
        title: (*title).into(),
        ticket_type: TicketType::Task,
        status: Status::Open,
        priority: 2,
        parent,
        blocked_by: Vec::new(),
        related: Vec::new(),
        supersedes: Vec::new(),
        discovered_from: None,
        labels: Vec::new(),
        created: today(),
        closed: None,
        close_reason: None,
        kind: None,
        go: None,
        stage: None,
        body: String::new(),
    };
    update::apply(ticket, options)
}
