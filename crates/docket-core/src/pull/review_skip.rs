//! docket-n0r.14: a build that skipped review as not risky must run it once its pull request
//! turns out risky. Reads the build's stage log; the rule matches `closeout.py`'s
//! `review_due_at_pull` (sk-04s.10), where no approval overrides it.
use super::merge_types::{local_record, records_copy};
use serde::Deserialize;
use std::path::Path;

const STAGE_PREFIX: &str = "- Stage log: ";

/// What the build's stage log says about a review that was skipped as risky-free.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Skip {
    /// No review skip is on record, or a review pass covers the head.
    Settled,
    /// Review was skipped as not risky and no review pass covers the head.
    Open,
    /// The log is there but cannot be read.
    Unreadable,
}

#[derive(Deserialize)]
struct Entry {
    kind: String,
    check: Option<String>,
    head: Option<String>,
    result: Option<String>,
    from: Option<String>,
    to: Option<String>,
    graph: Option<String>,
    reason: Option<String>,
    evidence: Option<String>,
    event: Option<String>,
    skipped: Option<String>,
    value: Option<String>,
}

/// Read the stage log of `id` in `main` (the local loop, else its cached records copy).
/// A build with no loop is a legacy build with no skip on record.
pub(crate) fn read(main: &Path, id: &str, head: &str) -> Skip {
    let path = format!("builds/{id}/loop.md");
    let text = match local_record(main, id) {
        Ok(Some(text)) => text,
        Ok(None) => match records_copy(main, id, &path) {
            Ok(Some(text)) => text,
            Ok(None) => return Skip::Settled,
            Err(_) => return Skip::Unreadable,
        },
        Err(_) => return Skip::Unreadable,
    };
    judge(&text, head)
}

fn judge(text: &str, head: &str) -> Skip {
    let mut entries = Vec::new();
    for line in text.lines().filter_map(|l| l.strip_prefix(STAGE_PREFIX)) {
        match serde_json::from_str::<Entry>(line) {
            Ok(entry) => entries.push(entry),
            Err(_) => return Skip::Unreadable,
        }
    }
    let skipped = entries.iter().any(|e| {
        e.kind == "event"
            && e.event.as_deref() == Some("skipped")
            && e.skipped.as_deref() == Some("review")
            && e.value.as_deref() == Some("risky")
    });
    if !skipped {
        return Skip::Settled;
    }
    let current = entries
        .iter()
        .rev()
        .find(|e| e.kind == "stage")
        .and_then(|e| e.to.as_deref());
    match reviewed_head(&entries, current) {
        Ok(Some(reviewed)) if reviewed == head => Skip::Settled,
        Ok(_) => Skip::Open,
        Err(()) => Skip::Unreadable,
    }
}

/// The head a review pass covers: the last review check if it passed, else the head a
/// coordinator-started review of the current stage names. `Err` for a stage entry with no
/// `from` or `to`.
fn reviewed_head<'a>(entries: &'a [Entry], current: Option<&str>) -> Result<Option<&'a str>, ()> {
    for entry in entries.iter().rev() {
        if entry.kind == "check" && entry.check.as_deref() == Some("review") {
            return Ok(if entry.result.as_deref() == Some("pass") {
                entry.head.as_deref()
            } else {
                None
            });
        }
        if entry.kind != "stage" {
            continue;
        }
        let (Some(from), Some(to)) = (entry.from.as_deref(), entry.to.as_deref()) else {
            return Err(());
        };
        if to == "review" {
            let started = matches!(current, Some("review" | "try-it"))
                && entry.graph.as_deref() == Some("allowed")
                && entry.reason.as_deref() == Some("coordinator started review");
            return Ok(started
                .then(|| {
                    entry
                        .evidence
                        .as_deref()
                        .and_then(|e| e.strip_prefix("branch HEAD "))
                        .filter(|sha| {
                            sha.len() == 40
                                && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                        })
                })
                .flatten());
        }
        if matches!(to, "build" | "correct" | "end") || from == "start" {
            break;
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
