//! Ranking on read for `docket capacity` (docs/specs/build-slots.md, decision
//! 21). Every configured project is loaded; then, under one machine lock, the
//! reader reads Herdr and the wait history, ranks, and appends the new lines.
use crate::output::Facts;
use docket_core::question::delivery::Wake;
#[cfg(feature = "window")]
use docket_core::slots::reading::{Allocation, Usage};
use docket_core::{
    Repository, Status,
    capacity::{BuildSettings, Limits},
    column::{Actor, Column, Event as ColumnEvent, Run as ColumnRun},
    coordinator::Config,
    herdr::{self, BuildObservation, Snapshot},
    pickup::Pickup,
    slots::{
        Job, JobKind, Occupied, SlotSettings,
        collision::{self, PullRoster, RosterMark, Target},
        history::{Event as SlotEvent, History, MachineLock, NoticeResult, WaitLine},
        inputs, notice,
        reading::{self, Action, CollisionProject, Reading, Refusal, ReportNeed, Seen},
    },
    work_approval::{self, Visual},
};
use jiff::{Timestamp, Unit, tz::TimeZone};

mod poll;
pub(super) mod preview;
#[cfg(feature = "window")]
pub(super) mod window;

/// `design_wait`'s reason while the owner's pick is pending.
const PICK_PENDING: &str = "pending";
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    io,
    path::{Path, PathBuf},
    time::Duration,
};

/// Longest wait for another reader's read, rank and append. It covers a full
/// Herdr snapshot, which is taken under the lock.
const LOCK_WAIT: Duration = Duration::from_secs(15);

pub(super) fn record_grant_notice(
    id: usize,
    result: NoticeResult,
) -> io::Result<Option<Timestamp>> {
    machine_history()?.record_grant_notice(id, result, LOCK_WAIT)
}

type Offer<'a> = dyn FnMut(&Repository, &reading::Live) -> io::Result<bool> + 'a;

enum Reader<'a> {
    Coordinator(Option<Action<'a>>),
    Foreman(&'a mut Offer<'a>),
    #[cfg(feature = "window")]
    Window,
}

#[cfg(feature = "window")]
fn allocation_usage(limits: &Limits, snapshot: &Snapshot, reading: &Reading) -> Option<Usage> {
    let counted = crate::capacity::counted(&snapshot.builds, Some(reading));
    Some(Usage {
        running: limits.capacity(None, None, Some(&counted)).running?,
        granted: reading.granted.len(),
        waiting: reading.waiting.len(),
        lent: reading.lent,
    })
}

#[cfg(feature = "window")]
fn allocation_of(total: u32, settings: SlotSettings, usage: Option<Usage>) -> Allocation {
    Allocation {
        total,
        projects: settings
            .projects
            .into_iter()
            .filter(|p| !p.parked)
            .map(|p| p.name)
            .collect(),
        usage,
    }
}

/// What this read did with slots.
#[derive(Debug)]
pub(super) enum Slots {
    /// No total is set, or Herdr is unavailable: nothing is ranked or granted, as before.
    Unranked,
    /// The history could not be read or saved: nothing is granted.
    Paused(io::Error),
    /// A coordinator's action was refused: nothing was logged.
    Refused(Refusal),
    Ranked(Box<Reading>),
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

/// Read the machine's wait history without locking or ranking. With no
/// total set, nothing is ranked and the history is treated as empty.
pub(super) fn pickup_history(limits: &Limits) -> io::Result<Vec<WaitLine>> {
    if limits.global.is_none() {
        return Ok(Vec::new());
    }
    machine_history()?.read_replay()
}

/// One project as the rank sees it.
struct Project<'a> {
    repo: &'a Repository,
    parked: bool,
    facts: Facts,
    collision: CollisionProject,
}

#[derive(Default)]
pub(super) struct Pulls {
    pub reviews: Option<BTreeMap<String, u64>>,
    pub roster: Option<PullRoster>,
}

#[derive(Clone, Copy)]
enum HoldRead {
    Active,
    Passive,
}

fn pull_source(root: &Path) -> Pulls {
    crate::stalled::pull_index(root).map_or_else(Pulls::default, |index| Pulls {
        reviews: Some(index.mentions),
        roster: index.roster,
    })
}

