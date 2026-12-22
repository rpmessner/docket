//! History of pins seen by the pull listing. No approval or slot decision reads it.
use crate::{forge, slots::collision::PullPin};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write as _},
    path::Path,
};

#[derive(Deserialize, Serialize)]
struct Observation {
    at: Timestamp,
    pull: String,
    head: String,
    target: String,
    base: String,
}

impl Observation {
    fn same_pin(&self, other: &Self) -> bool {
        (&self.pull, &self.head, &self.target, &self.base)
            == (&other.pull, &other.head, &other.target, &other.base)
    }
}

/// Record distinct same-repo head and target pins from a successful listing.
/// Missing or unchanged listings do not establish when a pull opened or closed.
/// # Errors
/// Fails when the local observation directory cannot be opened, locked or written.
pub fn record(
    checkout: &Path,
    repo: &forge::Repo,
    at: Timestamp,
    pins: impl Iterator<Item = PullPin>,
) -> io::Result<()> {
    record_in(&docket_platform::data_dir()?, checkout, repo, at, pins)
}

fn record_in(
    data: &Path,
    checkout: &Path,
    repo: &forge::Repo,
    at: Timestamp,
    pins: impl Iterator<Item = PullPin>,
) -> io::Result<()> {
    let dir = data
        .join("pull-observations")
        .join(repo.slug().to_ascii_lowercase());
    let mut pins = pins
        .filter(|pin| {
            !pin.cross_repo
                && super::valid_head(&pin.head_ref_oid)
                && super::valid_head(&pin.base_ref_oid)
                && !pin.base_ref_name.is_empty()
                && forge::pull_identity(&pin.url).is_some_and(|(slug, number)| {
                    slug.eq_ignore_ascii_case(repo.slug()) && number == pin.number
                })
        })
        .peekable();
    if pins.peek().is_none() {
        return Ok(());
    }
    super::outside_checkout(checkout, &dir)?;
    fs::create_dir_all(&dir)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("lock"))?;
    crate::capacity::lock_within(&lock, crate::capacity::LOCK_WAIT)?;
    let mut first_failure = None;
    for pin in pins {
        let path = dir.join(format!("{}.jsonl", pin.number));
        let observed = Observation {
            at,
            pull: pin.url.to_ascii_lowercase(),
            head: pin.head_ref_oid,
            target: pin.base_ref_name,
            base: pin.base_ref_oid,
        };
        if let Err(error) = save(&dir, &path, &observed) {
            first_failure.get_or_insert(error);
        }
    }
    first_failure.map_or(Ok(()), Err)
}

fn save(dir: &Path, path: &Path, observed: &Observation) -> io::Result<()> {
    let old = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    if old
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str::<Observation>(line).into_iter().next())
        .is_some_and(|last| last.at > observed.at || last.same_pin(observed))
    {
        return Ok(());
    }
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(old.as_bytes())?;
    if !old.is_empty() && !old.ends_with('\n') {
        writeln!(temp)?;
    }
    serde_json::to_writer(&mut temp, observed)?;
    writeln!(temp)?;
    temp.as_file().sync_data()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests;
