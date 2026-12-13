use super::{Options, usage};
use docket_core::{
    Ticket,
    status::{Event, today},
};
use std::io;

fn csv(text: &str) -> Vec<String> {
    let mut values: Vec<_> = text
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.trim().to_owned())
        .collect();
    values.sort();
    values.dedup();
    values
}

pub(super) fn nullable(text: &str) -> Option<String> {
    (!matches!(text, "" | "null")).then(|| text.to_owned())
}

pub(super) fn apply(mut ticket: Ticket, options: Options<'_>) -> io::Result<Ticket> {
    for (key, value) in options {
        match key {
            "--title" => value.clone_into(&mut ticket.title),
            "--body" => value.clone_into(&mut ticket.body),
            "--type" => {
                ticket.ticket_type = value
                    .parse()
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
            }
            "--kind" => ticket.kind = Some(Some(value.into())),
            "--priority" => {
                ticket.priority = value
                    .parse()
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
            }
            "--labels" => ticket.labels = csv(value),
            "--related" => ticket.related = csv(value),
            "--blocked-by" => ticket.blocked_by = csv(value),
            "--supersedes" => ticket.supersedes = csv(value),
            "--parent" => ticket.parent = nullable(value),
            "--discovered-from" => ticket.discovered_from = nullable(value),
            "--status" => {
                let event = match value {
                    "open" => Event::Reopen,
                    "closed" => Event::Close,
                    "in_progress" => Event::Start,
                    "deferred" => Event::Defer,
                    _ => return Err(usage("invalid status")),
                };
                ticket.transition(event, &today());
            }
            _ => return Err(usage("invalid ticket option")),
        }
    }
    Ok(ticket)
}
