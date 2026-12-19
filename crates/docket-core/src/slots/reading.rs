//! Ranking on read (spec decision 21): one reader's step from the wait history
//! and what it sees now to the lines it appends, the live grants and the waits.
//! Pure: no IO and no clock. The caller holds the machine lock around read,
//! this step and the append.
//!
//! Each job's state comes from replaying its history lines; each change runs
//! through [`lifecycle::step`], and the step's effects become the new lines.
use super::{
    Job, JobKind, Lending, Occupied, Slot, SlotSettings,
    history::{Event as Line, WaitLine},
    lifecycle::{self, Effect, Event, State},
    pause, rank,
};
use jiff::{SignedDuration, Timestamp};
use std::collections::{BTreeMap, BTreeSet};

/// A grant reserves its slot this long (decision 23).
pub const GRANT_FOR: SignedDuration = SignedDuration::from_mins(10);

/// What the reader sees now, across every configured project on this machine.
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub now: Timestamp,
    pub settings: &'a SlotSettings,
    /// Every ticket on a terminal whose turn is working.
    pub working: &'a BTreeSet<String>,
    /// One entry per working build terminal: the slots running builds hold.
    pub running: &'a [Occupied],
    /// New starts that may join the line now: Go, ready, not held, not
    /// waiting on the owner, no build terminal, project unparked.
    pub startable: &'a [Job],
    /// Jobs that may keep a wait or a grant but not join: the same, except a
    /// build terminal is open and not working (starting up or ended).
    pub staying: &'a [Job],
    /// Tickets whose stopped build is done: in review or closed.
    pub done: &'a BTreeSet<String>,
    /// The project whose coordinator is reading its grants: a capacity read
    /// from its checkout. It lifts that project's pause from an earlier read.
    /// `None` for a read that is not a coordinator's, such as the window's.
    pub coordinator: Option<&'a str>,
}

/// A live grant.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Live {
    pub ticket: String,
    pub project: String,
    pub job: JobKind,
    pub slot: Slot,
    pub at: Timestamp,
    pub expires: Timestamp,
}

/// A job ahead of a waiting one.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Ahead {
    pub ticket: String,
    pub project: String,
    pub job: JobKind,
}

/// A waiting job's place in the machine's line, 1 first.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Queued {
    pub ticket: String,
    pub project: String,
    pub job: JobKind,
    pub place: usize,
    pub ahead: Vec<Ahead>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Reading {
    /// New history lines, in order.
    pub lines: Vec<WaitLine>,
    /// Every live grant on this machine, oldest first.
    pub granted: Vec<Live>,
    /// Every waiting job on this machine, in line order.
    pub waiting: Vec<Queued>,
}

/// One job as its history lines leave it.
#[derive(Clone, Debug)]
struct Record {
    state: State,
    project: String,
    job: JobKind,
    go_at: Option<Timestamp>,
    granted: Option<(Timestamp, Slot)>,
}

/// The project a ticket ID names: its prefix.
fn prefix(id: &str) -> &str {
    id.split_once('-').map_or(id, |(project, _)| project)
}

type Records = BTreeMap<String, Record>;
type Starts = BTreeMap<String, Timestamp>;

/// A paused project and the lapse that paused it, which its seen line names.
#[derive(Clone, Debug)]
struct Pause {
    state: pause::State,
    ticket: String,
    job: JobKind,
}

type Pauses = BTreeMap<String, Pause>;

/// Step `project`'s pause for a lapse of `ticket`'s grant. The first lapse
/// since the project was last open is the one its seen line names.
fn lapse(pauses: &mut Pauses, project: &str, ticket: &str, job: JobKind) {
    let entry = pauses.entry(project.to_owned()).or_insert_with(|| Pause {
        state: pause::State::Open,
        ticket: ticket.to_owned(),
        job,
    });
    if entry.state == pause::State::Open {
        ticket.clone_into(&mut entry.ticket);
        entry.job = job;
    }
    if let Ok(step) = pause::step(entry.state, pause::Event::GrantLapsed) {
        entry.state = step.to;
    }
}

/// Projects paused for grants now.
fn paused(pauses: &Pauses) -> BTreeSet<String> {
    pauses
        .iter()
        .filter(|(_, pause)| pause.state == pause::State::Paused)
        .map(|(project, _)| project.clone())
        .collect()
}

