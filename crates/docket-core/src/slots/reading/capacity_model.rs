//! Build-slot capacity, checked over every order of steps in a small machine
//! (docs/specs/build-slots.md, design pack "Formal check: recommended").
//!
//! The search calls the real [`read_with_collisions`] for every read and the
//! real [`replay`] for every job state, so the lifecycle table, the ranker and
//! the history replay are the code under test, not a copy. The world around
//! them is the model: tickets, Herdr terminals, the clock and which reader
//! reads when. `.agents/skills/verify-slots/SKILL.md` states the projection,
//! the bounds and how to read a failure.
use super::{Action, Reading, Replayed, Seen, expiry, prefix, read_with_collisions, replay};
use crate::{
    capacity::Limits,
    herdr::{self, Snapshot, Terminal, Turn},
    slots::{
        Job, JobKind, Lending, Occupied, ProjectSlots, Size, SlotSettings, history::WaitLine,
        lifecycle::State,
    },
};
use jiff::{SignedDuration, Timestamp};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    fmt::Write as _,
    io::Write as _,
    sync::Arc,
};

/// One clock step. A grant lasts two of them, so two grants made one step
/// apart lapse at different times.
const TICK: SignedDuration = SignedDuration::from_mins(5);

/// What a project's records say about a ticket, as `docket-cli`'s `rank`
/// sorts it into [`Seen`]'s lists.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Access {
    /// Held, blocked or without Go: it may not wait.
    Closed,
    /// Ready with Go.
    Open,
    /// In review: an open pull request.
    Review,
    /// The ticket is closed.
    Finished,
}

/// A build terminal's agent status, as Herdr reports it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Status {
    /// No agent status yet: Herdr counts the terminal as building.
    Bare,
    /// Idle before its first turn.
    Idle,
    Working,
    /// A turn ended.
    Stopped,
}

/// One live terminal labelled with a ticket.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Term {
    /// Which opening of the terminal this is; Herdr's `created_ms`.
    created: u8,
    /// Herdr's `turn`: it goes up when a working turn ends.
    turn: u8,
    status: Status,
    /// The turn now building began while the history held no slot for its
    /// ticket: an ungranted turn.
    ungranted: bool,
}

impl Term {
    const fn building(self) -> bool {
        matches!(self.status, Status::Bare | Status::Working)
    }
}

/// Everything outside the history file.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct World {
    access: Vec<Access>,
    terms: Vec<Option<Term>>,
    /// Terminals opened so far, per ticket.
    opened: Vec<u8>,
    /// Careful coordinators only: the ticket's coordinator last read a live
    /// grant for it and has not started it.
    told: Vec<bool>,
}

impl World {
    /// The world in a few characters, for the search's table of states.
    fn code(&self) -> String {
        let mut code = String::new();
        for index in 0..self.access.len() {
            write!(
                code,
                "{:?}{:?}{}{};",
                self.access[index],
                self.terms[index].map(|t| (t.created, t.turn, t.status, t.ungranted)),
                self.opened[index],
                u8::from(self.told[index]),
            )
            .unwrap();
        }
        code
    }
}

/// The append-only history, shared between states.
#[derive(Debug)]
struct Appended {
    before: Option<Arc<Self>>,
    lines: Vec<WaitLine>,
}

/// What the real `replay` makes of a history at one time, kept beside the
/// state so each history is replayed once.
#[derive(Debug)]
struct View {
    /// The history's part of the projection; see `file_key`.
    key: String,
    /// Each ticket's lifecycle state and whether it runs ungranted.
    jobs: BTreeMap<String, (State, bool)>,
    /// Tickets whose history state holds a slot (granted, launching, starting
    /// or a running `--self` build), and whether that job is marked ungranted.
    holding: BTreeMap<String, bool>,
}

#[derive(Clone, Debug)]
struct Sys {
    world: World,
    ticks: u32,
    history: Option<Arc<Appended>>,
    view: Arc<View>,
}

fn now(ticks: u32) -> Timestamp {
    let base: Timestamp = "2026-12-19T09:00:00Z".parse().unwrap();
    (0..ticks).fold(base, |at, _| at.checked_add(TICK).unwrap())
}

impl Sys {
    fn lines(&self) -> Vec<WaitLine> {
        let mut chunks = Vec::new();
        let mut at = self.history.as_ref();
        while let Some(appended) = at {
            chunks.push(&appended.lines);
            at = appended.before.as_ref();
        }
        chunks.into_iter().rev().flatten().cloned().collect()
    }

