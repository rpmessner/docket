use super::{Options, update, usage};
use docket_core::{Repository, Ticket};
use std::io;

pub(super) fn create(
    repo: &Repository,
    args: &[&str],
    options: Options<'_>,
    pictures: &[&str],
) -> io::Result<Ticket> {
    let title = options
        .get("--title")
        .or_else(|| args.first())
        .ok_or_else(|| usage("new requires a title"))?;
    let parent = options
        .get("--parent")
        .and_then(|value| update::nullable(value));
    let ticket = repo.new_task((*title).into(), parent)?;
    let mut ticket = update::apply(ticket, options)?;
    docket_core::ticket_pictures::append(&repo.root, &mut ticket, pictures)?;
    Ok(ticket)
}
