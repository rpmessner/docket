//! Build limits are preferences. The live terminal snapshot never goes to disk.
use crate::coordinator::Config;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
use toml_edit::{DocumentMut, Item, Table, TableLike};

#[derive(Default, Deserialize)]
struct Settings {
    #[serde(default)]
    builds: Limits,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    /// The machine's total builds: the build limit plus one guaranteed slot per unparked project.
    pub global: Option<u32>,
    /// Project roots, top first. Unlisted projects rank last, in `repos` order.
    pub order: Vec<PathBuf>,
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
    let mut seen = BTreeSet::new();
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
    /// Waiting in the machine's line in the wait history (docs/specs/build-slots.md).
    InLine,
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
        repo.ready_go_with_live(None, None, Some(&BTreeSet::new()))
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

/// The machine's build settings as the config file says them. Ranking reads the
/// converted `slots::SlotSettings`, never this file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildSettings {
    /// The owner's total. `None` when unset, so nothing can start.
    pub total: Option<u32>,
    /// Configured projects, without duplicates, in `repos` order.
    pub repos: Vec<PathBuf>,
    /// The owner's project order, top first.
    pub order: Vec<PathBuf>,
    /// Configured projects that are parked.
    pub parked: BTreeSet<PathBuf>,
    /// Optional per-project caps, applied after the guarantee. The caller supplies them.
    pub caps: BTreeMap<PathBuf, u32>,
}

impl BuildSettings {
    #[must_use]
    pub fn new(limits: &Limits, config: &Config, caps: BTreeMap<PathBuf, u32>) -> Self {
        let mut repos: Vec<PathBuf> = Vec::new();
        for root in config
            .repos
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
        {
            if !repos.contains(&root) {
                repos.push(root);
            }
        }
        let parked = repos
            .iter()
            .filter(|root| config.is_parked(root))
            .cloned()
            .collect();
        Self {
            total: limits.global,
            repos,
            order: limits
                .order
                .iter()
                .cloned()
                .map(docket_platform::expand_home)
                .collect(),
            parked,
            caps,
        }
    }

    /// One guaranteed slot per unparked project.
    #[must_use]
    pub fn guaranteed(&self) -> usize {
        self.repos
            .iter()
            .filter(|root| !self.parked.contains(*root))
            .count()
    }

    /// The total minus the guaranteed slots, never below zero.
    #[must_use]
    pub fn shared(&self) -> Option<u32> {
        self.total
            .map(|total| total.saturating_sub(u32::try_from(self.guaranteed()).unwrap_or(u32::MAX)))
    }

    /// Configured projects, the owner's order first; unlisted projects keep `repos` order.
    #[must_use]
    pub fn ordered(&self) -> Vec<&PathBuf> {
        let mut ranked: Vec<(usize, usize, &PathBuf)> = self
            .repos
            .iter()
            .enumerate()
            .map(|(index, root)| {
                let place = self
                    .order
                    .iter()
                    .position(|listed| listed == root)
                    .unwrap_or(self.order.len());
                (place, index, root)
            })
            .collect();
        ranked.sort();
        ranked.into_iter().map(|(_, _, root)| root).collect()
    }

    /// The rank's view: projects in `ordered()` order, each named by its ticket prefix.
    /// An unset total becomes 0, so nothing can start, as with the no-limit path.
    /// # Errors
    /// Returns the first configured project with no prefix in `names`.
    pub fn slot_settings(
        &self,
        names: &BTreeMap<PathBuf, String>,
    ) -> Result<crate::slots::SlotSettings, PathBuf> {
        let projects = self
            .ordered()
            .into_iter()
            .map(|root| {
                Ok(crate::slots::ProjectSlots {
                    name: names.get(root).ok_or_else(|| root.clone())?.clone(),
                    parked: self.parked.contains(root),
                    cap: self
                        .caps
                        .get(root)
                        .map(|cap| usize::try_from(*cap).unwrap_or(usize::MAX)),
                })
            })
            .collect::<Result<Vec<_>, PathBuf>>()?;
        Ok(crate::slots::SlotSettings {
            total: self
                .total
                .map_or(0, |total| usize::try_from(total).unwrap_or(usize::MAX)),
            projects,
            lending: crate::slots::Lending::default(),
        })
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
        let limits = toml::from_str::<Settings>(&source(path)?)
            .map_err(io::Error::other)?
            .builds;
        limits.check()?;
        Ok(limits)
    }

