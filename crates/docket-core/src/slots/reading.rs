//! Ranking on read (spec decision 21): one reader's step from the wait history
//! and what it sees now to the lines it appends, the live grants and the waits.
//! Pure: no IO and no clock. The caller holds the machine lock around read,
//! this step and the append.
//!
//! Each job's state comes from replaying its history lines; each change runs
//! through [`lifecycle::step`], and the step's effects become the new lines.
use super::{
    Job, JobKind, Lending, Occupied, Slot, SlotSettings,
    admission::AdmissionGrant,
    collision::{
        self, Claim, CollisionInput, CollisionObservation, CollisionVerdict, Footprint,
        GitSnapshot, Missing, RosterMark, Target,
    },
    history::{Event as Line, GrantLapses, GrantPolicy, WaitLine},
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
    /// Instruction holds with no terminal still running.
    pub owner_stopped: &'a BTreeSet<String>,
    /// New starts that may join the line now: Go, ready, not held, not
    /// waiting on the owner, no build terminal, project unparked.
    pub startable: &'a [Job],
    /// Latest saved scheduling move for each startable card. Model readers
    /// without a board supply `None`; production readers always supply a map.
    pub scheduling: Option<&'a BTreeMap<String, Timestamp>>,
    /// Startable tickets with a legacy design label and an owner-specified look.
    pub specified: &'a BTreeSet<String>,
    /// Jobs that may keep a wait or a grant but not join: the same, except a
    /// build terminal is open and not working (starting up or ended).
    pub staying: &'a [Job],
    /// Tickets in review. A finishing job may wait, be granted or be asked
    /// for on one; a new start may not.
    pub review: &'a [Job],
    /// Tickets whose stopped build is done: in review, closed, or a design
    /// round whose owner pick is pending or was rejected.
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
    pub id: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admission: Option<AdmissionGrant>,
}

/// A consumed grant awaiting matching start evidence or proved no-start.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Launch {
    pub ticket: String,
    pub project: String,
    pub job: JobKind,
    pub id: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admission: Option<AdmissionGrant>,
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
    /// Grants that ran out unused since each project's last build start.
    pub grant_lapses: Option<Box<GrantLapses>>,
    pub admission: Option<Box<AdmissionReading>>,
    /// `--self` builds holding a slot with no working terminal: they count as running.
    pub self_builds: Vec<Occupied>,
    /// Tickets held on owner stop, with no work still occupying a slot.
    pub paused: Box<[String]>,
    /// Running jobs that started without a grant: they count, with a warning.
    pub ungranted: Vec<Occupied>,
    /// Otherwise empty guarantees currently held by shared work.
    pub lent: usize,
    /// Slots still free after counting running builds, starts and grants.
    pub free: usize,
    /// What approving each unapproved ticket now would do. Filled only for the
    /// window's read; a forecast is never a grant and never logged.
    pub forecast: BTreeMap<String, Forecast>,
}

/// Collision waits and the launch protocol are separate from the slot counts.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AdmissionReading {
    pub waits: Vec<CollisionWait>,
    pub launching: Vec<Launch>,
    /// An action can fail after revalidation; the resulting journal must still be saved.
    pub action_refusal: Option<Refusal>,
}

/// A waiting job that cannot enter the slot line while its collision verdict holds.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct CollisionWait {
    pub ticket: String,
    pub project: String,
    pub job: JobKind,
    pub held_by: CollisionVerdict,
}

/// The warning for a running job that started without a grant.
pub const UNGRANTED: &str = "Started without a slot grant";

