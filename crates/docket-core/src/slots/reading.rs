//! Ranking on read (spec decision 21): one reader's step from the wait history
//! and what it sees now to the lines it appends, the live grants and the waits.
//! Pure: no IO and no clock. The caller holds the machine lock around read,
//! this step and the append.
//!
//! Each job's state comes from replaying its history lines; each change runs
//! through [`lifecycle::step`], and the step's effects become the new lines.
use super::{
    Job, JobKind, Lending, Occupied, Slot, SlotSettings,
    collision::{
        self, Claim, CollisionInput, CollisionObservation, Footprint, GitSnapshot, Missing,
        RosterMark, Target,
    },
    history::{Event as Line, WaitLine},
    lifecycle::{self, Effect, Event, State},
    pause, rank, snapshot,
};
use crate::herdr::{BuildObservation, BuildTurn};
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
    /// Every ticket on a live, labelled build terminal, regardless of turn state.
    pub live_builds: &'a BTreeMap<String, Option<BuildObservation>>,
    /// One entry per working build terminal: the slots running builds hold.
    pub running: &'a [Occupied],
    /// New starts that may join the line now: Go, ready, not held, not
    /// waiting on the owner, no build terminal, project unparked.
    pub startable: &'a [Job],
    /// Jobs that may keep a wait or a grant but not join: the same, except a
    /// build terminal is open and not working (starting up or ended).
    pub staying: &'a [Job],
    /// Tickets in review. A finishing job may wait, be granted or be asked
    /// for on one; a new start may not.
    pub review: &'a [Job],
    /// Tickets whose stopped build is done: in review, closed, or a design
    /// round whose owner pick is pending.
    pub done: &'a BTreeSet<String>,
    /// Latest report round per relevant ticket (0 if none; absent if unreadable).
    pub reports: &'a BTreeMap<String, u64>,
    /// Tickets with a build the history may not show: an open build terminal
    /// or a build report. With a logged start, a finishing ask may name them.
    pub built: &'a BTreeSet<String>,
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
    /// Record-only evidence for the wait journal's daily observation stream.
    pub capacity_snapshot: Option<Box<snapshot::Snapshot>>,
    /// Every live grant on this machine, oldest first.
    pub granted: Vec<Live>,
    /// Every waiting job on this machine, in line order.
    pub waiting: Vec<Queued>,
    /// Waiting tickets that lead with their project's guaranteed slot.
    pub guaranteed_in_line: BTreeSet<String>,
    /// The missed deadline of each currently waiting ticket whose grant lapsed.
    pub lapsed: BTreeMap<String, Timestamp>,
    /// `--self` builds holding a slot with no working terminal: they count as running.
    pub self_builds: Vec<Occupied>,
    /// Running jobs that started without a grant: they count, with a warning.
    pub ungranted: Vec<Occupied>,
    /// Otherwise empty guarantees currently held by shared work.
    pub lent: usize,
    /// Slots still free after counting running builds, starts and grants.
    pub free: usize,
}

/// The machine-wide part of a capacity read, for both Builds menus.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Allocation {
    pub total: u32,
    /// Unparked projects in allocation order.
    pub projects: Vec<String>,
    /// No counts when the machine could not rank slots.
    pub usage: Option<Usage>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Usage {
    pub running: usize,
    pub granted: usize,
    pub waiting: usize,
    pub lent: usize,
}

/// The warning for a running job that started without a grant.
pub const UNGRANTED: &str = "Started without a slot grant";