    fn key(&self) -> String {
        format!("{}|{}", self.world.code(), self.view.key)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reader {
    /// The window's slot poll: nobody's coordinator.
    Window,
    /// `docket capacity` or `docket slot` from this project's checkout.
    Coordinator(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Ask {
    FixRound(usize),
    TakeSelf(usize),
    Release(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Tick,
    Records(usize, Access),
    Open(usize, Status),
    /// A bare terminal's agent reports its first status.
    Agent(usize, Status),
    TurnStarts(usize),
    TurnEnds(usize),
    Close(usize),
    Read {
        reader: Reader,
        ask: Option<Ask>,
    },
}

/// Who opens terminals and starts turns.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Coordinators {
    /// Anything may start at any time.
    Any,
    /// A coordinator starts a job only after its own read listed a live grant.
    Careful,
}

/// A kind of step a search may take.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Allow {
    /// `--self` builds and fix-round asks, on rich tickets.
    Asks,
    /// Rich tickets go into review, where only finishing work waits.
    Review,
    /// Time passes, so grants lapse.
    Clock,
    /// Tickets with Go are held or blocked again, so waits and grants leave.
    Holds,
    /// Tickets close, so a stopped build's ticket can start again.
    Finish,
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    total: usize,
    tickets: &'static [&'static str],
    projects: &'static [&'static str],
    parked: &'static [&'static str],
    coordinators: Coordinators,
    /// How many leading tickets get the three settings below and `Asks` and
    /// `Review`. The rest open
    /// one working terminal, run one turn and are never asked for.
    rich: usize,
    /// Agent statuses a terminal may open with.
    opens: &'static [Status],
    /// Terminals opened per ticket.
    openings: u8,
    /// Working turns per terminal after its first.
    turns: u8,
    /// Which kinds of step the search takes.
    allows: &'static [Allow],
    /// Check the projection on every nth merge of two histories.
    audit_every: usize,
    /// Stop past this many states and report the search as cut short.
    limit: usize,
}

impl Bounds {
    fn allows(&self, step: Allow) -> bool {
        self.allows.contains(&step)
    }

    fn settings(&self) -> SlotSettings {
        SlotSettings {
            total: self.total,
            projects: self
                .projects
                .iter()
                .map(|name| ProjectSlots {
                    name: (*name).to_owned(),
                    parked: self.parked.contains(name),
                    cap: None,
                })
                .collect(),
            lending: Lending::default(),
        }
    }

    fn project_of(&self, ticket: usize) -> usize {
        let name = prefix(self.tickets[ticket]);
        self.projects.iter().position(|p| *p == name).unwrap()
    }

    fn start(&self) -> Sys {
        let count = self.tickets.len();
        Sys {
            world: World {
                access: vec![Access::Closed; count],
                terms: vec![None; count],
                opened: vec![0; count],
                told: vec![false; count],
            },
            ticks: 0,
            history: None,
            view: Arc::new(view(&[], now(0))),
        }
    }
}

/// The history's side of a state, from the real `replay`.
fn view(lines: &[WaitLine], now: Timestamp) -> View {
    let replayed = replay(lines);
    View {
        key: file_key(&replayed, now),
        jobs: replayed
            .records
            .iter()
            .map(|(id, record)| (id.clone(), (record.state, record.ungranted)))
            .collect(),
        holding: replayed
            .records
            .iter()
            .filter(|(_, record)| {
                matches!(
                    record.state,
                    State::Granted | State::Launching | State::Starting
                ) || record.holds_self()
            })
            .map(|(id, record)| (id.clone(), record.ungranted))
            .collect(),
    }
}

/// How old a grant is, in clock steps, up to its lapse.
fn age(now: Timestamp, at: Timestamp) -> u8 {
    if now >= expiry(at) {
        2
    } else {
        u8::from(now > at)
    }
}

/// The projection: what of a history can change a later read. Two histories
/// with one key are searched as one state; `audit` checks that they then log
/// the same lines and reach the same keys. Left out: absolute times (a grant
/// keeps its age up to the lapse; starts keep their order, their ties and
/// whether they were made at this time), each line's place in line, and every
/// line a job's later line replaced.
fn file_key(replayed: &Replayed, now: Timestamp) -> String {
    let Replayed {
        records,
        starts,
        pauses,
        built,
    } = replayed;
    let mut key = String::new();
    for (id, record) in records {
        let grant = record.granted.map(|(at, slot)| (age(now, at), slot));
        write!(
            key,
            "{id}:{:?},{},{:?},{},{grant:?},{},{},{},{:?},{},{:?};",
            record.state,
            record.project,
            record.job,
            record.go_at.is_some(),
            record.reservation.is_some(),
            record.started_claims.len(),
            record.lapsed.is_some(),
            record.terminal_turn,
            record.ungranted,
            record.self_completion,
        )
        .unwrap();
    }
    let mut order: Vec<(Timestamp, &String)> = starts.iter().map(|(p, at)| (*at, p)).collect();
    order.sort();
    let mut last = None;
    for (at, project) in order {
        let tie = if last == Some(at) { "=" } else { "<" };
        // A start logged by the next read ties with one made at this time.
        let fresh = if at == now { "@now" } else { "" };
        write!(key, "{tie}{project}{fresh}").unwrap();
        last = Some(at);
    }
    for (project, pause) in pauses {
        write!(
            key,
            "|{project}:{:?},{},{:?}",
            pause.state, pause.ticket, pause.job
        )
        .unwrap();
    }
    write!(key, "|{built:?}").unwrap();
    key
}