/// A coordinator's request, applied under the machine lock in the same read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action<'a> {
    /// Ask for a finishing job (fix round, resume, step-up, after pick) on a
    /// ticket whose build exists. It waits in the finishing tier.
    Ask { ticket: &'a str, job: JobKind },
    /// Take back a finishing ask before it is launched.
    Withdraw { ticket: &'a str, job: JobKind },
    /// A `--self` build takes its ticket's live grant and holds it as running.
    TakeSelf { ticket: &'a str },
    Redeem {
        ticket: &'a str,
        job: JobKind,
        id: usize,
        as_self: bool,
    },
    LaunchFailed {
        ticket: &'a str,
        id: usize,
        reason: Option<&'a str>,
    },
    /// A `--self` build gives its slot back.
    Release { ticket: &'a str },
}

/// Why docket refused an [`Action`]. A refusal may still log new observations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// Only fix rounds, resumes, step-ups and the build after a pick are asked for.
    NotFinishing,
    /// No logged start, open build terminal or build report.
    NoBuild,
    /// The job already waits, holds a grant or runs.
    Queued(State),
    /// No matching finishing ask can be taken back.
    NoAsk,
    /// An active turn or a redeemed launch cannot be withdrawn.
    CannotWithdrawActive,
    /// The ticket cannot wait now: no Go, not ready, held, waiting on the owner or parked.
    NotOpen,
    /// A `--self` build needs a live grant for its ticket.
    NoGrant,
    NeedsRedemption,
    NoRedemption,
    LaunchUnresolved,
    LaunchWorktreeUnresolved,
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
            Self::NoAsk => format!("{ticket} has no matching finishing slot ask to withdraw."),
            Self::CannotWithdrawActive => format!(
                "{ticket} already has an active launch or build. Use slot launch-failed only if the launch did not and cannot start, or slot release for a --self build."
            ),
            Self::NotOpen => format!(
                "{ticket} can't wait for a slot now: it needs Go and must be ready, not held, not waiting on the owner and not parked."
            ),
            Self::NoGrant => format!(
                "No slot is granted for {ticket}; start it when docket capacity lists its grant."
            ),
            Self::NeedsRedemption => format!(
                "{ticket} needs its enforced grant redeemed. Use slot redeem with the job and grant ID."
            ),
            Self::NoRedemption => format!(
                "{ticket} has no matching unused grant. Check capacity before trying again."
            ),
            Self::LaunchUnresolved => format!(
                "{ticket}: no matching launch can be released safely. Reconcile the existing launch before retrying."
            ),
            Self::LaunchWorktreeUnresolved => format!(
                "{ticket}: cannot release the launch: its worktree is not proved clean at its base."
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
    /// The grant identity survives until the launch starts or is canceled.
    grant_id: Option<usize>,
    grant_policy: Option<GrantPolicy>,
    scheduled_at: Option<Timestamp>,
    /// Enforced grants and launches also retain a collision pin.
    reservation: Option<AdmissionGrant>,
    /// Unpublished claims, independent of the slot and any finishing reservation.
    started_claims: BTreeMap<Target, Footprint>,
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
            grant_id: None,
            grant_policy: None,
            scheduled_at: None,
            reservation: None,
            started_claims: BTreeMap::new(),
            lapsed: None,
            terminal_turn: None,
            ungranted: false,
            place: None,
            self_completion: SelfCompletion::TicketDone,
        }
    }

    fn log_grant(&self, line: &mut WaitLine) {
        line.admission = self.reservation.clone().map(Box::new);
        if line.admission.is_none() {
            line.grant_id = self.grant_id;
        }
    }

    fn active(&self) -> bool {
        matches!(
            self.state,
            State::Granted | State::Launching | State::Starting | State::Running
        )
    }

    fn retained_claims<'a>(
        &'a self,
        transferred: Option<&'a Target>,
    ) -> impl Iterator<Item = (&'a Target, &'a Footprint)> {
        self.reservation
            .iter()
            .map(|pin| (&pin.target, &pin.footprint))
            .chain(
                self.started_claims
                    .iter()
                    .filter(move |(target, _)| Some(*target) != transferred),
            )
    }

    fn finishing_grant(&self) -> bool {
        matches!(self.state, State::Granted | State::Launching) && self.job.finishing()
    }

    /// A granted `--self` build holds its slot even without a working terminal.
    fn holds_self(&self) -> bool {
        self.state == State::Running && self.job == JobKind::SelfBuild && !self.ungranted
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
#[derive(Clone)]
struct Replayed {
    records: Records,
    starts: Starts,
    pauses: Pauses,
    /// Tickets with a logged start.
    built: BTreeSet<String>,
}

/// Job records, each project's last build start and pauses, from the history.
fn retain_started(claims: &mut BTreeMap<Target, Footprint>, pin: &AdmissionGrant) {
    claims
        .entry(pin.target.clone())
        .and_modify(|footprint| footprint.add(&pin.footprint))
        .or_insert_with(|| pin.footprint.clone());
}

fn replay(history: &[WaitLine]) -> Replayed {
    replay_attempts(history, &BuildAttempts::new())
}

fn replay_attempts(history: &[WaitLine], attempts: &BuildAttempts<'_>) -> Replayed {
    let mut records: BTreeMap<String, Record> = BTreeMap::new();
    let mut last_start: BTreeMap<String, Timestamp> = BTreeMap::new();
    let mut pauses = Pauses::new();
    let mut built = BTreeSet::new();
    for (index, line) in history.iter().enumerate() {
        let state = match line.event {
            Line::Collision => {
                if let Some(record) = records.get_mut(&line.ticket)
                    && !record.active()
                    && let Some(observation) = line
                        .collision
                        .as_ref()
                        .filter(|score| score.handed_off_head.is_some())
                    && let Some(target) = observation.target.as_ref()
                {
                    record.started_claims.remove(target);
                }
                continue;
            }
            Line::Startable | Line::Waiting | Line::Lapsed | Line::Revoked | Line::LaunchFailed => {
                State::Waiting
            }
            Line::Granted => State::Granted,
            Line::Redeemed => State::Launching,
            Line::Started if line.terminal_turn.is_some() => State::Starting,
            Line::Started => State::Running,
            Line::Freed => State::Stopped,
            Line::OwnerPaused => State::Paused,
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
        if line.event == Line::Started && !line.continued {
            let last = last_start.entry(line.project.clone()).or_insert(line.at);
            *last = (*last).max(line.at);
        }
        if let Some(attempt) = previous_attempt(attempts, &line.ticket, index) {
            retain_other_target_start(&mut records, line, attempt.target);
            continue;
        }
        if matches!(line.event, Line::Started | Line::OwnerPaused) {
            built.insert(line.ticket.clone());
        }
        let lapsed = (line.event == Line::Lapsed)
            .then(|| records.get(&line.ticket)?.granted.map(|(at, _)| expiry(at)))
            .flatten();
        let self_completion = replay_self_completion(line, records.get(&line.ticket));
        let mut started_claims = records
            .get_mut(&line.ticket)
            .map_or_else(BTreeMap::new, |record| {
                std::mem::take(&mut record.started_claims)
            });
        if line.event == Line::Started
            && let Some(pin) = &line.admission
        {
            retain_started(&mut started_claims, pin);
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
                grant_id: line.slot_id(index),
                grant_policy: line.grant_policy,
                scheduled_at: line.scheduled_at,
                reservation: matches!(line.event, Line::Granted | Line::Redeemed)
                    .then(|| line.admission.as_deref().cloned())
                    .flatten(),
                started_claims,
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

/// The replacement is proved on its current target only.
fn retain_other_target_start(records: &mut Records, line: &WaitLine, target: &Target) {
    if line.event == Line::Started
        && let Some(pin) = line.admission.as_ref().filter(|pin| &pin.target != target)
    {
        let record = records
            .entry(line.ticket.clone())
            .or_insert_with(|| Record::new(&line.ticket));
        retain_started(&mut record.started_claims, pin);
    }
}

fn replay_self_completion(line: &WaitLine, prior: Option<&Record>) -> SelfCompletion {
    if line.event == Line::Started && line.job == JobKind::SelfBuild {
        match line.report_before_start {
            Some(round) => return SelfCompletion::ReportAfter(round),
            None if prior.is_some_and(Record::finishing_grant) => {
                return SelfCompletion::ReleaseOnly;
            }
            None => {}
        }
    }
    SelfCompletion::TicketDone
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
    /// The first working turn of a launch already logged during startup.
    LaunchContinues,
    Startup(&'a BuildTurn),
    StillStarting,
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
    /// A live enforced grant is not authority to start without redeeming it.
    must_redeem: bool,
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
        TurnEvidence::Startup(_) if state == State::Granted && now.must_redeem => {
            return Some(Event::UnredeemedIdle);
        }
        TurnEvidence::Working | TurnEvidence::StartedStopped
            if state == State::Granted && now.must_redeem =>
        {
            return Some(Event::UnredeemedWorking);
        }
        TurnEvidence::Working => return (state != State::Running).then_some(Event::TurnWorking),
        TurnEvidence::Startup(_) if matches!(state, State::Granted | State::Launching) => {
            return Some(Event::StartSeenIdle);
        }
        TurnEvidence::StartedStopped if matches!(state, State::Granted | State::Launching) => {
            return Some(Event::StartSeenStopped);
        }
        TurnEvidence::StillStarting => return None,
        TurnEvidence::Stopped | TurnEvidence::StartedStopped | TurnEvidence::Startup(_) => {}
    }
    match state {
        State::Running if now.held => None,
        State::Starting | State::Running => Some(Event::Freed),
        State::Waiting | State::Granted if now.access == Access::Closed => Some(Event::Left),
        State::Granted
            if !now.must_redeem && now.expires.is_some_and(|expires| now.at >= expires) =>
        {
            Some(Event::Lapsed)
        }
        State::NotStartable | State::Stopped if now.access == Access::Joins => {
            Some(Event::BecomesStartable)
        }
        State::NotStartable
        | State::Waiting
        | State::Granted
        | State::Launching
        | State::Stopped
        | State::Paused
        | State::Done => None,
    }
}

/// Jobs that may wait now, by ticket, and the ones among them that may join.
struct Open<'a> {
    /// New starts and design rounds that may join, and jobs that may stay.
    jobs: BTreeMap<&'a str, &'a Job>,
    joins: BTreeSet<&'a str>,
    specified: &'a BTreeSet<String>,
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
            specified: seen.specified,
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

    fn stays(&self, id: &str, kind: JobKind) -> bool {
        let Some(job) = self.job(id, kind) else {
            return false;
        };
        match kind {
            JobKind::New => job.kind != JobKind::DesignRound || !self.joins.contains(id),
            JobKind::DesignRound => !self.specified.contains(id),
            JobKind::FixRound
            | JobKind::Resume
            | JobKind::StepUp
            | JobKind::AfterPick
            | JobKind::SelfBuild => true,
        }
    }

    fn access(&self, id: &str, kind: JobKind, joins_now: bool) -> Access {
        if joins_now {
            Access::Joins
        } else if self.stays(id, kind) {
            Access::Stays
        } else {
            Access::Closed
        }
    }

    /// A first job joins by itself; finishing work rejoins if already asked.
    fn joining_kind(&self, id: &str, prior: JobKind, built: bool) -> Option<JobKind> {
        let open = self.job(id, prior)?;
        if prior.finishing() {
            return Some(prior);
        }
        if !self.joins.contains(id) {
            return None;
        }
        if open.kind != JobKind::AfterPick {
            return Some(open.kind);
        }
        (!built && prior != JobKind::DesignRound).then_some(JobKind::New)
    }
}

/// Log `step`'s effects for one job and move it.
fn apply(
    record: &mut Record,
    id: &str,
    step: &lifecycle::Step,
    now: Timestamp,
    startup_turn: Option<&BuildTurn>,
    starts: &mut Starts,
    pauses: &mut Pauses,
) -> Vec<WaitLine> {
    let mut lines = Vec::new();
    let ungranted = step.effects.contains(&Effect::LogUngranted)
        || (record.ungranted && step.effects.contains(&Effect::LogContinued));
    for effect in step.effects {
        let Some(mark) = logged(*effect) else {
            continue;
        };
        let mut line = WaitLine::new(now, mark, &record.project, id, record.job);
        line.go_at = record.go_at;
        line.withdrawn = *effect == Effect::LogWithdrawn;
        if matches!(mark, Line::Redeemed | Line::Revoked | Line::LaunchFailed)
            || (mark == Line::Started && step.effects.contains(&Effect::KeepClaim))
        {
            record.log_grant(&mut line);
        }
        if mark == Line::Started {
            if let SelfCompletion::ReportAfter(round) = record.self_completion {
                line.report_before_start = Some(round);
            }
            line.ungranted = ungranted;
            line.continued = *effect == Effect::LogContinued;
            if !line.continued {
                starts.insert(record.project.clone(), now);
            }
        }
        if *effect == Effect::LogIdleStart {
            line.terminal_turn = startup_turn.cloned();
        } else if *effect == Effect::LogRedeemed {
            line.terminal_turn.clone_from(&record.terminal_turn);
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
    if step.to != State::Launching {
        record.grant_id = None;
    }
    if step.effects.contains(&Effect::KeepClaim)
        && let Some(pin) = record.reservation.take()
    {
        retain_started(&mut record.started_claims, &pin);
    }
    if step.effects.contains(&Effect::ReleaseReservation) {
        record.reservation = None;
    }
    if !step.effects.contains(&Effect::LogRedeemed) {
        record.terminal_turn = startup_turn
            .filter(|_| step.effects.contains(&Effect::LogIdleStart))
            .cloned();
    }
    record.ungranted = ungranted;
    lines
}

fn owner_stop_event(
    record: &mut Record,
    id: &str,
    open: &Open<'_>,
    asked: Option<&str>,
    held: bool,
) -> Option<Event> {
    if held {
        return (record.state != State::Paused).then_some(Event::OwnerPaused);
    }
    if record.state == State::Paused && asked != Some(id) && open.job(id, JobKind::Resume).is_some()
    {
        record.job = JobKind::Resume;
        return Some(Event::FinishingAsked);
    }
    None
}

fn retryable_start(prior: JobKind, open_kind: Option<JobKind>) -> bool {
    match prior {
        JobKind::New => true,
        JobKind::DesignRound => open_kind != Some(JobKind::AfterPick),
        JobKind::FixRound
        | JobKind::Resume
        | JobKind::StepUp
        | JobKind::AfterPick
        | JobKind::SelfBuild => false,
    }
}

/// Fire each job's event from what is seen now and log the step's effects.
/// A lapse pauses its project.
fn observe(
    replayed: &mut Replayed,
    seen: &Seen<'_>,
    open: &Open<'_>,
    asked: Option<&str>,
    managed: ManagedRuns<'_>,
) -> Vec<WaitLine> {
    let Replayed {
        records,
        starts,
        pauses,
        built,
    } = replayed;
    let tickets: BTreeSet<String> = records
        .keys()
        .chain(seen.working)
        .chain(seen.owner_stopped)
        .cloned()
        .chain(open.joins.iter().map(|id| (*id).to_owned()))
        .collect();
    let mut lines = Vec::new();
    for id in &tickets {
        let working = seen.working.contains(id);
        let owner_stopped = seen.owner_stopped.contains(id);
        let mut record = records.get(id).cloned().unwrap_or_else(|| Record::new(id));
        if let Some(job) = open.job(id, record.job) {
            record.project.clone_from(&job.project);
            record.go_at = Some(job.go_at);
        }
        let no_build = !seen.live_builds.contains_key(id) && seen.reports.get(id) == Some(&0);
        let open_kind = open.jobs.get(id.as_str()).map(|job| job.kind);
        // Missing design can require a different first job, but does not
        // by itself send a reported design back for another round.
        let needs_design =
            record.job == JobKind::New && no_build && open_kind == Some(JobKind::DesignRound);
        let has_build = built.contains(id) || seen.built.contains(id);
        // Retry on the read after freeing, so an already waiting job can use
        // the slot on the read that frees it.
        let rejoin = record.state == State::Stopped
            && retryable_start(record.job, open_kind)
            && no_build
            && open.joins.contains(id.as_str())
            && open.stays(id, record.job);
        // A freed build may be done or owner-paused in the same read.
        for _ in 0..3 {
            let done = seen.done.contains(id) || (needs_design && record.state != State::Paused);
            if !working
                && done
                && lifecycle::step(record.state, Event::Finished).is_ok_and(|s| s.to == State::Done)
            {
                record = Record {
                    project: record.project,
                    go_at: record.go_at,
                    started_claims: record.started_claims,
                    ..Record::new(id)
                };
            }
            let first_join = (record.state == State::NotStartable)
                .then(|| open.joining_kind(id, record.job, has_build))
                .flatten();
            if let Some(kind) = first_join {
                record.job = kind;
            }
            let turn = turn_evidence(&record, seen.live_builds.get(id), working, owner_stopped);
            // The foreman offer was durably recorded under this machine lock
            // after the normal rank revalidated this exact grant. It consumes
            // the grant even if the run finished before the next observation.
            let fired = if managed.consumed_grant(id, &record) {
                Some(Event::SelfRedeemed)
            } else {
                event(
                    record.state,
                    Now {
                        turn,
                        access: open.access(id, record.job, first_join.is_some() || rejoin),
                        held: record.holds_self()
                            && !owner_stopped
                            && !record.self_finished(done, seen.reports.get(id).copied()),
                        must_redeem: record.reservation.is_some(),
                        expires: record.granted.map(|(at, _)| expiry(at)),
                        at: seen.now,
                    },
                )
            };
            let fired = fired.or_else(|| {
                (!working && !done).then_some(())?;
                owner_stop_event(&mut record, id, open, asked, owner_stopped)
            });
            let Some(step) =
                fired.and_then(|event| lifecycle::step(record.state, event).into_iter().next())
            else {
                break;
            };
            let startup_turn = if let TurnEvidence::Startup(turn) = turn {
                Some(turn)
            } else {
                None
            };
            lines.extend(apply(
                &mut record,
                id,
                &step,
                seen.now,
                startup_turn,
                starts,
                pauses,
            ));
        }
        records.insert(id.clone(), record);
    }
    lines
}

/// A design round can report and get its pick between reads. Refresh its
/// waiting record after grant observation and revalidation, never an active job.
fn refresh_design_waits(
    records: &mut Records,
    open: &Open<'_>,
    now: Timestamp,
    lines: &mut Vec<WaitLine>,
) {
    for (id, record) in records {
        if record.state != State::Waiting
            || record.job != JobKind::DesignRound
            || open
                .job(id, record.job)
                .is_none_or(|job| job.kind != JobKind::AfterPick)
        {
            continue;
        }
        record.job = JobKind::AfterPick;
        record.lapsed = None;
        for mark in [Line::Startable, Line::Waiting] {
            let mut line = WaitLine::new(now, mark, &record.project, id, record.job);
            line.go_at = record.go_at;
            lines.push(line);
        }
    }
}

/// Apply a coordinator's action to the jobs as this read left them.
fn act(
    replayed: &mut Replayed,
    seen: &Seen<'_>,
    open: &Open<'_>,
    action: Action<'_>,
    checked: &BTreeMap<String, AdmissionGrant>,
    projects: &BTreeMap<String, CollisionProject>,
) -> Result<Vec<WaitLine>, Refusal> {
    let Replayed {
        records,
        starts,
        pauses,
        built,
    } = replayed;
    let (ticket, event) = match action {
        Action::Ask { job, .. } if !job.finishing() => return Err(Refusal::NotFinishing),
        Action::Ask { ticket, .. } if !built.contains(ticket) && !seen.built.contains(ticket) => {
            return Err(Refusal::NoBuild);
        }
        Action::Ask { ticket, .. } => (ticket, Event::FinishingAsked),
        Action::Withdraw { ticket, .. } => (ticket, Event::Withdrawn),
        Action::TakeSelf { ticket } => (ticket, Event::TurnWorking),
        Action::Redeem {
            ticket, as_self, ..
        } => (
            ticket,
            if as_self {
                Event::SelfRedeemed
            } else {
                Event::Redeemed
            },
        ),
        Action::LaunchFailed { ticket, .. } => (ticket, Event::LaunchFailed),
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
            if matches!(
                record.state,
                State::Launching | State::Starting | State::Running
            ) || (queued && record.job.finishing())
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
        Action::Withdraw { job, .. }
            if job.finishing() && (record.job == job || record.holds_self()) => {}
        Action::Withdraw { .. } => return Err(Refusal::NoAsk),
        Action::TakeSelf { .. } if record.state == State::Granted => {
            if record.reservation.is_some() {
                return Err(Refusal::NeedsRedemption);
            }
            start_self(&mut record, ticket, seen)?;
        }
        Action::Redeem {
            job, id, as_self, ..
        } => {
            let checked = checked.get(ticket);
            prepare_redemption(&mut record, ticket, job, id, as_self, seen, checked)?;
        }
        Action::LaunchFailed { id, .. } => {
            verify_failed_launch(&record, ticket, id, seen, projects)?;
        }
        Action::TakeSelf { .. } => return Err(Refusal::NoGrant),
        Action::Release { .. } if record.holds_self() => {}
        Action::Release { .. } => return Err(Refusal::NotSelf),
    }
    let step = lifecycle::step(record.state, event)
        .map_err(|refused| action_refusal(action, record.state, refused))?;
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

fn action_refusal(action: Action<'_>, state: State, refused: lifecycle::Refused) -> Refusal {
    match action {
        Action::Ask { .. } => Refusal::Queued(state),
        Action::Withdraw { .. } if refused == lifecycle::Refused::NoPreemption => {
            Refusal::CannotWithdrawActive
        }
        Action::Withdraw { .. } => Refusal::NoAsk,
        Action::TakeSelf { .. } => Refusal::NoGrant,
        Action::Redeem { .. } => Refusal::NoRedemption,
        Action::LaunchFailed { .. } => Refusal::LaunchUnresolved,
        Action::Release { .. } => Refusal::NotSelf,
    }
}

fn prepare_redemption(
    record: &mut Record,
    ticket: &str,
    job: JobKind,
    id: usize,
    as_self: bool,
    seen: &Seen<'_>,
    checked: Option<&AdmissionGrant>,
) -> Result<(), Refusal> {
    if record.grant_id != Some(id) || record.job != job {
        return Err(Refusal::NoRedemption);
    }
    if record.reservation.is_some() {
        record.reservation = Some(checked.ok_or(Refusal::NoRedemption)?.clone());
    }
    let build = observation(seen, ticket);
    if !as_self && seen.live_builds.contains_key(ticket) && build.is_none() {
        return Err(Refusal::LaunchUnresolved);
    }
    record.terminal_turn = build.map(|build| build.identity.clone());
    if as_self {
        start_self(record, ticket, seen)?;
    }
    Ok(())
}

fn verify_failed_launch(
    record: &Record,
    ticket: &str,
    id: usize,
    seen: &Seen<'_>,
    projects: &BTreeMap<String, CollisionProject>,
) -> Result<(), Refusal> {
    if record.state != State::Launching
        || record.grant_id != Some(id)
        || seen.live_builds.contains_key(ticket)
            && observation(seen, ticket)
                .is_none_or(|build| build.changed_since(record.terminal_turn.as_ref()))
    {
        return Err(Refusal::LaunchUnresolved);
    }
    let Some(pin) = &record.reservation else {
        return Ok(());
    };
    let git = projects
        .get(&record.project)
        .map(|project| &project.git)
        .filter(|git| git.builds_read && git.target.as_ref() == Some(&pin.target))
        .ok_or(Refusal::LaunchUnresolved)?;
    // Readers that took their Git snapshot before the edits still need this claim.
    if git.launch_blocker(ticket, &pin.tip).is_some() {
        return Err(Refusal::LaunchWorktreeUnresolved);
    }
    Ok(())
}

fn start_self(record: &mut Record, ticket: &str, seen: &Seen<'_>) -> Result<(), Refusal> {
    if record.finishing_grant() {
        let baseline = seen
            .reports
            .get(ticket)
            .ok_or(Refusal::ReportsUnavailable)?;
        record.self_completion = SelfCompletion::ReportAfter(*baseline);
    }
    record.job = JobKind::SelfBuild;
    Ok(())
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
        Effect::LogFreed | Effect::LogWithdrawn => Some(Line::Freed),
        Effect::LogLapsed => Some(Line::Lapsed),
        Effect::LogGranted => Some(Line::Granted),
        Effect::LogRedeemed => Some(Line::Redeemed),
        Effect::LogRevoked => Some(Line::Revoked),
        Effect::LogLaunchFailed => Some(Line::LaunchFailed),
        Effect::LogOwnerPaused => Some(Line::OwnerPaused),
        Effect::LogUngranted
        | Effect::Notify
        | Effect::Warn
        | Effect::PauseProject
        | Effect::Rerank
        | Effect::ReserveClaim
        | Effect::ReleaseReservation
        | Effect::KeepClaim => None,
    }
}

fn observation<'a>(seen: &Seen<'a>, ticket: &str) -> Option<&'a BuildObservation> {
    seen.live_builds.get(ticket)?.as_ref()
}

fn turn_evidence<'a>(
    record: &Record,
    terminal: Option<&'a Option<BuildObservation>>,
    working: bool,
    owner_stopped: bool,
) -> TurnEvidence<'a> {
    let build = terminal.and_then(Option::as_ref);
    let tracked = build.zip(record.terminal_turn.as_ref());
    let startup = build.and_then(|build| {
        build
            .initial_idle_turn()
            .or_else(|| build.initial_unreported_turn())
    });
    if record.state == State::Launching {
        if !build.is_some_and(|build| {
            record
                .grant_id
                .is_some_and(|id| build.proves_launch(id, record.terminal_turn.as_ref()))
        }) {
            return TurnEvidence::Stopped;
        }
        return if let Some(turn) = startup.filter(|_| !owner_stopped) {
            TurnEvidence::Startup(turn)
        } else if working {
            TurnEvidence::Working
        } else {
            TurnEvidence::StartedStopped
        };
    }
    if record.state == State::Starting
        && !owner_stopped
        && startup.is_some_and(|turn| record.terminal_turn.as_ref() == Some(turn))
    {
        return TurnEvidence::StillStarting;
    }
    if working {
        if matches!(record.state, State::Starting | State::Stopped)
            && tracked.is_some_and(|(build, before)| build.is_working_turn(before))
        {
            return TurnEvidence::LaunchContinues;
        }
        return TurnEvidence::Working;
    }
    if (record.job == JobKind::New || record.state == State::Starting)
        && let Some(turn) = build.and_then(BuildObservation::initial_idle_turn)
        && !owner_stopped
    {
        return TurnEvidence::Startup(turn);
    }
    let started = match record.job {
        JobKind::New | JobKind::DesignRound => terminal.is_some(),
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
    ranked: &mut Ranked,
    places: &BTreeMap<&str, usize>,
    seen: &Seen<'_>,
) -> Vec<WaitLine> {
    let now = seen.now;
    let mut lines = Vec::new();
    for grant in &ranked.grants {
        let Some(record) = records.get_mut(&grant.ticket) else {
            continue;
        };
        let pin = ranked.pins.remove(&grant.ticket);
        let event = if pin.is_some() {
            Event::Admitted
        } else {
            Event::Ranked
        };
        let Ok(step) = lifecycle::step(record.state, event) else {
            continue;
        };
        record.grant_id = Some(pin.as_ref().map_or_else(
            || {
                ranked.last_grant_id = ranked.last_grant_id.saturating_add(1);
                ranked.last_grant_id
            },
            |pin| pin.id,
        ));
        if step.effects.contains(&Effect::ReserveClaim) {
            record.reservation = pin;
        }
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
            line.total = (!ranked.cutover).then_some(seen.settings.total);
            if ranked.cutover {
                line.grant_policy = Some(GrantPolicy::LegacyFinish);
            }
            line.scheduled_at = scheduling_revision(seen, &grant.ticket, grant.kind);
            record.log_grant(&mut line);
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
                id: record.grant_id?,
                admission: record.reservation.clone(),
            })
        })
        .collect();
    granted.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.ticket.cmp(&b.ticket)));
    granted
}

