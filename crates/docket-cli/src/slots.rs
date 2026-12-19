//! Ranking on read for `docket capacity` (docs/specs/build-slots.md, decision
//! 21). Every configured project is loaded; then, under one machine lock, the
//! reader reads Herdr and the wait history, ranks, and appends the new lines.
use crate::output::Facts;
use docket_core::question::delivery::Wake;
use docket_core::{
    Repository, Status, Ticket,
    capacity::{BuildSettings, Limits},
    coordinator::Config,
    herdr::{self, Snapshot},
    pickup::Pickup,
    slots::{
        Job, JobKind, Occupied, SlotSettings,
        history::History,
        inputs, notice,
        reading::{self, Reading, Seen},
    },
};
use jiff::{Timestamp, Unit, tz::TimeZone};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::{Path, PathBuf},
    time::Duration,
};

/// Longest wait for another reader's read, rank and append. It covers a full
/// Herdr snapshot, which is taken under the lock.
const LOCK_WAIT: Duration = Duration::from_secs(15);

/// What this read did with slots.
#[derive(Debug)]
pub(super) enum Slots {
    /// No total is set, or Herdr is unavailable: nothing is ranked or granted, as before.
    Unranked,
    /// The history could not be read or saved: nothing is granted.
    Paused(String),
    Ranked(Reading),
}

impl Slots {
    /// "Slots paused: history not saved (reason)", when paused.
    pub(super) fn paused(&self) -> Option<String> {
        match self {
            Self::Paused(reason) => Some(format!("Slots paused: history not saved ({reason})")),
            Self::Unranked | Self::Ranked(_) => None,
        }
    }
}

/// One project as the rank sees it.
struct Project<'a> {
    repo: &'a Repository,
    parked: bool,
    facts: Facts,
}

/// Every configured project, loaded. The reader's own checkout stands in for
/// its project; a reader that is not configured joins as an unlisted project.
pub(super) struct Machine {
    others: Vec<(PathBuf, Repository)>,
    /// Configured roots that did not load. They keep their guaranteed slot, with no work.
    unread: Vec<PathBuf>,
    /// The reader's configured root, if any.
    reader_root: Option<PathBuf>,
}