/// Herdr's snapshot of the world's terminals, built as `herdr::live_snapshot`
/// builds it from `hc get` replies.
fn snapshot(bounds: &Bounds, world: &World) -> Snapshot {
    let mut snapshot = Snapshot::default();
    for (index, term) in world.terms.iter().enumerate() {
        let Some(term) = term else { continue };
        let id = bounds.tickets[index];
        let status = match term.status {
            Status::Bare => "",
            Status::Idle => r#","status":{"state":"idle"}"#,
            Status::Working => r#","status":{"state":"working"}"#,
            Status::Stopped => r#","status":{"state":"done"}"#,
        };
        let reply = format!(
            r#"{{"address":"t{index}","state":"live","labels":{{"ticket":"{id}"}}{status},"created_ms":{},"turn":{}}}"#,
            term.created, term.turn
        );
        let terminal: Terminal = serde_json::from_str(&reply).unwrap();
        if term.building() {
            snapshot.builds.push(id.to_owned());
        }
        snapshot.terminals.insert(format!("t{index}"), terminal);
    }
    // The model's "building" must be the real `Terminal::build`'s.
    for (id, build) in snapshot.ticket_terminals() {
        assert_eq!(
            build.turn == Turn::Building,
            snapshot.builds.contains(&id),
            "{id}: the model and Terminal::build disagree on building"
        );
    }
    snapshot
}

fn job(id: &str) -> Job {
    Job {
        ticket: id.to_owned(),
        project: prefix(id).to_owned(),
        kind: JobKind::New,
        priority: 2,
        size: Size::Medium,
        go_at: "2026-12-19T08:00:00Z".parse().unwrap(),
        unblocks: 0,
    }
}

/// What one read logged and reported, or the refusal's name, without times.
/// Compared between two histories the search treats as one state.
type Outcome = String;

fn outcome(result: &Result<Reading, super::Refusal>) -> Outcome {
    match result {
        Err(refusal) => format!("refused {refusal:?}"),
        Ok(reading) => {
            let lines: Vec<_> = reading
                .lines
                .iter()
                .map(|line| {
                    (
                        line.event,
                        line.ticket.as_str(),
                        line.job,
                        line.slot,
                        line.ungranted,
                        line.continued,
                        line.terminal_turn.as_ref(),
                    )
                })
                .collect();
            let granted: Vec<_> = reading
                .granted
                .iter()
                .map(|g| (&g.ticket, g.slot))
                .collect();
            let waiting: Vec<_> = reading.waiting.iter().map(|w| &w.ticket).collect();
            format!(
                "{lines:?} granted {granted:?} waiting {waiting:?} self {:?} ungranted {:?} lapsed {:?} lent {} free {}",
                reading.self_builds,
                reading.ungranted,
                reading.lapsed.keys().collect::<Vec<_>>(),
                reading.lent,
                reading.free
            )
        }
    }
}

/// What a reader sees of the world: Herdr's terminals and each project's
/// records, as owned data for [`Seen`].
#[derive(Debug)]
struct Sight {
    settings: SlotSettings,
    working: BTreeSet<String>,
    live_builds: BTreeMap<String, Option<herdr::BuildObservation>>,
    running: Vec<Occupied>,
    startable: Vec<Job>,
    staying: Vec<Job>,
    review: Vec<Job>,
    done: BTreeSet<String>,
    reports: BTreeMap<String, u64>,
    built: BTreeSet<String>,
}

/// The lists are sorted as `docket-cli`'s `rank` sorts them. A reader loads
/// the records before it takes the lock; a read with old records is the order
/// in which the records change back, the read runs and they change again.
fn sight(bounds: &Bounds, world: &World) -> Sight {
    let facts = &world.access;
    let snapshot = snapshot(bounds, world);
    let working = herdr::building_ids(&snapshot.builds);
    let running: Vec<Occupied> = Limits::default()
        .capacity(None, None, Some(&snapshot.builds))
        .ids
        .unwrap_or_default()
        .into_iter()
        .map(|ticket| Occupied {
            project: prefix(&ticket).to_owned(),
            ticket,
        })
        .collect();
    let live_builds = snapshot.live_build_turns();
    let (mut startable, mut staying, mut review) = (Vec::new(), Vec::new(), Vec::new());
    let (mut done, mut built) = (BTreeSet::new(), BTreeSet::new());
    for (index, id) in bounds.tickets.iter().enumerate() {
        let term = world.terms[index];
        let building = term.is_some_and(Term::building);
        let in_review = facts[index] == Access::Review && !building;
        if facts[index] == Access::Finished || in_review {
            done.insert((*id).to_owned());
        }
        if term.is_some() {
            built.insert((*id).to_owned());
        }
        if bounds.parked.contains(&prefix(id)) || building {
            continue;
        }
        match facts[index] {
            Access::Open if term.is_some() => staying.push(job(id)),
            Access::Open => startable.push(job(id)),
            Access::Review => review.push(job(id)),
            Access::Closed | Access::Finished => {}
        }
    }
    Sight {
        settings: bounds.settings(),
        working,
        live_builds,
        running,
        startable,
        staying,
        review,
        done,
        // Report rounds stay at zero: a `--self` finishing build ends by release.
        reports: bounds
            .tickets
            .iter()
            .map(|id| ((*id).to_owned(), 0))
            .collect(),
        built,
    }
}

