fn note<'a>((date, rest): (&'a str, &'a str)) -> Option<(&'a str, Option<&'a str>)> {
    let text = rest
        .strip_prefix("owner: ")
        .or_else(|| rest.strip_prefix("docket: "))?;
    match text {
        "Backlog" | "deferred" => Some((date, None)),
        _ => Some((date, Some(text.strip_prefix("Backlog: ")?))),
    }
}

impl crate::Decision {
    pub(crate) fn parked(body: &str) -> Self {
        let (since, reason) = crate::ages::notes(body)
            .filter_map(note)
            .last()
            .map_or((None, None), |(date, why)| {
                (Some(date.to_owned()), why.map(str::to_owned))
            });
        Self::Backlog { since, reason }
    }
}

/// A dated owner park or withdrawal of approval is a decision. Filing and
/// ordinary edits also write docket notes, but never speak for the owner.
pub(crate) fn decided(ticket: &crate::Ticket) -> bool {
    crate::ages::notes(&ticket.body).any(|(date, rest)| {
        if rest.starts_with("owner: ") {
            return note((date, rest)).is_some();
        }
        let Some(reason) = rest.strip_prefix("docket: Backlog: ") else {
            return false;
        };
        matches!(
            reason,
            "Go approval undone" | "No Go mark or approved epic (park-unmarked)"
        ) || reason.starts_with("Go removed from ")
            || reason.starts_with("Undo removed Go from ")
            || (reason.starts_with("Epic ") && reason.ends_with(" parked"))
    })
}