    /// Refuse an order with an empty or repeated project; a malformed type fails to parse.
    fn check(&self) -> io::Result<()> {
        let mut seen = BTreeSet::new();
        for root in &self.order {
            if root.as_os_str().is_empty() {
                return Err(io::Error::other("[builds] order has an empty project path"));
            }
            if !seen.insert(root) {
                return Err(io::Error::other(format!(
                    "[builds] order lists {} twice",
                    root.display()
                )));
            }
        }
        Ok(())
    }

    /// Set the owner's project order. An empty list removes it.
    /// # Errors
    /// Refuses repeated or empty projects, malformed config, a busy lock and failed publication.
    pub fn set_order(path: &Path, order: &[PathBuf]) -> io::Result<Self> {
        Self::write_order(path, order, None)
    }

    /// Save the window's move only if the order it was based on is still current.
    /// # Errors
    /// As for [`Self::set_order`], or if another writer changed the order.
    pub fn set_order_if(path: &Path, order: &[PathBuf], expected: &[PathBuf]) -> io::Result<Self> {
        Self::write_order(path, order, Some(expected))
    }

    fn write_order(
        path: &Path,
        order: &[PathBuf],
        expected: Option<&[PathBuf]>,
    ) -> io::Result<Self> {
        Self {
            order: order.to_vec(),
            ..Self::default()
        }
        .check()?;
        edit_config(path, |doc| {
            if let Some(expected) = expected {
                let prior =
                    toml::from_str::<Settings>(&doc.to_string()).map_err(io::Error::other)?;
                if prior.builds.order != expected {
                    return Err(io::Error::other("the order changed since it was loaded"));
                }
            }
            let builds = table(doc.as_table_mut(), "builds")?;
            if order.is_empty() {
                builds.remove("order");
            } else {
                let mut paths = toml_edit::Array::new();
                for root in order {
                    paths.push(
                        root.to_str()
                            .ok_or_else(|| io::Error::other("Project path is not UTF-8"))?,
                    );
                }
                builds.insert("order", toml_edit::value(paths));
            }
            Ok(true)
        })
        .map(|(limits, _)| limits)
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

#[cfg(test)]
mod slot_settings_tests {
    use super::{BuildSettings, Limits};
    use crate::coordinator::Config;
    use crate::slots::{Lending, ProjectSlots};
    use std::io::Write;
    use std::{collections::BTreeMap, path::PathBuf};

    fn roots(names: &[&str]) -> Vec<PathBuf> {
        names
            .iter()
            .map(|name| PathBuf::from(format!("/nope/{name}")))
            .collect()
    }

    fn slots(total: Option<u32>, names: &[&str], parked: &[&str]) -> BuildSettings {
        let config = Config {
            repos: roots(names),
            parked: roots(parked).into_iter().collect(),
            ..Config::default()
        };
        let limits = Limits {
            global: total,
            ..Limits::default()
        };
        BuildSettings::new(&limits, &config, BTreeMap::new())
    }

    #[test]
    fn total_minus_unparked_is_shared() {
        let s = slots(Some(8), &["a", "b", "c"], &[]);
        assert_eq!((s.total, s.guaranteed(), s.shared()), (Some(8), 3, Some(5)));
    }

    #[test]
    fn parking_moves_a_guaranteed_slot_into_shared() {
        let s = slots(Some(8), &["a", "b", "c"], &["c"]);
        assert_eq!((s.guaranteed(), s.shared()), (2, Some(6)));
    }

    #[test]
    fn shared_never_goes_below_zero() {
        let s = slots(Some(3), &["a", "b", "c", "d"], &[]);
        assert_eq!((s.guaranteed(), s.shared()), (4, Some(0)));
    }

    #[test]
    fn unset_total_has_no_shared_number() {
        let s = slots(None, &["a", "b", "c"], &[]);
        assert_eq!((s.guaranteed(), s.shared()), (3, None));
    }

    #[test]
    fn duplicate_repos_count_once() {
        let s = slots(Some(8), &["a", "a", "b"], &[]);
        assert_eq!(s.guaranteed(), 2);
    }

    #[test]
    fn unlisted_projects_rank_last_in_repos_order() {
        let mut s = slots(Some(8), &["dotfiles", "skills", "docket", "other"], &[]);
        s.order = roots(&["docket", "skills", "dotfiles"]);
        let names: Vec<_> = s
            .ordered()
            .into_iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap().to_owned())
            .collect();
        assert_eq!(names, ["docket", "skills", "dotfiles", "other"]);
    }

    fn write(dir: &std::path::Path, text: &str) -> PathBuf {
        let path = dir.join("config.toml");
        std::fs::File::create(&path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        path
    }

    #[test]
    fn read_refuses_a_malformed_order() {
        let dir = tempfile::tempdir().unwrap();
        for text in [
            "[builds]\norder = \"docket\"\n",
            "[builds]\norder = [1]\n",
            "[builds]\norder = [\"/a\", \"/a\"]\n",
            "[builds]\norder = [\"\"]\n",
        ] {
            let path = write(dir.path(), text);
            assert!(Limits::read(&path).is_err(), "{text}");
        }
    }

    #[test]
    fn set_order_keeps_unrelated_settings_and_comments() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(
            dir.path(),
            "# keep me\nnotifications = false\n[builds]\nglobal = 8 # the total\n",
        );
        let limits = Limits::set_order(&path, &roots(&["docket", "skills"])).unwrap();
        assert_eq!(limits.order, roots(&["docket", "skills"]));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("# keep me"), "{text}");
        assert!(text.contains("notifications = false"), "{text}");
        assert!(text.contains("global = 8 # the total"), "{text}");
        assert_eq!(Limits::read(&path).unwrap().global, Some(8));
    }