/// One read under the machine lock: snapshot, history, rank, append.
fn read(
    bounds: &Bounds,
    sys: &Sys,
    lines: &[WaitLine],
    sight: &Sight,
    reader: Reader,
    ask: Option<Ask>,
) -> (Outcome, Option<Reading>) {
    let seen = Seen {
        now: now(sys.ticks),
        settings: &sight.settings,
        working: &sight.working,
        live_builds: &sight.live_builds,
        running: &sight.running,
        startable: &sight.startable,
        specified: &BTreeSet::new(),
        staying: &sight.staying,
        review: &sight.review,
        done: &sight.done,
        reports: &sight.reports,
        built: &sight.built,
        coordinator: match reader {
            Reader::Window => None,
            Reader::Coordinator(project) => Some(bounds.projects[project]),
        },
    };
    let action = ask.map(|ask| match ask {
        Ask::FixRound(ticket) => Action::Ask {
            ticket: bounds.tickets[ticket],
            job: JobKind::FixRound,
        },
        Ask::TakeSelf(ticket) => Action::TakeSelf {
            ticket: bounds.tickets[ticket],
        },
        Ask::Release(ticket) => Action::Release {
            ticket: bounds.tickets[ticket],
        },
    });
    let result = read_with_collisions(lines, &seen, action, &BTreeMap::new());
    let outcome = outcome(&result);
    // A refused action logs nothing: `Slots::Refused` in `Machine::read_with`.
    match result {
        Ok(reading) => (outcome, Some(reading)),
        Err(_refused) => (outcome, None),
    }
}

/// Whether the history holds a slot for a ticket whose turn starts now.
const fn covered(state: State, ungranted: bool) -> bool {
    match state {
        State::Granted | State::Launching => true,
        State::Starting | State::Running => !ungranted,
        State::NotStartable | State::Waiting | State::Stopped | State::Done => false,
    }
}

/// Mark a turn that starts building now as granted or not.
fn begin(bounds: &Bounds, sys: &Sys, ticket: usize, mut term: Term) -> Term {
    term.ungranted = term.building()
        && !sys
            .view
            .jobs
            .get(bounds.tickets[ticket])
            .is_some_and(|(state, ungranted)| covered(*state, *ungranted));
    term
}

/// The steps enabled in `sys`. They depend on the world, never on the history.
fn steps(bounds: &Bounds, sys: &Sys) -> Vec<Step> {
    let world = &sys.world;
    let careful = bounds.coordinators == Coordinators::Careful;
    let mut steps = Vec::new();
    if bounds.allows(Allow::Clock) {
        steps.push(Step::Tick);
    }
    for ticket in 0..bounds.tickets.len() {
        let rich = ticket < bounds.rich;
        let next: &[Access] = match world.access[ticket] {
            Access::Closed | Access::Finished => &[Access::Open],
            Access::Open => &[Access::Closed, Access::Review, Access::Finished],
            Access::Review => &[Access::Open, Access::Finished],
        };
        steps.extend(
            next.iter()
                .filter(|access| match access {
                    Access::Review => rich && bounds.allows(Allow::Review),
                    Access::Finished => bounds.allows(Allow::Finish),
                    Access::Closed => bounds.allows(Allow::Holds),
                    Access::Open => true,
                })
                .map(|access| Step::Records(ticket, *access)),
        );
        let (opens, openings, turns): (&[Status], u8, u8) = if rich {
            (bounds.opens, bounds.openings, bounds.turns)
        } else {
            (&[Status::Working], 1, 0)
        };
        match world.terms[ticket] {
            None => {
                if world.opened[ticket] < openings && (!careful || world.told[ticket]) {
                    steps.extend(opens.iter().map(|status| Step::Open(ticket, *status)));
                }
            }
            Some(term) => {
                steps.push(Step::Close(ticket));
                match term.status {
                    Status::Bare => steps.extend(
                        [Status::Idle, Status::Working].map(|status| Step::Agent(ticket, status)),
                    ),
                    Status::Idle => steps.push(Step::TurnStarts(ticket)),
                    Status::Working => steps.push(Step::TurnEnds(ticket)),
                    Status::Stopped => {
                        if term.turn <= turns && (!careful || world.told[ticket]) {
                            steps.push(Step::TurnStarts(ticket));
                        }
                    }
                }
            }
        }
    }
    let mut readers = vec![Reader::Window];
    readers.extend(
        (0..bounds.projects.len())
            .filter(|project| !bounds.parked.contains(&bounds.projects[*project]))
            .map(Reader::Coordinator),
    );
    for reader in readers {
        steps.push(Step::Read { reader, ask: None });
        if let Reader::Coordinator(project) = reader
            && bounds.allows(Allow::Asks)
        {
            for ticket in (0..bounds.rich).filter(|t| bounds.project_of(*t) == project) {
                let mut asks = vec![Ask::FixRound(ticket), Ask::Release(ticket)];
                // A careful coordinator uses a grant once: a terminal or `--self`.
                if !careful || world.told[ticket] {
                    asks.push(Ask::TakeSelf(ticket));
                }
                steps.extend(asks.into_iter().map(|ask| Step::Read {
                    reader,
                    ask: Some(ask),
                }));
            }
        }
    }
    steps
}