/// A coordinator's request, applied under the machine lock in the same read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action<'a> {
    /// Ask for a finishing job (fix round, resume, step-up, after pick) on a
    /// ticket whose build exists. It waits in the finishing tier.
    Ask { ticket: &'a str, job: JobKind },
    /// A `--self` build takes its ticket's live grant and holds it as running.
    TakeSelf { ticket: &'a str },
    /// A `--self` build gives its slot back.
    Release { ticket: &'a str },
}

/// Why docket refused an [`Action`]. Nothing is logged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// Only fix rounds, resumes, step-ups and the build after a pick are asked for.
    NotFinishing,
    /// No logged start, open build terminal or build report.
    NoBuild,
    /// The job already waits, holds a grant or runs.
    Queued(State),
    /// The ticket cannot wait now: no Go, not ready, held, waiting on the owner or parked.
    NotOpen,
    /// A `--self` build needs a live grant for its ticket.
    NoGrant,
    /// The finishing job's existing reports could not be read before starting it.
    ReportsUnavailable,
    /// Only a running `--self` build is released.
    NotSelf,
}

impl Refusal {
    /// What the coordinator reads, for `ticket`.
    #[must_use]
    pub fn message(self, ticket: &str) -> String {
        match self {
            Self::NotFinishing => format!(
                "Ask for fix_round, resume, step_up or after_pick on {ticket}; new starts and design rounds join by themselves."
            ),
            Self::NoBuild => {
                format!("No build exists for {ticket}; it starts as new work when granted.")
            }
            Self::Queued(State::Waiting) => format!("{ticket} already waits for a slot."),
            Self::Queued(State::Granted) => {
                format!("{ticket} already has a slot granted: start it.")
            }
            Self::Queued(_) => format!("{ticket} is already running."),
            Self::NotOpen => format!(
                "{ticket} can't wait for a slot now: it needs Go and must be ready, not held, not waiting on the owner and not parked."
            ),
            Self::NoGrant => format!(
                "No slot is granted for {ticket}; start it when docket capacity lists its grant."
            ),
            Self::ReportsUnavailable => format!(
                "Could not read the existing build reports for {ticket}; the slot was not taken."
            ),
            Self::NotSelf => format!("{ticket} holds no --self build slot."),
        }
    }
}

/// Evidence that can finish a self build without an explicit release.
#[derive(Clone, Copy, Debug)]
enum SelfCompletion {
    TicketDone,
    ReportAfter(u64),
    // Older self finishing starts did not log their report baseline.
    ReleaseOnly,
}

/// One job as its history lines leave it.
#[derive(Clone, Debug)]
struct Record {
    state: State,
    project: String,
    job: JobKind,
    go_at: Option<Timestamp>,
    granted: Option<(Timestamp, Slot)>,
    lapsed: Option<Timestamp>,
    terminal_turn: Option<BuildTurn>,
    /// Running since a start with no grant.
    ungranted: bool,
    /// The place in line the last line logged, if it logged one.
    place: Option<usize>,
    self_completion: SelfCompletion,
}

impl Record {
    fn new(id: &str) -> Self {
        Self {
            state: State::NotStartable,
            project: prefix(id).to_owned(),
            job: JobKind::New,
            go_at: None,
            granted: None,
            lapsed: None,
            terminal_turn: None,
            ungranted: false,
            place: None,
            self_completion: SelfCompletion::TicketDone,
        }
    }

    fn finishing_grant(&self) -> bool {
        self.state == State::Granted && self.job.finishing()
    }

    /// A running `--self` build holds its slot even without a working terminal.
    fn holds_self(&self) -> bool {
        self.state == State::Running && self.job == JobKind::SelfBuild
    }

    fn self_finished(&self, ticket_done: bool, report: Option<u64>) -> bool {
        match self.self_completion {
            SelfCompletion::TicketDone => ticket_done,
            SelfCompletion::ReportAfter(baseline) => report.is_some_and(|round| round > baseline),
            SelfCompletion::ReleaseOnly => false,
        }
    }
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
    /// Tickets with a logged start.
    built: BTreeSet<String>,
}

/// Job records, each project's last build start and pauses, from the history.
fn replay(history: &[WaitLine]) -> Replayed {
    let mut records: BTreeMap<String, Record> = BTreeMap::new();
    let mut last_start: BTreeMap<String, Timestamp> = BTreeMap::new();
    let mut pauses = Pauses::new();
    let mut built = BTreeSet::new();
    for line in history {
        let state = match line.event {
            Line::Collision => continue,
            Line::Startable | Line::Waiting | Line::Lapsed => State::Waiting,
            Line::Granted => State::Granted,
            Line::Started if line.job == JobKind::New && line.terminal_turn.is_some() => {
                State::Starting
            }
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
            built.insert(line.ticket.clone());
            if !line.continued {
                let last = last_start.entry(line.project.clone()).or_insert(line.at);
                *last = (*last).max(line.at);
            }
        }
        let lapsed = (line.event == Line::Lapsed)
            .then(|| records.get(&line.ticket)?.granted.map(|(at, _)| expiry(at)))
            .flatten();
        let self_completion = if line.event == Line::Started && line.job == JobKind::SelfBuild {
            let finishing = records
                .get(&line.ticket)
                .is_some_and(Record::finishing_grant);
            match line.report_before_start {
                Some(round) => SelfCompletion::ReportAfter(round),
                None if finishing => SelfCompletion::ReleaseOnly,
                None => SelfCompletion::TicketDone,
            }
        } else {
            SelfCompletion::TicketDone
        };
        records.insert(
            line.ticket.clone(),
            Record {
                state,
                project: line.project.clone(),
                job: line.job,
                go_at: line.go_at,
                granted: (line.event == Line::Granted)
                    .then(|| (line.at, line.slot.unwrap_or(Slot::Shared))),
                lapsed,
                terminal_turn: line.terminal_turn.clone(),
                ungranted: line.event == Line::Started && line.ungranted,
                place: line.place,
                self_completion,
            },
        );
    }
    Replayed {
        records,
        starts: last_start,
        pauses,
        built,
    }
}

/// Waiting jobs in the order free slots would go to them: the guarantee pass,
/// then the tiers. Caps are ignored, so a capped job's place is its best case.
fn line<'a>(
    jobs: &'a [Job],
    occupied: &[Occupied],
    settings: &SlotSettings,
    last_start: &BTreeMap<String, Timestamp>,
) -> Vec<(&'a Job, Slot)> {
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
        .filter_map(|grant| {
            let job = jobs.iter().find(|job| job.ticket == grant.ticket)?;
            Some((job, grant.slot))
        })
        .collect()
}

/// When a grant made at `at` lapses: [`GRANT_FOR`] later, or never at the
/// end of time.
fn expiry(at: Timestamp) -> Timestamp {
    at.checked_add(GRANT_FOR).unwrap_or(Timestamp::MAX)
}

/// Whether a job may wait now.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Access {
    /// It can no longer wait: a wait or grant leaves.
    Closed,
    /// It may keep a wait or a grant.
    Stays,
    /// It may keep a wait or a grant, or join the line.
    Joins,
}

#[derive(Clone, Copy)]
enum TurnEvidence<'a> {
    Working,
    /// The first working turn of a launch already logged while idle.
    LaunchContinues,
    InitialIdle(&'a BuildTurn),
    StillIdle,
    /// A stopped terminal proves the grant was used.
    StartedStopped,
    Stopped,
}

/// What one read sees of one job.
#[derive(Clone, Copy)]
struct Now<'a> {
    turn: TurnEvidence<'a>,
    /// Whether it may keep a wait or a grant, or join the line.
    access: Access,
    /// A `--self` build holds its slot with no working turn.
    held: bool,
    /// When its grant, if any, lapses.
    expires: Option<Timestamp>,
    /// The time of this read.
    at: Timestamp,
}

