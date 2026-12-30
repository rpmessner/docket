use docket_core::{
    Repository, forge,
    pull::{
        receipt::{Store, Verdict},
        records::ChangedFile,
    },
};
use serde::Deserialize;
use std::{collections::BTreeSet, time::Duration};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Review {
    number: u64,
    url: String,
    head_ref_name: String,
    body: String,
}

pub(super) fn overlaps_open_review(
    store: &Store<'_>,
    url: &str,
    files: &[ChangedFile],
) -> Result<bool, Verdict> {
    let tickets: BTreeSet<_> = files
        .iter()
        .flat_map(|file| {
            [
                Some(file.filename.as_str()),
                file.previous_filename.as_deref(),
            ]
        })
        .flatten()
        .filter_map(record_ticket)
        .collect();
    if tickets.is_empty() {
        return Ok(false);
    }
    let (_, current) = forge::pull_identity(url).ok_or(Verdict::WrongPull)?;
    let remote = Repository::code_remote(store.checkout()).ok_or(Verdict::Unavailable)?;
    let repo = remote
        .repo()
        .filter(|repo| repo.slug().eq_ignore_ascii_case(store.slug()))
        .ok_or(Verdict::Unavailable)?;
    let bytes = forge::response(docket_platform::checkout::run(
        store.checkout(),
        None,
        Duration::from_secs(12),
        forge::LIST_LIMIT,
        forge::open_pulls(repo),
    ))
    .map_err(|_error| Verdict::Unavailable)?;
    let rows: Vec<Review> =
        serde_json::from_slice(&bytes).map_err(|_error| Verdict::Unavailable)?;
    if rows.len() >= forge::MAX_ROWS {
        return Err(Verdict::Unavailable);
    }
    let mut seen = BTreeSet::new();
    for row in rows {
        if row.head_ref_name.is_empty()
            || !repo.pull(row.number).eq_ignore_ascii_case(&row.url)
            || !seen.insert(row.number)
        {
            return Err(Verdict::Unavailable);
        }
        if row.number != current
            && forge::review_tickets(&row.head_ref_name, &row.body)
                .iter()
                .any(|ticket| tickets.contains(ticket.as_str()))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn record_ticket(path: &str) -> Option<&str> {
    let (tree, rest) = path.split_once('/')?;
    let first = rest.split('/').next()?;
    let ticket = match tree {
        "builds" => first,
        "tickets" => first
            .strip_suffix(".column.json")
            .or_else(|| first.strip_suffix(".md"))
            .unwrap_or(first),
        _ => return None,
    };
    docket_core::valid_id(ticket).then_some(ticket)
}
