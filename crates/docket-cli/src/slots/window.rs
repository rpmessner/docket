use super::{
    Config, Machine, Path, PathBuf, Read, Reader, Repository, Slots, allocation_of,
    allocation_usage, io, poll::Poll,
};
use docket_core::store_paths;
use docket_core::{capacity::BuildSettings, herdr};
use docket_platform::FileStamp;
use docket_window::{SlotInput, SlotObservation, SlotReader, SlotReading};
use std::{collections::BTreeMap, fs};

#[derive(Default)]
struct Projects {
    loaded: Option<(Repository, Machine)>,
    stamp: Option<ProjectStamp>,
}

#[derive(PartialEq, Eq)]
struct ProjectStamp {
    roots: Vec<PathBuf>,
    configured: Vec<PathBuf>,
    blocker_roots: Vec<PathBuf>,
    files: BTreeMap<PathBuf, FileStamp>,
}

impl ProjectStamp {
    fn read(roots: &[PathBuf], config: &Config, blocker_roots: &[PathBuf]) -> Option<Self> {
        let mut files = BTreeMap::new();
        if let Some(registry) = docket_platform::registry_dir() {
            for name in docket_platform::REGISTRY_FILES {
                stamp(&mut files, &registry.join(name))?;
            }
        }
        let checkouts: super::BTreeSet<_> = roots
            .iter()
            .chain(&config.repos)
            .chain(blocker_roots)
            .cloned()
            .map(docket_platform::expand_home)
            .collect();
        for root in checkouts {
            if !stamp(&mut files, &root)?.is_dir() {
                return None;
            }
            stamp(&mut files, &root.join("docket.toml"))?;
            let git = root.join(".git");
            // For a linked/separate Git directory, fall back to Git's normal
            // resolution rather than assuming where its shared records live.
            if !stamp(&mut files, &git)?.is_dir() {
                return None;
            }
            stamp(&mut files, &git.join("config"))?;
            if stamp(&mut files, &git.join("commondir"))?.exists() {
                return None;
            }
            let store = git.join(store_paths::ROOT);
            stamp(&mut files, &store)?;
            stamp(&mut files, &store.join(store_paths::BUILD_LIMIT))?;
            for name in [
                store_paths::GO,
                store_paths::KEPT,
                store_paths::MIGRATED,
                store_paths::HOLD,
            ] {
                stamp_entries(&mut files, &store.join(name), |_| true)?;
            }
            stamp_entries(&mut files, &root.join("tickets"), |p| {
                p.extension().is_some_and(|ext| ext == "md")
            })?;
        }
        Some(Self {
            roots: roots.to_vec(),
            configured: config.repos.clone(),
            blocker_roots: blocker_roots.to_vec(),
            files,
        })
    }
}

enum Entry {
    Missing,
    Present(fs::Metadata),
}

impl Entry {
    fn is_dir(&self) -> bool {
        matches!(self, Self::Present(meta) if meta.is_dir())
    }
    fn exists(&self) -> bool {
        matches!(self, Self::Present(_))
    }
}

fn stamp(files: &mut BTreeMap<PathBuf, FileStamp>, path: &Path) -> Option<Entry> {
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_symlink() => {
            files.insert(path.to_owned(), FileStamp::of(&meta)?);
            Some(Entry::Present(meta))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Some(Entry::Missing),
        _ => None,
    }
}

fn stamp_entries(
    files: &mut BTreeMap<PathBuf, FileStamp>,
    path: &Path,
    include: impl Fn(&Path) -> bool,
) -> Option<()> {
    if stamp(files, path)?.is_dir() {
        let Ok(entries) = fs::read_dir(path) else {
            return None;
        };
        for entry in entries {
            let Ok(entry) = entry else {
                return None;
            };
            let file = entry.path();
            if include(&file) && !stamp(files, &file)?.exists() {
                return None;
            }
        }
    }
    Some(())
}