/// The event this read fires for one job, if any. Evidence of a start comes
/// before checking whether the grant should leave or lapse.
fn event(state: State, now: Now<'_>) -> Option<Event> {
    match now.turn {
        TurnEvidence::LaunchContinues => return Some(Event::LaunchTurnWorking),
        TurnEvidence::Working => return (state != State::Running).then_some(Event::TurnWorking),
        TurnEvidence::InitialIdle(_) if state == State::Granted => {
            return Some(Event::StartSeenIdle);
        }
        TurnEvidence::StartedStopped if state == State::Granted => {
            return Some(Event::StartSeenStopped);
        }
        TurnEvidence::StillIdle => return None,
        TurnEvidence::Stopped | TurnEvidence::StartedStopped | TurnEvidence::InitialIdle(_) => {}
    }
    match state {
        State::Running if now.held => None,
        State::Starting | State::Running => Some(Event::Freed),
        State::Waiting | State::Granted if now.access == Access::Closed => Some(Event::Left),
        State::Granted if now.expires.is_some_and(|expires| now.at >= expires) => {
            Some(Event::Lapsed)
        }
        State::NotStartable if now.access == Access::Joins => Some(Event::BecomesStartable),
        State::NotStartable | State::Waiting | State::Granted | State::Stopped | State::Done => {
            None
        }
    }
}

/// Jobs that may wait now, by ticket, and the ones among them that may join.
struct Open<'a> {
    /// New starts and design rounds that may join, and jobs that may stay.
    jobs: BTreeMap<&'a str, &'a Job>,
    joins: BTreeSet<&'a str>,
    /// Tickets in review: open to finishing jobs only.
    review: BTreeMap<&'a str, &'a Job>,
}

impl<'a> Open<'a> {
    fn new(seen: &Seen<'a>) -> Self {
        let by_ticket = |jobs: &'a [Job]| jobs.iter().map(|job| (job.ticket.as_str(), job));
        Self {
            jobs: by_ticket(seen.startable)
                .chain(by_ticket(seen.staying))
                .collect(),
            joins: seen
                .startable
                .iter()
                .map(|job| job.ticket.as_str())
                .collect(),
            review: by_ticket(seen.review).collect(),
        }
    }

    /// The ticket's rank inputs when a job of `kind` may wait on it now.
    fn job(&self, id: &str, kind: JobKind) -> Option<&'a Job> {
        self.jobs
            .get(id)
            .or_else(|| kind.finishing().then(|| self.review.get(id)).flatten())
            .copied()
    }

    /// Whether a job of `kind` that is not startable joins now. A new start
    /// or design round joins by itself; finishing work rejoins once its
    /// ticket can wait again.
    fn joins(&self, id: &str, kind: JobKind) -> bool {
        if kind.finishing() {
            self.job(id, kind).is_some()
        } else {
            self.joins.contains(id)
        }
    }
}

/// Log `step`'s effects for one job and move it.
fn apply(
    record: &mut Record,
    id: &str,
    step: &lifecycle::Step,
    now: Timestamp,
    idle_launch: Option<&BuildTurn>,
    starts: &mut Starts,
    pauses: &mut Pauses,
) -> Vec<WaitLine> {
    let mut lines = Vec::new();
    for effect in step.effects {
        let Some(mark) = logged(*effect) else {
            continue;
        };
        let mut line = WaitLine::new(now, mark, &record.project, id, record.job);
        line.go_at = record.go_at;
        if mark == Line::Started {
            if let SelfCompletion::ReportAfter(round) = record.self_completion {
                line.report_before_start = Some(round);
            }
            line.ungranted = step.effects.contains(&Effect::LogUngranted);
            line.continued = *effect == Effect::LogContinued;
            if !line.continued {
                starts.insert(record.project.clone(), now);
            }
        }
        if *effect == Effect::LogIdleStart {
            line.terminal_turn = idle_launch.cloned();
        }
        lines.push(line);
    }
    if step.effects.contains(&Effect::PauseProject) {
        lapse(pauses, &record.project, id, record.job);
    }
    record.lapsed = step
        .effects
        .contains(&Effect::PauseProject)
        .then(|| record.granted.map(|(at, _)| expiry(at)))
        .flatten();
    record.state = step.to;
    record.granted = None;
    record.terminal_turn = idle_launch
        .filter(|_| step.effects.contains(&Effect::LogIdleStart))
        .cloned();
    record.ungranted = step.effects.contains(&Effect::LogUngranted);
    lines
}

/// Fire each job's event from what is seen now and log the step's effects.
/// A lapse pauses its project.
fn observe(replayed: &mut Replayed, seen: &Seen<'_>, open: &Open<'_>) -> Vec<WaitLine> {
    let Replayed {
        records,
        starts,
        pauses,
        ..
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
        let mut record = records.get(id).cloned().unwrap_or_else(|| Record::new(id));
        if let Some(job) = open.job(id, record.job) {
            record.project.clone_from(&job.project);
            record.go_at = Some(job.go_at);
        }
        // A ticket that needs a design round again (sent back, or its design
        // went missing) ends its stopped build: the round joins by itself
        // (decision 20), not by an ask.
        let redesign = open
            .joins
            .contains(id.as_str())
            .then(|| open.jobs.get(id.as_str()))
            .flatten()
            .is_some_and(|job| job.kind == JobKind::DesignRound);
        let done = seen.done.contains(id) || redesign;
        // A freed build may be done in the same read, so step until quiet.
        // Each step moves forward (running, stopped, not startable, waiting).
        for _ in 0..3 {
            // A done build's ticket starts a new job if it waits again. A
            // stopped build that is not done waits for its coordinator's ask.
            if !working
                && done
                && lifecycle::step(record.state, Event::Finished).is_ok_and(|s| s.to == State::Done)
            {
                record = Record {
                    project: record.project,
                    go_at: record.go_at,
                    ..Record::new(id)
                };
            }
            let joins = record.state == State::NotStartable && open.joins(id, record.job);
            if joins && !record.job.finishing() {
                // A new start or design round joins as what its ticket needs now.
                if let Some(job) = open.jobs.get(id.as_str()) {
                    record.job = job.kind;
                }
            }
            let turn = turn_evidence(&record, seen, id, working);
            let fired = event(
                record.state,
                Now {
                    turn,
                    access: if joins {
                        Access::Joins
                    } else if open.job(id, record.job).is_some() {
                        Access::Stays
                    } else {
                        Access::Closed
                    },
                    held: record.holds_self()
                        && !record.self_finished(done, seen.reports.get(id).copied()),
                    expires: record.granted.map(|(at, _)| expiry(at)),
                    at: seen.now,
                },
            );
            let Some(step) =
                fired.and_then(|event| lifecycle::step(record.state, event).into_iter().next())
            else {
                break;
            };
            let idle_launch = if let TurnEvidence::InitialIdle(turn) = turn {
                Some(turn)
            } else {
                None
            };
            lines.extend(apply(
                &mut record,
                id,
                &step,
                seen.now,
                idle_launch,
                starts,
                pauses,
            ));
        }
        records.insert(id.clone(), record);
    }
    lines
}