/// The history replayed: job records, each project's last build start and pauses.
struct Replayed {
    records: Records,
    starts: Starts,
    pauses: Pauses,
}

/// Job records, each project's last build start and pauses, from the history.
fn replay(history: &[WaitLine]) -> Replayed {
    let mut records: BTreeMap<String, Record> = BTreeMap::new();
    let mut last_start: BTreeMap<String, Timestamp> = BTreeMap::new();
    let mut pauses = Pauses::new();
    for line in history {
        let state = match line.event {
            Line::Startable | Line::Waiting | Line::Lapsed => State::Waiting,
            Line::Granted => State::Granted,
            Line::Started => State::Running,
            Line::Freed => State::Stopped,
            Line::Left => State::NotStartable,
            Line::Seen => {
                if let Some(pause) = pauses.get_mut(&line.project)
                    && let Ok(step) = pause::step(pause.state, pause::Event::CoordinatorRead)
                {
                    pause.state = step.to;
                }
                continue;
            }
        };
        if line.event == Line::Lapsed {
            lapse(&mut pauses, &line.project, &line.ticket, line.job);
        }
        if line.event == Line::Started {
            let last = last_start.entry(line.project.clone()).or_insert(line.at);
            *last = (*last).max(line.at);
        }
        records.insert(
            line.ticket.clone(),
            Record {
                state,
                project: line.project.clone(),
                job: line.job,
                go_at: line.go_at,
                granted: (line.event == Line::Granted)
                    .then(|| (line.at, line.slot.unwrap_or(Slot::Shared))),
            },
        );
    }
    Replayed {
        records,
        starts: last_start,
        pauses,
    }
}

/// Waiting jobs in the order free slots would go to them: the guarantee pass,
/// then the tiers. Caps are ignored, so a capped job's place is its best case.
fn line<'a>(
    jobs: &'a [Job],
    occupied: &[Occupied],
    settings: &SlotSettings,
    last_start: &BTreeMap<String, Timestamp>,
) -> Vec<&'a Job> {
    let open = SlotSettings {
        total: occupied.len().saturating_add(jobs.len()),
        projects: settings
            .projects
            .iter()
            .cloned()
            .map(|mut project| {
                project.cap = None;
                project
            })
            .collect(),
        lending: Lending::On,
    };
    rank(jobs, occupied, &open, &BTreeSet::new(), last_start)
        .iter()
        .filter_map(|grant| jobs.iter().find(|job| job.ticket == grant.ticket))
        .collect()
}

/// When a grant made at `at` lapses: [`GRANT_FOR`] later, or never at the
/// end of time.
fn expiry(at: Timestamp) -> Timestamp {
    at.checked_add(GRANT_FOR).unwrap_or(Timestamp::MAX)
}

/// What one read sees of one job.
#[derive(Clone, Copy)]
struct Now {
    /// Its turn is working.
    working: bool,
    /// It may keep a wait or a grant.
    open: bool,
    /// It may join the line.
    joins: bool,
    /// When its grant, if any, lapses.
    expires: Option<Timestamp>,
    /// The time of this read.
    at: Timestamp,
}

/// The event this read fires for one job, if any. A working turn comes
/// first; a wait or grant leaves only when its ticket can no longer wait,
/// and a grant that leaves is released without pausing its project.
fn event(state: State, now: Now) -> Option<Event> {
    if now.working {
        return (state != State::Running).then_some(Event::TurnWorking);
    }
    match state {
        State::Running => Some(Event::Freed),
        State::Waiting | State::Granted if !now.open => Some(Event::Left),
        State::Granted if now.expires.is_some_and(|expires| now.at >= expires) => {
            Some(Event::Lapsed)
        }
        State::NotStartable if now.joins => Some(Event::BecomesStartable),
        State::NotStartable | State::Waiting | State::Granted | State::Stopped | State::Done => {
            None
        }
    }
}

/// Jobs that may wait now, by ticket, and the ones among them that may join.
struct Open<'a> {
    jobs: BTreeMap<&'a str, &'a Job>,
    joins: BTreeSet<&'a str>,
}

