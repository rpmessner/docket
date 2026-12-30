use crate::forge;
use docket_platform::checkout;
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path, time::Duration};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResultRow {
    number: u64,
    url: String,
    #[serde(rename = "headRefName")]
    head: String,
    body: String,
    state: String,
    closed_at: String,
}

fn github(root: &Path, command: std::process::Command) -> Result<Vec<u8>, &'static str> {
    forge::response(checkout::run(
        root,
        None,
        Duration::from_secs(8),
        forge::LIST_LIMIT,
        command,
    ))
}

/// Recent, confirmed merges for tickets named by the same association as review.
/// Projects without a forge remote have no merge evidence.
///
/// # Errors
/// Returns an error if configured GitHub outcomes cannot be read.
pub fn recent_merges(root: &Path) -> Result<BTreeMap<String, jiff::Timestamp>, &'static str> {
    let Some(repo) = crate::Repository::code_remote(root).and_then(|r| r.repo().cloned()) else {
        return Ok(BTreeMap::new());
    };
    let rows: Vec<ResultRow> =
        serde_json::from_slice(&github(root, forge::recent_outcomes(&repo))?)
            .map_err(|_error| "Invalid GitHub reply")?;
    let mut merged = BTreeMap::new();
    for row in rows.into_iter().filter(|row| row.state == "MERGED") {
        if row.number == 0 || !repo.pull(row.number).eq_ignore_ascii_case(&row.url) {
            return Err("Unexpected GitHub pull URL");
        }
        let at = row
            .closed_at
            .parse::<jiff::Timestamp>()
            .map_err(|_error| "Invalid closure time")?;
        for id in forge::review_tickets(&row.head, &row.body) {
            merged
                .entry(id)
                .and_modify(|old: &mut jiff::Timestamp| *old = (*old).max(at))
                .or_insert(at);
        }
    }
    Ok(merged)
}
