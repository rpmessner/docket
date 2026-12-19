//! Build limits are preferences. The live terminal snapshot never goes to disk.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
    thread,
    time::{Duration, Instant},
};
use toml_edit::{DocumentMut, Item, Table, TableLike};

#[derive(Default, Deserialize)]
struct Settings {
    #[serde(default)]
    builds: Limits,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub global: Option<u32>,
    // Accept pre-cutover configs without applying one prefix's cap to other clones.
    #[serde(rename = "repos")]
    _legacy: BTreeMap<String, u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Capacity {
    pub limit: Option<u32>,
    pub running: Option<usize>,
    pub ids: Option<Vec<String>>,
    pub repo_limit: Option<u32>,
    pub repo_running: Option<usize>,
    pub remaining: Option<usize>,
}

// A grouped build uses one slot, identified by its first valid ticket.
// Any member can bring the group under a repo cap.
fn primary_ids<'a>(labels: &'a [String], prefix: Option<&str>) -> Vec<&'a str> {
    let mut seen = std::collections::BTreeSet::new();
    labels
        .iter()
        .filter(|label| {
            prefix.is_none_or(|key| {
                crate::herdr::ticket_ids(label)
                    .any(|id| id.split_once('-').is_some_and(|(p, _)| p == key))
            })
        })
        .filter_map(|label| crate::herdr::ticket_ids(label).next())
        .filter(|id| seen.insert(*id))
        .collect()
}

fn free((limit, count): (u32, usize)) -> usize {
    usize::try_from(limit)
        .unwrap_or(usize::MAX)
        .saturating_sub(count)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotWait {
    LimitUnset,
    LimitReached,
}

impl Capacity {
    /// Rank the whole ready queue before any view filters. Unknown liveness
    /// grants no slots but is not evidence of a wait either.
    pub fn slot_waits(
        &self,
        repo: &crate::Repository,
        unclaimed: impl Fn(&crate::Ticket) -> bool,
    ) -> BTreeMap<String, SlotWait> {
        if self.running.is_none() {
            return BTreeMap::new();
        }
        let why = if self.limit.is_none() {
            SlotWait::LimitUnset
        } else {
            SlotWait::LimitReached
        };
        repo.ready_go_with_live(None, None, Some(&std::collections::BTreeSet::new()))
            .into_iter()
            .filter(|ticket| unclaimed(ticket))
            .skip(self.remaining.unwrap_or_default())
            .map(|ticket| (ticket.id.clone(), why))
            .collect()
    }

    /// With a live count and room under the repo cap, only the owner's choice is missing.
    #[must_use]
    pub fn waiting_for_limit(&self) -> bool {
        self.limit.is_none()
            && self.running.is_some()
            && self
                .repo_limit
                .is_none_or(|limit| self.repo_running.is_some_and(|n| free((limit, n)) > 0))
    }
}

impl Limits {
    #[must_use]
    pub fn capacity(
        &self,
        prefix: Option<&str>,
        repo_limit: Option<u32>,
        live: Option<&[String]>,
    ) -> Capacity {
        let ids = live.map(|labels| {
            primary_ids(labels, None)
                .into_iter()
                .map(str::to_owned)
                .collect()
        });
        let running = ids.as_ref().map(Vec::len);
        let repo_running = prefix
            .zip(live)
            .map(|(key, labels)| primary_ids(labels, Some(key)).len());
        let remaining = self.global.zip(running).map(free).map(|slots| {
            repo_limit
                .zip(repo_running)
                .map(free)
                .map_or(slots, |repo| slots.min(repo))
        });
        Capacity {
            limit: self.global,
            running,
            ids,
            repo_limit,
            repo_running,
            remaining,
        }
    }

    /// # Errors
    /// Refuses unreadable or malformed settings rather than assuming unlimited work.
    pub fn read(path: &Path) -> io::Result<Self> {
        Ok(toml::from_str::<Settings>(&source(path)?)
            .map_err(io::Error::other)?
            .builds)
    }

    /// Edit one limit without rewriting unrelated preferences or comments.
    /// # Errors
    /// Waits up to 2s for other writers; refuses malformed config, a busy lock and failed publication.
    pub fn set_global(path: &Path, limit: Option<u32>) -> io::Result<Self> {
        edit_config(path, |doc| Self::write_global(doc, limit)).map(|(limits, _)| limits)
    }

    pub(crate) fn set_checked(
        path: &Path,
        limit: Option<u32>,
        check: impl FnOnce(Option<u32>) -> io::Result<bool>,
    ) -> io::Result<(Self, bool)> {
        edit_config(path, |doc| {
            let prior = toml::from_str::<Settings>(&doc.to_string()).map_err(io::Error::other)?;
            if !check(prior.builds.global)? {
                return Ok(false);
            }
            Self::write_global(doc, limit)
        })
    }

    fn write_global(doc: &mut DocumentMut, limit: Option<u32>) -> io::Result<bool> {
        let builds = table(doc.as_table_mut(), "builds")?;
        if let Some(value) = limit {
            builds.insert("global", toml_edit::value(i64::from(value)));
        } else {
            builds.remove("global");
        }
        Ok(true)
    }
}

/// Longest wait for a docket lock file. A concurrent fork can hold a copy of the
/// descriptor until its exec (flock is per open file description), which is far
/// shorter than this; a competing writer that outlasts it is refused. Short enough
/// for window handlers.
pub(crate) const LOCK_WAIT: Duration = Duration::from_secs(2);
/// Longest wait for a foreign read's shared lock. Long enough for a fork-to-exec
/// window to close; short enough that a read never stalls behind a real writer.
pub(crate) const READ_LOCK_WAIT: Duration = Duration::from_millis(50);
const LOCK_RETRY: Duration = Duration::from_millis(5);

/// Take an exclusive lock, retrying `try_lock` until `bound`. A lock still held
/// after `bound` is a competing writer and fails with `WouldBlock`.
pub(crate) fn lock_within(file: &fs::File, bound: Duration) -> io::Result<()> {
    retry_within(bound, || file.try_lock()).map_err(|e| match e {
        fs::TryLockError::WouldBlock => io::Error::other(fs::TryLockError::WouldBlock),
        fs::TryLockError::Error(error) => error,
    })
}

/// Shared variant of `lock_within` for reads. A refusal keeps the plain
/// `try_lock_shared` error shape (`WouldBlock` kind) that readers already report.
pub(crate) fn lock_shared_within(file: &fs::File, bound: Duration) -> io::Result<()> {
    retry_within(bound, || file.try_lock_shared()).map_err(io::Error::from)
}

fn retry_within(
    bound: Duration,
    attempt: impl Fn() -> Result<(), fs::TryLockError>,
) -> Result<(), fs::TryLockError> {
    let start = Instant::now();
    loop {
        match attempt() {
            Err(fs::TryLockError::WouldBlock) if start.elapsed() < bound => {
                thread::sleep(LOCK_RETRY);
            }
            result => return result,
        }
    }
}

// A false result leaves even the original TOML formatting and mtime untouched.
pub(crate) fn edit_config(
    path: &Path,
    edit: impl FnOnce(&mut DocumentMut) -> io::Result<bool>,
) -> io::Result<(Limits, bool)> {
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("missing config directory"))?;
    fs::create_dir_all(dir)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("config.lock"))?;
    lock_within(&lock, LOCK_WAIT)?;
    if path.is_symlink() {
        return Err(io::Error::other("cannot replace symlinked config"));
    }
    let text = source(path)?;
    let mut doc = text.parse::<DocumentMut>().map_err(io::Error::other)?;
    let changed = edit(&mut doc)?;
    let updated = doc.to_string();
    let settings = toml::from_str::<Settings>(&updated).map_err(io::Error::other)?;
    if !changed {
        return Ok((settings.builds, false));
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(updated.as_bytes())?;
    tmp.as_file().sync_all()?;
    if source(path)? != text {
        return Err(io::Error::other("config changed; retry"));
    }
    tmp.persist(path).map_err(|e| e.error)?;
    Ok((settings.builds, true))
}