/// Fire each job's event from what is seen now and log the step's effects.
/// A lapse pauses its project.
fn observe(replayed: &mut Replayed, seen: &Seen<'_>, open: &Open<'_>) -> Vec<WaitLine> {
    let Replayed {
        records,
        starts,
        pauses,
    } = replayed;
    let tickets: BTreeSet<String> = records
        .keys()
        .chain(seen.working)
        .cloned()
        .chain(open.joins.iter().map(|id| (*id).to_owned()))
        .collect();
    let mut lines = Vec::new();
    for id in &tickets {
        let working = seen.working.contains(id);
        let mut record = records.get(id).cloned().unwrap_or_else(|| Record {
            state: State::NotStartable,
            project: prefix(id).to_owned(),
            job: JobKind::New,
            go_at: None,
            granted: None,
        });
        if let Some(job) = open.jobs.get(id.as_str()) {
            record.project.clone_from(&job.project);
            record.go_at = Some(job.go_at);
        }
        // A freed build may rejoin in the same read, so step until quiet.
        // Each step moves forward (running, stopped, not startable, waiting).
        for _ in 0..3 {
            // A done build's ticket starts a new job if it waits again.
            // Interim until docket-nwi.13's finishing ask replaces it: a stopped
            // build whose ticket has no build terminal at all and can start again
            // counts as done too, so it rejoins as a new start as it did before
            // slots. A stopped build with an idle terminal still waits for the ask.
            let restarts = open.joins.contains(id.as_str());
            if !working
                && (seen.done.contains(id) || restarts)
                && lifecycle::step(record.state, Event::Finished).is_ok_and(|s| s.to == State::Done)
            {
                record.state = State::NotStartable;
                record.job = JobKind::New;
            }
            let expires = record.granted.map(|(at, _)| expiry(at));
            let fired = event(
                record.state,
                Now {
                    working,
                    open: open.jobs.contains_key(id.as_str()),
                    joins: open.joins.contains(id.as_str()),
                    expires,
                    at: seen.now,
                },
            );
            let Some(step) =
                fired.and_then(|event| lifecycle::step(record.state, event).into_iter().next())
            else {
                break;
            };
            for effect in step.effects {
                let Some(mark) = logged(*effect) else {
                    continue;
                };
                let mut line = WaitLine::new(seen.now, mark, &record.project, id, record.job);
                line.go_at = record.go_at;
                if mark == Line::Started {
                    line.ungranted = step.effects.contains(&Effect::LogUngranted);
                    starts.insert(record.project.clone(), seen.now);
                }
                lines.push(line);
            }
            if step.effects.contains(&Effect::PauseProject) {
                lapse(pauses, &record.project, id, record.job);
            }
            record.state = step.to;
            record.granted = None;
        }
        records.insert(id.clone(), record);
    }
    lines
}

/// The history line an effect writes. The started line carries
/// `LogUngranted`; the lapsed line records the pause; notices, warnings and
/// the rerank belong to the rank that follows or to later work.
const fn logged(effect: Effect) -> Option<Line> {
    match effect {
        Effect::LogStartable => Some(Line::Startable),
        Effect::LogWaiting => Some(Line::Waiting),
        Effect::LogLeft => Some(Line::Left),
        Effect::LogStarted => Some(Line::Started),
        Effect::LogFreed => Some(Line::Freed),
        Effect::LogLapsed => Some(Line::Lapsed),
        Effect::LogGranted => Some(Line::Granted),
        Effect::LogUngranted
        | Effect::Notify
        | Effect::Warn
        | Effect::PauseProject
        | Effect::Rerank => None,
    }
}

/// Grant the ranked jobs, logging each, and add them to `occupied`.
fn grant(
    records: &mut Records,
    occupied: &mut Vec<Occupied>,
    grants: &[super::Grant],
    places: &BTreeMap<&str, usize>,
    now: Timestamp,
    total: usize,
) -> Vec<WaitLine> {
    let mut lines = Vec::new();
    for grant in grants {
        let Some(record) = records.get_mut(&grant.ticket) else {
            continue;
        };
        let Ok(step) = lifecycle::step(record.state, Event::Ranked) else {
            continue;
        };
        if step.effects.contains(&Effect::LogGranted) {
            let mut line = WaitLine::new(
                now,
                Line::Granted,
                &grant.project,
                &grant.ticket,
                grant.kind,
            );
            line.slot = Some(grant.slot);
            line.place = places.get(grant.ticket.as_str()).copied();
            line.why = Some(grant.why);
            line.go_at = record.go_at;
            line.total = Some(total);
            lines.push(line);
        }
        record.state = step.to;
        record.granted = Some((now, grant.slot));
        occupied.push(Occupied {
            ticket: grant.ticket.clone(),
            project: grant.project.clone(),
        });
    }
    lines
}