/// A read by the project's coordinator lifts a lapse pause from an earlier
/// read. A connected foreman is the reader for every configured project.
fn lift(pauses: &mut Pauses, seen: &Seen<'_>, all: bool) -> Vec<WaitLine> {
    pauses
        .iter_mut()
        .filter(|(project, _)| {
            seen.coordinator == Some(project.as_str())
                || all
                    && seen
                        .settings
                        .projects
                        .iter()
                        .any(|configured| configured.name == **project)
        })
        .filter_map(|(project, pause)| {
            let step = pause::step(pause.state, pause::Event::CoordinatorRead)
                .into_iter()
                .next()?;
            pause.state = step.to;
            step.effects
                .contains(&pause::Effect::LogSeen)
                .then(|| WaitLine::new(seen.now, Line::Seen, project, &pause.ticket, pause.job))
        })
        .collect()
}

/// Why the reader may need to check for a report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportNeed {
    /// A stopped initial build, only if its ticket is startable now.
    StoppedStart,
    /// A running or about-to-start finishing self build.
    SelfBuild,
}

/// Tickets that may need fresh report evidence, derived from the journal.
#[must_use]
pub fn report_tickets<'a>(
    history: &'a [WaitLine],
    action: Option<Action<'_>>,
) -> Vec<(&'a str, ReportNeed)> {
    let latest: BTreeMap<&str, &WaitLine> = history
        .iter()
        .filter(|line| !matches!(line.event, Line::Seen | Line::Collision))
        .map(|line| (line.ticket.as_str(), line))
        .collect();
    latest
        .into_values()
        .filter_map(|line| {
            let need = if line.event == Line::Freed
                && matches!(line.job, JobKind::New | JobKind::DesignRound)
            {
                Some(ReportNeed::StoppedStart)
            } else if (line.event == Line::Started && line.report_before_start.is_some())
                || (line.event == Line::Granted
                    && line.job.finishing()
                    && matches!(action, Some(Action::TakeSelf { ticket } | Action::Redeem { ticket, as_self: true, .. }) if ticket == line.ticket))
            {
                Some(ReportNeed::SelfBuild)
            } else {
                None
            };
            need.map(|need| (line.ticket.as_str(), need))
        })
        .collect()
}