/// Apply a coordinator's action to the jobs as this read left them.
fn act(
    replayed: &mut Replayed,
    seen: &Seen<'_>,
    open: &Open<'_>,
    action: Action<'_>,
) -> Result<Vec<WaitLine>, Refusal> {
    let Replayed {
        records,
        starts,
        pauses,
        built,
    } = replayed;
    let (ticket, event) = match action {
        Action::Ask { ticket, job } => {
            if !job.finishing() {
                return Err(Refusal::NotFinishing);
            }
            if !built.contains(ticket) && !seen.built.contains(ticket) {
                return Err(Refusal::NoBuild);
            }
            (ticket, Event::FinishingAsked)
        }
        Action::TakeSelf { ticket } => (ticket, Event::TurnWorking),
        Action::Release { ticket } => (ticket, Event::Freed),
    };
    let mut record = records
        .get(ticket)
        .cloned()
        .unwrap_or_else(|| Record::new(ticket));
    let mut lines = Vec::new();
    match action {
        Action::Ask { job, .. } => {
            let queued = matches!(record.state, State::Waiting | State::Granted);
            if matches!(record.state, State::Starting | State::Running)
                || (queued && record.job.finishing())
            {
                return Err(Refusal::Queued(record.state));
            }
            let inputs = open.job(ticket, job).ok_or(Refusal::NotOpen)?;
            if queued {
                // A ticket whose build predates the history may already wait as
                // a new start: that job leaves, and the finishing job joins.
                let left = lifecycle::step(record.state, Event::Left)
                    .map_err(|_refused| Refusal::Queued(record.state))?;
                lines.extend(apply(
                    &mut record,
                    ticket,
                    &left,
                    seen.now,
                    None,
                    starts,
                    pauses,
                ));
            }
            record.job = job;
            record.project.clone_from(&inputs.project);
            record.go_at = Some(inputs.go_at);
        }
        Action::TakeSelf { .. } if record.state == State::Granted => {
            if record.finishing_grant() {
                let baseline = seen
                    .reports
                    .get(ticket)
                    .ok_or(Refusal::ReportsUnavailable)?;
                record.self_completion = SelfCompletion::ReportAfter(*baseline);
            }
            record.job = JobKind::SelfBuild;
        }
        Action::TakeSelf { .. } => return Err(Refusal::NoGrant),
        Action::Release { .. } if record.holds_self() => {}
        Action::Release { .. } => return Err(Refusal::NotSelf),
    }
    let step = lifecycle::step(record.state, event).map_err(|_refused| match action {
        Action::Ask { .. } => Refusal::Queued(record.state),
        Action::TakeSelf { .. } => Refusal::NoGrant,
        Action::Release { .. } => Refusal::NotSelf,
    })?;
    lines.extend(apply(
        &mut record,
        ticket,
        &step,
        seen.now,
        None,
        starts,
        pauses,
    ));
    records.insert(ticket.to_owned(), record);
    Ok(lines)
}

/// The history line an effect writes. The started line carries
/// `LogUngranted`; the lapsed line records the pause; notices, warnings and
/// the rerank belong to the rank that follows or to later work.
const fn logged(effect: Effect) -> Option<Line> {
    match effect {
        Effect::LogStartable => Some(Line::Startable),
        Effect::LogWaiting => Some(Line::Waiting),
        Effect::LogLeft => Some(Line::Left),
        Effect::LogStarted | Effect::LogIdleStart | Effect::LogContinued => Some(Line::Started),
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

fn observation<'a>(seen: &Seen<'a>, ticket: &str) -> Option<&'a BuildObservation> {
    seen.live_builds.get(ticket)?.as_ref()
}

fn turn_evidence<'a>(
    record: &Record,
    seen: &Seen<'a>,
    ticket: &str,
    working: bool,
) -> TurnEvidence<'a> {
    let build = observation(seen, ticket);
    let tracked = build.zip(record.terminal_turn.as_ref());
    if working {
        if matches!(record.state, State::Starting | State::Stopped)
            && record.job == JobKind::New
            && tracked.is_some_and(|(build, before)| build.is_working_turn(before))
        {
            return TurnEvidence::LaunchContinues;
        }
        return TurnEvidence::Working;
    }
    if record.job == JobKind::New
        && let Some(turn) = build.and_then(BuildObservation::initial_idle_turn)
    {
        if record.state == State::Starting && record.terminal_turn.as_ref() == Some(turn) {
            return TurnEvidence::StillIdle;
        }
        return TurnEvidence::InitialIdle(turn);
    }
    let started = match record.job {
        JobKind::New | JobKind::DesignRound => seen.live_builds.contains_key(ticket),
        JobKind::FixRound => {
            tracked.is_some_and(|(build, before)| build.identity.advanced_from(before))
        }
        JobKind::Resume | JobKind::StepUp | JobKind::AfterPick | JobKind::SelfBuild => false,
    };
    if started {
        TurnEvidence::StartedStopped
    } else {
        TurnEvidence::Stopped
    }
}