/// Take one step from `sys`, whose history is `lines`. Returns the next state
/// and, for a read, what it logged and reported.
fn take(
    bounds: &Bounds,
    sys: &Sys,
    lines: &[WaitLine],
    sight: &Sight,
    step: Step,
) -> (Sys, Outcome) {
    let mut next = sys.clone();
    let world = &mut next.world;
    match step {
        Step::Tick => {
            next.ticks = next.ticks.saturating_add(1);
            next.view = Arc::new(view(lines, now(next.ticks)));
        }
        Step::Records(ticket, access) => world.access[ticket] = access,
        Step::Open(ticket, status) => {
            world.opened[ticket] = world.opened[ticket].saturating_add(1);
            world.told[ticket] = false;
            let term = Term {
                created: world.opened[ticket],
                turn: 0,
                status,
                ungranted: false,
            };
            world.terms[ticket] = Some(begin(bounds, sys, ticket, term));
        }
        Step::Agent(ticket, status) => {
            let term = world.terms[ticket].as_mut().unwrap();
            term.status = status;
            // Still the turn that began when the terminal opened.
            term.ungranted = term.ungranted && term.building();
        }
        Step::TurnStarts(ticket) => {
            let mut term = world.terms[ticket].unwrap();
            if term.status == Status::Stopped {
                world.told[ticket] = false;
            }
            term.status = Status::Working;
            world.terms[ticket] = Some(begin(bounds, sys, ticket, term));
        }
        Step::TurnEnds(ticket) => {
            let term = world.terms[ticket].as_mut().unwrap();
            term.status = Status::Stopped;
            term.turn = term.turn.saturating_add(1);
            term.ungranted = false;
        }
        Step::Close(ticket) => world.terms[ticket] = None,
        Step::Read { reader, ask } => {
            let (outcome, reading) = read(bounds, sys, lines, sight, reader, ask);
            let Some(reading) = reading else {
                return (next, outcome);
            };
            if let Reader::Coordinator(project) = reader
                && bounds.coordinators == Coordinators::Careful
            {
                for ticket in (0..bounds.tickets.len()).filter(|t| bounds.project_of(*t) == project)
                {
                    next.world.told[ticket] = reading
                        .granted
                        .iter()
                        .any(|grant| grant.ticket == bounds.tickets[ticket]);
                }
            }
            if !reading.lines.is_empty() {
                let mut all = lines.to_vec();
                all.extend(reading.lines.iter().cloned());
                next.view = Arc::new(view(&all, now(next.ticks)));
                next.history = Some(Arc::new(Appended {
                    before: sys.history.as_ref().map(Arc::clone),
                    lines: reading.lines.clone(),
                }));
            }
            // A read that gives a building terminal's slot back (`docket slot
            // release`) leaves its turn without a grant.
            for (index, term) in next.world.terms.iter_mut().enumerate() {
                if let Some(term) = term
                    && term.building()
                {
                    term.ungranted = term.ungranted
                        || !next
                            .view
                            .jobs
                            .get(bounds.tickets[index])
                            .is_some_and(|(state, ungranted)| covered(*state, *ungranted));
                }
            }
            let outcome = match misreport(bounds, &next, &reading) {
                Some(wrong) => format!("{outcome} MISREPORT {wrong}"),
                None => outcome,
            };
            return (next, outcome);
        }
    }
    (next, String::new())
}

/// Tickets that hold a slot: the history's grants, launches, idle starts and
/// `--self` builds, and every terminal now building.
fn holders<'a>(bounds: &'a Bounds, sys: &Sys, with_ungranted: bool) -> BTreeSet<&'a str> {
    let mut holders: BTreeSet<&str> = bounds
        .tickets
        .iter()
        .copied()
        .filter(|id| {
            sys.view
                .holding
                .get(*id)
                .is_some_and(|ungranted| with_ungranted || !ungranted)
        })
        .collect();
    for (index, term) in sys.world.terms.iter().enumerate() {
        if term.is_some_and(|term| term.building() && (with_ungranted || !term.ungranted)) {
            holders.insert(bounds.tickets[index]);
        }
    }
    holders
}