impl Machine {
    /// # Errors
    /// Refuses two projects with one ticket prefix: the rank keys projects by prefix.
    pub(super) fn load(reader: &Repository, config: &Config) -> io::Result<Self> {
        let mut machine = Self {
            others: Vec::new(),
            unread: Vec::new(),
            reader_root: None,
        };
        let mut seen: BTreeMap<String, PathBuf> = BTreeMap::new();
        if let Some(prefix) = reader.prefix() {
            seen.insert(prefix.to_owned(), reader.root.clone());
        }
        let mut roots: Vec<PathBuf> = Vec::new();
        for root in config
            .repos
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
        {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
        for root in roots {
            let Ok(repo) = Repository::load(&root) else {
                machine.unread.push(root);
                continue;
            };
            let Some(prefix) = repo.prefix().map(str::to_owned) else {
                machine.unread.push(root);
                continue;
            };
            if reader.prefix() == Some(prefix.as_str()) && machine.reader_root.is_none() {
                machine.reader_root = Some(root);
                continue;
            }
            if let Some(first) = seen.insert(prefix.clone(), root.clone()) {
                return Err(io::Error::other(format!(
                    "{} and {} both use ticket prefix {prefix}; slots need one prefix per project",
                    first.display(),
                    root.display()
                )));
            }
            machine.others.push((root, repo));
        }
        Ok(machine)
    }

    /// Every project's optional cap, by root.
    pub(super) fn caps(&self, reader: &Repository) -> BTreeMap<PathBuf, u32> {
        let reader_cap = reader.repo_limit.map(|cap| (self.reader(reader), cap));
        self.others
            .iter()
            .filter_map(|(root, repo)| Some((root.clone(), repo.repo_limit?)))
            .chain(reader_cap)
            .collect()
    }

    fn reader(&self, reader: &Repository) -> PathBuf {
        self.reader_root
            .clone()
            .unwrap_or_else(|| reader.root.clone())
    }

    /// The rank's settings: the configured projects, plus the reader when it
    /// is not configured. A project that did not load is named by its root.
    fn rank_settings(
        &self,
        reader: &Repository,
        settings: &BuildSettings,
    ) -> io::Result<SlotSettings> {
        let mut settings = settings.clone();
        let root = self.reader(reader);
        if !settings.repos.contains(&root) {
            settings.repos.push(root.clone());
        }
        let mut names: BTreeMap<PathBuf, String> = self
            .others
            .iter()
            .filter_map(|(root, repo)| Some((root.clone(), repo.prefix()?.to_owned())))
            .collect();
        names.extend(
            self.unread
                .iter()
                .map(|root| (root.clone(), root.display().to_string())),
        );
        names.insert(
            root.clone(),
            reader
                .prefix()
                .map_or_else(|| root.display().to_string(), str::to_owned),
        );
        settings
            .slot_settings(&names)
            .map_err(|root| io::Error::other(format!("{} has no ticket prefix", root.display())))
    }

    fn projects<'a>(
        &'a self,
        reader: &'a Repository,
        config: &Config,
    ) -> io::Result<Vec<Project<'a>>> {
        // Each project's facts may wait on its forge for open pulls; read them side by side.
        let repos: Vec<(&Path, &Repository)> = std::iter::once((reader.root.as_path(), reader))
            .chain(
                self.others
                    .iter()
                    .map(|(root, repo)| (root.as_path(), repo)),
            )
            .collect();
        let facts: Vec<io::Result<Facts>> = std::thread::scope(|scope| {
            let reads: Vec<_> = repos
                .iter()
                .map(|(_, repo)| scope.spawn(|| Facts::read(repo, None)))
                .collect();
            reads
                .into_iter()
                .map(|read| {
                    read.join()
                        .unwrap_or_else(|_panic| Err(io::Error::other("reading a project failed")))
                })
                .collect()
        });
        let mut projects = Vec::new();
        for (index, ((root, repo), facts)) in repos.into_iter().zip(facts).enumerate() {
            // The reader's own errors stop the read. Another project's records
            // that cannot be read leave it with no startable work, like a
            // project that did not load; its builds still count.
            let facts = match facts {
                Ok(facts) => facts,
                Err(error) if index == 0 => return Err(error),
                Err(_unreadable) => continue,
            };
            projects.push(Project {
                parked: config.is_parked(root),
                repo,
                facts,
            });
        }
        Ok(projects)
    }

    /// Rank on read. Returns the Herdr snapshot taken under the lock, the
    /// reader's facts with it, and what happened to slots.
    /// # Errors
    /// Fails when a project's records cannot be read.
    pub(super) fn read(
        &self,
        reader: &Repository,
        config: &Config,
        settings: &BuildSettings,
    ) -> io::Result<(Option<Snapshot>, Facts, Slots)> {
        let mut projects = self.projects(reader, config)?;
        // The snapshot is taken under the lock, so readers see builds in order.
        let locked = docket_platform::data_dir().and_then(|dir| {
            let history = History::new(&dir);
            let lock = history.lock(LOCK_WAIT)?;
            Ok((history, lock))
        });
        let Ok(snapshot) = herdr::snapshot() else {
            return Ok((None, reader_facts(projects), Slots::Unranked));
        };
        for project in &mut projects {
            project.facts.observe(project.repo, &snapshot);
        }
        let slots = match locked {
            Err(error) => Slots::Paused(error.to_string()),
            Ok((history, lock)) => {
                let settings = self.rank_settings(reader, settings)?;
                let outcome = match history.read() {
                    Err(error) => Slots::Paused(error.to_string()),
                    Ok(lines) => {
                        // A capacity read from a checkout is its coordinator reading its grants.
                        let reading =
                            rank(&projects, &snapshot, &settings, &lines, reader.prefix());
                        match history.append(&reading.lines) {
                            Ok(()) => Slots::Ranked(reading),
                            Err(error) => Slots::Paused(error.to_string()),
                        }
                    }
                };
                drop(lock);
                outcome
            }
        };
        self.notify(reader, config, &slots);
        Ok((Some(snapshot), reader_facts(projects), slots))
    }

    /// The project whose ticket prefix this is, by its configured root.
    fn root_of(&self, reader: &Repository, prefix: &str) -> Option<PathBuf> {
        if reader.prefix() == Some(prefix) {
            return Some(self.reader(reader));
        }
        self.others
            .iter()
            .find(|(_, repo)| repo.prefix() == Some(prefix))
            .map(|(root, _)| root.clone())
    }

    /// One notice per grant this read wrote (decision 22). Parked or unreachable
    /// routes send nothing; a refused or unknown delivery is not retried, as
    /// ready notices are not after an ambiguous paste.
    fn notify(&self, reader: &Repository, config: &Config, slots: &Slots) {
        let Slots::Ranked(reading) = slots else {
            return;
        };
        let owed = notice::owed(&reading.lines);
        if owed.is_empty() {
            return;
        }
        let zone = TimeZone::system();
        let snapshot = herdr::coordinator_snapshot();
        for line in owed {
            let Some(root) = self.root_of(reader, &line.project) else {
                continue;
            };
            let Some(start_by) = notice::start_by(line, &zone) else {
                continue;
            };
            let route = config.resolve(&root, &snapshot);
            let wake = Wake::Granted {
                ticket: line.ticket.clone(),
                job: line.job,
                start_by,
            };
            drop(wake.attempt(&route));
        }
    }
}

