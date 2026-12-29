//! The local interaction log: `events.jsonl`, rotated to `events.jsonl.1`.
//! Windows and the CLI append to the same files under one lock.
use crate::{Detail, Record};
use docket_platform::journal_options as options;
use std::{
    fs,
    io::{self, Write as _},
    path::Path,
    time::SystemTime,
};

pub const LIMIT: u64 = 4 * 1024 * 1024;
pub const CURRENT: &str = "events.jsonl";
pub const OLD: &str = "events.jsonl.1";

/// Append one line, rotating past `limit`. A separate lock file survives renames.
///
/// # Errors
/// Fails when the log cannot be locked, rotated or written.
pub fn append(dir: &Path, record: &str, limit: u64) -> io::Result<()> {
    let lock = options()
        .append(true)
        .create(true)
        .open(dir.join("events.lock"))?;
    lock.lock()?;
    let path = dir.join(CURRENT);
    let mut file = options().create(true).append(true).open(&path)?;
    if file
        .metadata()?
        .len()
        .saturating_add(record.len().try_into().unwrap_or(u64::MAX))
        > limit
    {
        fs::rename(&path, dir.join(OLD))?;
        file = options().create_new(true).append(true).open(path)?;
    }
    file.write_all(record.as_bytes())
}

/// A local-machine record from `source`, in the same format the window writes.
///
/// # Errors
/// Fails when the directory or the log is not writable.
pub fn record(dir: &Path, source: &str, repo: Option<String>, detail: Detail) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let millis = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let mut line = serde_json::to_string(&Record {
        machine: "Local".into(),
        time: u64::try_from(millis).unwrap_or(u64::MAX),
        pid: std::process::id(),
        source: source.to_owned(),
        repo,
        epic: None,
        detail,
    })?;
    line.push('\n');
    append(dir, &line, LIMIT)
}