/// The property: granted plus running builds never exceed the total, not
/// counting turns that started without a grant.
fn over_total(bounds: &Bounds, sys: &Sys) -> Option<String> {
    let held = holders(bounds, sys, false);
    (held.len() > bounds.total).then(|| {
        format!(
            "{} slots held with a total of {}: {held:?}",
            held.len(),
            bounds.total
        )
    })
}

/// A turn building with no grant that takes the machine over its total.
fn ungranted_over(bounds: &Bounds, sys: &Sys) -> Option<String> {
    let index = sys
        .world
        .terms
        .iter()
        .position(|term| term.is_some_and(|term| term.ungranted))?;
    let held = holders(bounds, sys, true);
    (held.len() > bounds.total).then(|| {
        format!(
            "{} is building without a grant and {} slots are held with a total of {}: {held:?}",
            bounds.tickets[index],
            held.len(),
            bounds.total
        )
    })
}

/// Marks the known `--self` gap among misreports.
const STUCK: &str = "stuck --self slot:";

/// What a read reported against the state it left: its free count, and the
/// ungranted turns marked ungranted. A turn whose slot this same read gave
/// back (`docket slot release`) is marked by the next read, not this one.
fn misreport(bounds: &Bounds, after: &Sys, reading: &Reading) -> Option<String> {
    let held = holders(bounds, after, true);
    let free = bounds.total.saturating_sub(held.len());
    if reading.free != free {
        return Some(format!(
            "free is {} but {held:?} hold slots of {}",
            reading.free, bounds.total
        ));
    }
    let marked: BTreeSet<&str> = reading
        .ungranted
        .iter()
        .map(|o| o.ticket.as_str())
        .collect();
    let real: BTreeSet<&str> = after
        .world
        .terms
        .iter()
        .enumerate()
        .filter(|(_, term)| term.is_some_and(|term| term.ungranted))
        .map(|(index, _)| bounds.tickets[index])
        .collect();
    let logged = |id: &&str| {
        after
            .view
            .jobs
            .get(*id)
            .is_some_and(|(state, _)| matches!(state, State::Starting | State::Running))
    };
    let unmarked = real.iter().any(|id| logged(id) && !marked.contains(id));
    // Known gap: an ungranted start on a ticket whose last job was a `--self`
    // build is logged as a `--self` build, which keeps its slot with no turn.
    let stuck: Vec<&&str> = marked
        .iter()
        .filter(|id| !real.contains(*id) && after.view.holding.get(**id) == Some(&true))
        .collect();
    if !unmarked
        && !stuck.is_empty()
        && marked
            .iter()
            .all(|id| real.contains(id) || stuck.contains(&id))
    {
        return Some(format!(
            "{STUCK} {stuck:?} hold a slot with no terminal building"
        ));
    }
    (unmarked || !marked.is_subset(&real))
        .then(|| format!("marked ungranted {marked:?}, building ungranted {real:?}"))
}

fn words(bounds: &Bounds, step: Step) -> String {
    let id = |ticket: usize| bounds.tickets[ticket];
    let status = |status: Status| match status {
        Status::Bare => "with no agent status yet (Herdr counts it as building)",
        Status::Idle => "idle before its first turn",
        Status::Working => "working",
        Status::Stopped => "stopped",
    };
    match step {
        Step::Tick => "5 minutes pass".to_owned(),
        Step::Records(ticket, access) => format!(
            "{} {}",
            id(ticket),
            match access {
                Access::Closed => "is held, blocked or loses Go",
                Access::Open => "is ready with Go",
                Access::Review => "goes into review",
                Access::Finished => "is closed",
            }
        ),
        Step::Open(ticket, state) => format!(
            "a terminal labelled ticket={} opens, {}",
            id(ticket),
            status(state)
        ),
        Step::Agent(ticket, state) => {
            format!("{}'s agent appears, {}", id(ticket), status(state))
        }
        Step::TurnStarts(ticket) => format!("{}'s terminal starts a working turn", id(ticket)),
        Step::TurnEnds(ticket) => format!("{}'s working turn ends", id(ticket)),
        Step::Close(ticket) => format!("{}'s terminal closes", id(ticket)),
        Step::Read { reader, ask } => {
            let who = match reader {
                Reader::Window => "the window's slot poll".to_owned(),
                Reader::Coordinator(project) => {
                    format!("{}'s coordinator", bounds.projects[project])
                }
            };
            let what = match ask {
                None if reader == Reader::Window => "ranks".to_owned(),
                None => "runs docket capacity".to_owned(),
                Some(Ask::FixRound(ticket)) => {
                    format!("runs docket slot ask {} fix_round", id(ticket))
                }
                Some(Ask::TakeSelf(ticket)) => format!("runs docket slot self {}", id(ticket)),
                Some(Ask::Release(ticket)) => format!("runs docket slot release {}", id(ticket)),
            };
            format!("{who} takes the lock and {what}")
        }
    }
}

