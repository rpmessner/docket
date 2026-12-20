//! Ranking on read for `docket capacity` (docs/specs/build-slots.md, decision
//! 21). Every configured project is loaded; then, under one machine lock, the
//! reader reads Herdr and the wait history, ranks, and appends the new lines.
use crate::output::Facts;
use docket_core::question::delivery::Wake;
use docket_core::{
    Repository, Status,
    capacity::{BuildSettings, Limits},
    coordinator::Config,
    herdr::{self, Snapshot},
    pickup::Pickup,
    slots::{
        JobKind, Occupied, SlotSettings,
        history::{History, WaitLine},
        inputs, notice,
        reading::{self, Action, Reading, Refusal, Seen},
    },
};
use jiff::{Timestamp, Unit, tz::TimeZone};

/// `design_wait`'s reason while the owner's pick is pending.
const PICK_PENDING: &str = "pending";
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
    Paused(io::Error),
    /// A coordinator's action was refused: nothing was logged.
    Refused(Refusal),
    Ranked(Reading),
}

impl Slots {
    /// "Slots paused: history not saved (reason)", when paused.
    pub(super) fn paused(&self) -> Option<String> {
        match self {
            Self::Paused(reason) => Some(format!("Slots paused: history not saved ({reason})")),
            Self::Unranked | Self::Refused(_) | Self::Ranked(_) => None,
        }
    }
}