impl Projects {
    fn read(
        &mut self,
        roots: &[PathBuf],
        config: &Config,
        blocker_roots: Option<&[PathBuf]>,
        mut load: impl FnMut(&Path) -> Result<Repository, docket_core::RepositoryError>,
    ) -> io::Result<Option<&(Repository, Machine)>> {
        let stamp = || ProjectStamp::read(roots, config, blocker_roots?);
        let before = stamp();
        if before.is_some() && self.stamp == before {
            return Ok(self.loaded.as_ref());
        }
        self.stamp = None;
        self.loaded = roots
            .iter()
            .find_map(|root| load(root).into_iter().next())
            .map(|reader| {
                let machine = Machine::load_with(&reader, config, load)?;
                Ok::<_, io::Error>((reader, machine))
            })
            .transpose()?;
        // Never retain an error/partial read, or tag old data with a stamp
        // collected only after a writer changed its inputs.
        if before.is_some()
            && self.loaded.as_ref().is_some_and(|(reader, machine)| {
                roots.first() == Some(&reader.root)
                    && machine.unread.is_empty()
                    && std::iter::once(reader)
                        .chain(machine.others.iter().map(|(_, repo)| repo))
                        .flat_map(|repo| repo.list(None, None))
                        .all(|ticket| {
                            ticket
                                .foreign_blockers
                                .values()
                                .all(|edge| edge.error.is_none())
                        })
            })
            && stamp() == before
        {
            self.stamp = before;
        }
        Ok(self.loaded.as_ref())
    }
}

/// Own one set of derived inputs per window, off the UI thread.
pub(crate) fn reader() -> SlotReader {
    let mut projects = Projects::default();
    let mut poll = Poll::default();
    Box::new(move |input| observe(input, &mut projects, &mut poll))
}