/// The steps to a state, in the code's words, with what each read logged.
fn story(bounds: &Bounds, path: &[Step]) -> String {
    let mut sys = bounds.start();
    let mut story = String::new();
    for (number, step) in path.iter().enumerate() {
        let lines = sys.lines();
        let (next, _) = take(bounds, &sys, &lines, &sight(bounds, &sys.world), *step);
        let logged: Vec<String> = next
            .lines()
            .iter()
            .skip(lines.len())
            .map(|line| {
                let slot = line
                    .slot
                    .map_or_else(String::new, |slot| format!(" {slot:?}"));
                let mark = if line.ungranted { " ungranted" } else { "" };
                format!("{:?} {}{slot}{mark}", line.event, line.ticket)
            })
            .collect();
        writeln!(
            story,
            "{}. {}",
            number.saturating_add(1),
            words(bounds, *step)
        )
        .unwrap();
        if !logged.is_empty() {
            writeln!(story, "   logs: {}", logged.join(", ")).unwrap();
        }
        sys = next;
    }
    story
}

/// Two histories with one key must act alike: every step logs the same lines
/// and lands on the same key.
fn audit(bounds: &Bounds, merged: &Sys, kept: &Sys) -> Option<String> {
    let (merged_lines, kept_lines) = (merged.lines(), kept.lines());
    // One key means one world, so both see the same.
    let sight = sight(bounds, &merged.world);
    steps(bounds, merged).into_iter().find_map(|step| {
        let (a, logged_a) = take(bounds, merged, &merged_lines, &sight, step);
        let (b, logged_b) = take(bounds, kept, &kept_lines, &sight, step);
        (logged_a != logged_b || a.key() != b.key())
            .then(|| format!("after \"{}\": {logged_a} | {logged_b}", words(bounds, step)))
    })
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Found {
    states: usize,
    steps: usize,
    /// Merges of two histories checked by `audit`.
    audited: usize,
    /// The search stopped at the bounds' state limit: not exhaustive.
    cut_short: bool,
    /// The shortest path to a state over the total, if any.
    over_total: Option<String>,
    /// The shortest path to a read that misreports, if any.
    misreport: Option<String>,
    /// The shortest path to the known stuck `--self` slot, if any.
    stuck_self: Option<String>,
    /// The shortest path to an ungranted turn over the total, if any.
    ungranted: Option<String>,
    /// The first pair of merged histories that act differently, if any.
    projection: Option<String>,
}

fn path(from: &[Option<(usize, Step)>], mut at: usize, last: Step) -> Vec<Step> {
    let mut path = vec![last];
    while let Some((before, step)) = from[at] {
        path.push(step);
        at = before;
    }
    path.reverse();
    path
}

/// Breadth first over every order of steps, so each path reported is a
/// shortest one.
fn search(bounds: &Bounds) -> Found {
    let mut found = Found::default();
    let start = bounds.start();
    let mut seen: HashMap<String, usize> = HashMap::from([(start.key(), 0)]);
    let mut kept = vec![start];
    let mut from: Vec<Option<(usize, Step)>> = vec![None];
    let mut queue = VecDeque::from([0_usize]);
    let mut merges = 0_usize;
    while let Some(index) = queue.pop_front() {
        let sys = kept[index].clone();
        let lines = sys.lines();
        if index > 0 && index.is_multiple_of(20_000) {
            writeln!(
                std::io::stderr(),
                "capacity model: {index} of {} states expanded, {} lines deep",
                kept.len(),
                lines.len()
            )
            .unwrap();
        }
        if kept.len() > bounds.limit {
            found.cut_short = true;
            break;
        }
        let sight = sight(bounds, &sys.world);
        for step in steps(bounds, &sys) {
            found.steps = found.steps.saturating_add(1);
            let (next, logged) = take(bounds, &sys, &lines, &sight, step);
            let told =
                |what: String| format!("{what}\n{}", story(bounds, &path(&from, index, step)));
            if logged.contains(STUCK) {
                if found.stuck_self.is_none() {
                    found.stuck_self = Some(told(logged));
                }
            } else if found.misreport.is_none() && logged.contains("MISREPORT") {
                found.misreport = Some(told(logged));
            }
            let next_key = next.key();
            if let Some(same) = seen.get(&next_key) {
                merges = merges.saturating_add(1);
                if merges.is_multiple_of(bounds.audit_every) {
                    found.audited = found.audited.saturating_add(1);
                    if found.projection.is_none()
                        && let Some(differs) = audit(bounds, &next, &kept[*same])
                    {
                        found.projection = Some(told(differs));
                    }
                }
                continue;
            }
            if found.over_total.is_none()
                && let Some(over) = over_total(bounds, &next)
            {
                found.over_total = Some(told(over));
            }
            if found.ungranted.is_none()
                && let Some(turn) = ungranted_over(bounds, &next)
            {
                found.ungranted = Some(told(turn));
            }
            seen.insert(next_key, kept.len());
            queue.push_back(kept.len());
            kept.push(next);
            from.push(Some((index, step)));
        }
    }
    found.states = kept.len();
    writeln!(
        std::io::stderr(),
        "capacity model: {} states, {} steps, {} merges audited ({bounds:?})",
        found.states,
        found.steps,
        found.audited
    )
    .unwrap();
    found
}

/// Two projects, one ticket each, one slot. Every other bound is this one
/// with the named fields changed.
const ACROSS: Bounds = Bounds {
    total: 1,
    tickets: &["docket-1", "skills-1"],
    projects: &["docket", "skills"],
    parked: &[],
    coordinators: Coordinators::Any,
    rich: 2,
    opens: &[Status::Working],
    openings: 1,
    turns: 0,
    allows: &[Allow::Clock, Allow::Holds, Allow::Finish],
    audit_every: 25,
    limit: 600_000,
};

const ANY_OPENING: &[Status] = &[Status::Bare, Status::Idle, Status::Working];
const THREE: &[&str] = &["docket-1", "docket-2", "skills-1"];

/// Search `bounds` to the end and require the property. Returns what else
/// the search found.
fn checked(bounds: &Bounds, states: usize, steps: usize) -> Found {
    let found = search(bounds);
    assert!(!found.cut_short, "the search stopped at its state limit");
    assert_eq!(
        found.projection, None,
        "the projection merges histories that act differently: fix file_key"
    );
    assert_eq!(
        found.over_total, None,
        "granted and running builds exceed the total"
    );
    assert_eq!(found.misreport, None, "a read misreports its slots");
    assert!(found.audited > 0, "no merge was audited");
    // Pinned so a change in what the search reaches is seen and explained.
    assert_eq!(
        (found.states, found.steps),
        (states, steps),
        "the search reached a different set of states"
    );
    found
}

#[test]
fn a_grant_lasts_two_clock_steps() {
    assert_eq!(TICK.checked_add(TICK), Some(super::GRANT_FOR));
}

/// The gate's copy: no clock and no closing, so it stays small.
#[test]
fn two_projects_one_slot_without_a_clock() {
    let bounds = Bounds {
        allows: &[Allow::Holds],
        audit_every: 1,
        ..ACROSS
    };
    checked(&bounds, 2_720, 18_640);
}

#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn two_projects_one_slot() {
    checked(&ACROSS, 98_208, 833_568);
}

