use crate::{Repository, Ticket};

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

impl Repository {
    #[must_use]
    pub fn backlog(&self) -> Vec<Parked<'_>> {
        let mut rows: Vec<_> = self
            .list(None, None)
            .into_iter()
            .filter_map(|ticket| {
                let crate::Decision::Backlog { since, reason } = ticket.decision() else {
                    return None;
                };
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