fn observe(
    input: SlotInput,
    projects: &mut Projects,
    poll: &mut Poll,
) -> io::Result<SlotObservation> {
    let SlotInput {
        config,
        limits,
        roots,
        reviews,
        collision_rosters,
    } = input;
    let blocker_config = Config::read().into_iter().next();
    let blocker_roots = blocker_config.as_ref().map(|c| c.repos.as_slice());
    let Some((reader, machine)) = projects.read(&roots, &config, blocker_roots, |root| {
        Repository::load_with(root, blocker_roots)
    })?
    else {
        return Ok(SlotObservation {
            snapshot: herdr::window_snapshot().into_iter().next(),
            slots: SlotReading::Loading,
            allocation: None,
        });
    };
    let settings = machine.rank_settings(
        reader,
        &BuildSettings::new(&limits, &config, machine.caps(reader)),
    )?;
    let (snapshot, _, slots) = machine.read_with(
        reader,
        &config,
        &settings,
        Reader::Window,
        Read {
            snapshot: herdr::window_observer(),
            data_dir: docket_platform::data_dir(),
            poll: Some(poll),
            pulls: |root: &Path| super::Pulls {
                reviews: reviews.get(root).cloned(),
                roster: collision_rosters.get(root).cloned(),
            },
            notify: |lines: &[super::WaitLine]| machine.notify(reader, &config, lines),
        },
    )?;
    let usage = match (&snapshot, &slots) {
        (Some(snapshot), Slots::Ranked(reading)) => allocation_usage(&limits, snapshot, reading),
        _ => None,
    };
    let allocation = limits
        .global
        .map(|total| allocation_of(total, settings, usage));
    let slots = match slots {
        Slots::Ranked(reading) => SlotReading::Ranked(reading),
        Slots::Paused(error) => SlotReading::paused(&error),
        Slots::Unranked | Slots::Refused(_) => SlotReading::Loading,
    };
    Ok(SlotObservation {
        snapshot,
        slots,
        allocation,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slots::{History, JobKind, LOCK_WAIT, Reading, WaitLine};
    use docket_core::{capacity::Limits, herdr::Snapshot, slots::history::Event};
    use jiff::Timestamp;
    use std::{io::Write as _, process::Command};

    const TICKET: &str = "---\nid: app-1\nstatus: open\ntitle: First\ntype: task\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: '2026-12-20'\nclosed: null\nclose_reason: null\ngo: {by: owner, at: '2026-12-20T00:00:00Z'}\n---\nBody\n";

    struct Fixture {
        config: Config,
        data_dir: PathBuf,
        history: History,
        projects: Projects,
        poll: Poll,
        reads: u32,
        _scratch: tempfile::TempDir,
    }

    impl Fixture {
        fn new() -> Self {
            let scratch = tempfile::tempdir().expect("scratch");
            let root = scratch.path().join("repo");
            fs::create_dir(&root).expect("checkout directory");
            assert!(
                Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(&root)
                    .status()
                    .expect("git")
                    .success()
            );
            Repository::init(&root, "app").expect("init");
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(root.join("tickets/app-1.md"))
                .expect("new ticket")
                .write_all(TICKET.as_bytes())
                .expect("ticket");
            let data_dir = scratch.path().join("data");
            Self {
                config: Config {
                    repos: vec![root],
                    ..Config::default()
                },
                history: History::new(&data_dir),
                data_dir,
                projects: Projects::default(),
                poll: Poll::default(),
                reads: 0,
                _scratch: scratch,
            }
        }

        fn root(&self) -> &Path {
            self.config.repos.first().expect("fixture repo")
        }

        // The window reader never waits for the slot lock: a read that finds it
        // held reports `Paused` and the next poll retries. Under load a sibling
        // test's fork can hold the descriptor for a moment, so poll until ranked.
        fn read(&mut self, total: u32, builds: &[String]) -> Reading {
            let started = std::time::Instant::now();
            loop {
                match self.read_once(total, builds) {
                    Slots::Ranked(reading) => return *reading,
                    Slots::Paused(reason)
                        if started.elapsed() < std::time::Duration::from_secs(60) =>
                    {
                        drop(reason);
                        std::thread::sleep(std::time::Duration::from_millis(20));
                    }
                    other @ (Slots::Unranked | Slots::Paused(_) | Slots::Refused(_)) => {
                        panic!("expected rank: {other:?}")
                    }
                }
            }
        }

        fn read_once(&mut self, total: u32, builds: &[String]) -> Slots {
            let (reader, machine) = self
                .projects
                .read(
                    &self.config.repos,
                    &self.config,
                    Some(&self.config.repos),
                    |path| {
                        self.reads = self.reads.saturating_add(1);
                        Repository::load(path)
                    },
                )
                .expect("read")
                .expect("projects");
            let mut limits = Limits::default();
            limits.global = Some(total);
            let settings = machine
                .rank_settings(
                    reader,
                    &BuildSettings::new(&limits, &self.config, machine.caps(reader)),
                )
                .expect("slot settings");
            let (_, _, slots) = machine
                .read_with(
                    reader,
                    &self.config,
                    &settings,
                    Reader::Window,
                    Read {
                        snapshot: || {
                            let mut snapshot = Snapshot::default();
                            snapshot.builds = builds.to_vec();
                            Ok(snapshot)
                        },
                        pulls: |_: &Path| super::super::Pulls::default(),
                        data_dir: Ok(self.data_dir.clone()),
                        poll: Some(&mut self.poll),
                        notify: |_: &[WaitLine]| {},
                    },
                )
                .expect("read slots");
            slots
        }

        fn grant_and_settle(&mut self) {
            let first = self.read(1, &[]);
            assert_eq!(first.granted.first().expect("grant").ticket, "app-1");
            assert!(first.lines.iter().any(|line| line.event == Event::Granted));
            let settled = self.read(1, &[]);
            assert_eq!(settled.lines, []);
            assert_eq!(settled.granted, first.granted);
        }
    }

    #[test]
    fn window_read_forecasts_an_approval_without_logging_or_granting_it() {
        use docket_core::slots::reading::Forecast;
        let mut fixture = Fixture::new();
        for (id, blocker) in [("app-2", "[]"), ("app-3", "[app-2]"), ("app-4", "[]")] {
            let body = TICKET
                .replace("id: app-1", &format!("id: {id}"))
                .replace("blocked_by: []", &format!("blocked_by: {blocker}"))
                // The Backlog, where an unapproved ticket waits for its Approve.
                .replace("status: open", "status: deferred")
                .replace("go: {by: owner, at: '2026-12-20T00:00:00Z'}\n", "")
                // app-4 was kept in the Backlog, so no row asks about it.
                .replace(
                    "Body\n",
                    if id == "app-4" {
                        "Body\n\n## Notes\n- 2026-12-18 owner: Backlog\n"
                    } else {
                        "Body\n"
                    },
                );
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(fixture.root().join(format!("tickets/{id}.md")))
                .expect("new ticket")
                .write_all(body.as_bytes())
                .expect("ticket");
        }
        fixture.grant_and_settle();
        let before = fixture.history.read().expect("history");
        let reading = fixture.read(1, &[]);
        assert_eq!(reading.forecast.get("app-2"), Some(&Forecast::Place(1)));
        assert_eq!(reading.forecast.get("app-3"), Some(&Forecast::Blocked));
        assert!(!reading.forecast.contains_key("app-1"));
        assert!(!reading.forecast.contains_key("app-4"), "no row shows it");
        assert_eq!(reading.lines, []);
        assert_eq!(reading.waiting, []);
        assert_eq!(fixture.history.read().expect("history"), before);
    }

    #[test]
    fn a_window_read_uses_the_connect_lock_in_its_data_directory() {
        let mut fixture = Fixture::new();
        fs::create_dir(&fixture.data_dir).expect("data directory");
        let connection =
            fs::File::create(fixture.data_dir.join("connect.lock")).expect("connect lock");
        connection.try_lock().expect("foreman connected");
        assert!(fixture.read(1, &[]).granted.is_empty());
        drop(connection);
        fixture.grant_and_settle();
    }

    #[test]
    fn unchanged_poll_does_not_read_ticket_bodies_again() {
        let mut fixture = Fixture::new();
        fixture.grant_and_settle();
        assert_eq!(fixture.read(1, &[]).granted.len(), 1);
        assert_eq!(
            fixture.reads, 1,
            "the unchanged polls must not load the ticket again"
        );
    }

    #[test]
    fn edited_ticket_leaves_its_grant_on_the_next_poll() {
        let mut fixture = Fixture::new();
        fixture.grant_and_settle();
        let closed = TICKET
            .replace("status: open", "status: closed")
            .replace("closed: null", "closed: '2026-12-20'")
            .replace("go: {by: owner, at: '2026-12-20T00:00:00Z'}\n", "");
        // An in-place edit does not change the ticket directory timestamp.
        fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(fixture.root().join("tickets/app-1.md"))
            .expect("open ticket")
            .write_all(closed.as_bytes())
            .expect("close ticket in place");
        let after = fixture.read(1, &[]);
        assert_eq!(after.granted, []);
        assert!(after.lines.iter().any(|line| line.event == Event::Left));
    }

    #[test]
    fn new_hold_releases_its_grant_on_the_next_poll() {
        let mut fixture = Fixture::new();
        fixture.grant_and_settle();
        Repository::load(fixture.root())
            .expect("repo")
            .hold(
                "app-1",
                "wait for scope",
                "rescope",
                "fixture",
                &fixture.config.repos,
            )
            .expect("hold");
        let after = fixture.read(1, &[]);
        assert_eq!(after.granted, []);
        assert!(after.lines.iter().any(|line| line.event == Event::Left));
    }

    #[test]
    fn new_herdr_build_consumes_its_grant_on_the_next_poll() {
        let mut fixture = Fixture::new();
        fixture.grant_and_settle();
        let after = fixture.read(1, &["app-1".into()]);
        assert_eq!(after.granted, []);
        assert_eq!(after.ungranted, []);
        assert!(after.lines.iter().any(|line| line.event == Event::Started));
        assert_eq!(fixture.reads, 1);
    }

    #[test]
    fn another_readers_history_tail_takes_effect_on_the_next_poll() {
        let mut fixture = Fixture::new();
        fixture.grant_and_settle();
        let lock = fixture.history.lock(LOCK_WAIT).expect("machine lock");
        fixture
            .history
            .append(&[WaitLine::new(
                Timestamp::now(),
                Event::Left,
                "app",
                "app-1",
                JobKind::New,
            )])
            .expect("append from another reader");
        drop(lock);
        let after = fixture.read(1, &[]);
        assert_eq!(after.granted.len(), 1);
        assert!(after.lines.iter().any(|line| line.event == Event::Granted));
        assert_eq!(fixture.reads, 1);
    }

    #[test]
    fn raising_the_limit_grants_the_waiting_ticket_on_the_next_poll() {
        let mut fixture = Fixture::new();
        assert_eq!(fixture.read(0, &[]).waiting.len(), 1);
        assert_eq!(fixture.read(0, &[]).lines, []);
        let after = fixture.read(1, &[]);
        assert_eq!(after.granted.len(), 1);
        assert_eq!(after.waiting, []);
        assert_eq!(fixture.reads, 1);
    }
}
