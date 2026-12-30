use crate::{Repository, Ticket};

#[derive(Debug)]
pub struct KeepReceipt {
    pub(crate) root: std::path::PathBuf,
    pub(crate) id: String,
    pub(crate) mark: crate::ticket::GoMark,
}

#[derive(Debug, serde::Serialize)]
pub struct Parked<'a> {
    #[serde(flatten)]
    pub ticket: &'a Ticket,
    pub parked: Option<&'a str>,
    pub reason: Option<&'a str>,
}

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
pub(crate) fn decided(ticket: &Ticket) -> bool {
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

impl Ticket {
    /// Legacy files retain dated deferral notes after a Go reopens the ticket.
    /// A date near the direct Go cannot settle which action the owner intended at cutover.
    #[must_use]
    pub fn deferral_near_own_go(&self) -> bool {
        use jiff::civil::Date;
        let Some((at, _)) = self.own_go().and_then(|mark| mark.at.split_once('T')) else {
            return false;
        };
        let Ok(day) = at.parse::<Date>() else {
            return false;
        };
        crate::ages::notes(&self.body)
            .filter_map(note)
            .filter(|(_, reason)| *reason == Some("Deferred by request"))
            .any(|(date, _)| {
                date.parse::<Date>().is_ok_and(|date| {
                    date == day || day.yesterday().is_ok_and(|previous| date == previous)
                })
            })
    }
}

impl Repository {
    #[must_use]
    pub fn can_use_epic_approval(&self, ticket: &Ticket) -> bool {
        ticket.is_backlogged()
            && ticket.ticket_type != crate::TicketType::Epic
            && self.approved_ancestor(ticket).is_some()
    }

    pub(crate) fn approved_ancestor(&self, ticket: &Ticket) -> Option<&Ticket> {
        self.approved_ancestor_excluding(ticket, None)
    }

    pub(crate) fn approved_ancestor_excluding(
        &self,
        ticket: &Ticket,
        exclude: Option<&str>,
    ) -> Option<&Ticket> {
        let mut ancestor = ticket.parent.as_deref();
        while let Some(parent) = ancestor.and_then(|id| self.get(id)) {
            if Some(parent.id.as_str()) != exclude
                && parent.ticket_type == crate::TicketType::Epic
                && parent.own_go().is_some()
            {
                return Some(parent);
            }
            ancestor = parent.parent.as_deref();
        }
        None
    }

    #[must_use]
    pub fn decided_backlog(&self) -> Vec<Parked<'_>> {
        self.backlog()
            .into_iter()
            .filter(|row| !self.needs_decision(row.ticket))
            .collect()
    }

    #[must_use]
    pub fn backlog(&self) -> Vec<Parked<'_>> {
        let mut rows: Vec<_> = self
            .list(None, None)
            .into_iter()
            .filter_map(|ticket| {
                let crate::Decision::Backlog { since, reason } = ticket.decision() else {
                    return None;
                };
                if let Some(at) = self.kept_date(&ticket.id)
                    && !decided(ticket)
                {
                    return Some(Parked {
                        ticket,
                        parked: Some(at),
                        reason: Some("Kept in Backlog"),
                    });
                }
                Some(Parked {
                    ticket,
                    parked: since.as_deref(),
                    reason: reason.as_deref(),
                })
            })
            .collect();
        rows.sort_by_key(|row| (row.parked.is_none(), row.parked));
        rows
    }
}
