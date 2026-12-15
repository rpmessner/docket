//! Durable, local pull decisions. Never open a question store.
pub mod receipt;
pub mod sent_back;
use crate::forge::pull_identity;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    pull: String,
    evidence: [String; 1],
    kind: String,
    status: String,
    answer: String,
    by: String,
    source: String,
    approved: bool,
    pub at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
}

pub(crate) fn valid_head(head: &str) -> bool {
    head.len() == 40
        && head
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn path(url: &str) -> io::Result<PathBuf> {
    let (slug, number) = pull_identity(url)
        .ok_or_else(|| io::Error::other("Expected a canonical pull request URL"))?;
    Ok(docket_platform::data_dir()?
        .join("pulls")
        .join(slug)
        .join(format!("{number}.json")))
}

impl Approval {
    fn accepted(url: &str, at: String, head: Option<String>) -> Self {
        Self {
            pull: url.into(),
            evidence: [url.into()],
            kind: "confirm".into(),
            status: "answered".into(),
            answer: "accept".into(),
            by: "owner".into(),
            source: "window".into(),
            approved: true,
            head,
            at,
        }
    }

    /// # Errors
    /// Invalid URLs and invalid or unreadable records fail closed.
    pub fn read(url: &str) -> io::Result<Option<Self>> {
        Self::for_display(url, "")
    }

    /// Prefer the displayed head, otherwise return the latest receipt as history only.
    /// # Errors
    /// Invalid records or unreadable directories fail closed.
    pub fn for_display(url: &str, current: &str) -> io::Result<Option<Self>> {
        let old = path(url)?;
        let mut latest = Self::load(url, &old, None)?;
        let files = match fs::read_dir(old.with_extension("")) {
            Ok(files) => files,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(latest),
            Err(e) => return Err(e),
        };
        for file in files {
            let file = file?.path();
            if file.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let head = file
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| valid_head(s))
                .ok_or_else(|| io::Error::other("Invalid approval filename"))?;
            if let Some(record) = Self::load(url, &file, Some(head.into()))?
                && (head == current
                    || match &latest {
                        None => true,
                        Some(r) => {
                            r.head.as_deref() != Some(current)
                                && record.timestamp()? > r.timestamp()?
                        }
                    })
            {
                latest = Some(record);
            }
        }
        Ok(latest)
    }

    fn timestamp(&self) -> io::Result<jiff::Timestamp> {
        self.at.parse().map_err(io::Error::other)
    }

    fn load(url: &str, file: &Path, head: Option<String>) -> io::Result<Option<Self>> {
        let bytes = match fs::read(file) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let record: Self = serde_json::from_slice(&bytes)?;
        if record.at.parse::<jiff::Timestamp>().is_err()
            || record != Self::accepted(url, record.at.clone(), head)
        {
            return Err(io::Error::other("Invalid pull approval"));
        }
        Ok(Some(record))
    }

    /// Publish once so racing windows cannot both notify the coordinator.
    /// # Errors
    /// Returns an error for invalid URLs, duplicate decisions or filesystem failures.
    pub fn publish(root: &Path, url: &str, head: &str) -> io::Result<()> {
        if !valid_head(head) {
            return Err(io::Error::other("Invalid approval head"));
        }
        let file = path(url)?.with_extension("").join(format!("{head}.json"));
        let dir = prepare(root, &file)?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(
            &mut temp,
            &Self::accepted(url, jiff::Timestamp::now().to_string(), Some(head.into())),
        )?;
        temp.as_file().sync_all()?;
        drop(temp.persist_noclobber(&file).map_err(|e| e.error)?);
        fs::File::open(dir)?.sync_all()
    }
}

fn prepare<'a>(root: &Path, file: &'a Path) -> io::Result<&'a Path> {
    let dir = file
        .parent()
        .ok_or_else(|| io::Error::other("No approval directory"))?;
    let root = root.canonicalize()?;
    for parent in dir.ancestors() {
        if parent.try_exists()? {
            if parent.canonicalize()?.starts_with(&root) {
                return Err(io::Error::other(
                    "Approval directory inside watched checkout",
                ));
            }
            break;
        }
    }
    fs::create_dir_all(dir)?;
    Ok(dir)
}