/// One read: replay the history, lift the reading coordinator's pause, apply
/// what is seen now, rank, and report.
#[must_use]
pub fn read(history: &[WaitLine], seen: &Seen<'_>) -> Reading {
    let open = Open::new(seen);
    let (mut replayed, mut lines) =
        observed(replay(history), seen, &open, None, ManagedRuns::default());
    refresh_design_waits(&mut replayed.records, &open, seen.now, &mut lines);
    let mut reading = rank_and_report(
        replayed,
        lines,
        seen,
        &open,
        CollisionRead {
            projects: &BTreeMap::new(),
            history,
            attempts: &BuildAttempts::new(),
            priority: None,
            cutover: None,
        },
    );
    reading.collect_grant_lapses(history);
    reading
}

impl Reading {
    fn collect_grant_lapses(&mut self, history: &[WaitLine]) {
        let lapses = GrantLapses::read(history.iter().chain(&self.lines));
        self.grant_lapses = (!lapses.is_empty()).then(|| Box::new(lapses));
    }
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
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CollisionProject {
    pub git: GitSnapshot,
    pub intents: BTreeMap<String, Footprint>,
    pub enforce: bool,
}

/// Rank with the prefetched collision input. Only opted-in targets restrict grants.
/// # Errors
/// Refuses legacy actions that have no effect. A refusal after revalidation is
/// in the reading so the caller saves the new facts before returning it.
pub fn read_with_collisions(
    history: &[WaitLine],
    seen: &Seen<'_>,
    action: Option<Action<'_>>,
    projects: &BTreeMap<String, CollisionProject>,
) -> Result<Reading, Refusal> {
    read_with_managed_runs(history, seen, action, projects, ManagedRuns::default())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ManagedRuns<'a> {
    /// Durable receipts keyed by ticket and grant ID.
    pub consumed: Option<&'a BTreeMap<String, usize>>,
    /// This foreman reads on behalf of every configured project.
    pub coordinator: bool,
    /// Leave new grants for the connected foreman to rank and offer together.
    pub priority: Option<ForemanPriority<'a>>,
    /// Observe legacy starts, but admit only these explicitly requested finishing jobs.
    pub cutover: Option<&'a BTreeMap<String, JobKind>>,
}

#[derive(Clone, Copy, Debug)]
pub struct ForemanPriority<'a> {
    pub projects: &'a BTreeSet<String>,
    pub resumes: &'a BTreeSet<String>,
}

/// Which jobs foreman can offer, before checking live build terminals.
#[must_use]
pub const fn foreman_start(job: JobKind, foreman_resume: bool) -> bool {
    matches!(
        job,
        JobKind::New | JobKind::DesignRound | JobKind::AfterPick
    ) || matches!(job, JobKind::Resume) && foreman_resume
}

impl ForemanPriority<'_> {
    fn defers(self, job: &Job, seen: &Seen<'_>) -> bool {
        self.projects.contains(&job.project)
            && !seen.live_builds.contains_key(&job.ticket)
            && foreman_start(job.kind, self.resumes.contains(&job.ticket))
    }
}

impl ManagedRuns<'_> {
    fn consumed_grant(self, ticket: &str, record: &Record) -> bool {
        record.state == State::Granted
            && self
                .consumed
                .and_then(|grants| grants.get(ticket))
                .is_some_and(|grant| Some(*grant) == record.grant_id)
    }
}

/// Legacy launch state that can still race a Foreman offer during the cutover.
/// An unused grant may be taken over, but a redeemed launch or self build belongs
/// to its existing launcher even before Herdr can see it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LegacyStart {
    Waiting(JobKind),
    Grant {
        id: usize,
        job: JobKind,
    },
    InFlight(JobKind),
    /// An owner stop was observed; clearing it allows a resume.
    Paused,
}

#[must_use]
pub fn legacy_starts(history: &[WaitLine]) -> BTreeMap<String, LegacyStart> {
    project_legacy_starts(replay(history).records)
}

fn project_legacy_starts(records: Records) -> BTreeMap<String, LegacyStart> {
    records
        .into_iter()
        .filter_map(|(id, record)| {
            let launch = match record.state {
                State::Waiting => LegacyStart::Waiting(record.job),
                // A finishing ask can rejoin after a wait made it leave the line.
                State::NotStartable if record.job.finishing() => LegacyStart::Waiting(record.job),
                State::Paused => LegacyStart::Paused,
                State::Granted => LegacyStart::Grant {
                    id: record.grant_id?,
                    job: record.job,
                },
                State::Launching | State::Starting => LegacyStart::InFlight(record.job),
                State::Running if record.holds_self() => LegacyStart::InFlight(record.job),
                State::NotStartable | State::Running | State::Stopped | State::Done => return None,
            };
            Some((id, launch))
        })
        .collect()
}

