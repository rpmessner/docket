//! Window-issued v1 approval receipts. Never infer an approval from question history.
mod store;
use super::{pull_identity, valid_head};
use serde::{Deserialize, Serialize};
pub use store::Store;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    OwnerApproved,
    Missing,
    Malformed,
    UnsupportedVersion,
    WrongPull,
    WrongTarget,
    Unrecorded,
    NotOwner,
    NotWindow,
    Stale,
    Ambiguous,
    Unavailable,
    Closed,
    Unconfigured,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u64,
    pull: String,
    head: String,
    by: String,
    source: String,
    at: String,
}

/// Check one record against a canonical pull and its live open head.
#[must_use]
pub fn validate(url: &str, live: Option<&str>, bytes: &[u8]) -> Verdict {
    let Some(head) = live.filter(|s| valid_head(s)) else {
        return Verdict::Unavailable;
    };
    decode(url, head, bytes).map_or_else(|why| why, |_| Verdict::OwnerApproved)
}

fn decode(url: &str, head: &str, bytes: &[u8]) -> Result<jiff::Timestamp, Verdict> {
    // Serde also accepts positional arrays for structs. Only objects are receipts.
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Verdict::Malformed);
    }
    let record: Receipt = serde_json::from_slice(bytes).map_err(|_error| Verdict::Malformed)?;
    let at = record.at.parse::<jiff::Timestamp>();
    let refusals = [
        (record.version != 1, Verdict::UnsupportedVersion),
        (
            pull_identity(url).is_none() || record.pull != url,
            Verdict::WrongPull,
        ),
        (!valid_head(&record.head) || at.is_err(), Verdict::Malformed),
        (record.by != "owner", Verdict::NotOwner),
        (record.source != "window", Verdict::NotWindow),
        (record.head != head, Verdict::Stale),
    ];
    for (reject, why) in refusals {
        if reject {
            return Err(why);
        }
    }
    at.map_err(|_error| Verdict::Malformed)
}