fn source(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        result => result,
    }
}

fn table<'a>(parent: &'a mut dyn TableLike, key: &str) -> io::Result<&'a mut dyn TableLike> {
    parent
        .entry(key)
        .or_insert(Item::Table(Table::new()))
        .as_table_like_mut()
        .ok_or_else(|| io::Error::other(format!("expected a table for {key}")))
}

#[cfg(test)]
mod lock_within_tests {
    use super::{LOCK_WAIT, READ_LOCK_WAIT, lock_shared_within, lock_within};
    use std::time::Duration;
    use std::{fs, io, path::Path, thread};

    fn open(dir: &Path) -> fs::File {
        fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("lock"))
            .unwrap()
    }

    #[test]
    fn lock_within_refuses_a_lock_held_past_the_bound() {
        let dir = tempfile::tempdir().unwrap();
        let holder = open(dir.path());
        holder.lock().unwrap();
        let error = lock_within(&open(dir.path()), Duration::ZERO).unwrap_err();
        assert!(format!("{error:?}").contains("WouldBlock"), "{error:?}");
    }

    #[test]
    fn lock_within_takes_a_lock_released_during_the_wait() {
        let dir = tempfile::tempdir().unwrap();
        let holder = open(dir.path());
        holder.lock().unwrap();
        let waiter = open(dir.path());
        let caller = thread::spawn(move || lock_within(&waiter, LOCK_WAIT));
        drop(holder);
        caller
            .join()
            .unwrap()
            .expect("a briefly held lock is taken within the bound");
    }

    #[test]
    fn shared_wait_refuses_an_exclusive_lock_held_past_the_bound() {
        let dir = tempfile::tempdir().unwrap();
        let holder = open(dir.path());
        holder.lock().unwrap();
        let error = lock_shared_within(&open(dir.path()), Duration::ZERO).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WouldBlock, "{error:?}");
    }

    #[test]
    fn shared_wait_takes_a_lock_released_during_the_wait() {
        let dir = tempfile::tempdir().unwrap();
        let holder = open(dir.path());
        holder.lock().unwrap();
        let reader = open(dir.path());
        let caller = thread::spawn(move || lock_shared_within(&reader, READ_LOCK_WAIT));
        drop(holder);
        caller
            .join()
            .unwrap()
            .expect("a lock released within the read bound is taken");
    }
}