    #[test]
    fn set_order_refuses_duplicates_and_leaves_the_file_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "[builds]\nglobal = 8\n");
        assert!(Limits::set_order(&path, &roots(&["a", "a"])).is_err());
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "[builds]\nglobal = 8\n"
        );
    }

    #[test]
    fn set_order_replaces_a_malformed_order_that_reads_refuse() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "[builds]\norder = \"docket\"\n");
        assert!(Limits::read(&path).is_err());
        Limits::set_order(&path, &roots(&["a"])).unwrap();
        assert_eq!(Limits::read(&path).unwrap().order, roots(&["a"]));
    }

    fn names() -> BTreeMap<PathBuf, String> {
        [("a", "docket"), ("b", "skills"), ("c", "dotfiles")]
            .into_iter()
            .map(|(root, name)| (PathBuf::from(format!("/nope/{root}")), name.to_owned()))
            .collect()
    }

    #[test]
    fn converts_into_the_rank_settings_in_project_order() {
        let mut s = slots(Some(8), &["a", "b", "c"], &["b"]);
        s.order = roots(&["c"]);
        s.caps.insert(PathBuf::from("/nope/a"), 2);
        let converted = s.slot_settings(&names()).unwrap();
        assert_eq!(converted.total, 8);
        assert_eq!(
            converted.projects,
            [
                ProjectSlots {
                    name: "dotfiles".into(),
                    parked: false,
                    cap: None,
                },
                ProjectSlots {
                    name: "docket".into(),
                    parked: false,
                    cap: Some(2),
                },
                ProjectSlots {
                    name: "skills".into(),
                    parked: true,
                    cap: None,
                },
            ]
        );
        assert_eq!(converted.shared(), 6);
        assert_eq!(converted.lending, Lending::On);
    }

    #[test]
    fn unset_total_converts_to_zero_and_an_unnamed_project_is_refused() {
        let s = slots(None, &["a"], &[]);
        assert_eq!(s.slot_settings(&names()).unwrap().total, 0);
        let mut unnamed = names();
        unnamed.remove(&PathBuf::from("/nope/a"));
        assert_eq!(
            s.slot_settings(&unnamed).unwrap_err(),
            PathBuf::from("/nope/a")
        );
    }

    #[test]
    fn empty_order_removes_the_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "[builds]\nglobal = 8\norder = [\"/a\"]\n");
        Limits::set_order(&path, &[]).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("order"), "{text}");
        assert_eq!(Limits::read(&path).unwrap().global, Some(8));
    }
}