/// Where jobs stand in the machine's wait history, read with no lock and no
/// ranking, for pickup data and `stalled`. Empty with no total set (nothing
/// is ranked) or an unreadable history, which leaves the old per-repo pass.
pub(super) fn standings(limits: &Limits) -> docket_core::stalled::Slotted {
    if limits.global.is_none() {
        return BTreeMap::new();
    }
    match docket_platform::data_dir().and_then(|dir| History::new(&dir).read()) {
        Ok(lines) => reading::standings(&lines, Timestamp::now()),
        Err(_unreadable) => BTreeMap::new(),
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
        reviews: &(impl Fn(&Path) -> Option<BTreeMap<String, u64>> + Sync),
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
                .map(|(_, repo)| scope.spawn(|| Facts::read_with_reviews(repo, None, reviews)))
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
        action: Option<Action<'_>>,
    ) -> io::Result<(Option<Snapshot>, Facts, Slots)> {
        self.read_with(
            reader,
            config,
            settings,
            Read {
                coordinator: reader.prefix(),
                action,
                snapshot: herdr::snapshot,
                reviews: crate::stalled::reviews,
            },
        )
    }

    fn read_with(
        &self,
        reader: &Repository,
        config: &Config,
        settings: &BuildSettings,
        source: Read<
            '_,
            impl FnOnce() -> io::Result<Snapshot>,
            impl Fn(&Path) -> Option<BTreeMap<String, u64>> + Sync,
        >,
    ) -> io::Result<(Option<Snapshot>, Facts, Slots)> {
        let Read {
            coordinator,
            action,
            snapshot,
            reviews,
        } = source;
        // A finishing ask may name a build that left only its report.
        let mut built = BTreeSet::new();
        if let Some(Action::Ask { ticket, .. }) = action
            && report_round(reader, ticket)? > 0
        {
            built.insert(ticket.to_owned());
        }
        let mut projects = self.projects(reader, config, &reviews)?;
        // The snapshot is taken under the lock, so readers see builds in order.
        let locked = docket_platform::data_dir().and_then(|dir| {
            let history = History::new(&dir);
            let lock = history.lock(LOCK_WAIT)?;
            Ok((history, lock))
        });
        let Ok(snapshot) = snapshot() else {
            return Ok((None, reader_facts(projects), Slots::Unranked));
        };
        for project in &mut projects {
            project.facts.observe(project.repo, &snapshot);
        }
        let slots = match locked {
            Err(error) => Slots::Paused(error),
            Ok((history, lock)) => {
                let settings = self.rank_settings(reader, settings)?;
                let outcome = match history.read() {
                    Err(error) => Slots::Paused(error),
                    Ok(lines) => {
                        match rank(
                            &projects,
                            &snapshot,
                            &settings,
                            &lines,
                            coordinator,
                            action,
                            &built,
                        ) {
                            Err(refusal) => Slots::Refused(refusal),
                            Ok(reading) => match history.append(&reading.lines) {
                                Ok(()) => Slots::Ranked(reading),
                                Err(error) => Slots::Paused(error),
                            },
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

struct Read<'a, Observe, Reviews> {
    coordinator: Option<&'a str>,
    action: Option<Action<'a>>,
    snapshot: Observe,
    reviews: Reviews,
}

/// The window ranks with the same inputs and lock as capacity, but never lifts a
/// project's lapse pause. Use its already fetched pull listings rather than
/// running a forge request on every Herdr poll.
#[cfg(feature = "window")]
pub(super) fn window(
    input: docket_window::SlotInput,
) -> io::Result<docket_window::SlotObservation> {
    use docket_window::{SlotObservation, SlotReading};
    let docket_window::SlotInput {
        config,
        limits,
        roots,
        reviews,
    } = input;
    let Some(reader) = roots
        .iter()
        .find_map(|root| Repository::load(root).into_iter().next())
    else {
        return Ok(SlotObservation {
            snapshot: herdr::window_snapshot().into_iter().next(),
            slots: SlotReading::Loading,
        });
    };
    let machine = Machine::load(&reader, &config)?;
    let settings = BuildSettings::new(&limits, &config, machine.caps(&reader));
    let (snapshot, _, slots) = machine.read_with(
        &reader,
        &config,
        &settings,
        Read {
            coordinator: None,
            action: None,
            snapshot: herdr::window_observer(),
            reviews: |root: &Path| reviews.get(root).cloned(),
        },
    )?;
    let slots = match slots {
        Slots::Ranked(reading) => SlotReading::Ranked(reading),
        Slots::Paused(error) => SlotReading::paused(&error),
        Slots::Unranked | Slots::Refused(_) => SlotReading::Loading,
    };
    Ok(SlotObservation { snapshot, slots })
}

/// Latest report round in the ticket's build folder in the main checkout.
fn report_round(repo: &Repository, ticket: &str) -> io::Result<u64> {
    let main = Repository::main_checkout(&repo.root).map_err(io::Error::other)?;
    docket_core::doc::latest_report_round(&main, ticket)
}

/// Round evidence to read under the history lock. Unreadable reports do not free a slot.
fn report_rounds(
    history: &[WaitLine],
    action: Option<Action<'_>>,
    repos: &[&Repository],
) -> BTreeMap<String, u64> {
    reading::report_tickets(history, action)
        .into_iter()
        .filter_map(|id| {
            let (prefix, _) = id.split_once('-')?;
            let repo = repos.iter().find(|repo| repo.prefix() == Some(prefix))?;
            match report_round(repo, id) {
                Ok(round) => Some((id.to_owned(), round)),
                Err(_unreadable) => None,
            }
        })
        .collect()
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
    history: &[WaitLine],
    coordinator: Option<&str>,
    action: Option<Action<'_>>,
    built: &BTreeSet<String>,
) -> Result<Reading, Refusal> {
    let repos: Vec<&Repository> = projects.iter().map(|p| p.repo).collect();
    let unblocks = inputs::unblock_counts(&repos);
    let zone = TimeZone::system();
    let mut startable = Vec::new();
    let mut staying = Vec::new();
    let mut review = Vec::new();
    let mut done = BTreeSet::new();
    let mut built = built.clone();
    for project in projects {
        let sizes = sizes(&project.repo.root);
        for ticket in project.repo.list(None, None) {
            let pickup = project.facts.base_pickup(ticket);
            // A design round whose owner pick is pending has reported.
            if ticket.status() == Status::Closed
                || pickup == Pickup::InReview
                || project.facts.design(ticket) == Some(PICK_PENDING)
            {
                done.insert(ticket.id.clone());
            }
            if project.facts.terminal(ticket) {
                built.insert(ticket.id.clone());
            }
        }
        if project.parked {
            continue;
        }
        let none = BTreeSet::new();
        for ticket in project.repo.ready_go_with_live(None, None, Some(&none)) {
            let terminal = project.facts.terminal(ticket);
            let (into, kind) = match project.facts.base_pickup(ticket) {
                Pickup::Unclaimed => (&mut startable, JobKind::New),
                Pickup::TurnEnded | Pickup::BuildBlocked | Pickup::BuildError => {
                    (&mut staying, JobKind::New)
                }
                // Decision 20: a design round joins by itself, not while the owner's pick is pending.
                Pickup::NeedsDesign if project.facts.design_round(ticket) => {
                    let into = if terminal {
                        &mut staying
                    } else {
                        &mut startable
                    };
                    (into, JobKind::DesignRound)
                }
                // Only finishing work waits on a ticket in review.
                Pickup::InReview => (&mut review, JobKind::New),
                Pickup::Building
                | Pickup::Held
                | Pickup::NeedsDesign
                | Pickup::WaitingOnYou
                | Pickup::WaitingForSlot
                | Pickup::Granted
                | Pickup::WaitingForUndo
                | Pickup::Map => continue,
            };
            if let Some(job) = inputs::job(
                &repos,
                &ticket.id,
                kind,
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
    let reports = report_rounds(history, action, &repos);
    let seen = Seen {
        now: whole_second(Timestamp::now()),
        settings,
        working: &working,
        live_builds: &snapshot.live_build_ids(),
        running: &running,
        startable: &startable,
        staying: &staying,
        review: &review,
        done: &done,
        reports: &reports,
        built: &built,
        coordinator,
    };
    match action {
        None => Ok(reading::read(history, &seen)),
        Some(action) => reading::act_on(history, &seen, action),
    }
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

/// History lines carry whole seconds, as the pack's shape shows.
fn whole_second(now: Timestamp) -> Timestamp {
    now.round(Unit::Second).unwrap_or(now)
}
