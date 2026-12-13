use super::{Options, usage};
use docket_core::Ticket;
use std::{env, io};

pub(super) fn edit(mut ticket: Ticket, text: &str, options: &Options<'_>) -> io::Result<Ticket> {
    if options.keys().any(|key| *key != "--actor") {
        return Err(usage("note accepts only --actor"));
    }
    let actor = match options.get("--actor") {
        Some(value) => (*value).to_owned(),
        None => match env::var("FOREMAN_ACTOR") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => "user".into(),
            Err(error @ env::VarError::NotUnicode(_)) => {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, error));
            }
        },
    };
    ticket.add_note(&actor, text);
    Ok(ticket)
}
