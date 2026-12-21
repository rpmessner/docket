//! One request for a fix per canonical pull URL and head. Never approval evidence.
use super::{prepare, pull_identity};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub conclusion: String,
    pub link: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    Unknown,
    Local,
    Failed(String),
    Sent(String),
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub pull: String,
    pub head: String,
    pub at: String,
    pub conflicts_with: Option<String>,
    pub checks: Vec<Check>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub design_gaps: Vec<String>,
    pub delivery: Delivery,
}

fn directory(url: &str) -> io::Result<PathBuf> {
    let (slug, number) = pull_identity(url)
        .ok_or_else(|| io::Error::other("Expected a canonical pull request URL"))?;
    Ok(docket_platform::data_dir()?
        .join(crate::store_paths::SENT_BACK)
        .join(slug)
        .join(number.to_string()))
}
fn path(url: &str, head: &str) -> io::Result<PathBuf> {
    if head.len() != 40 || !head.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(io::Error::other("Invalid head commit"));
    }
    Ok(directory(url)?.join(format!("{head}.json")))
}
fn load(file: &Path) -> io::Result<Record> {
    let record: Record = serde_json::from_slice(&fs::read(file)?)?;
    if path(&record.pull, &record.head)? != file
        || record.at.parse::<jiff::Timestamp>().is_err()
        || (record.conflicts_with.is_none()
            && record.checks.is_empty()
            && record.design_gaps.is_empty())
    {
        return Err(io::Error::other("Invalid send-back record"));
    }
    Ok(record)
}

/// # Errors
/// Invalid identity or unreadable record.
pub fn read(url: &str, head: &str) -> io::Result<Option<Record>> {
    match load(&path(url, head)?) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

/// # Errors
/// Invalid URL or unreadable history.
pub fn list(url: Option<&str>) -> io::Result<Vec<Record>> {
    let (dir, depth) = match url {
        Some(url) => (directory(url)?, 0),
        None => (
            docket_platform::data_dir()?.join(crate::store_paths::SENT_BACK),
            3,
        ),
    };
    let mut records = Vec::new();
    if dir.try_exists()? {
        collect(&dir, depth, &mut records)?;
    }
    records.sort_by(|a, b| {
        b.at.cmp(&a.at)
            .then_with(|| a.pull.cmp(&b.pull))
            .then_with(|| a.head.cmp(&b.head))
    });
    Ok(records)
}
fn collect(dir: &Path, depth: u8, records: &mut Vec<Record>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if depth > 0 && kind.is_dir() {
            collect(&entry.path(), depth.saturating_sub(1), records)?;
        } else if depth == 0
            && kind.is_file()
            && entry.path().extension().is_some_and(|ext| ext == "json")
        {
            records.push(load(&entry.path())?);
        }
    }
    Ok(())
}

/// Hold the head lock across publication and delivery, including explicit retries.
#[derive(Debug)]
pub struct Attempt {
    _lock: fs::File,
    file: PathBuf,
}
impl Attempt {
    /// # Errors
    /// Refuse stale clicks, concurrent delivery and repeating a successful notice.
    pub fn publish(root: &Path, record: &Record, previous: Option<&Record>) -> io::Result<Self> {
        let file = path(&record.pull, &record.head)?;
        prepare(root, &file)?;
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(file.with_extension("lock"))?;
        crate::capacity::lock_within(&lock, crate::capacity::LOCK_WAIT)?;
        if read(&record.pull, &record.head)?.as_ref() != previous
            || previous.is_some_and(|r| matches!(r.delivery, Delivery::Sent(_)))
        {
            return Err(io::Error::other(
                "Send-back changed. Refresh pull requests.",
            ));
        }
        let attempt = Self { _lock: lock, file };
        attempt.save(record)?;
        Ok(attempt)
    }
    /// # Errors
    /// Report a failure to persist the receipt separately from delivery.
    pub fn save(&self, record: &Record) -> io::Result<()> {
        let dir = self
            .file
            .parent()
            .ok_or_else(|| io::Error::other("No record directory"))?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(&mut temp, record)?;
        temp.as_file().sync_all()?;
        drop(temp.persist(&self.file).map_err(|e| e.error)?);
        fs::File::open(dir)?.sync_all()
    }
}
