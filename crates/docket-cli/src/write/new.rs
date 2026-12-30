use super::{Options, update, usage};
use docket_core::{Provenance, Repository, SourceKind, Ticket};
use std::io;

pub(crate) fn create(
    repo: &Repository,
    args: &[&str],
    mut options: Options<'_>,
    pictures: &[&str],
    owner_terminal: Option<&str>,
) -> io::Result<Ticket> {
    let provenance = match (
        options.remove("--owner-request"),
        options.remove("--provenance"),
    ) {
        (Some(_), Some(_)) => {
            return Err(usage(
                "use either --owner-request or --provenance, not both",
            ));
        }
        (Some(quote), None) => Some(owner_provenance(quote, owner_terminal)?),
        (None, Some(text)) => Some(
            Provenance::from_json(text)
                .map_err(|error| usage(&format!("invalid --provenance: {error}")))?,
        ),
        (None, None) => None,
    };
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

fn owner_provenance(quote: &str, terminal: Option<&str>) -> io::Result<Provenance> {
    if quote.trim().is_empty() {
        return Err(usage("--owner-request requires a nonblank quote"));
    }
    let terminal = terminal
        .filter(|address| docket_core::herdr::terminal_id(address))
        .ok_or_else(|| usage("--owner-request requires HC_TERMINAL_ID; file normally instead"))?;
    Ok(Provenance {
        raised_by: "owner".into(),
        source_kind: SourceKind::OwnerChat,
        source_ref: Some(terminal.into()),
        raised_at: jiff::Timestamp::now().to_string(),
    })
}