#[derive(Debug)]
pub struct LegacyPickups {
    pub starts: BTreeMap<String, LegacyStart>,
    pub pickups: BTreeMap<String, Timestamp>,
    pub lines: Vec<WaitLine>,
}

/// Record the pickups seen by the first Herdr scan, under the launch lock.
/// Use the same launch proof and lifecycle as a slot read, without ranking or
/// making any decisions about missing terminals or new admissions. A Started
/// receipt for the same Ready move also repairs an interrupted board pickup.
#[must_use]
pub fn legacy_positive_pickups(
    history: &[WaitLine],
    ready: &BTreeMap<String, Timestamp>,
    live: &BTreeMap<String, Option<BuildObservation>>,
    working: &BTreeSet<String>,
    at: Timestamp,
) -> LegacyPickups {
    let Replayed {
        mut records,
        mut starts,
        mut pauses,
        ..
    } = replay(history);
    let mut pickups: BTreeMap<_, _> = history
        .iter()
        .filter_map(|line| {
            let revision = *ready.get(&line.ticket)?;
            (line.event == Line::Started && line.scheduled_at == Some(revision))
                .then(|| (line.ticket.clone(), revision))
        })
        .collect();
    let mut lines = Vec::new();
    for (id, revision) in ready {
        if *revision > at
            || pickups.contains_key(id)
            || !(live.contains_key(id) || working.contains(id))
        {
            continue;
        }
        let record = records.entry(id.clone()).or_insert_with(|| Record::new(id));
        let working = working.contains(id);
        let turn = turn_evidence(record, live.get(id), working, false);
        if record.state == State::Running && working {
            pickups.insert(id.clone(), *revision);
            continue;
        }
        let observed = Now {
            turn,
            access: Access::Stays,
            held: false,
            must_redeem: record.reservation.is_some(),
            expires: None,
            at,
        };
        if let Some(fired) = event(record.state, observed)
            && let Ok(step) = lifecycle::step(record.state, fired)
            && step
                .effects
                .iter()
                .any(|effect| logged(*effect) == Some(Line::Started))
        {
            let startup = if let TurnEvidence::Startup(turn) = turn {
                Some(turn)
            } else {
                None
            };
            pickups.insert(id.clone(), *revision);
            let mut pickup = apply(record, id, &step, at, startup, &mut starts, &mut pauses);
            for line in pickup.iter_mut().filter(|line| line.event == Line::Started) {
                line.scheduled_at = Some(*revision);
            }
            lines.extend(pickup);
        }
    }
    LegacyPickups {
        starts: project_legacy_starts(records),
        pickups,
        lines,
    }
}

/// Rank with durable foreman consumption receipts keyed by ticket and grant ID.
/// The caller must have written those receipts after ranking under the same lock.
/// # Errors
/// Refuses legacy actions that cannot be applied.
pub fn read_with_managed_runs(
    history: &[WaitLine],
    seen: &Seen<'_>,
    action: Option<Action<'_>>,
    projects: &BTreeMap<String, CollisionProject>,
    managed: ManagedRuns<'_>,
) -> Result<Reading, Refusal> {
    let attempts = build_attempts(history, seen, projects);
    let replayed = replay_attempts(history, &attempts);
    let mut reading = read_prepared(
        history, seen, action, projects, &attempts, replayed, managed,
    )?;
    reading.collect_grant_lapses(history);
    Ok(reading)
}

/// The read after the history is replayed. `replayed` is consumed, so a caller
/// reading several hypotheses clones one replay instead of repeating it.
fn read_prepared(
    history: &[WaitLine],
    seen: &Seen<'_>,
    action: Option<Action<'_>>,
    projects: &BTreeMap<String, CollisionProject>,
    attempts: &BuildAttempts<'_>,
    replayed: Replayed,
    managed: ManagedRuns<'_>,
) -> Result<Reading, Refusal> {
    let open = Open::new(seen);
    let asked = match action {
        Some(Action::Ask { ticket, .. }) => Some(ticket),
        _ => None,
    };
    let (mut replayed, mut lines) = observed(replayed, seen, &open, asked, managed);
    let read = CollisionRead {
        projects,
        history,
        attempts,
        priority: managed.priority,
        cutover: managed.cutover,
    };
    let checked = revalidate(&read, seen, &mut replayed, &mut lines);
    refresh_design_waits(&mut replayed.records, &open, seen.now, &mut lines);
    let mut refused = None;
    if let Some(action) = action {
        match act(&mut replayed, seen, &open, action, &checked, projects) {
            Ok(mut events) => {
                record_launch_failure_reason(action, &mut events);
                lines.extend(events);
            }
            Err(reason)
                if matches!(action, Action::Redeem { .. } | Action::LaunchFailed { .. })
                    || lines.iter().any(|line| line.event == Line::Revoked) =>
            {
                refused = Some(reason);
            }
            Err(reason) => return Err(reason),
        }
    }
    let mut reading = rank_and_report(replayed, lines, seen, &open, read);
    if let Some(reason) = refused {
        reading
            .admission
            .get_or_insert_with(Box::default)
            .action_refusal = Some(reason);
    }
    Ok(reading)
}

fn record_launch_failure_reason(action: Action<'_>, events: &mut [WaitLine]) {
    if let Action::LaunchFailed {
        reason: Some(reason),
        ..
    } = action
        && let Some(line) = events
            .iter_mut()
            .find(|line| line.event == Line::LaunchFailed)
    {
        line.launch_failure_reason = Some(reason.to_owned());
    }
}

fn score(
    admission: &AdmissionRank<'_>,
    ticket: &str,
    job: JobKind,
    record: Option<&Record>,
) -> Option<CollisionObservation> {
    let project = admission.projects.get(prefix(ticket))?;
    let past = admission.past.get(ticket);
    let claims = &admission.claims;
    let git = &project.git;
    let mut missing = BTreeSet::new();
    let roster_at = git
        .target
        .as_ref()
        .and_then(|target| admission.rosters.get(target))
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
    let build = git.builds.get(ticket);
    let handoff = handoff_head(git, ticket, past, roster_at.is_some());
    if let Some(build) = build {
        footprint.add(&build.footprint);
    }
    if let Some(prior) = record.and_then(|record| record.started_claims.get(git.target.as_ref()?))
        && handoff.is_none()
        && !admission.released.contains(ticket)
    {
        footprint.add(prior);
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
    result.handed_off_head = handoff;
    Some(result)
}

type Claims = BTreeMap<(Target, String), Claim>;

fn pull_claims(
    projects: &BTreeMap<String, CollisionProject>,
    rosters: &BTreeMap<Target, &RosterMark>,
) -> Claims {
    let mut claims = Claims::new();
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
    claims
}

/// A retire is not a handoff: require absence in both the Git/forge read
/// and the live terminal read before ignoring a started claim on this target.
fn released_claims<'a>(
    projects: &'a BTreeMap<String, CollisionProject>,
    seen: &Seen<'_>,
    rosters: &BTreeMap<Target, &RosterMark>,
    past: &BTreeMap<&str, CollisionPast<'_>>,
    history_len: usize,
) -> BTreeSet<&'a str> {
    projects
        .values()
        .flat_map(|project| {
            let git = &project.git;
            let current = git.target.as_ref().and_then(|target| rosters.get(target));
            let fresh = git.roster.as_ref().is_some_and(|mark| {
                seen.now.duration_since(mark.at) <= collision::ROSTER_FOR
                    && current.is_some_and(|current| current.pulls == mark.pulls)
            });
            git.retirements
                .iter()
                .filter(move |id| {
                    fresh
                        && git.builds_read
                        && git.tip.is_some()
                        && !seen.live_builds.contains_key(*id)
                        && !seen.working.contains(*id)
                        && !git.pulls.iter().any(|pull| pull.owners.contains(*id))
                        && git.retirement_history_len.is_some_and(|prefix| {
                            prefix <= history_len
                                && past
                                    .get(id.as_str())
                                    .and_then(|past| past.last_start_index)
                                    .is_none_or(|index| index < prefix)
                        })
                })
                .map(String::as_str)
        })
        .collect()
}

/// Build claims use the newest slot state but only pre-lock Git evidence.
fn claims(
    projects: &BTreeMap<String, CollisionProject>,
    seen: &Seen<'_>,
    records: &Records,
    rosters: &BTreeMap<Target, &RosterMark>,
    past: &BTreeMap<&str, CollisionPast<'_>>,
    released: &BTreeSet<&str>,
) -> Vec<Claim> {
    let mut claims = pull_claims(projects, rosters);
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
                    .filter(|(_, entry)| entry.last_start_index.is_some() && entry.latest.is_some())
                    .map(|(id, _)| *id),
            )
            .filter(|id| self::prefix(id) == prefix)
            .collect();
        for id in ids {
            let record = records.get(id);
            let state = record.map(|record| record.state);
            let active = record.is_some_and(Record::active);
            let build = git.builds.get(id);
            let history = past.get(id);
            let retired = released.contains(id);
            let transferred =
                retired || handoff_head(git, id, history, rosters.contains_key(target)).is_some();
            let has_build = !retired
                && (seen.live_builds.contains_key(id)
                    || matches!(state, Some(State::Stopped | State::Paused))
                    || record.is_some_and(|r| !r.started_claims.is_empty())
                    || history.is_some_and(|past| {
                        past.last_start_index.is_some()
                            && (past.latest.is_some() || !seen.done.contains(id))
                    }));
            if !retired
                && !active
                && !has_build
                && build.is_none_or(|b| b.footprint.paths.is_empty())
            {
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
            let claim = |target: &Target, footprint| Claim {
                source: id.to_owned(),
                owners: BTreeSet::from([id.to_owned()]),
                target: target.clone(),
                active,
                footprint,
                head: build.and_then(|b| b.head.clone()),
            };
            if let Some(record) = record {
                // A changed declaration, missing observation, or changed target
                // cannot silently clear a reserved or unpublished path.
                for (held_target, held) in record.retained_claims(transferred.then_some(target)) {
                    if held_target == target {
                        footprint.add(held);
                    } else {
                        claims
                            .entry((held_target.clone(), id.to_owned()))
                            .and_modify(|current| current.footprint.add(held))
                            .or_insert_with(|| claim(held_target, held.clone()));
                    }
                }
            }
            if active || !transferred {
                claims.insert((target.clone(), id.to_owned()), claim(target, footprint));
            }
        }
    }
    retain_unresolved_targets(projects, records, &mut claims);
    claims.into_values().collect()
}

