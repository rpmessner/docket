use super::{Options, update, usage};
use docket_core::{Repository, Ticket};
use std::io;

pub(super) fn create(
    repo: &Repository,
    args: &[&str],
    mut options: Options<'_>,
    pictures: &[&str],
) -> io::Result<Ticket> {
    let provenance = options
        .remove("--provenance")
        .map(|text| {
            docket_core::Provenance::from_json(text)
                .map_err(|error| usage(&format!("invalid --provenance: {error}")))
        })
        .transpose()?;
    let title = options
        .get("--title")
        .or_else(|| args.first())
        .ok_or_else(|| usage("new requires a title"))?;
    let parent = options
        .get("--parent")
        .and_then(|value| update::nullable(value));
    let ticket = repo.new_task((*title).into(), parent)?;
    let mut ticket = update::apply(ticket, options)?;
    ticket.provenance = provenance;
    docket_core::ticket_pictures::append(&repo.root, &mut ticket, pictures)?;
    Ok(ticket)
}