fn project_facts(
    repo: &Repository,
    source: impl FnOnce(&Path) -> Pulls,
    previous: &BTreeMap<Target, RosterMark>,
    enforce: bool,
    passive_roots: Option<&[PathBuf]>,
) -> io::Result<(Facts, CollisionProject)> {
    let pulls = std::cell::OnceCell::new();
    let mut source = Some(source);
    let mut read = || {
        pulls.get_or_init(|| {
            source
                .take()
                .map_or_else(Pulls::default, |load| load(&repo.root))
        })
    };
    let reviews = |_: &Path| read().reviews.clone();
    let facts = if let Some(roots) = passive_roots {
        Facts::read_passive(repo, roots, reviews)?
    } else {
        Facts::read_with_reviews(repo, None, reviews)?
    };
    let tickets = repo.list(None, None);
    let intents = tickets
        .iter()
        .map(|ticket| (ticket.id.clone(), collision::intent(&ticket.body)))
        .collect();
    let roster = if enforce
        || repo.board_active()
        || repo
            .ready_go_with_live(None, None, Some(&BTreeSet::new()))
            .iter()
            .any(|ticket| {
                matches!(
                    facts.base_pickup(ticket),
                    Pickup::Unclaimed | Pickup::InReview | Pickup::NeedsDesign
                )
            }) {
        read().roster.as_ref()
    } else {
        pulls.get().and_then(|p| p.roster.as_ref())
    };
    let git = collision::snapshot(repo, roster, previous, |target| {
        crate::stalled::settlements(&repo.root, target)
    });
    Ok((
        facts,
        CollisionProject {
            git,
            intents,
            enforce,
        },
    ))
}