fn retain_unresolved_targets(
    projects: &BTreeMap<String, CollisionProject>,
    records: &Records,
    claims: &mut Claims,
) {
    for (id, record) in records {
        if projects
            .get(&record.project)
            .is_some_and(|project| project.git.target.is_some())
        {
            continue;
        }
        for (target, held) in record.retained_claims(None) {
            let mut footprint = held.clone();
            if record.started_claims.contains_key(target) {
                footprint.complete = false;
            }
            claims
                .entry((target.clone(), id.clone()))
                .and_modify(|claim| claim.footprint.add(&footprint))
                .or_insert_with(|| Claim {
                    source: id.clone(),
                    owners: BTreeSet::from([id.clone()]),
                    target: target.clone(),
                    active: record.active(),
                    footprint,
                    head: None,
                });
        }
    }
}

/// The history replayed, the reading coordinator's pause lifted and what is
/// seen now applied, with the lines that logs.
fn observed(
    mut replayed: Replayed,
    seen: &Seen<'_>,
    open: &Open<'_>,
    asked: Option<&str>,
    managed: ManagedRuns<'_>,
) -> (Replayed, Vec<WaitLine>) {
    let mut lines = lift(&mut replayed.pauses, seen, managed.coordinator);
    lines.extend(observe(&mut replayed, seen, open, asked, managed));
    (replayed, lines)
}

type BuildAttempts<'a> = BTreeMap<&'a str, BuildAttempt<'a>>;

struct BuildAttempt<'a> {
    first_line: usize,
    target: &'a Target,
}

#[derive(Default)]
struct AttemptHistory<'a> {
    prior: Option<&'a WaitLine>,
    previous_build: bool,
    current_first: Option<usize>,
    current_start: bool,
}

/// A newer preparation replaces an earlier build, not an ordinary unused
/// first-start grant. A redeemed launch and an after-pick grant can both
/// intentionally precede creation of the checkout, so preserve them.
fn build_attempts<'a>(
    history: &[WaitLine],
    seen: &Seen<'_>,
    projects: &'a BTreeMap<String, CollisionProject>,
) -> BuildAttempts<'a> {
    let preparations: BTreeMap<_, _> = projects
        .values()
        .filter_map(|project| Some((project.git.target.as_ref()?, &project.git.preparations)))
        .flat_map(|(target, prepared)| {
            prepared
                .iter()
                .map(move |(id, at)| (id.as_str(), (*at, target)))
        })
        .collect();
    let mut journals = BTreeMap::<&str, AttemptHistory<'_>>::new();
    for (index, line) in history.iter().enumerate() {
        if matches!(line.event, Line::Collision | Line::Seen) {
            continue;
        }
        if let Some((at, _)) = preparations.get(line.ticket.as_str()) {
            let journal = journals.entry(line.ticket.as_str()).or_default();
            // A waiting or revoked line written by a reader after prepare can
            // still belong to the old job. Use the next first-start boundary.
            if line.at >= *at
                && !line.job.finishing()
                && matches!(line.event, Line::Startable | Line::Started)
            {
                journal.current_first.get_or_insert(index);
            }
            if journal.current_first.is_none() {
                journal.prior = Some(line);
                journal.previous_build |= line.at < *at
                    && (matches!(line.event, Line::Started | Line::OwnerPaused)
                        || (line.job.finishing() && line.event == Line::Startable));
            } else {
                journal.current_start |= matches!(line.event, Line::Started | Line::Redeemed);
            }
        }
    }
    preparations
        .into_iter()
        .filter_map(|(id, (_, target))| {
            let journal = journals.get(id)?;
            let prior = journal.prior?;
            let has_live = seen.live_builds.contains_key(id) || seen.working.contains(id);
            (journal.previous_build
                && (!has_live || journal.current_start)
                && !matches!(prior.event, Line::Redeemed | Line::Started)
                && (prior.job != JobKind::AfterPick
                    || matches!(prior.event, Line::Freed | Line::Left | Line::OwnerPaused)))
            .then_some((
                id,
                BuildAttempt {
                    first_line: journal.current_first.unwrap_or(history.len()),
                    target,
                },
            ))
        })
        .collect()
}

fn previous_attempt<'a>(
    attempts: &'a BuildAttempts<'_>,
    ticket: &str,
    index: usize,
) -> Option<&'a BuildAttempt<'a>> {
    attempts
        .get(ticket)
        .filter(|attempt| index < attempt.first_line)
}

#[derive(Clone, Copy)]
struct CollisionRead<'a> {
    projects: &'a BTreeMap<String, CollisionProject>,
    history: &'a [WaitLine],
    attempts: &'a BuildAttempts<'a>,
    priority: Option<ForemanPriority<'a>>,
    cutover: Option<&'a BTreeMap<String, JobKind>>,
}

#[derive(Default)]
struct CollisionPast<'a> {
    latest: Option<&'a CollisionObservation>,
    before_round: Option<&'a CollisionObservation>,
    finishing_job: Option<JobKind>,
    last_start_index: Option<usize>,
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

fn collision_past<'a>(
    history: &'a [WaitLine],
    lines: &'a [WaitLine],
    attempts: &BuildAttempts<'_>,
) -> BTreeMap<&'a str, CollisionPast<'a>> {
    let mut past: BTreeMap<&str, CollisionPast<'_>> = BTreeMap::new();
    for (index, line) in history.iter().chain(lines.iter()).enumerate() {
        if previous_attempt(attempts, &line.ticket, index).is_some() {
            continue;
        }
        let journal = past.entry(line.ticket.as_str()).or_default();
        if line.event == Line::Startable {
            journal.finishing_job = line.job.finishing().then_some(line.job);
            journal.before_round = journal.latest.filter(|_| journal.finishing_job.is_some());
        }
        if line.event == Line::Started {
            journal.last_start_index = Some(index);
            journal.handoff = None;
        }
        if let Some(observation) = line.collision.as_deref() {
            journal.latest = Some(observation);
            journal.handoff = observation.handed_off_head.as_ref().map(|_| observation);
        }
    }
    past
}

