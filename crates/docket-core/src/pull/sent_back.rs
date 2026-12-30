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

impl Record {
    /// The saved decision and its evidence, as free text for the Foreman answer.
    #[must_use]
    pub fn answer_text(&self) -> String {
        let mut heading = String::from("Sent back");
        if let Some(receipt) = read_receipt(self) {
            heading = receipt.heading();
            if let Some(detail) = receipt.detail() {
                heading.push_str(": ");
                heading.push_str(detail);
            }
        }
        let mut lines = vec![heading];
        if let Some(base) = &self.conflicts_with {
            lines.push(format!("Conflicts with {base}"));
        }
        if !self.checks.is_empty() {
            let names: Vec<_> = self
                .checks
                .iter()
                .map(|check| check.name.as_str())
                .collect();
            lines.push(format!("Checks failed: {}", names.join(", ")));
        }
        lines.extend(self.design_gaps.iter().cloned());
        lines.join("\n")
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Receipt {
    #[serde(skip_serializing_if = "Option::is_none")]
    sender: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    automatic: Option<String>,
}

impl Receipt {
    #[must_use]
    pub fn owner(sender: &str, reason: &str) -> Self {
        let sender = sender.trim();
        let reason = reason.trim();
        Self {
            sender: Some(
                if sender.is_empty() {
                    "the owner"
                } else {
                    sender
                }
                .into(),
            ),
            reason: (!reason.is_empty()).then(|| reason.into()),
            automatic: None,
        }
    }

    #[must_use]
    pub fn heading(&self) -> String {
        match (&self.sender, &self.automatic) {
            (Some(sender), None) if !sender.trim().is_empty() => format!("Sent back by {sender}"),
            (None, Some(rule)) if self.reason.is_none() && !rule.trim().is_empty() => {
                "Sent back automatically".into()
            }
            _ => "Sent back".into(),
        }
    }

    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        match (&self.sender, &self.automatic) {
            (Some(sender), None) if !sender.trim().is_empty() => self.reason.as_deref(),
            (None, Some(rule)) if self.reason.is_none() && !rule.trim().is_empty() => Some(rule),
            _ => None,
        }
    }

    #[must_use]
    pub fn automatic_rule(&self) -> Option<&str> {
        self.automatic.as_ref()?;
        self.detail()
    }
}

#[derive(Deserialize, Serialize)]
struct Companion {
    pull: String,
    head: String,
    at: String,
    #[serde(flatten)]
    receipt: Receipt,
}

fn receipt_path(file: &Path) -> PathBuf {
    file.with_extension("receipt-v1")
}

fn read_receipt_at(file: &Path, record: &Record) -> Option<Receipt> {
    let Ok(bytes) = fs::read(receipt_path(file)) else {
        return None;
    };
    let Ok(saved) = serde_json::from_slice::<Companion>(&bytes) else {
        return None;
    };
    (saved.pull == record.pull && saved.head == record.head && saved.at == record.at)
        .then_some(saved.receipt)
}

/// Older, stale or unreadable companions do not alter the send-back record.
#[must_use]
pub fn read_receipt(record: &Record) -> Option<Receipt> {
    let Ok(file) = path(&record.pull, &record.head) else {
        return None;
    };
    read_receipt_at(&file, record)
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
#[cfg(test)]
mod tests;

impl Attempt {
    /// # Errors
    /// Refuse stale clicks, concurrent delivery and repeating a successful notice.
    pub fn publish(root: &Path, record: &Record, previous: Option<&Record>) -> io::Result<Self> {
        let file = path(&record.pull, &record.head)?;
        prepare(root, &file)?;
        Self::publish_at(file, record, previous, None)
    }

    /// Save metadata with a new request. Retries use `publish` and leave the companion alone.
    ///
    /// # Errors
    /// Refuses stale clicks or an incomplete write; no notice should be sent on failure.
    pub fn publish_with_receipt(
        root: &Path,
        record: &Record,
        receipt: &Receipt,
    ) -> io::Result<Self> {
        let file = path(&record.pull, &record.head)?;
        prepare(root, &file)?;
        Self::publish_at(file, record, None, Some(receipt))
    }

    fn publish_at(
        file: PathBuf,
        record: &Record,
        previous: Option<&Record>,
        receipt: Option<&Receipt>,
    ) -> io::Result<Self> {
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(file.with_extension("lock"))?;
        crate::capacity::lock_within(&lock, crate::capacity::LOCK_WAIT)?;
        let current = match load(&file) {
            Ok(record) => Some(record),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        if current.as_ref() != previous
            || previous.is_some_and(|r| matches!(r.delivery, Delivery::Sent(_)))
        {
            return Err(io::Error::other(
                "Send-back changed. Refresh pull requests.",
            ));
        }
        let attempt = Self { _lock: lock, file };
        if let Some(receipt) = receipt {
            // Publish the companion first. An orphan can never show without a matching record.
            save_json(
                &receipt_path(&attempt.file),
                &Companion {
                    pull: record.pull.clone(),
                    head: record.head.clone(),
                    at: record.at.clone(),
                    receipt: receipt.clone(),
                },
            )?;
        }
        attempt.save(record)?;
        Ok(attempt)
    }
    /// # Errors
    /// Report a failure to persist the receipt separately from delivery.
    pub fn save(&self, record: &Record) -> io::Result<()> {
        save_json(&self.file, record)
    }
}

fn save_json(file: &Path, data: &impl Serialize) -> io::Result<()> {
    let dir = file
        .parent()
        .ok_or_else(|| io::Error::other("No record directory"))?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut temp, data)?;
    temp.as_file().sync_all()?;
    drop(temp.persist(file).map_err(|e| e.error)?);
    fs::File::open(dir)?.sync_all()
}