/// The reader's facts: the first project is always the reader.
fn reader_facts(projects: Vec<Project<'_>>) -> Facts {
    projects
        .into_iter()
        .next()
        .map_or_else(Facts::default, |p| p.facts)
}

/// What the rank sees now, from every project's facts and the snapshot.
fn rank(
    projects: &[Project<'_>],
    snapshot: &Snapshot,
    settings: &SlotSettings,
    history: &[docket_core::slots::history::WaitLine],
    coordinator: Option<&str>,
) -> Reading {
    let repos: Vec<&Repository> = projects.iter().map(|p| p.repo).collect();
    let unblocks = inputs::unblock_counts(&repos);
    let zone = TimeZone::system();
    let mut startable = Vec::new();
    let mut staying = Vec::new();
    let mut done = BTreeSet::new();
    for project in projects {
        let sizes = sizes(&project.repo.root);
        for ticket in project.repo.list(None, None) {
            if ticket.status() == Status::Closed
                || project.facts.base_pickup(ticket) == Pickup::InReview
            {
                done.insert(ticket.id.clone());
            }
        }
        if project.parked {
            continue;
        }
        let none = BTreeSet::new();
        for ticket in project.repo.ready_go_with_live(None, None, Some(&none)) {
            let into = match project.facts.base_pickup(ticket) {
                Pickup::Unclaimed => &mut startable,
                Pickup::TurnEnded | Pickup::BuildBlocked | Pickup::BuildError => &mut staying,
                Pickup::Building
                | Pickup::Held
                | Pickup::NeedsDesign
                | Pickup::InReview
                | Pickup::WaitingOnYou
                | Pickup::WaitingForSlot
                | Pickup::WaitingForUndo
                | Pickup::Map => continue,
            };
            if let Some(job) = job(
                &repos,
                ticket,
                sizes.get(&ticket.id).copied(),
                &unblocks,
                &zone,
            ) {
                into.push(job);
            }
        }
    }
    let working = herdr::building_ids(&snapshot.builds);
    let running: Vec<Occupied> = Limits::default()
        .capacity(None, None, Some(&snapshot.builds))
        .ids
        .unwrap_or_default()
        .into_iter()
        .map(|ticket| Occupied {
            project: ticket
                .split_once('-')
                .map_or(ticket.as_str(), |(p, _)| p)
                .to_owned(),
            ticket,
        })
        .collect();
    reading::read(
        history,
        &Seen {
            now: whole_second(Timestamp::now()),
            settings,
            working: &working,
            running: &running,
            startable: &startable,
            staying: &staying,
            done: &done,
            coordinator,
        },
    )
}

/// Stored Jev sizes. Reading capacity never scores; unreadable records rank as medium.
fn sizes(root: &Path) -> BTreeMap<String, docket_core::slots::Size> {
    match docket_core::jev::load(root) {
        Ok(records) => records
            .into_iter()
            .map(|(id, record)| (id, record.size()))
            .collect(),
        Err(_unreadable) => BTreeMap::new(),
    }
}

/// A new start's rank inputs.
fn job(
    repos: &[&Repository],
    ticket: &Ticket,
    size: Option<docket_core::slots::Size>,
    unblocks: &BTreeMap<String, u32>,
    zone: &TimeZone,
) -> Option<Job> {
    inputs::job(repos, &ticket.id, JobKind::New, size, unblocks, zone)
}

/// History lines carry whole seconds, as the pack's shape shows.
fn whole_second(now: Timestamp) -> Timestamp {
    now.round(Unit::Second).unwrap_or(now)
}
