//! Coordinator gate evidence, published with the ticket's Git records, not an approval receipt.
use super::{merge_types, pull_identity, valid_head};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Read as _, Write as _},
    path::{Path, PathBuf},
};

const FILE: &str = "gate-results.json";
const VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Pass,
    Fail,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    pull: String,
    head: String,
    result: Outcome,
    commands: Vec<String>,
    at: String,
}

impl Record {
    fn valid(&self) -> bool {
        pull_identity(&self.pull).is_some()
            && valid_head(&self.head)
            && !self.commands.is_empty()
            && self.commands.iter().all(|cmd| !cmd.trim().is_empty())
            && self.at.parse::<jiff::Timestamp>().is_ok()
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Records {
    version: u8,
    records: Vec<Record>,
}

pub(super) fn path(id: &str) -> String {
    format!("builds/{id}/{FILE}")
}

impl Records {
    fn decode(text: &str) -> io::Result<Self> {
        let file: Self = serde_json::from_str(text)?;
        let mut keys = BTreeSet::new();
        if file.version != VERSION
            || !file
                .records
                .iter()
                .all(|record| record.valid() && keys.insert((&record.pull, &record.head)))
        {
            return Err(io::Error::other("invalid gate record"));
        }
        Ok(file)
    }

    pub(super) fn load(main: &Path, id: &str) -> io::Result<Self> {
        let path = path(id);
        if let Some(text) = merge_types::committed_blob(main, "HEAD", &path)? {
            return Self::decode(&text);
        }
        if let Some(reference) = merge_types::records_refs(main, id)?.first()
            && let Some(text) = merge_types::committed_blob(main, reference, &path)?
        {
            return Self::decode(&text);
        }
        Ok(Self {
            version: VERSION,
            records: Vec::new(),
        })
    }

    pub(super) fn for_pull<'a>(
        &'a self,
        pull: &'a str,
    ) -> impl Iterator<Item = (&'a str, Outcome)> {
        self.records.iter().filter_map(move |record| {
            (record.pull == pull).then_some((record.head.as_str(), record.result))
        })
    }
}

fn directory(root: &Path, id: &str) -> io::Result<PathBuf> {
    let mut dir = root.to_path_buf();
    for part in ["builds", id] {
        dir.push(part);
        if let Err(error) = fs::create_dir(&dir)
            && error.kind() != io::ErrorKind::AlreadyExists
        {
            return Err(error);
        }
        if !dir.symlink_metadata()?.is_dir() {
            return Err(io::Error::other("expected a real build directory"));
        }
    }
    Ok(dir)
}

fn working_file(path: &Path) -> io::Result<Option<Records>> {
    match path.symlink_metadata() {
        Ok(meta) if meta.is_file() && meta.len() < merge_types::LIMIT => {
            let mut text = String::new();
            fs::File::open(path)?
                .take(merge_types::LIMIT)
                .read_to_string(&mut text)?;
            Records::decode(&text).map(Some)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
        Ok(_) => Err(io::Error::other(
            "expected a regular gate record within the read limit",
        )),
    }
}

pub(super) fn write(
    root: &Path,
    main: &Path,
    id: &str,
    pull: &str,
    head: &str,
    result: Outcome,
    commands: &[&str],
) -> io::Result<String> {
    let record = Record {
        pull: pull.to_owned(),
        head: head.to_owned(),
        result,
        commands: commands.iter().map(|&cmd| cmd.to_owned()).collect(),
        at: jiff::Timestamp::now().to_string(),
    };
    if !record.valid() {
        return Err(io::Error::other(
            "expected a full head SHA and nonempty gate commands",
        ));
    }
    let git = crate::Repository::git_dir(root).map_err(io::Error::other)?;
    let lock = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(git.join("docket-gate-results.lock"))?;
    lock.lock()?;
    let dir = directory(root, id)?;
    let file = dir.join(FILE);
    let mut records = match working_file(&file)? {
        Some(records) => records,
        None => Records::load(main, id)?,
    };
    records
        .records
        .retain(|old| old.pull != pull || old.head != head);
    records.records.push(record);
    let mut output = serde_json::to_vec_pretty(&records)?;
    output.push(b'\n');
    if u64::try_from(output.len()).map_or(true, |length| length >= merge_types::LIMIT) {
        return Err(io::Error::other("gate record exceeds the read limit"));
    }
    let mut temp = tempfile::NamedTempFile::new_in(&dir)?;
    temp.write_all(&output)?;
    temp.as_file().sync_all()?;
    temp.persist(file).map_err(|error| error.error)?;
    Ok(path(id))
}