/// Grant the ranked jobs, logging each, and add them to `occupied`.
fn grant(
    records: &mut Records,
    occupied: &mut Vec<Occupied>,
    grants: &[super::Grant],
    places: &BTreeMap<&str, usize>,
    seen: &Seen<'_>,
) -> Vec<WaitLine> {
    let now = seen.now;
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
            line.total = Some(seen.settings.total);
            if record.job == JobKind::FixRound {
                line.terminal_turn =
                    observation(seen, &grant.ticket).map(|build| build.identity.clone());
            }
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
fn queue(order: &[(&Job, Slot)]) -> Vec<Queued> {
    let ahead = |(job, _): &(&Job, Slot)| Ahead {
        ticket: job.ticket.clone(),
        project: job.project.clone(),
        job: job.kind,
    };
    order
        .iter()
        .enumerate()
        .map(|(index, (job, _))| Queued {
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

/// Tickets whose report rounds this read needs: running finishing self builds
/// and a finishing grant about to be taken as a self build.
#[must_use]
pub fn report_tickets<'a>(history: &'a [WaitLine], action: Option<Action<'_>>) -> Vec<&'a str> {
    let latest: BTreeMap<&str, &WaitLine> = history
        .iter()
        .filter(|line| !matches!(line.event, Line::Seen | Line::Collision))
        .map(|line| (line.ticket.as_str(), line))
        .collect();
    latest
        .into_values()
        .filter(|line| {
            (line.event == Line::Started && line.report_before_start.is_some())
                || (line.event == Line::Granted
                    && line.job.finishing()
                    && matches!(action, Some(Action::TakeSelf { ticket }) if ticket == line.ticket))
        })
        .map(|line| line.ticket.as_str())
        .collect()
}

/// One read: replay the history, lift the reading coordinator's pause, apply
/// what is seen now, rank, and report.
#[must_use]
pub fn read(history: &[WaitLine], seen: &Seen<'_>) -> Reading {
    let open = Open::new(seen);
    let (replayed, lines) = observed(history, seen, &open);
    rank_and_report(
        replayed,
        lines,
        seen,
        &open,
        CollisionRead {
            projects: &BTreeMap::new(),
            history: &[],
        },
    )
}

/// One read with a coordinator's action applied after what is seen now and
/// before the rank, so an asked job can be granted in the same read.
/// # Errors
/// Refuses the action; nothing is logged then.
pub fn act_on(
    history: &[WaitLine],
    seen: &Seen<'_>,
    action: Action<'_>,
) -> Result<Reading, Refusal> {
    read_with_collisions(history, seen, Some(action), &BTreeMap::new())
}

/// Evidence prepared outside the machine lock for one configured project.
#[derive(Debug, Default)]
pub struct CollisionProject {
    pub git: GitSnapshot,
    pub intents: BTreeMap<String, Footprint>,
}

/// Rank normally, recording collision evidence in history only.
/// # Errors
/// Refuses the same coordinator actions as [`act_on`].
pub fn read_with_collisions(
    history: &[WaitLine],
    seen: &Seen<'_>,
    action: Option<Action<'_>>,
    projects: &BTreeMap<String, CollisionProject>,
) -> Result<Reading, Refusal> {
    let open = Open::new(seen);
    let (mut replayed, mut lines) = observed(history, seen, &open);
    if let Some(action) = action {
        lines.extend(act(&mut replayed, seen, &open, action)?);
    }
    Ok(rank_and_report(
        replayed,
        lines,
        seen,
        &open,
        CollisionRead { projects, history },
    ))
}

fn score(
    projects: &BTreeMap<String, CollisionProject>,
    claims: &[Claim],
    ticket: &str,
    job: JobKind,
    past: Option<&CollisionPast<'_>>,
    rosters: &BTreeMap<Target, &RosterMark>,
) -> Option<CollisionObservation> {
    let project = projects.get(prefix(ticket))?;
    let git = &project.git;
    let mut missing = BTreeSet::new();
    let roster_at = git
        .target
        .as_ref()
        .and_then(|target| rosters.get(target))
        .map(|mark| mark.at);
    if roster_at.is_none() {
        missing.insert(Missing::PullRoster);
    }
    if !git.builds_read {
        missing.insert(Missing::BuildRoster);
    }
    if git.target.is_some() && git.tip.is_none() {
        missing.insert(Missing::TargetTip);
    }
    let mut footprint = project.intents.get(ticket).cloned().unwrap_or_default();
    if let Some(build) = git.builds.get(ticket) {
        footprint.add(&build.footprint);
    }
    for pull in claims.iter().filter(|claim| {
        git.target.as_ref() == Some(&claim.target)
            && claim.source != ticket
            && claim.owners.contains(ticket)
    }) {
        footprint.add(&pull.footprint);
    }
    let empty_baseline = BTreeMap::new();
    let mut result = CollisionInput {
        ticket,
        job: if job == JobKind::SelfBuild {
            past.and_then(|past| past.finishing_job).unwrap_or(job)
        } else {
            job
        },
        target: git.target.as_ref(),
        tip: git.tip.as_deref(),
        roster_at,
        footprint: &footprint,
        missing: &missing,
        claims,
        before_round: past
            .and_then(|past| past.before_round)
            .filter(|past| past.target == git.target)
            .map_or(&empty_baseline, |past| &past.confirmed_overlaps),
    }
    .observe();
    result.handed_off_head = handoff_head(git, ticket, past, roster_at.is_some());
    Some(result)
}

/// Build claims use the newest slot state but only pre-lock Git evidence.
fn claims(
    projects: &BTreeMap<String, CollisionProject>,
    seen: &Seen<'_>,
    records: &Records,
    rosters: &BTreeMap<Target, &RosterMark>,
    past: &BTreeMap<&str, CollisionPast<'_>>,
) -> Vec<Claim> {
    let mut claims = BTreeMap::new();
    for project in projects.values() {
        let Some(mark) = project.git.roster.as_ref() else {
            continue;
        };
        let Some(newest) = rosters.get(&mark.target) else {
            continue;
        };
        if mark.pulls != newest.pulls {
            continue;
        }
        for pull in &project.git.pulls {
            claims
                .entry((pull.target.clone(), pull.source.clone()))
                .and_modify(|claim: &mut Claim| {
                    claim.owners.extend(pull.owners.iter().cloned());
                    match (claim.footprint.complete, pull.footprint.complete) {
                        (false, true) => claim.footprint.clone_from(&pull.footprint),
                        (false, false) => claim.footprint.add(&pull.footprint),
                        (true, true) if claim.footprint != pull.footprint => {
                            claim.footprint.complete = false;
                        }
                        (true, _) => {}
                    }
                })
                .or_insert_with(|| pull.clone());
        }
    }
    for (prefix, project) in projects {
        let git = &project.git;
        let Some(target) = &git.target else {
            continue;
        };
        let ids: BTreeSet<_> = records
            .keys()
            .chain(seen.live_builds.keys())
            .chain(git.builds.keys())
            .map(String::as_str)
            .chain(
                past.iter()
                    .filter(|(_, entry)| entry.started && entry.latest.is_some())
                    .map(|(id, _)| *id),
            )
            .filter(|id| self::prefix(id) == prefix)
            .collect();
        for id in ids {
            let state = records.get(id).map(|record| record.state);
            let active = matches!(
                state,
                Some(State::Granted | State::Starting | State::Running)
            );
            let build = git.builds.get(id);
            let history = past.get(id);
            if !active
                && (build.is_some_and(|b| b.abandoned)
                    || handoff_head(git, id, history, rosters.contains_key(target)).is_some())
            {
                continue;
            }
            let has_build = seen.live_builds.contains_key(id)
                || state == Some(State::Stopped)
                || history.is_some_and(|past| past.started && past.latest.is_some());
            if !active && !has_build && build.is_none_or(|b| b.footprint.paths.is_empty()) {
                continue;
            }
            let mut footprint = project.intents.get(id).cloned().unwrap_or_default();
            if let Some(build) = build {
                footprint.add(&build.footprint);
            } else if has_build || matches!(state, Some(State::Running | State::Starting)) {
                footprint.complete = false;
                if let Some(before) = history
                    .and_then(|entry| entry.latest)
                    .filter(|before| before.target.as_ref() == Some(target))
                {
                    footprint
                        .paths
                        .extend(before.footprint.paths.iter().cloned());
                }
            }
            claims.insert(
                (target.clone(), id.to_owned()),
                Claim {
                    source: id.to_owned(),
                    owners: BTreeSet::from([id.to_owned()]),
                    target: target.clone(),
                    active,
                    footprint,
                    head: build.and_then(|b| b.head.clone()),
                },
            );
        }
    }
    claims.into_values().collect()
}

/// The history replayed, the reading coordinator's pause lifted and what is
/// seen now applied, with the lines that logs.
fn observed(history: &[WaitLine], seen: &Seen<'_>, open: &Open<'_>) -> (Replayed, Vec<WaitLine>) {
    let mut replayed = replay(history);
    let mut lines: Vec<WaitLine> = lift(&mut replayed.pauses, seen).into_iter().collect();
    lines.extend(observe(&mut replayed, seen, open));
    (replayed, lines)
}

#[derive(Clone, Copy)]
struct CollisionRead<'a> {
    projects: &'a BTreeMap<String, CollisionProject>,
    history: &'a [WaitLine],
}

#[derive(Default)]
struct CollisionPast<'a> {
    latest: Option<&'a CollisionObservation>,
    before_round: Option<&'a CollisionObservation>,
    finishing_job: Option<JobKind>,
    started: bool,
    handoff: Option<&'a CollisionObservation>,
}

fn handoff_head(
    git: &GitSnapshot,
    ticket: &str,
    past: Option<&CollisionPast<'_>>,
    current: bool,
) -> Option<String> {
    let tree = git.builds.get(ticket);
    if current && tree.is_some_and(|build| build.handed_off) {
        return tree.and_then(|build| build.head.clone());
    }
    let handoff = past?.handoff?;
    let head = handoff.handed_off_head.as_ref()?;
    (handoff.target == git.target
        && git.builds_read
        && tree.is_none_or(|build| build.clean && build.head.as_ref() == Some(head)))
    .then(|| head.clone())
}

#[derive(Default)]
struct Evidence {
    journal: BTreeMap<String, (JobKind, CollisionObservation)>,
    /// A start and a finishing ask may name different jobs on the same ticket
    /// in one read. Journal the start's score; snapshot the job rank saw.
    rank_overrides: BTreeMap<String, CollisionObservation>,
}

impl Evidence {
    fn ranked<'a>(&'a self, jobs: &'a [Job]) -> BTreeMap<&'a str, &'a CollisionObservation> {
        jobs.iter()
            .filter_map(|job| {
                let score = self.rank_overrides.get(&job.ticket).or_else(|| {
                    self.journal
                        .get(&job.ticket)
                        .filter(|(kind, _)| *kind == job.kind)
                        .map(|(_, score)| score)
                })?;
                Some((job.ticket.as_str(), score))
            })
            .collect()
    }
}

fn evidence(
    read: &CollisionRead<'_>,
    seen: &Seen<'_>,
    records: &Records,
    lines: &[WaitLine],
    rosters: &BTreeMap<Target, &RosterMark>,
    waiting: &[Job],
) -> Evidence {
    if read.projects.is_empty() {
        return Evidence::default();
    }
    let mut past: BTreeMap<&str, CollisionPast<'_>> = BTreeMap::new();
    for line in read.history.iter().chain(lines.iter()) {
        let journal = past.entry(line.ticket.as_str()).or_default();
        if line.event == Line::Startable {
            journal.finishing_job = line.job.finishing().then_some(line.job);
            journal.before_round = journal.latest.filter(|_| journal.finishing_job.is_some());
        }
        if line.event == Line::Started {
            journal.started = true;
            journal.handoff = None;
        }
        if let Some(observation) = &line.collision {
            journal.latest = Some(observation);
            journal.handoff = observation.handed_off_head.as_ref().map(|_| observation);
        }
    }
    let claims = claims(read.projects, seen, records, rosters, &past);
    let candidates: BTreeMap<&str, JobKind> = records
        .iter()
        .filter(|(_, r)| {
            matches!(
                r.state,
                State::Waiting | State::Granted | State::Starting | State::Running | State::Stopped
            )
        })
        .map(|(id, r)| (id.as_str(), r.job))
        .collect();
    let candidates = seen
        .review
        .iter()
        .chain(seen.staying)
        .map(|job| (job.ticket.as_str(), job.kind))
        .chain(candidates)
        .chain(
            lines
                .iter()
                .filter(|line| line.event == Line::Started)
                .map(|line| (line.ticket.as_str(), line.job)),
        )
        .collect::<BTreeMap<_, _>>();
    let observe = |id: &str, job| score(read.projects, &claims, id, job, past.get(id), rosters);
    let rank_overrides = waiting
        .iter()
        .filter_map(|job| {
            (candidates.get(job.ticket.as_str()) != Some(&job.kind))
                .then(|| Some((job.ticket.clone(), observe(&job.ticket, job.kind)?)))
                .flatten()
        })
        .collect();
    let journal = candidates
        .into_iter()
        .filter_map(|(id, job)| Some((id.to_owned(), (job, observe(id, job)?))))
        .collect();
    Evidence {
        journal,
        rank_overrides,
    }
}

fn current_rosters<'a>(
    projects: &'a BTreeMap<String, CollisionProject>,
    past: &BTreeMap<Target, RosterMark>,
    now: Timestamp,
) -> BTreeMap<Target, &'a RosterMark> {
    // A concurrent reader may have seen a new head or closure since this read
    // prepared its Git evidence. Never append a result derived from those old pins.
    let mut rosters = BTreeMap::<Target, &RosterMark>::new();
    for git in projects.values().map(|project| &project.git) {
        let Some(mark) = &git.roster else {
            continue;
        };
        let prior = past.get(&mark.target);
        if now.duration_since(mark.at) > SignedDuration::from_mins(5)
            || git.previous_roster.as_ref() != prior
        {
            continue;
        }
        if rosters
            .get(&mark.target)
            .is_none_or(|older| older.at < mark.at)
        {
            rosters.insert(mark.target.clone(), mark);
        }
    }
    rosters
}

