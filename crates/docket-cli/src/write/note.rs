use super::{Options, usage};
use docket_core::{Ticket, status::today};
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
    let line = format!("- {} {actor}: {text}\n", today());
    let mut section = false;
    let mut before = String::new();
    let mut lines = ticket.body.split_inclusive('\n');
    while let Some(part) = lines.next() {
        if section && part.starts_with("## ") {
            ticket.body = format!(
                "{}\n{line}\n{part}{}",
                before.trim_end_matches('\n'),
                lines.collect::<String>()
            );
            return Ok(ticket);
        }
        section |= part.trim_end_matches([' ', '\t', '\r', '\n']) == "## Notes";
        before.push_str(part);
    }
    let body = before.trim_end_matches('\n');
    ticket.body = if section {
        format!("{body}\n{line}")
    } else if body.is_empty() {
        format!("## Notes\n{line}")
    } else {
        format!("{body}\n\n## Notes\n{line}")
    };
    Ok(ticket)
}