/// Each job in `order` with its place and the jobs ahead of it.
fn queue(order: &[&Job]) -> Vec<Queued> {
    let ahead = |job: &&Job| Ahead {
        ticket: job.ticket.clone(),
        project: job.project.clone(),
        job: job.kind,
    };
    order
        .iter()
        .enumerate()
        .map(|(index, job)| Queued {
            ticket: job.ticket.clone(),
            project: job.project.clone(),
            job: job.kind,
            place: index.saturating_add(1),
            ahead: order.iter().take(index).map(ahead).collect(),
        })
        .collect()
}

/// Every live grant, oldest first.
fn live(records: &Records) -> Vec<Live> {
    let mut granted: Vec<Live> = records
        .iter()
        .filter_map(|(id, record)| {
            let (at, slot) = record.granted.filter(|_| record.state == State::Granted)?;
            let Ok(expires) = at.checked_add(GRANT_FOR) else {
                return None;
            };
            Some(Live {
                ticket: id.clone(),
                project: record.project.clone(),
                job: record.job,
                slot,
                at,
                expires,
            })
        })
        .collect();
    granted.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.ticket.cmp(&b.ticket)));
    granted
}

/// The seen line for the reading coordinator's project, if a pause from an
/// earlier read is lifted.
fn lift(pauses: &mut Pauses, seen: &Seen<'_>) -> Option<WaitLine> {
    let project = seen.coordinator?;
    let pause = pauses.get_mut(project)?;
    let Ok(step) = pause::step(pause.state, pause::Event::CoordinatorRead) else {
        return None;
    };
    pause.state = step.to;
    step.effects
        .contains(&pause::Effect::LogSeen)
        .then(|| WaitLine::new(seen.now, Line::Seen, project, &pause.ticket, pause.job))
}

/// One read: replay the history, lift the reading coordinator's pause, apply
/// what is seen now, rank, and report.
#[must_use]
pub fn read(history: &[WaitLine], seen: &Seen<'_>) -> Reading {
    let mut replayed = replay(history);
    let mut lines: Vec<WaitLine> = lift(&mut replayed.pauses, seen).into_iter().collect();
    let open = Open {
        jobs: seen
            .startable
            .iter()
            .chain(seen.staying)
            .map(|job| (job.ticket.as_str(), job))
            .collect(),
        joins: seen
            .startable
            .iter()
            .map(|job| job.ticket.as_str())
            .collect(),
    };
    lines.extend(observe(&mut replayed, seen, &open));
    let Replayed {
        mut records,
        starts,
        pauses,
    } = replayed;

    let waiting: Vec<Job> = records
        .iter()
        .filter(|(_, record)| record.state == State::Waiting)
        .filter_map(|(id, record)| {
            let mut job = (*open.jobs.get(id.as_str())?).clone();
            job.kind = record.job;
            Some(job)
        })
        .collect();
    let mut occupied: Vec<Occupied> = seen.running.to_vec();
    occupied.extend(
        records
            .iter()
            .filter(|(_, record)| record.state == State::Granted)
            .map(|(id, record)| Occupied {
                ticket: id.clone(),
                project: record.project.clone(),
            }),
    );
    let places: BTreeMap<&str, usize> = line(&waiting, &occupied, seen.settings, &starts)
        .into_iter()
        .zip(1_usize..)
        .map(|(job, place)| (job.ticket.as_str(), place))
        .collect();
    for line in &mut lines {
        if line.event == Line::Waiting {
            line.place = places.get(line.ticket.as_str()).copied();
        }
    }

    let grants = rank(
        &waiting,
        &occupied,
        seen.settings,
        &paused(&pauses),
        &starts,
    );
    lines.extend(grant(
        &mut records,
        &mut occupied,
        &grants,
        &places,
        seen.now,
        seen.settings.total,
    ));
    let left: Vec<Job> = waiting
        .into_iter()
        .filter(|job| !grants.iter().any(|grant| grant.ticket == job.ticket))
        .collect();
    Reading {
        lines,
        granted: live(&records),
        waiting: queue(&line(&left, &occupied, seen.settings, &starts)),
    }
}