fn capacity_snapshot(
    read: &CollisionRead<'_>,
    seen: &Seen<'_>,
    waiting: &[Job],
    occupied: &[Occupied],
    paused: &BTreeSet<String>,
    starts: &Starts,
    scores: &Evidence,
) -> Option<snapshot::Snapshot> {
    (!read.projects.is_empty()).then(|| {
        snapshot::Inputs {
            at: seen.now,
            jobs: waiting,
            occupants: occupied,
            settings: seen.settings,
            paused,
            starts,
            projects: read.projects,
            scores: scores.ranked(waiting),
        }
        .capture()
    })
}

/// Rank the waiting jobs into free slots and report the read.
fn rank_and_report(
    replayed: Replayed,
    mut lines: Vec<WaitLine>,
    seen: &Seen<'_>,
    open: &Open<'_>,
    read: CollisionRead<'_>,
) -> Reading {
    let Replayed {
        mut records,
        starts,
        pauses,
        ..
    } = replayed;

    let waiting: Vec<Job> = records
        .iter()
        .filter(|(_, record)| record.state == State::Waiting)
        .filter_map(|(id, record)| {
            let mut job = open.job(id, record.job)?.clone();
            job.kind = record.job;
            Some(job)
        })
        .collect();
    let occupant = |(id, record): (&String, &Record)| Occupied {
        ticket: id.clone(),
        project: record.project.clone(),
    };
    let self_builds: Vec<Occupied> = records
        .iter()
        .filter(|(id, record)| record.holds_self() && !seen.working.contains(*id))
        .map(occupant)
        .collect();
    let ungranted: Vec<Occupied> = records
        .iter()
        .filter(|(_, record)| record.state == State::Running && record.ungranted)
        .map(occupant)
        .collect();
    let mut occupied: Vec<Occupied> = seen.running.to_vec();
    occupied.extend(self_builds.iter().cloned());
    occupied.extend(
        records
            .iter()
            .filter(|(_, record)| matches!(record.state, State::Granted | State::Starting))
            .map(occupant),
    );
    let previous_rosters = collision::rosters(read.history);
    let rosters = current_rosters(read.projects, &previous_rosters, seen.now);
    let scores = evidence(&read, seen, &records, &lines, &rosters, &waiting);
    let paused = paused(&pauses);
    let mut capacity_snapshot =
        capacity_snapshot(&read, seen, &waiting, &occupied, &paused, &starts, &scores);
    let mut scores = scores.journal;
    let places: BTreeMap<&str, usize> = line(&waiting, &occupied, seen.settings, &starts)
        .into_iter()
        .zip(1_usize..)
        .map(|((job, _), place)| (job.ticket.as_str(), place))
        .collect();
    for line in &mut lines {
        if line.event == Line::Waiting {
            line.place = places.get(line.ticket.as_str()).copied();
        }
        if line.event == Line::Started {
            line.collision = scores
                .remove(line.ticket.as_str())
                .map(|(_, observation)| observation);
        }
    }

    let grants = rank(&waiting, &occupied, seen.settings, &paused, &starts);
    let granted = grant(&mut records, &mut occupied, &grants, &places, seen);
    if let Some(snapshot) = &mut capacity_snapshot {
        snapshot.finish(&occupied, &granted);
    }
    lines.extend(granted.into_iter().map(|mut line| {
        line.collision = scores
            .remove(line.ticket.as_str())
            .map(|(_, observation)| observation);
        line
    }));
    lines.extend(collision_changes(read.history, &records, seen.now, scores));
    lines.extend(roster_changes(&previous_rosters, rosters, seen.now));
    let left: Vec<Job> = waiting
        .into_iter()
        .filter(|job| !grants.iter().any(|grant| grant.ticket == job.ticket))
        .collect();
    let order = line(&left, &occupied, seen.settings, &starts);
    Reading {
        lines,
        capacity_snapshot: capacity_snapshot.map(Box::new),
        granted: live(&records),
        waiting: queue(&order),
        guaranteed_in_line: order
            .iter()
            .filter(|(_, slot)| *slot == Slot::Guaranteed)
            .map(|(job, _)| job.ticket.clone())
            .collect(),
        lapsed: left
            .iter()
            .filter_map(|job| Some((job.ticket.clone(), records.get(&job.ticket)?.lapsed?)))
            .collect(),
        lent: lent(&occupied, seen.settings),
        free: seen.settings.total.saturating_sub(occupied.len()),
        self_builds,
        ungranted,
    }
}

