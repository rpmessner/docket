use crate::{Repository, Ticket};

#[derive(Debug, serde::Serialize)]
pub struct Parked<'a> {
    #[serde(flatten)]
    pub ticket: &'a Ticket,
    pub parked: Option<&'a str>,
    pub reason: Option<&'a str>,
}

fn note<'a>((date, rest): (&'a str, &'a str)) -> Option<(&'a str, Option<&'a str>)> {
    let text = rest.strip_prefix("owner: ")?;
    match text {
        "Backlog" | "deferred" => Some((date, None)),
        _ => Some((date, Some(text.strip_prefix("Backlog: ")?))),
    }
}

impl Repository {
    #[must_use]
    pub fn backlog(&self) -> Vec<Parked<'_>> {
        let mut rows: Vec<_> = self
            .list(Some("deferred"), None)
            .into_iter()
            .map(|ticket| {
                let (parked, reason) = crate::ages::notes(&ticket.body)
                    .filter_map(note)
                    .last()
                    .map_or((None, None), |(date, why)| (Some(date), why));
                Parked {
                    ticket,
                    parked,
                    reason,
                }
            })
            .collect();
        rows.sort_by_key(|row| (row.parked.is_none(), row.parked));
        rows
    }
}