/// Every configured project, loaded. An unlisted reader joins as another project.
/// A linked worktree uses its main checkout's ticket files for the slot read.
pub(super) struct Machine {
    reader_main: Option<Repository>,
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
        Self::load_with(reader, config, Repository::load)
    }

    fn load_with(
        reader: &Repository,
        config: &Config,
        mut load: impl FnMut(&Path) -> Result<Repository, docket_core::RepositoryError>,
    ) -> io::Result<Self> {
        // A linked worktree has a .git file, not a directory. Never fall back
        // to its copy of the tickets if the main checkout cannot be read.
        let reader_main = if reader.root.join(".git").is_file() {
            let main = Repository::main_checkout(&reader.root).map_err(io::Error::other)?;
            Some(load(&main).map_err(io::Error::other)?)
        } else {
            None
        };
        let mut machine = Self {
            reader_main,
            others: Vec::new(),
            unread: Vec::new(),
            reader_root: None,
        };
        let reader = machine.reader_main.as_ref().unwrap_or(reader);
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
            if root == reader.root && machine.reader_root.is_none() && reader.prefix().is_some() {
                machine.reader_root = Some(root);
                continue;
            }
            let Ok(repo) = load(&root) else {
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

    pub(super) fn reader_repo<'a>(&'a self, reader: &'a Repository) -> &'a Repository {
        self.reader_main.as_ref().unwrap_or(reader)
    }

    /// Every project's optional cap, by root.
    pub(super) fn caps(&self, reader: &Repository) -> BTreeMap<PathBuf, u32> {
        let reader = self.reader_repo(reader);
        let reader_cap = reader
            .repo_limit
            .map(|cap| (self.reader_path(reader).to_owned(), cap));
        self.others
            .iter()
            .filter_map(|(root, repo)| Some((root.clone(), repo.repo_limit?)))
            .chain(reader_cap)
            .collect()
    }

    fn reader_path<'a>(&'a self, reader: &'a Repository) -> &'a Path {
        self.reader_root
            .as_deref()
            .unwrap_or_else(|| self.reader_repo(reader).root.as_path())
    }

    /// The rank's settings: the configured projects, plus the reader when it
    /// is not configured. A project that did not load is named by its root.
    fn rank_settings(
        &self,
        reader: &Repository,
        settings: &BuildSettings,
    ) -> io::Result<SlotSettings> {
        let reader = self.reader_repo(reader);
        let mut settings = settings.clone();
        let root = self.reader_path(reader).to_owned();
        if reader.board_active() {
            settings.parked.remove(&root);
        }
        for (root, repo) in &self.others {
            if repo.board_active() {
                settings.parked.remove(root);
            }
        }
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
        pulls: &(impl Fn(&Path) -> Pulls + Sync),
        previous: &BTreeMap<Target, RosterMark>,
        holds: HoldRead,
    ) -> io::Result<Vec<Project<'a>>> {
        // Each project's facts may wait on its forge for open pulls; read them side by side.
        let reader = self.reader_repo(reader);
        let repos: Vec<(&Path, &Repository)> = std::iter::once((self.reader_path(reader), reader))
            .chain(
                self.others
                    .iter()
                    .map(|(root, repo)| (root.as_path(), repo)),
            )
            .collect();
        let facts = std::thread::scope(|scope| {
            let reads: Vec<_> = repos
                .iter()
                .map(|(_, repo)| {
                    scope.spawn(|| {
                        let enforce = repo
                            .prefix()
                            .is_some_and(|p| config.collision_enforce.contains(p));
                        let passive =
                            matches!(holds, HoldRead::Passive).then_some(config.repos.as_slice());
                        project_facts(repo, pulls, previous, enforce, passive)
                    })
                })
                .collect();
            reads
                .into_iter()
                .map(|read| {
                    read.join()
                        .unwrap_or_else(|_panic| Err(io::Error::other("reading a project failed")))
                })
                .collect::<Vec<_>>()
        });
        let mut projects = Vec::new();
        for (index, ((root, repo), facts)) in repos.into_iter().zip(facts).enumerate() {
            // The reader's own errors stop the read. Another project's records
            // that cannot be read leave it with no startable work, like a
            // project that did not load; its builds still count.
            let (facts, collision) = match facts {
                Ok(facts) => facts,
                Err(error) if index == 0 => return Err(error),
                Err(_unreadable) => continue,
            };
            projects.push(Project {
                parked: !repo.board_active() && config.is_parked(root),
                repo,
                facts,
                collision,
            });
        }
        Ok(projects)
    }

    fn prepare_projects<'a>(
        &'a self,
        reader: &'a Repository,
        config: &Config,
        pulls: &(impl Fn(&Path) -> Pulls + Sync),
        history: Option<&History>,
        poll: Option<&mut poll::Poll>,
    ) -> io::Result<(Vec<Project<'a>>, BTreeMap<String, CollisionProject>)> {
        // Reconciliation may require a fresh forge read. The unlocked history is
        // only a hint; the actual rank and observation check use the locked read.
        let (previous, history_len) = history.map_or_else(
            || (Cow::default(), None),
            |history| match poll {
                Some(poll) => poll.before_git(history).map_or_else(
                    |_| (Cow::default(), None),
                    |(rosters, len)| (Cow::Borrowed(rosters), Some(len)),
                ),
                None => history.read_replay().map_or_else(
                    |_| (Cow::default(), None),
                    |lines| (Cow::Owned(collision::rosters(&lines)), Some(lines.len())),
                ),
            },
        );
        let mut projects = self.projects(reader, config, pulls, &previous, HoldRead::Active)?;
        let collision = projects
            .iter_mut()
            .filter_map(|project| {
                let prefix = project.repo.prefix()?.to_owned();
                let mut evidence = std::mem::take(&mut project.collision);
                evidence.git.pin_retirements(history_len);
                Some((prefix, evidence))
            })
            .collect();
        Ok((projects, collision))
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
        let settings = self.rank_settings(reader, settings)?;
        self.read_slots(reader, config, &settings, Reader::Coordinator(action))
    }

    pub(super) fn offer_to_foreman(
        &self,
        reader: &Repository,
        config: &Config,
        settings: &BuildSettings,
        offer: &mut Offer<'_>,
    ) -> io::Result<()> {
        let settings = self.rank_settings(reader, settings)?;
        let (_, _, slots) = self.read_slots(reader, config, &settings, Reader::Foreman(offer))?;
        match slots {
            Slots::Paused(error) => Err(error),
            Slots::Unranked | Slots::Refused(_) | Slots::Ranked(_) => Ok(()),
        }
    }

    fn read_slots(
        &self,
        reader: &Repository,
        config: &Config,
        settings: &SlotSettings,
        mode: Reader<'_>,
    ) -> io::Result<(Option<Snapshot>, Facts, Slots)> {
        self.read_with(
            reader,
            config,
            settings,
            mode,
            Read {
                snapshot: herdr::snapshot,
                pulls: pull_source,
                data_dir: docket_platform::data_dir(),
                poll: None,
                notify: |lines: &[WaitLine]| self.notify(reader, config, lines),
            },
        )
    }

    fn read_with(
        &self,
        reader: &Repository,
        config: &Config,
        settings: &SlotSettings,
        mode: Reader<'_>,
        source: Read<
            '_,
            impl FnOnce() -> io::Result<Snapshot>,
            impl Fn(&Path) -> Pulls + Sync,
            impl FnOnce(&[WaitLine]),
        >,
    ) -> io::Result<(Option<Snapshot>, Facts, Slots)> {
        let Read {
            snapshot,
            pulls,
            data_dir,
            mut poll,
            notify,
        } = source;
        let reader = self.reader_repo(reader);
        let (coordinator, action, lock_wait, offer) = match mode {
            Reader::Coordinator(action) => (reader.prefix(), action, LOCK_WAIT, None),
            Reader::Foreman(offer) => (None, None, LOCK_WAIT, Some(offer)),
            #[cfg(feature = "window")]
            Reader::Window => (None, None, Duration::ZERO, None),
        };
        // A finishing ask may name a build that left only its report.
        let mut built = BTreeSet::new();
        if let Some(Action::Ask { ticket, .. }) = action
            && report_round(reader, ticket)? > 0
        {
            built.insert(ticket.to_owned());
        }
        let store = data_dir.map(|dir| (History::new(&dir), dir));
        let history = store.iter().map(|(history, _)| history).next();
        let (mut projects, collision) =
            self.prepare_projects(reader, config, &pulls, history, poll.as_deref_mut())?;
        // The snapshot is taken under the lock, so readers see builds in order.
        let locked = store.and_then(|(history, dir)| {
            let lock = history.lock(lock_wait)?;
            Ok((dir, history, lock))
        });
        let Ok(mut snapshot) = snapshot() else {
            return Ok((None, reader_facts(projects), Slots::Unranked));
        };
        for project in &mut projects {
            project.facts.observe(project.repo, &snapshot);
        }
        let mut offered = BTreeSet::new();
        let slots = match locked {
            Err(error) => Slots::Paused(error),
            Ok((dir, history, lock)) => {
                let first = steering(&mut projects, &dir, config)?;
                let request = RankRequest {
                    coordinator,
                    action,
                    foreman: offer.is_some(),
                };
                let mut input =
                    RankInput::new(&projects, &snapshot, settings, &built, collision.clone())
                        .with_first(&first);
                self.observe_foreman(&dir, reader, &mut input, &mut snapshot, request.foreman)?;
                let (foreman_grants, observed_at) = (input.managed.clone(), Timestamp::now());
                let ranked = match poll {
                    Some(poll) => poll.rank(&history, &projects, input),
                    None => history.read_replay().map(|lines| {
                        let reports = report_rounds(
                            reading::report_tickets(&lines, action),
                            &projects,
                            &input.startable,
                        );
                        input.rank(&lines, &reports, request, whole_second(Timestamp::now()))
                    }),
                };
                let outcome = match ranked {
                    Err(error) => Slots::Paused(error),
                    Ok(Err(refusal)) => Slots::Refused(refusal),
                    Ok(Ok(reading)) => match append_rank(&history, &lock, reading) {
                        Ok(reading) => {
                            apply_board_lines(
                                self,
                                reader,
                                &reading.lines,
                                &foreman_grants,
                                action,
                                observed_at,
                            );
                            for project in &projects {
                                crate::board_events::warn(
                                    project.repo.prefix().unwrap_or("project"),
                                    crate::board_events::settle_waits(project.repo, observed_at),
                                );
                            }
                            if let Some(offer) = offer {
                                offered =
                                    offer_grants(offer, &projects, &snapshot, &reading.granted)?;
                            }
                            Slots::Ranked(Box::new(reading))
                        }
                        Err(error) => Slots::Paused(error),
                    },
                };
                drop(lock);
                outcome
            }
        };
        if let Slots::Ranked(reading) = &slots {
            notify_legacy(notify, &reading.lines, &offered);
            if let Some(error) = launch_worktree_error(action, reading, &collision) {
                return Err(error);
            }
        }
        Ok((Some(snapshot), reader_facts(projects), slots))
    }

    fn observe_foreman(
        &self,
        data: &Path,
        reader: &Repository,
        input: &mut RankInput,
        snapshot: &mut Snapshot,
        foreman: bool,
    ) -> io::Result<()> {
        let ledger = crate::connect::Ledger::read_in(data)?;
        input.observe_foreman_in_snapshot(snapshot, &ledger);
        if !foreman && crate::connect::connected_in(data)? {
            input.foreman_projects.extend(
                self.others
                    .iter()
                    .filter_map(|(_, repo)| repo.prefix().map(str::to_owned)),
            );
            if self.reader_root.is_some()
                && let Some(prefix) = reader.prefix()
            {
                input.foreman_projects.insert(prefix.to_owned());
            }
            input
                .foreman_resumes
                .extend(ledger.resumable().map(str::to_owned));
        }
        Ok(())
    }

    /// The project whose ticket prefix this is, by its configured root.
    fn root_of(&self, reader: &Repository, prefix: &str) -> Option<PathBuf> {
        if self.reader_repo(reader).prefix() == Some(prefix) {
            return Some(self.reader_path(reader).to_owned());
        }
        self.others
            .iter()
            .find(|(_, repo)| repo.prefix() == Some(prefix))
            .map(|(root, _)| root.clone())
    }

    /// One notice per grant this read wrote (decision 22). Parked or unreachable
    /// routes send nothing; a refused or unknown delivery is not retried, as
    /// ready notices are not after an ambiguous paste.
    fn notify(&self, reader: &Repository, config: &Config, lines: &[WaitLine]) {
        let owed = notice::owed(lines);
        if owed.is_empty() {
            return;
        }
        let (Ok(connected), Ok(ledger)) =
            (crate::connect::connected(), crate::connect::Ledger::read())
        else {
            return;
        };
        let zone = TimeZone::system();
        let snapshot = herdr::coordinator_snapshot();
        let live = snapshot
            .as_ref()
            .map_or_else(|_| BTreeMap::new(), Snapshot::live_build_turns);
        for line in owed {
            let configured = self
                .others
                .iter()
                .any(|(_, repo)| repo.prefix() == Some(line.project.as_str()))
                || (self.reader_root.is_some()
                    && self.reader_repo(reader).prefix() == Some(line.project.as_str()));
            if ledger
                .active()
                .any(|(ticket, project)| ticket == line.ticket && project == line.project)
                || (connected
                    && configured
                    && !live.contains_key(&line.ticket)
                    && reading::foreman_start(
                        line.job,
                        ledger.resumable().any(|id| id == line.ticket),
                    ))
            {
                continue;
            }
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

/// Recheck the admission source under the slot lock before using an earlier snapshot.
fn steering(
    projects: &mut [Project<'_>],
    data: &Path,
    config: &Config,
) -> io::Result<BTreeMap<String, usize>> {
    let sources: Vec<_> = projects.iter().map(|project| project.repo).collect();
    for repo in &sources {
        if !repo.board_mode_current().map_err(io::Error::other)? {
            return Err(io::Error::other(
                "project switched while reading slots; retry",
            ));
        }
    }
    let legacy: Vec<_> = sources
        .iter()
        .copied()
        .filter(|repo| !repo.board_active())
        .collect();
    if legacy.is_empty() {
        return Ok(BTreeMap::new());
    }
    let first = docket_core::first::List::read_settled(data, &sources)?.places(&legacy);
    for project in projects
        .iter_mut()
        .filter(|project| !project.repo.board_active())
    {
        project.facts.pauses = project
            .repo
            .pauses_for_slots(&config.repos)
            .map_err(io::Error::other)?;
    }
    Ok(first)
}

fn apply_board_lines(
    machine: &Machine,
    reader: &Repository,
    lines: &[WaitLine],
    foreman_grants: &BTreeMap<String, usize>,
    action: Option<Action<'_>>,
    observed_at: Timestamp,
) {
    for line in lines {
        let reported_grant = line.admission.as_ref().map(|pin| pin.id).or(line.grant_id);
        let is_offer =
            reported_grant.is_some() && reported_grant == foreman_grants.get(&line.ticket).copied();
        let queued_fix = matches!(action, Some(Action::Ask { ticket, job: JobKind::FixRound }) if ticket == line.ticket);
        let effect = match line.event {
            SlotEvent::Started if !line.continued && !is_offer => BoardSlot::Pickup,
            SlotEvent::LaunchFailed => {
                let Some(reason) = line.launch_failure_reason.as_deref() else {
                    continue;
                };
                BoardSlot::Failed(reason)
            }
            SlotEvent::Waiting if queued_fix && line.job == JobKind::FixRound => {
                BoardSlot::QueueFix
            }
            SlotEvent::Startable
            | SlotEvent::Waiting
            | SlotEvent::Granted
            | SlotEvent::Started
            | SlotEvent::Freed
            | SlotEvent::Lapsed
            | SlotEvent::Left
            | SlotEvent::Seen
            | SlotEvent::Collision
            | SlotEvent::Redeemed
            | SlotEvent::Revoked
            | SlotEvent::OwnerPaused => continue,
        };
        let Some(root) = machine.root_of(reader, &line.project) else {
            continue;
        };
        let result = (|| {
            let root = Repository::main_checkout(&root)?;
            let Some(mut card) = crate::board_events::Card::load(&root, &line.ticket)? else {
                return Ok(());
            };
            match effect {
                BoardSlot::Pickup => card.pickup(Actor::Coordinator, observed_at),
                BoardSlot::Failed(reason) => {
                    let reason = reason.replace(char::is_control, " ");
                    card.wait(Actor::Coordinator, &reason, observed_at)
                }
                BoardSlot::QueueFix => card.apply(
                    ColumnEvent::QueueFix,
                    Actor::Worker,
                    ColumnRun::Idle,
                    None,
                    observed_at,
                ),
            }
        })();
        // A failed card write cannot un-consume a grant or free its slot.
        crate::board_events::warn(&line.ticket, result);
    }
}

enum BoardSlot<'a> {
    Pickup,
    Failed(&'a str),
    QueueFix,
}

fn append_rank(history: &History, lock: &MachineLock, mut reading: Reading) -> io::Result<Reading> {
    history.append(&reading.lines)?;
    if let Some(evidence) = reading.capacity_snapshot.take() {
        // Never turn a successful grant into a refusal for telemetry.
        drop(history.append_capacity(lock, &evidence));
    }
    Ok(reading)
}

fn offer_grants(
    offer: &mut Offer<'_>,
    projects: &[Project<'_>],
    snapshot: &Snapshot,
    grants: &[reading::Live],
) -> io::Result<BTreeSet<usize>> {
    let mut offered = BTreeSet::new();
    let live = snapshot.live_build_turns();
    for grant in grants {
        if !reading::foreman_start(grant.job, true) || live.contains_key(&grant.ticket) {
            continue;
        }
        if let Some(project) = projects
            .iter()
            .find(|p| p.repo.prefix() == Some(&grant.project))
            && offer(project.repo, grant)?
        {
            offered.insert(grant.id);
        }
    }
    Ok(offered)
}

fn notify_legacy(notify: impl FnOnce(&[WaitLine]), lines: &[WaitLine], offered: &BTreeSet<usize>) {
    if offered.is_empty() {
        notify(lines);
    } else {
        let legacy: Vec<_> = lines
            .iter()
            .filter(|line| line.grant_id.is_none_or(|id| !offered.contains(&id)))
            .cloned()
            .collect();
        notify(&legacy);
    }
}

fn launch_worktree_error(
    action: Option<Action<'_>>,
    reading: &Reading,
    projects: &BTreeMap<String, CollisionProject>,
) -> Option<io::Error> {
    let Action::LaunchFailed { ticket, .. } = action? else {
        return None;
    };
    let admission = reading.admission.as_ref()?;
    let refusal = admission.action_refusal?;
    if refusal != Refusal::LaunchWorktreeUnresolved {
        return None;
    }
    let launch = admission
        .launching
        .iter()
        .find(|launch| launch.ticket == ticket)?;
    let pin = launch.admission.as_ref()?;
    let path = projects
        .get(&launch.project)?
        .git
        .launch_blocker(ticket, &pin.tip)?;
    Some(crate::usage(&format!(
        "{} Worktree: {}",
        refusal.message(ticket),
        path.display()
    )))
}

struct Read<'a, Observe, PullSource, Notify> {
    snapshot: Observe,
    pulls: PullSource,
    data_dir: io::Result<PathBuf>,
    poll: Option<&'a mut poll::Poll>,
    notify: Notify,
}

fn machine_history() -> io::Result<History> {
    docket_platform::data_dir().map(|dir| History::new(&dir))
}

/// Latest report round in the ticket's build folder in the main checkout.
fn report_round(repo: &Repository, ticket: &str) -> io::Result<u64> {
    let main = Repository::main_checkout(&repo.root).map_err(io::Error::other)?;
    docket_core::doc::latest_report_round(&main, ticket)
}

/// Round evidence to read under the history lock. Unreadable reports do not free a slot.
fn report_rounds<'a>(
    tickets: impl IntoIterator<Item = (&'a str, ReportNeed)>,
    projects: &[Project<'_>],
    startable: &[Job],
) -> BTreeMap<String, u64> {
    let startable: BTreeSet<_> = startable.iter().map(|job| job.ticket.as_str()).collect();
    tickets
        .into_iter()
        .filter(|(id, need)| *need == ReportNeed::SelfBuild || startable.contains(id))
        .filter_map(|(id, _need)| {
            let (prefix, _) = id.split_once('-')?;
            let repo = projects
                .iter()
                .map(|p| p.repo)
                .find(|repo| repo.prefix() == Some(prefix))?;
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

#[derive(Clone, Copy, Default)]
struct RankRequest<'a> {
    coordinator: Option<&'a str>,
    action: Option<Action<'a>>,
    foreman: bool,
}

/// All non-history evidence used by the rank, after interpreting the raw
/// ticket, steering, pull, Git and Herdr inputs.
#[derive(Default, PartialEq, Eq)]
struct RankInput {
    settings: SlotSettings,
    working: BTreeSet<String>,
    live_builds: BTreeMap<String, Option<BuildObservation>>,
    running: Vec<Occupied>,
    managed: BTreeMap<String, usize>,
    foreman_projects: BTreeSet<String>,
    foreman_resumes: BTreeSet<String>,
    owner_stopped: BTreeSet<String>,
    startable: Vec<Job>,
    specified: BTreeSet<String>,
    staying: Vec<Job>,
    review: Vec<Job>,
    done: BTreeSet<String>,
    built: BTreeSet<String>,
    collision: BTreeMap<String, CollisionProject>,
    /// Unapproved tickets that would join the line if approved now. Their Go
    /// clock is a placeholder: the forecast sets it to the read's time.
    approvable: Vec<Job>,
    /// Unapproved tickets whose dependencies would hold them.
    blocked: BTreeSet<String>,
}

/// Tickets whose build loop ends in dispatch's retire and that have no terminal.
/// Their stale finishing job in the history must not keep a reopened ticket from
/// starting again. A loop that can't be read, or a checkout without a main one, names none.
fn retired_builds(project: &Project<'_>) -> BTreeSet<String> {
    let Ok(main) = Repository::main_checkout(&project.repo.root) else {
        return BTreeSet::new();
    };
    project
        .repo
        .list(None, None)
        .into_iter()
        .filter(|ticket| {
            !project.facts.terminal(ticket)
                && docket_core::doc::read_loop_in(&main, &ticket.id)
                    .is_ok_and(|record| record.retired())
        })
        .map(|ticket| ticket.id.clone())
        .collect()
}

#[derive(Clone, Copy)]
enum Bucket {
    Startable,
    Staying,
    Review,
}

/// Which list a ready ticket would join, and as what job; `None` when it joins none.
fn classify(
    project: &Project<'_>,
    ticket: &docket_core::Ticket,
    specified: &mut BTreeSet<String>,
) -> Option<(Bucket, JobKind)> {
    let terminal = project.facts.terminal(ticket);
    let bucket = match project.facts.base_pickup(ticket) {
        Pickup::Unclaimed if project.facts.design_pick_approved(ticket) => {
            (Bucket::Startable, JobKind::AfterPick)
        }
        Pickup::Unclaimed => {
            if ticket.labels.iter().any(|label| label == "design")
                && matches!(
                    work_approval::check(ticket).visual,
                    Some(Visual::Specified(_))
                )
            {
                specified.insert(ticket.id.clone());
            }
            (Bucket::Startable, JobKind::New)
        }
        Pickup::TurnEnded | Pickup::BuildBlocked | Pickup::BuildError => {
            let kind = if project.facts.design_pick_approved(ticket) {
                JobKind::AfterPick
            } else {
                JobKind::New
            };
            (Bucket::Staying, kind)
        }
        // Decision 20: a design round joins by itself, not while the owner's pick is pending.
        Pickup::NeedsDesign if project.facts.design_round(ticket) => {
            let bucket = if terminal {
                Bucket::Staying
            } else {
                Bucket::Startable
            };
            (bucket, JobKind::DesignRound)
        }
        // Only finishing work waits on a ticket in review.
        Pickup::InReview => (Bucket::Review, JobKind::New),
        Pickup::Building
        | Pickup::Held
        | Pickup::NeedsDesign
        | Pickup::WaitingOnYou
        | Pickup::WaitingForSlot
        | Pickup::Granted
        | Pickup::WaitingForUndo
        | Pickup::Paused
        | Pickup::Map => return None,
    };
    // Like work in review, a pause is closed to new starts but leaves the
    // finishing lane open. The ranker still requires proof a build exists.
    if project.facts.pauses.contains(&ticket.id) {
        Some((Bucket::Review, bucket.1))
    } else {
        Some(bucket)
    }
}

fn classify_card(project: &Project<'_>, ticket: &docket_core::Ticket) -> Option<(Bucket, JobKind)> {
    if !ticket.on_board()
        || ticket
            .blocked_by
            .iter()
            .any(|id| !project.repo.blocker_closed(ticket, id))
    {
        return None;
    }
    match ticket.column() {
        Column::Ready if project.facts.design_pick_approved(ticket) => {
            Some((Bucket::Startable, JobKind::AfterPick))
        }
        Column::Ready if project.facts.design_round(ticket) => {
            Some((Bucket::Startable, JobKind::DesignRound))
        }
        Column::Ready if project.facts.design(ticket).is_none() => {
            Some((Bucket::Startable, JobKind::New))
        }
        Column::InProgress => Some((Bucket::Staying, JobKind::New)),
        Column::Review => Some((Bucket::Review, JobKind::New)),
        Column::Ready | Column::Backlog | Column::Blocked | Column::Done => None,
    }
}

impl RankInput {
    fn new(
        projects: &[Project<'_>],
        snapshot: &Snapshot,
        settings: &SlotSettings,
        built: &BTreeSet<String>,
        collision: BTreeMap<String, CollisionProject>,
    ) -> Self {
        let repos: Vec<&Repository> = projects.iter().map(|p| p.repo).collect();
        let unblocks = inputs::unblock_counts(&repos);
        let zone = TimeZone::system();
        let mut input = Self {
            settings: settings.clone(),
            working: herdr::building_ids(&snapshot.builds),
            live_builds: snapshot.live_build_turns(),
            running: running_slots(snapshot),
            built: built.clone(),
            collision,
            ..Self::default()
        };
        for project in projects {
            input
                .owner_stopped
                .extend(project.facts.confirmed_owner_stops().cloned());
            input.done.extend(retired_builds(project));
            if project.repo.board_active() {
                input.board_jobs(project, &zone);
            } else {
                input.legacy_jobs(project, &repos, &unblocks, &zone);
            }
        }
        input
    }

    fn board_jobs(&mut self, project: &Project<'_>, zone: &TimeZone) {
        let repos = [project.repo];
        let unblocks = BTreeMap::new();
        for ticket in project.repo.list(None, None) {
            let id = &ticket.id;
            if project.facts.terminal(ticket) {
                self.built.insert(id.clone());
            }
            if matches!(ticket.column(), Column::Done | Column::Review) {
                self.done.insert(id.clone());
            }
            let Some((bucket, kind)) = classify_card(project, ticket) else {
                continue;
            };
            let Some(job) = inputs::job(&repos, id, kind, None, &unblocks, zone) else {
                continue;
            };
            if ticket.labels.iter().any(|label| label == "design")
                && matches!(
                    work_approval::check(ticket).visual,
                    Some(Visual::Specified(_))
                )
            {
                self.specified.insert(id.clone());
            }
            self.add_job(bucket, job);
        }
    }

    fn add_job(&mut self, bucket: Bucket, job: Job) {
        match bucket {
            Bucket::Startable => self.startable.push(job),
            Bucket::Staying => self.staying.push(job),
            Bucket::Review => self.review.push(job),
        }
    }

    fn legacy_jobs(
        &mut self,
        project: &Project<'_>,
        repos: &[&Repository],
        unblocks: &BTreeMap<String, u32>,
        zone: &TimeZone,
    ) {
        let sizes = sizes(&project.repo.root);
        for ticket in project.repo.list(None, None) {
            let pickup = project.facts.base_pickup(ticket);
            let design = project.facts.design(ticket);
            // A pending or rejected design pick ends the previous round.
            if ticket.status() == Status::Closed
                || pickup == Pickup::InReview
                || matches!(design, Some(PICK_PENDING | "not_approved"))
            {
                self.done.insert(ticket.id.clone());
            }
            if project.facts.terminal(ticket) {
                self.built.insert(ticket.id.clone());
            }
        }
        if project.parked {
            return;
        }
        let none = BTreeSet::new();
        for ticket in project.repo.ready_go_with_live(None, None, Some(&none)) {
            let Some((bucket, kind)) = classify(project, ticket, &mut self.specified) else {
                continue;
            };
            if let Some(job) = inputs::job(
                repos,
                &ticket.id,
                kind,
                sizes.get(&ticket.id).copied(),
                unblocks,
                zone,
            ) {
                self.add_job(bucket, job);
            }
        }
        // Only the tickets the Work approvals rows show get a forecast, never a join.
        for ticket in project.repo.new_tickets() {
            match project.repo.unapproved_state(ticket, Some(&none)) {
                Some(docket_core::graph::State::Blocked) => {
                    self.blocked.insert(ticket.id.clone());
                }
                Some(docket_core::graph::State::Ready) => {
                    if let Some((Bucket::Startable, kind)) =
                        classify(project, ticket, &mut self.specified)
                        && let Some(job) = inputs::job_at(
                            repos,
                            &ticket.id,
                            kind,
                            sizes.get(&ticket.id).copied(),
                            unblocks,
                            Timestamp::UNIX_EPOCH,
                        )
                    {
                        self.approvable.push(job);
                    }
                }
                _ => {}
            }
        }
    }

    fn with_first(mut self, places: &BTreeMap<String, usize>) -> Self {
        for job in self
            .startable
            .iter_mut()
            .chain(&mut self.staying)
            .chain(&mut self.review)
            .chain(&mut self.approvable)
        {
            job.first = places.get(&job.ticket).copied();
        }
        self
    }

    fn observe_foreman_in_snapshot(
        &mut self,
        snapshot: &mut Snapshot,
        ledger: &crate::connect::Ledger,
    ) {
        let observed = self.running.len();
        self.observe_foreman(ledger);
        snapshot.builds.extend(
            self.running
                .iter()
                .skip(observed)
                .map(|build| build.ticket.clone()),
        );
    }

    fn observe_foreman(&mut self, ledger: &crate::connect::Ledger) {
        self.managed = ledger.consumed();
        for (ticket, project) in ledger.active() {
            self.working.insert(ticket.to_owned());
            self.live_builds.entry(ticket.to_owned()).or_insert(None);
            if !self.running.iter().any(|build| build.ticket == ticket) {
                self.running.push(Occupied {
                    ticket: ticket.to_owned(),
                    project: project.to_owned(),
                });
            }
        }
        let active: BTreeSet<_> = ledger.active().map(|(ticket, _)| ticket).collect();
        let available = |job: &Job| {
            !active.contains(job.ticket.as_str())
                && ledger
                    .stopped_since(&job.ticket)
                    .is_none_or(|since| job.go_at > since)
        };
        self.startable.retain(available);
        self.staying.retain(available);
        self.review.retain(available);
        // A manual handoff is evidence of a prior build even if no slot
        // reader saw it running. Its existing Go only covers finishing asks.
        let handoffs = ledger.manual_handoffs();
        self.built
            .extend(handoffs.keys().map(|ticket| (*ticket).to_owned()));
        let manual = |job: &mut Job| {
            handoffs
                .get(job.ticket.as_str())
                .is_some_and(|since| job.go_at <= *since)
        };
        self.review.extend(self.startable.extract_if(.., manual));
        self.review.extend(self.staying.extract_if(.., manual));
    }

    fn seen<'a>(
        &'a self,
        reports: &'a BTreeMap<String, u64>,
        coordinator: Option<&'a str>,
        now: Timestamp,
    ) -> Seen<'a> {
        Seen {
            now,
            settings: &self.settings,
            working: &self.working,
            live_builds: &self.live_builds,
            running: &self.running,
            owner_stopped: &self.owner_stopped,
            startable: &self.startable,
            specified: &self.specified,
            staying: &self.staying,
            review: &self.review,
            done: &self.done,
            reports,
            built: &self.built,
            coordinator,
        }
    }

    fn rank(
        &self,
        history: &[WaitLine],
        reports: &BTreeMap<String, u64>,
        request: RankRequest<'_>,
        now: Timestamp,
    ) -> Result<Reading, Refusal> {
        let seen = self.seen(reports, request.coordinator, now);
        let mut reading = reading::read_with_managed_runs(
            history,
            &seen,
            request.action,
            &self.collision,
            reading::ManagedRuns {
                consumed: Some(&self.managed),
                coordinator: request.foreman,
                priority: (!self.foreman_projects.is_empty()).then_some(reading::ForemanPriority {
                    projects: &self.foreman_projects,
                    resumes: &self.foreman_resumes,
                }),
            },
        )?;
        // Only the window's read shows forecasts; a coordinator's never does.
        if request.coordinator.is_none() && request.action.is_none() && !request.foreman {
            reading.forecast = reading::forecast_with_managed_runs(
                history,
                &seen,
                &self.collision,
                &self.approvable,
                &self.managed,
            );
            reading.forecast.extend(
                self.blocked
                    .iter()
                    .map(|id| (id.clone(), reading::Forecast::Blocked)),
            );
        }
        Ok(reading)
    }
}

fn running_slots(snapshot: &Snapshot) -> Vec<Occupied> {
    Limits::default()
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
        .collect()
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