fn collision_changes(
    history: &[WaitLine],
    records: &Records,
    now: Timestamp,
    scores: BTreeMap<String, (JobKind, CollisionObservation)>,
) -> impl Iterator<Item = WaitLine> {
    let previous: BTreeMap<_, _> = history
        .iter()
        .filter_map(|line| Some((line.ticket.as_str(), line.collision.as_ref()?)))
        .collect();
    scores
        .into_iter()
        .filter_map(move |(ticket, (job, score))| {
            let prior = previous.get(ticket.as_str());
            if (score.target.is_none() && prior.is_none())
                || prior.is_some_and(|before| score.same_outcome(before))
            {
                return None;
            }
            let mut line = WaitLine::new(now, Line::Collision, prefix(&ticket), &ticket, job);
            line.go_at = records.get(&ticket).and_then(|record| record.go_at);
            line.collision = Some(score);
            Some(line)
        })
}

fn roster_changes(
    prior: &BTreeMap<Target, RosterMark>,
    rosters: BTreeMap<Target, &RosterMark>,
    now: Timestamp,
) -> Vec<WaitLine> {
    rosters
        .into_iter()
        .filter_map(|(target, mark)| {
            let previous = prior.get(&target);
            let same = previous.is_some_and(|p| p.pulls == mark.pulls);
            if same && previous.is_some_and(|p| p.at == mark.at) {
                return None;
            }
            let mut line = WaitLine::new(now, Line::Collision, "", "", JobKind::New);
            line.collision_roster = Some(RosterMark {
                target,
                at: mark.at,
                pulls: if same { None } else { mark.pulls.clone() },
            });
            Some(line)
        })
        .collect()
}