fn evidence(
    admission: &AdmissionRank<'_>,
    seen: &Seen<'_>,
    records: &Records,
    lines: &[WaitLine],
) -> Scores {
    let candidates: BTreeMap<&str, JobKind> = records
        .iter()
        .filter(|(_, r)| {
            matches!(
                r.state,
                State::Waiting
                    | State::Granted
                    | State::Launching
                    | State::Starting
                    | State::Running
                    | State::Stopped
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
    candidates
        .into_iter()
        .filter_map(|(id, job)| {
            Some((id.to_owned(), (job, admission.score_for(id, job, records)?)))
        })
        .collect()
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
        if now.duration_since(mark.at) > collision::ROSTER_FOR
            || (git.previous_roster.as_ref() != prior
                && !prior.is_some_and(|p| p.pulls == mark.pulls))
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

fn board_start(job: JobKind) -> bool {
    matches!(
        job,
        JobKind::New | JobKind::DesignRound | JobKind::AfterPick
    )
}

fn scheduling_revision(seen: &Seen<'_>, ticket: &str, job: JobKind) -> Option<Timestamp> {
    if !board_start(job) {
        return None;
    }
    seen.scheduling?.get(ticket).copied()
}

/// Check unused grants before either a launcher or the ranker can use them.
fn revalidate(
    read: &CollisionRead<'_>,
    seen: &Seen<'_>,
    replayed: &mut Replayed,
    lines: &mut Vec<WaitLine>,
) -> BTreeMap<String, AdmissionGrant> {
    if seen.scheduling.is_none()
        && !read.projects.values().any(|project| project.enforce)
        && !replayed
            .records
            .values()
            .any(|record| record.state == State::Granted && record.reservation.is_some())
    {
        return BTreeMap::new();
    }
    let prior = collision::rosters(read.history);
    let rosters = current_rosters(read.projects, &prior, seen.now);
    let admission = AdmissionRank::new(read, seen, &replayed.records, lines, &rosters);
    let mut checked = BTreeMap::new();
    let mut releases = Vec::new();
    for (id, record) in &replayed.records {
        if record.state != State::Granted || record.grant_policy == Some(GrantPolicy::LegacyFinish)
        {
            continue;
        }
        if seen.scheduling.is_some()
            && board_start(record.job)
            && (record.scheduled_at.is_none()
                || record.scheduled_at != scheduling_revision(seen, id, record.job))
        {
            releases.push((id.clone(), Event::Invalidated, None));
            continue;
        }
        let project = read
            .projects
            .get(&record.project)
            .filter(|_| enforced(read.projects, &record.project));
        if record.reservation.is_none() && project.is_none() {
            continue;
        }
        let observation = score(&admission, id, record.job, Some(record));
        let valid = project.and_then(|project| {
            record.reservation.as_ref()?.recheck(
                observation.as_ref()?,
                project.intents.get(id).cloned().unwrap_or_default(),
            )
        });
        if let Some(pin) = valid {
            if record.granted.is_some_and(|(at, _)| seen.now >= expiry(at)) {
                releases.push((id.clone(), Event::Lapsed, observation));
            } else {
                checked.insert(id.clone(), pin);
            }
        } else {
            releases.push((id.clone(), Event::Invalidated, observation));
        }
    }
    for (id, event, observation) in releases {
        if let Some(record) = replayed.records.get_mut(&id)
            && let Ok(step) = lifecycle::step(record.state, event)
        {
            lines.extend(
                apply(
                    record,
                    &id,
                    &step,
                    seen.now,
                    None,
                    &mut replayed.starts,
                    &mut replayed.pauses,
                )
                .into_iter()
                .map(|mut line| {
                    line.collision = observation.clone().map(Box::new);
                    line
                }),
            );
        }
    }
    checked
}

struct SlotUse {
    occupied: Vec<Occupied>,
    self_builds: Vec<Occupied>,
    ungranted: Vec<Occupied>,
    launching: Vec<Launch>,
}

fn slot_use(records: &Records, seen: &Seen<'_>) -> SlotUse {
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
        .filter(|(id, record)| {
            (matches!(record.state, State::Starting | State::Running) && record.ungranted)
                || (record.state == State::Launching && seen.working.contains(*id))
        })
        .map(occupant)
        .collect();
    let launching: Vec<Launch> = records
        .iter()
        .filter_map(|(id, record)| {
            if record.state != State::Launching {
                return None;
            }
            Some(Launch {
                ticket: id.clone(),
                project: record.project.clone(),
                job: record.job,
                id: record.grant_id?,
                admission: record.reservation.clone(),
            })
        })
        .collect();
    let mut occupied: Vec<Occupied> = seen.running.to_vec();
    occupied.extend(
        records
            .iter()
            .filter(|(id, record)| {
                matches!(record.state, State::Launching | State::Starting)
                    && !seen.working.contains(*id)
            })
            .map(occupant),
    );
    occupied.extend(self_builds.iter().cloned());
    occupied.extend(
        records
            .iter()
            .filter(|(_, record)| record.state == State::Granted)
            .map(occupant),
    );
    SlotUse {
        occupied,
        self_builds,
        ungranted,
        launching,
    }
}

type Scores = BTreeMap<String, (JobKind, CollisionObservation)>;

#[derive(Default)]
struct Ranked {
    cutover: bool,
    grants: Vec<super::Grant>,
    pins: BTreeMap<String, AdmissionGrant>,
    last_grant_id: usize,
    waits: BTreeMap<String, CollisionVerdict>,
    scores: Scores,
    capacity_snapshot: Option<snapshot::Snapshot>,
}

struct AdmissionRank<'a> {
    projects: &'a BTreeMap<String, CollisionProject>,
    rosters: &'a BTreeMap<Target, &'a RosterMark>,
    past: BTreeMap<&'a str, CollisionPast<'a>>,
    claims: Vec<Claim>,
    released: BTreeSet<&'a str>,
}

impl<'a> AdmissionRank<'a> {
    fn new(
        read: &CollisionRead<'a>,
        seen: &Seen<'_>,
        records: &Records,
        lines: &'a [WaitLine],
        rosters: &'a BTreeMap<Target, &'a RosterMark>,
    ) -> Self {
        let past = collision_past(read.history, lines, read.attempts);
        let released = released_claims(read.projects, seen, rosters, &past, read.history.len());
        Self {
            projects: read.projects,
            rosters,
            claims: claims(read.projects, seen, records, rosters, &past, &released),
            past,
            released,
        }
    }

    fn score(&self, job: &Job, records: &Records) -> Option<CollisionObservation> {
        self.score_for(&job.ticket, job.kind, records)
    }

    fn score_for(
        &self,
        ticket: &str,
        job: JobKind,
        records: &Records,
    ) -> Option<CollisionObservation> {
        score(self, ticket, job, records.get(ticket))
    }

    fn offer(&mut self, job: &Job, records: &Records, ranked: &mut Ranked) -> bool {
        !enforced(self.projects, &job.project) || self.offer_checked(job, records, ranked)
    }

    fn offer_checked(&mut self, job: &Job, records: &Records, ranked: &mut Ranked) -> bool {
        let Some(project) = self.projects.get(&job.project) else {
            return false;
        };
        let Some(record) = records.get(&job.ticket) else {
            return false;
        };
        let observation = self.score(job, records);
        let pin = ranked.last_grant_id.checked_add(1).and_then(|id| {
            AdmissionGrant::checked(
                id,
                observation.as_ref()?,
                project
                    .intents
                    .get(&job.ticket)
                    .cloned()
                    .unwrap_or_default(),
            )
        });
        let event = if pin.is_some() {
            Event::Admitted
        } else {
            Event::CollisionBlocked
        };
        let Ok(step) = lifecycle::step(record.state, event) else {
            return false;
        };
        if let Some(pin) = pin.filter(|_| step.effects.contains(&Effect::ReserveClaim)) {
            ranked.last_grant_id = pin.id;
            for claim in self
                .claims
                .iter_mut()
                .filter(|claim| claim.source == job.ticket)
            {
                claim.active = true;
            }
            self.claims.push(Claim {
                source: job.ticket.clone(),
                owners: BTreeSet::from([job.ticket.clone()]),
                target: pin.target.clone(),
                active: true,
                footprint: pin.footprint.clone(),
                head: None,
            });
            ranked.pins.insert(job.ticket.clone(), pin);
            if let Some(observation) = observation {
                ranked
                    .scores
                    .insert(job.ticket.clone(), (job.kind, observation));
            }
        }
        step.to == State::Granted
    }
}

fn select(
    read: &CollisionRead<'_>,
    seen: &Seen<'_>,
    replayed: &Replayed,
    lines: &[WaitLine],
    rosters: &BTreeMap<Target, &RosterMark>,
    waiting: &[Job],
    occupied: &[Occupied],
) -> Ranked {
    let before_grants = read.history.len().saturating_add(lines.len());
    let mut ranked = Ranked {
        last_grant_id: before_grants,
        ..Ranked::default()
    };
    let paused = paused(&replayed.pauses);
    let mut skip: BTreeSet<_> = lines
        .iter()
        .filter(|line| matches!(line.event, Line::Revoked | Line::LaunchFailed))
        .map(|line| line.ticket.as_str())
        .collect();
    if let Some(priority) = read.priority {
        skip.extend(
            waiting
                .iter()
                .filter(|job| priority.defers(job, seen))
                .map(|job| job.ticket.as_str()),
        );
    }
    let candidates: Vec<_> = waiting
        .iter()
        .filter(|job| !skip.contains(job.ticket.as_str()))
        .cloned()
        .collect();
    if let Some(finishing) = read.cutover {
        // Keep the old grant/redeem handshake, but do not rank or reserve capacity.
        ranked.cutover = true;
        ranked.grants = candidates
            .into_iter()
            .filter(|job| job.kind.finishing() && finishing.get(&job.ticket) == Some(&job.kind))
            .map(|job| super::Grant {
                ticket: job.ticket,
                project: job.project,
                kind: job.kind,
                slot: Slot::Shared,
                why: super::Why::Room,
            })
            .collect();
        return ranked;
    }
    let enforce = read.projects.values().any(|project| project.enforce);
    if !enforce {
        ranked.grants = rank(
            &candidates,
            occupied,
            seen.settings,
            &paused,
            &replayed.starts,
        );
    }
    if read.projects.is_empty() {
        return ranked;
    }
    let mut admission = AdmissionRank::new(read, seen, &replayed.records, lines, rosters);
    ranked.scores = evidence(&admission, seen, &replayed.records, lines);
    if enforce {
        ranked.grants = rank::rank_admitted(
            &candidates,
            occupied,
            seen.settings,
            &paused,
            &replayed.starts,
            |job| admission.offer(job, &replayed.records, &mut ranked),
        );
        enforced_waits(&admission, &replayed.records, waiting, &mut ranked);
    }
    let overrides = alternate_job_scores(&admission, &replayed.records, waiting, &ranked.scores);
    let alternate = (!enforce).then(|| {
        let mut shadow = Ranked {
            last_grant_id: before_grants,
            ..Ranked::default()
        };
        rank::rank_admitted(
            &candidates,
            occupied,
            seen.settings,
            &paused,
            &replayed.starts,
            |job| admission.offer_checked(job, &replayed.records, &mut shadow),
        )
    });
    ranked.capacity_snapshot = Some(
        snapshot::Inputs {
            at: seen.now,
            jobs: waiting,
            occupants: occupied,
            settings: seen.settings,
            paused: &paused,
            starts: &replayed.starts,
            projects: read.projects,
            scores: &ranked.scores,
            overrides: &overrides,
            skipped: &skip,
            blocked: &ranked.waits,
        }
        .capture(alternate),
    );
    ranked
}

fn alternate_job_scores(
    admission: &AdmissionRank<'_>,
    records: &Records,
    waiting: &[Job],
    scores: &Scores,
) -> BTreeMap<String, CollisionObservation> {
    waiting
        .iter()
        .filter_map(|job| {
            if scores
                .get(&job.ticket)
                .is_some_and(|(kind, _)| *kind == job.kind)
            {
                return None;
            }
            Some((job.ticket.clone(), admission.score(job, records)?))
        })
        .collect()
}

fn enforced_waits(
    admission: &AdmissionRank<'_>,
    records: &Records,
    waiting: &[Job],
    ranked: &mut Ranked,
) {
    for job in waiting.iter().filter(|job| {
        enforced(admission.projects, &job.project) && !ranked.pins.contains_key(&job.ticket)
    }) {
        if let Some(observation) = admission.score(job, records) {
            if !observation.verdict.permits_start() {
                ranked
                    .waits
                    .insert(job.ticket.clone(), observation.verdict.clone());
            }
            ranked
                .scores
                .insert(job.ticket.clone(), (job.kind, observation));
        }
    }
}

fn write_rank(
    lines: &mut Vec<WaitLine>,
    ranked: &mut Ranked,
    records: &mut Records,
    occupied: &mut Vec<Occupied>,
    waiting: &[Job],
    seen: &Seen<'_>,
    starts: &Starts,
) {
    let ranked_waiting: Vec<_> = waiting
        .iter()
        .filter(|job| !ranked.waits.contains_key(&job.ticket))
        .cloned()
        .collect();
    let places: BTreeMap<_, _> = line(&ranked_waiting, occupied, seen.settings, starts)
        .into_iter()
        .zip(1_usize..)
        .map(|((job, _), place)| (job.ticket.as_str(), place))
        .collect();
    let attach_score = |line: &mut WaitLine, scores: &mut Scores| {
        line.collision = scores
            .remove(line.ticket.as_str())
            .map(|(_, observation)| Box::new(observation));
    };
    for line in lines.iter_mut() {
        match line.event {
            Line::Waiting => line.place = places.get(line.ticket.as_str()).copied(),
            Line::Started => attach_score(line, &mut ranked.scores),
            Line::Startable
            | Line::Granted
            | Line::Freed
            | Line::Lapsed
            | Line::Left
            | Line::Seen
            | Line::Collision
            | Line::Redeemed
            | Line::Revoked
            | Line::LaunchFailed
            | Line::OwnerPaused => {}
        }
    }
    let mut granted = grant(records, occupied, ranked, &places, seen);
    for line in &mut granted {
        attach_score(line, &mut ranked.scores);
    }
    if let Some(snapshot) = &mut ranked.capacity_snapshot {
        snapshot.finish(occupied, &granted);
    }
    lines.extend(granted);
}

fn paused_tickets(seen: &Seen<'_>, occupied: &[Occupied]) -> Box<[String]> {
    seen.owner_stopped
        .iter()
        .filter(|id| !occupied.iter().any(|slot| &slot.ticket == *id))
        .cloned()
        .collect()
}

fn waiting_jobs(records: &BTreeMap<String, Record>, open: &Open<'_>) -> Vec<Job> {
    records
        .iter()
        .filter(|(_, record)| record.state == State::Waiting)
        .filter_map(|(id, record)| {
            let mut job = open.job(id, record.job)?.clone();
            job.kind = record.job;
            Some(job)
        })
        .collect()
}

/// Rank the waiting jobs into free slots and report the read.
fn rank_and_report(
    replayed: Replayed,
    mut lines: Vec<WaitLine>,
    seen: &Seen<'_>,
    open: &Open<'_>,
    read: CollisionRead<'_>,
) -> Reading {
    let waiting = waiting_jobs(&replayed.records, open);
    let SlotUse {
        mut occupied,
        self_builds,
        ungranted,
        launching,
    } = slot_use(&replayed.records, seen);
    let previous_rosters = collision::rosters(read.history);
    let rosters = current_rosters(read.projects, &previous_rosters, seen.now);
    let mut ranked = select(
        &read, seen, &replayed, &lines, &rosters, &waiting, &occupied,
    );
    let Replayed {
        mut records,
        starts,
        ..
    } = replayed;
    write_rank(
        &mut lines,
        &mut ranked,
        &mut records,
        &mut occupied,
        &waiting,
        seen,
        &starts,
    );
    let Ranked {
        grants,
        waits: mut collision_waits,
        scores,
        capacity_snapshot,
        ..
    } = ranked;
    let changes = collision_changes(
        read.history,
        &lines,
        &records,
        seen.now,
        scores,
        &collision_waits,
        &previous_rosters,
    );
    lines.extend(changes);
    lines.extend(roster_changes(&previous_rosters, rosters, seen.now));
    let left: Vec<Job> = waiting
        .into_iter()
        .filter(|job| !grants.iter().any(|grant| grant.ticket == job.ticket))
        .collect();
    let admissible: Vec<_> = left
        .iter()
        .filter(|job| !collision_waits.contains_key(&job.ticket))
        .cloned()
        .collect();
    let order = line(&admissible, &occupied, seen.settings, &starts);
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
        grant_lapses: None,
        lent: lent(&occupied, seen.settings),
        free: seen.settings.total.saturating_sub(occupied.len()),
        forecast: BTreeMap::new(),
        self_builds,
        paused: paused_tickets(seen, &occupied),
        ungranted,
        admission: (!collision_waits.is_empty() || !launching.is_empty()).then(|| {
            Box::new(AdmissionReading {
                waits: left
                    .into_iter()
                    .filter_map(|job| {
                        let reason = collision_waits.remove(&job.ticket)?;
                        Some(CollisionWait {
                            ticket: job.ticket,
                            project: job.project,
                            job: job.kind,
                            held_by: reason,
                        })
                    })
                    .collect(),
                launching,
                action_refusal: None,
            })
        }),
    }
}

fn enforced(projects: &BTreeMap<String, CollisionProject>, prefix: &str) -> bool {
    projects.get(prefix).is_some_and(|project| {
        project.enforce
            || project.git.target.as_ref().is_some_and(|target| {
                projects
                    .values()
                    .any(|peer| peer.enforce && peer.git.target.as_ref() == Some(target))
            })
    })
}

fn collision_changes(
    history: &[WaitLine],
    lines: &[WaitLine],
    records: &Records,
    now: Timestamp,
    scores: Scores,
    waits: &BTreeMap<String, CollisionVerdict>,
    rosters: &BTreeMap<Target, RosterMark>,
) -> Vec<WaitLine> {
    let previous: BTreeMap<_, _> = history
        .iter()
        .filter_map(|line| Some((line.ticket.as_str(), line.collision.as_ref()?)))
        .collect();
    let previous_waits = collision_waits(history.iter().chain(lines));
    scores
        .into_iter()
        .filter_map(|(ticket, (job, score))| {
            let prior = previous.get(ticket.as_str());
            let held = waits.get(&ticket);
            let same_score = (score.target.is_none() && prior.is_none())
                || prior.is_some_and(|before| {
                    score.same_outcome(before)
                        && (score.verdict.same_logged(&before.verdict)
                            || brief_spell(&score, rosters, now))
                });
            if same_score && held == previous_waits.get(ticket.as_str()).copied() {
                return None;
            }
            let mut line = WaitLine::new(now, Line::Collision, prefix(&ticket), &ticket, job);
            line.go_at = records.get(&ticket).and_then(|record| record.go_at);
            line.collision = (!same_score).then(|| Box::new(score.compacted()));
            line.collision_hold = held.cloned().map(Box::new);
            Some(line)
        })
        .collect()
}

/// A missing pull roster that has not lasted a roster's lifetime again.
/// The roster counted until its mark aged out, so the spell began then. With
/// no mark in the history the spell's start is unknown and it is logged.
fn brief_spell(
    score: &CollisionObservation,
    rosters: &BTreeMap<Target, RosterMark>,
    now: Timestamp,
) -> bool {
    score.verdict.roster_only_missing()
        && score
            .target
            .as_ref()
            .and_then(|target| rosters.get(target))
            .is_some_and(|mark| {
                now.duration_since(mark.at)
                    .saturating_sub(collision::ROSTER_FOR)
                    < collision::ROSTER_FOR
            })
}

/// Collision holds last seen by a slot reader. An observed verdict in record-only
/// mode does not hold the job, and a slot transition invalidates its prior hold.
#[must_use]
pub fn collision_waits<'a>(
    lines: impl IntoIterator<Item = &'a WaitLine>,
) -> BTreeMap<&'a str, &'a CollisionVerdict> {
    let mut waits = BTreeMap::new();
    for line in lines {
        if let Some(reason) = line
            .collision_hold
            .as_deref()
            .filter(|_| line.event == Line::Collision)
        {
            waits.insert(line.ticket.as_str(), reason);
        } else if line.event != Line::Seen {
            waits.remove(line.ticket.as_str());
        }
    }
    waits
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
            if same && previous.is_some_and(|p| p.at >= mark.at) {
                return None;
            }
            let mut line = WaitLine::new(now, Line::Collision, "", "", JobKind::New);
            line.collision_roster = Some(Box::new(RosterMark {
                target,
                at: mark.at,
                pulls: if same { None } else { mark.pulls.clone() },
            }));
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

/// Launch reservations that must be settled before a project changes admission source.
#[must_use]
pub fn pending_launches(history: &[WaitLine], project: &str) -> Vec<String> {
    replay(history)
        .records
        .into_iter()
        .filter_map(|(id, record)| {
            (record.project == project
                && matches!(record.state, State::Launching | State::Starting))
            .then_some(id)
        })
        .collect()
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
                State::Running if record.holds_self() => Standing::SelfBuild,
                State::NotStartable
                | State::Launching
                | State::Starting
                | State::Running
                | State::Stopped
                | State::Paused
                | State::Done => {
                    return None;
                }
            };
            Some((id, standing))
        })
        .collect()
}

mod forecast;
pub use forecast::{Forecast, forecast, forecast_with_managed_runs};

#[cfg(test)]
mod capacity_model;
#[cfg(test)]
mod collision_model;
#[cfg(test)]
mod collision_writes;