#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn one_project_two_tickets_one_slot() {
    let bounds = Bounds {
        tickets: &["docket-1", "docket-2"],
        ..ACROSS
    };
    checked(&bounds, 47_700, 406_380);
}

#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn a_parked_projects_builds_still_count() {
    let bounds = Bounds {
        parked: &["skills"],
        ..ACROSS
    };
    checked(&bounds, 15_012, 111_528);
}

#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn a_launch_seen_idle_or_without_a_status_keeps_one_slot() {
    let bounds = Bounds {
        rich: 1,
        opens: ANY_OPENING,
        ..ACROSS
    };
    checked(&bounds, 176_328, 1_615_188);
}

#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn fix_rounds_and_self_builds_without_a_clock() {
    let bounds = Bounds {
        rich: 1,
        turns: 1,
        allows: &[Allow::Asks, Allow::Review, Allow::Holds, Allow::Finish],
        ..ACROSS
    };
    let found = checked(&bounds, 34_104, 385_582);
    // Known gap, reported with the skill. If this fails the gap is closed:
    // say so in SKILL.md and require `None` here.
    assert!(
        found.stuck_self.is_some(),
        "the stuck --self slot is gone: update the known gaps"
    );
}

#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn fix_rounds_and_self_builds_with_lapses() {
    let bounds = Bounds {
        rich: 1,
        turns: 1,
        allows: &[Allow::Asks, Allow::Review, Allow::Clock],
        ..ACROSS
    };
    checked(&bounds, 130_630, 1_348_144);
}

#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn three_tickets_two_slots() {
    let bounds = Bounds {
        total: 2,
        tickets: THREE,
        rich: 0,
        allows: &[Allow::Holds],
        ..ACROSS
    };
    checked(&bounds, 174_256, 1_532_416);
}

/// Careful coordinators start a job only after their own read listed its
/// grant. The property holds; the total can still be passed, by a turn that
/// docket then marks ungranted, when the grant lapses between that read and
/// the start.
#[test]
#[ignore = "exhaustive: run by .agents/skills/verify-slots/verify-slots.sh"]
fn careful_coordinators_keep_the_property_but_a_lapse_can_pass_the_total() {
    let bounds = Bounds {
        coordinators: Coordinators::Careful,
        allows: &[Allow::Clock],
        ..ACROSS
    };
    let found = checked(&bounds, 5_321, 28_847);
    // Known gap, reported with the skill. If this fails the gap is closed:
    // say so in SKILL.md and require `None` here.
    let path = found
        .ungranted
        .expect("a careful start can no longer pass the total: update the known gaps");
    assert!(path.contains("Lapsed docket-1"), "{path}");
}