/// Count loans now, not the original slot type on a grant: other work may
/// have finished or taken a guarantee since then. Over-capacity starts are
/// not additional loans.
fn lent(occupied: &[Occupied], settings: &SlotSettings) -> usize {
    let projects: BTreeSet<&str> = occupied.iter().map(|slot| slot.project.as_str()).collect();
    let guarantees = settings.guarantees_in_use(|project| projects.contains(project));
    let shared = settings.shared();
    occupied
        .len()
        .min(settings.total)
        .saturating_sub(guarantees)
        .saturating_sub(shared)
}

/// Where a job stands in the history, for pickup data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Standing {
    /// Waiting for a slot. `place` is its place in line when the history
    /// last logged one (1 first).
    Waiting { job: JobKind, place: Option<usize> },
    /// Holding a live grant, not started.
    Granted(JobKind),
    /// A running `--self` build.
    SelfBuild,
}

/// Each job's standing as the history last left it, without ranking or
/// observing: a grant past its expiry reads as waiting, as its lapse would.
/// For pickup data read with no lock; `docket capacity` ranks.
#[must_use]
pub fn standings(history: &[WaitLine], now: Timestamp) -> BTreeMap<String, Standing> {
    replay(history)
        .records
        .into_iter()
        .filter_map(|(id, record)| {
            let standing = match record.state {
                State::Waiting => Standing::Waiting {
                    job: record.job,
                    place: record.place,
                },
                State::Granted if record.granted.is_some_and(|(at, _)| now >= expiry(at)) => {
                    Standing::Waiting {
                        job: record.job,
                        place: None,
                    }
                }
                State::Granted => Standing::Granted(record.job),
                State::Running if record.job == JobKind::SelfBuild => Standing::SelfBuild,
                State::NotStartable
                | State::Starting
                | State::Running
                | State::Stopped
                | State::Done => {
                    return None;
                }
            };
            Some((id, standing))
        })
        .collect()
}
