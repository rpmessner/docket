use crate::{Repository, Ticket};

#[derive(Debug, serde::Serialize)]
pub struct Parked<'a> {
    #[serde(flatten)]
    pub ticket: &'a Ticket,
    pub parked: Option<&'a str>,
    pub reason: Option<&'a str>,
}

fn note(line: &str) -> Option<(&str, Option<&str>)> {
    let (date, text) = line.strip_prefix("- ")?.split_once(" owner: ")?;
    date.parse::<jiff::civil::Date>().ok()?;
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
                let (parked, reason) = ticket
                    .body
                    .lines()
                    .rev()
                    .find_map(note)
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
