mod loop_record;
pub use loop_record::{LoopRecord, read_loop};

use crate::{
    RepositoryError,
    config::document_root,
    repository::{invalid, io},
    valid_id,
};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(crate) const BUILD: &[&str] = &[
    "brief", "message", "report", "review", "loop", "pr", "plan", "evidence",
];
pub(crate) const NOTES: &[&str] = &[
    "research",
    "diagnostic",
    "audit",
    "update",
    "message",
    "check",
    "decision",
    "retro",
];
pub(crate) const ROUNDED: &[&str] = &["brief", "message", "report", "review"];
pub(crate) fn slug(s: &str) -> bool {
    s.len() <= 40
        && s.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}
fn name(kind: &str, round: u64) -> String {
    match kind {
        "evidence" => kind.into(),
        "message" => format!("message-r{round}.md"),
        _ if round > 1 && ROUNDED.contains(&kind) => format!("{kind}-r{round}.md"),
        _ => format!("{kind}.md"),
    }
}
pub(crate) fn parse_name(file: &str) -> Option<(&str, u64)> {
    let stem = file.strip_suffix(".md")?;
    let (kind, round) = match stem.split_once("-r") {
        Some((kind, r)) => (kind, r.parse().unwrap_or(0)),
        None => (stem, 1),
    };
    (BUILD.contains(&kind) && round > 0 && name(kind, round) == file).then_some((kind, round))
}
fn next_round(dir: &Path, kind: &str) -> Result<u64, RepositoryError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(1),
        Err(e) => return Err(io(dir, e)),
    };
    let mut max = 0;
    for entry in entries {
        let file = entry.map_err(|e| io(dir, e))?.file_name();
        if let Some((found, round)) = file.to_str().and_then(parse_name)
            && found == kind
        {
            max = max.max(round);
        }
    }
    max.checked_add(1)
        .ok_or_else(|| invalid(dir, "round overflow"))
}
/// Resolve a build document without creating it or requiring the ticket to exist.
/// # Errors
/// Rejects unknown kinds, ids, prefixes, and unreadable round directories.
pub fn build_path(
    cwd: &Path,
    kind: &str,
    id: &str,
    next: bool,
) -> Result<PathBuf, RepositoryError> {
    if !BUILD.contains(&kind) || !valid_id(id) {
        return Err(invalid(cwd, "invalid document kind or ticket id"));
    }
    let dir = document_root(cwd, id.split_once('-').map(|(prefix, _)| prefix))?
        .join("builds")
        .join(id);
    let round = if next && ROUNDED.contains(&kind) {
        next_round(&dir, kind)?
    } else {
        1
    };
    Ok(dir.join(name(kind, round)))
}
/// Resolve a dated note in the main checkout.
/// # Errors
/// Rejects invalid dates, kinds, slugs or checkout paths.
pub fn note_path(
    cwd: &Path,
    date: &str,
    kind: &str,
    title: &str,
) -> Result<PathBuf, RepositoryError> {
    if !NOTES.contains(&kind) || !slug(title) || crate::codec::date(date.into(), "date").is_err() {
        return Err(invalid(
            cwd,
            "invalid note date, kind or slug (lowercase kebab-case, up to 40 characters)",
        ));
    }
    Ok(document_root(cwd, None)?
        .join("notes")
        .join(format!("{date}-{kind}-{title}.md")))
}
