//! Exhaustive capacity checks at the serialized slot-read seam. The world
//! supplies ticket facts and Herdr observations; Docket owns every transition.
use super::{Action, Reading, Refusal, Seen, read_with_collisions, replay};
use crate::{
    capacity::Limits,
    herdr::{self, Snapshot, Terminal},
    slots::{
        Job, JobKind, Lending, Occupied, ProjectSlots, Size, Slot, SlotSettings,
        history::{Event, WaitLine},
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

const TICK: SignedDuration = SignedDuration::from_mins(5);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Access {
    Held,
    Ready,
    Review,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Status {
    Bare,
    Idle,
    Working,
    Stopped,
}

impl Status {
    const fn building(self) -> bool {
        matches!(self, Self::Bare | Self::Working)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Token {
    id: usize,
    job: JobKind,
}

#[derive(Clone, Copy, Debug)]
struct TerminalTurn {
    launch: usize,
    turn: u8,
    status: Status,
}

#[derive(Clone, Debug)]
struct Ticket {
    access: Access,
    /// The grant returned by this ticket's coordinator's last capacity read.
    offered: Option<Token>,
    /// Successfully redeemed, but the launcher hasn't opened or sent yet.
    pending: Option<Token>,
    terminal: Option<TerminalTurn>,
    /// At most one opening; a fix round can send into the existing terminal.
    opened: bool,
}

impl Default for Ticket {
    fn default() -> Self {
        Self {
            access: Access::Held,
            offered: None,
            pending: None,
            terminal: None,
            opened: false,
        }
    }
}

/// Append-only history shared among sibling search states.
#[derive(Debug)]
struct Appended {
    before: Option<Arc<Self>>,
    lines: Vec<WaitLine>,
}

#[derive(Clone, Debug)]
struct World {
    tickets: Vec<Ticket>,
    ticks: u8,
    history: Option<Arc<Appended>>,
}

impl World {
    fn lines(&self) -> Vec<WaitLine> {
        let mut chunks = Vec::new();
        let mut cursor = self.history.as_deref();
        while let Some(history) = cursor {
            chunks.push(&history.lines);
            cursor = history.before.as_deref();
        }
        chunks.into_iter().rev().flatten().cloned().collect()
    }

    fn now(&self) -> Timestamp {
        let start: Timestamp = "2026-12-19T09:00:00Z".parse().unwrap();
        (0..self.ticks).fold(start, |at, _| at.checked_add(TICK).unwrap())
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Reached {
    TwoGrants,
    SecondProjectAfterFinish,
    IdleContinued,
    BareThenIdle,
    LapsedRedeemRefused,
    ReplacedRedeemRefused,
    CanceledLaunch,
    SelfRoundInReview,
    FixRoundSent,
    WaitingAskWithdrawn,
    GrantedAskWithdrawn,
    ActiveWithdrawalRefused,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Enable {
    Holds,
    Idle,
    Bare,
    Finishing,
    LaunchFailure,
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    total: usize,
    tickets: &'static [&'static str],
    projects: &'static [&'static str],
    ticks: u8,
    enable: &'static [Enable],
    required: &'static [Reached],
}

impl Bounds {
    fn allows(self, feature: Enable) -> bool {
        self.enable.contains(&feature)
    }

    fn start(self) -> World {
        World {
            tickets: vec![Ticket::default(); self.tickets.len()],
            ticks: 0,
            history: None,
        }
    }

    fn project(self, ticket: usize) -> &'static str {
        super::prefix(self.tickets[ticket])
    }

    fn settings(self) -> SlotSettings {
        SlotSettings {
            total: self.total,
            projects: self
                .projects
                .iter()
                .map(|name| ProjectSlots {
                    name: (*name).to_owned(),
                    parked: false,
                    cap: None,
                })
                .collect(),
            lending: Lending::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Command {
    Capacity(Option<&'static str>),
    Redeem(usize, bool),
    LaunchFailed(usize),
    FixRound(usize),
    Withdraw(usize),
    Release(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Tick,
    Records(usize, Access),
    Launch(usize, Status),
    Agent(usize, Status),
    Finish(usize),
    Close(usize),
    Read(Command),
}

fn steps(bounds: Bounds, world: &World) -> Vec<Step> {
    let mut steps = vec![Step::Read(Command::Capacity(None))];
    steps.extend(
        bounds
            .projects
            .iter()
            .map(|project| Step::Read(Command::Capacity(Some(project)))),
    );
    if world.ticks < bounds.ticks {
        steps.push(Step::Tick);
    }
    for (i, ticket) in world.tickets.iter().enumerate() {
        match ticket.access {
            Access::Held | Access::Review => steps.push(Step::Records(i, Access::Ready)),
            Access::Ready => {
                if bounds.allows(Enable::Holds) {
                    steps.push(Step::Records(i, Access::Held));
                }
                if bounds.allows(Enable::Finishing) && i == 0 && ticket.opened {
                    steps.push(Step::Records(i, Access::Review));
                }
            }
        }
        if ticket.offered.is_some() && ticket.pending.is_none() {
            steps.push(Step::Read(Command::Redeem(i, false)));
            if bounds.allows(Enable::Finishing) && i == 0 {
                steps.push(Step::Read(Command::Redeem(i, true)));
            }
        }
        if ticket.pending.is_some() {
            if bounds.allows(Enable::LaunchFailure) {
                steps.push(Step::Read(Command::LaunchFailed(i)));
            }
            match ticket.terminal {
                None if !ticket.opened => {
                    steps.push(Step::Launch(i, Status::Working));
                    if bounds.allows(Enable::Idle) && i == 0 {
                        steps.push(Step::Launch(i, Status::Idle));
                    }
                    if bounds.allows(Enable::Bare) && i == 0 {
                        steps.push(Step::Launch(i, Status::Bare));
                    }
                }
                Some(t) if t.status == Status::Stopped => {
                    steps.push(Step::Launch(i, Status::Working));
                }
                _ => {}
            }
        }
        if let Some(t) = ticket.terminal {
            steps.push(Step::Close(i));
            match t.status {
                Status::Bare => steps.extend([
                    Step::Agent(i, Status::Working),
                    Step::Agent(i, Status::Idle),
                ]),
                Status::Idle => steps.push(Step::Agent(i, Status::Working)),
                Status::Working => steps.push(Step::Finish(i)),
                Status::Stopped => {}
            }
        }
        if bounds.allows(Enable::Finishing) && i == 0 {
            steps.push(Step::Read(Command::Release(i)));
            steps.push(Step::Read(Command::Withdraw(i)));
            // Dispatch sends fixes only into a stopped build, with one fix send in this bound.
            if ticket.pending.is_none()
                && ticket
                    .terminal
                    .is_some_and(|t| t.status == Status::Stopped && t.turn == 1)
            {
                steps.push(Step::Read(Command::FixRound(i)));
            }
        }
    }
    steps
}

struct Sight {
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

fn sight(bounds: Bounds, world: &World) -> Sight {
    let mut snapshot = Snapshot::default();
    let (mut startable, mut staying, mut review) = (Vec::new(), Vec::new(), Vec::new());
    let (mut done, mut built, mut reports) = (BTreeSet::new(), BTreeSet::new(), BTreeMap::new());
    for (i, ticket) in world.tickets.iter().enumerate() {
        let id = bounds.tickets[i];
        let building = ticket.terminal.is_some_and(|term| term.status.building());
        reports.insert(id.to_owned(), 0);
        if let Some(term) = ticket.terminal {
            let status = match term.status {
                Status::Bare => "",
                Status::Idle => r#","status":{"state":"idle"}"#,
                Status::Working => r#","status":{"state":"working"}"#,
                Status::Stopped => r#","status":{"state":"done"}"#,
            };
            let reply = format!(
                r#"{{"address":"t{i}","state":"live","labels":{{"ticket":"{id}","docket.launch":"{}"}}{status},"created_ms":1,"turn":{}}}"#,
                term.launch, term.turn
            );
            let terminal: Terminal = serde_json::from_str(&reply).unwrap();
            snapshot.terminals.insert(format!("t{i}"), terminal);
            built.insert(id.to_owned());
            if building {
                snapshot.builds.push(id.to_owned());
            }
        }
        if building {
            continue;
        }
        let job = || Job {
            ticket: id.to_owned(),
            project: bounds.project(i).to_owned(),
            kind: JobKind::New,
            priority: 2,
            size: Size::Medium,
            go_at: "2026-12-19T08:00:00Z".parse().unwrap(),
            unblocks: 0,
            first: None,
        };
        match ticket.access {
            Access::Ready if ticket.terminal.is_some() => staying.push(job()),
            Access::Ready => startable.push(job()),
            Access::Review => {
                review.push(job());
                done.insert(id.to_owned());
            }
            Access::Held => {}
        }
    }
    let working = herdr::building_ids(&snapshot.builds);
    assert_eq!(
        working,
        snapshot
            .ticket_terminals()
            .into_iter()
            .filter(|(_, build)| build.turn == herdr::Turn::Building)
            .map(|(id, _)| id)
            .collect()
    );
    let live_builds = snapshot.live_build_turns();
    let running = Limits::default()
        .capacity(None, None, Some(&snapshot.builds))
        .ids
        .unwrap()
        .into_iter()
        .map(|ticket| Occupied {
            project: super::prefix(&ticket).to_owned(),
            ticket,
        })
        .collect();
    Sight {
        working,
        live_builds,
        running,
        startable,
        staying,
        review,
        done,
        reports,
        built,
    }
}

#[test]
fn first_preserves_a_hungry_projects_slot_and_never_starts_paused_work() {
    let bounds = Bounds {
        total: 3,
        tickets: &["one-1", "one-2", "two-1", "two-2"],
        projects: &["one", "two"],
        ..TWO
    };
    // The review bucket is also where the production reader places an
    // owner-paused ticket: finishing asks only, never a new start.
    for paused in 0..bounds.tickets.len() {
        for top in 0..bounds.tickets.len() {
            let mut world = World {
                tickets: vec![
                    Ticket {
                        access: Access::Ready,
                        ..Ticket::default()
                    };
                    bounds.tickets.len()
                ],
                ticks: 0,
                history: None,
            };
            world.tickets[paused].access = Access::Review;
            let mut sight = sight(bounds, &world);
            for job in sight.startable.iter_mut().chain(&mut sight.review) {
                job.first = (job.ticket == bounds.tickets[top]).then_some(1);
            }
            let result = read(bounds, &world, &[], &sight, Command::Capacity(None)).unwrap();
            assert_eq!(result.granted.len(), 3);
            assert!(
                !result
                    .granted
                    .iter()
                    .any(|grant| grant.ticket == bounds.tickets[paused])
            );
            for project in ["one", "two"] {
                assert_eq!(
                    result
                        .granted
                        .iter()
                        .filter(|grant| grant.project == project && grant.slot == Slot::Guaranteed)
                        .count(),
                    1
                );
            }
            if top != paused {
                assert!(
                    result
                        .granted
                        .iter()
                        .any(|grant| grant.ticket == bounds.tickets[top]
                            && grant.slot == Slot::Guaranteed)
                );
            }
        }
    }
}

impl Command {
    fn inputs(self, bounds: Bounds, world: &World) -> (Option<&str>, Option<Action<'_>>) {
        let ticket = |i: usize| bounds.tickets[i];
        let (index, action) = match self {
            Self::Capacity(project) => return (project, None),
            Self::Redeem(i, as_self) => {
                let Token { id, job } = world.tickets[i].offered.unwrap();
                (
                    i,
                    Action::Redeem {
                        ticket: ticket(i),
                        job,
                        id,
                        as_self,
                    },
                )
            }
            Self::LaunchFailed(i) => (
                i,
                Action::LaunchFailed {
                    ticket: ticket(i),
                    id: world.tickets[i].pending.unwrap().id,
                    reason: None,
                },
            ),
            Self::FixRound(i) => (
                i,
                Action::Ask {
                    ticket: ticket(i),
                    job: JobKind::FixRound,
                },
            ),
            Self::Withdraw(i) => (
                i,
                Action::Withdraw {
                    ticket: ticket(i),
                    job: JobKind::FixRound,
                },
            ),
            Self::Release(i) => (i, Action::Release { ticket: ticket(i) }),
        };
        (Some(bounds.project(index)), Some(action))
    }
}

fn read(
    bounds: Bounds,
    world: &World,
    lines: &[WaitLine],
    sight: &Sight,
    command: Command,
) -> Result<Reading, Refusal> {
    let (coordinator, action) = command.inputs(bounds, world);
    read_with_collisions(
        lines,
        &Seen {
            scheduling: None,
            now: world.now(),
            settings: &bounds.settings(),
            working: &sight.working,
            live_builds: &sight.live_builds,
            running: &sight.running,
            owner_stopped: &BTreeSet::new(),
            startable: &sight.startable,
            specified: &BTreeSet::new(),
            staying: &sight.staying,
            review: &sight.review,
            done: &sight.done,
            reports: &sight.reports,
            built: &sight.built,
            coordinator,
        },
        action,
        &BTreeMap::new(),
    )
}

fn take(
    bounds: Bounds,
    world: &World,
    lines: &[WaitLine],
    sight: &Sight,
    step: Step,
) -> (World, Option<Result<Reading, Refusal>>) {
    let mut next = world.clone();
    match step {
        Step::Tick => next.ticks = next.ticks.saturating_add(1),
        Step::Records(i, access) => next.tickets[i].access = access,
        Step::Launch(i, status) => {
            let t = &mut next.tickets[i];
            let launch = t.pending.take().unwrap().id;
            t.terminal = Some(TerminalTurn {
                launch,
                turn: t.terminal.map_or(0, |old| old.turn),
                status,
            });
            t.opened = true;
        }
        Step::Agent(i, status) => {
            let term = next.tickets[i].terminal.as_mut().unwrap();
            term.status = status;
        }
        Step::Finish(i) => {
            let term = next.tickets[i].terminal.as_mut().unwrap();
            term.status = Status::Stopped;
            term.turn = term.turn.saturating_add(1);
        }
        Step::Close(i) => next.tickets[i].terminal = None,
        Step::Read(command) => {
            let result = read(bounds, world, lines, sight, command);
            if let Ok(reading) = &result {
                let refused = reading.admission.as_ref().and_then(|a| a.action_refusal);
                match command {
                    Command::Capacity(Some(project)) => {
                        for (i, ticket) in next
                            .tickets
                            .iter_mut()
                            .enumerate()
                            .filter(|(i, _)| bounds.project(*i) == project)
                        {
                            ticket.offered = reading
                                .granted
                                .iter()
                                .find(|g| g.ticket == bounds.tickets[i])
                                .map(|g| Token {
                                    id: g.id,
                                    job: g.job,
                                });
                        }
                    }
                    Command::Redeem(i, as_self) => {
                        if refused.is_none() {
                            let token = next.tickets[i].offered.take();
                            if !as_self {
                                next.tickets[i].pending = token;
                            }
                        }
                    }
                    Command::LaunchFailed(i) => {
                        if refused.is_none() {
                            next.tickets[i].pending = None;
                        }
                    }
                    // Retain any offered ID: a coordinator can still try to redeem it.
                    Command::Capacity(None)
                    | Command::FixRound(_)
                    | Command::Withdraw(_)
                    | Command::Release(_) => {}
                }
                if !reading.lines.is_empty() {
                    next.history = Some(Arc::new(Appended {
                        before: world.history.clone(),
                        lines: reading.lines.clone(),
                    }));
                }
            }
            return (next, Some(result));
        }
    }
    (next, None)
}

/// Absolute grant IDs are unbounded when a failed launch is retried. A
/// launcher token can only equal its own ticket's current ID, or be stale
/// forever. The relation, not the counter, affects later behavior.
fn key(bounds: Bounds, world: &World, lines: &[WaitLine]) -> String {
    let journal = replay(lines);
    let mut key = format!("{}|{:?}|{:?}", world.ticks, journal.built, journal.starts);
    for (i, ticket) in world.tickets.iter().enumerate() {
        let record = journal.records.get(bounds.tickets[i]);
        let current = record.and_then(|r| r.grant_id);
        let token = |token: Token| (Some(token.id) == current, token.job);
        write!(
            key,
            "|{:?}{:?}{:?}{:?}{}",
            ticket.access,
            ticket.offered.map(token),
            ticket.pending.map(token),
            ticket
                .terminal
                .map(|t| (t.status, t.turn, Some(t.launch) == current)),
            ticket.opened
        )
        .unwrap();
        if let Some(r) = record {
            write!(
                key,
                "|{:?}{:?}{:?}{:?}{:?}{:?}{}{:?}",
                r.state,
                r.job,
                r.go_at,
                r.granted,
                r.lapsed,
                r.terminal_turn,
                r.ungranted,
                r.self_completion
            )
            .unwrap();
        }
    }
    for (p, pause) in journal.pauses {
        write!(
            key,
            "|{p}:{:?}, {}, {:?}",
            pause.state, pause.ticket, pause.job
        )
        .unwrap();
    }
    key
}

/// Observed reservations come from replay. Actual launch permits and terminal
/// occupancy (including startup idle) come from the launcher world.
fn held(bounds: Bounds, world: &World, lines: &[WaitLine]) -> BTreeSet<&'static str> {
    let journal = replay(lines);
    bounds
        .tickets
        .iter()
        .zip(&world.tickets)
        .filter(|(id, ticket)| {
            ticket.pending.is_some()
                || ticket.terminal.is_some_and(|t| t.status != Status::Stopped)
                || journal.records.get(**id).is_some_and(|r| {
                    matches!(r.state, State::Granted | State::Launching | State::Starting)
                        || r.holds_self()
                })
        })
        .map(|(id, _)| *id)
        .collect()
}

fn observation(result: Option<&Result<Reading, Refusal>>) -> String {
    match result {
        None => String::new(),
        Some(Err(reason)) => format!("refused {reason:?}"),
        Some(Ok(r)) => format!(
            "{:?}; free {}; granted {:?}; waiting {:?}; running self {:?}; ungranted {:?}; refusal {:?}",
            r.lines
                .iter()
                .map(|line| (
                    line.event,
                    &line.ticket,
                    line.job,
                    line.slot,
                    line.continued,
                    line.ungranted,
                    line.withdrawn,
                ))
                .collect::<Vec<_>>(),
            r.free,
            r.granted
                .iter()
                .map(|g| (&g.ticket, g.job, g.slot))
                .collect::<Vec<_>>(),
            r.waiting,
            r.self_builds,
            r.ungranted,
            r.admission.as_ref().and_then(|a| a.action_refusal)
        ),
    }
}

fn milestones(
    bounds: Bounds,
    before: &World,
    lines: &[WaitLine],
    step: Step,
    reading: Option<&Result<Reading, Refusal>>,
    reached: &mut BTreeSet<Reached>,
) {
    if let Step::Read(Command::Withdraw(ticket)) = step {
        withdrawal_milestones(bounds.tickets[ticket], lines, reading, reached);
    }
    let Some(Ok(r)) = reading else { return };
    if r.granted.len() > 1 {
        reached.insert(Reached::TwoGrants);
    }
    if r.lines.iter().any(|l| l.continued) {
        reached.insert(Reached::IdleContinued);
    }
    if matches!(step, Step::Read(Command::Redeem(_, false)))
        && r.admission.as_ref().and_then(|a| a.action_refusal) == Some(Refusal::NoRedemption)
        && r.lines.iter().any(|l| l.event == Event::Lapsed)
    {
        reached.insert(Reached::LapsedRedeemRefused);
    }
    for l in &r.lines {
        if l.event == Event::LaunchFailed {
            reached.insert(Reached::CanceledLaunch);
        }
        if l.event == Event::Granted
            && l.ticket == bounds.tickets[1]
            && before.tickets[0]
                .terminal
                .is_some_and(|t| t.status == Status::Stopped)
        {
            reached.insert(Reached::SecondProjectAfterFinish);
        }
        if l.event == Event::Started && l.job == JobKind::FixRound && !l.ungranted {
            reached.insert(Reached::FixRoundSent);
        }
    }
    if before.tickets[0].access == Access::Review
        && r.self_builds.iter().any(|t| t.ticket == bounds.tickets[0])
    {
        reached.insert(Reached::SelfRoundInReview);
    }
}

fn withdrawal_milestones(
    ticket: &str,
    history: &[WaitLine],
    result: Option<&Result<Reading, Refusal>>,
    reached: &mut BTreeSet<Reached>,
) {
    match result {
        Some(Err(Refusal::CannotWithdrawActive)) => {
            reached.insert(Reached::ActiveWithdrawalRefused);
        }
        Some(Ok(reading)) if reading.lines.iter().any(|line| line.withdrawn) => {
            match replay(history)
                .records
                .get(ticket)
                .map(|record| record.state)
            {
                Some(State::Waiting) => reached.insert(Reached::WaitingAskWithdrawn),
                Some(State::Granted) => reached.insert(Reached::GrantedAskWithdrawn),
                _ => false,
            };
        }
        _ => {}
    }
}

fn describe(bounds: Bounds, world: &World, step: Step) -> String {
    let id = |i: usize| bounds.tickets[i];
    match step {
        Step::Tick => "5 minutes pass".to_owned(),
        Step::Records(i, access) => format!("{} becomes {access:?}", id(i)),
        Step::Launch(i, status) => {
            format!("{}'s redeemed launch opens or sends ({status:?})", id(i))
        }
        Step::Agent(i, status) => format!("{}'s agent reports {status:?} on the same turn", id(i)),
        Step::Finish(i) => format!("{}'s working turn ends", id(i)),
        Step::Close(i) => format!("{}'s terminal closes", id(i)),
        Step::Read(command) => match command {
            Command::Capacity(None) => "window takes the lock and reads".to_owned(),
            Command::Capacity(Some(p)) => format!("{p} takes the lock and runs docket capacity"),
            Command::Redeem(i, as_self) => format!(
                "{} takes the lock and redeems {:?} (self: {as_self})",
                id(i),
                world.tickets[i].offered.unwrap()
            ),
            Command::LaunchFailed(i) => {
                format!("{} takes the lock and reports launch-failed", id(i))
            }
            Command::FixRound(i) => format!("{} takes the lock and asks for fix_round", id(i)),
            Command::Withdraw(i) => format!("{} takes the lock and withdraws fix_round", id(i)),
            Command::Release(i) => format!("{} takes the lock and releases its self slot", id(i)),
        },
    }
}

fn trace(
    bounds: Bounds,
    parents: &[Option<(usize, Step)>],
    mut parent: usize,
    last: Step,
) -> String {
    let mut path = vec![last];
    while let Some((from, step)) = parents[parent] {
        path.push(step);
        parent = from;
    }
    let mut world = bounds.start();
    let mut trace = String::new();
    for (n, step) in path.into_iter().rev().enumerate() {
        writeln!(
            trace,
            "{}. {}",
            n.saturating_add(1),
            describe(bounds, &world, step)
        )
        .unwrap();
        let (next, result) = take(bounds, &world, &world.lines(), &sight(bounds, &world), step);
        if result.is_some() {
            writeln!(trace, "   {}", observation(result.as_ref())).unwrap();
        }
        world = next;
    }
    trace
}

fn audit(bounds: Bounds, a: &World, b: &World) -> Option<Step> {
    let (lines_a, lines_b) = (a.lines(), b.lines());
    let (sight_a, sight_b) = (sight(bounds, a), sight(bounds, b));
    steps(bounds, a).into_iter().find(|step| {
        let (next_a, r_a) = take(bounds, a, &lines_a, &sight_a, *step);
        let (next_b, r_b) = take(bounds, b, &lines_b, &sight_b, *step);
        observation(r_a.as_ref()) != observation(r_b.as_ref())
            || key(bounds, &next_a, &next_a.lines()) != key(bounds, &next_b, &next_b.lines())
    })
}

#[derive(Default)]
struct Search {
    states: usize,
    transitions: usize,
    audits: usize,
}

impl Search {
    fn report(&self, bounds: Bounds) {
        writeln!(
            std::io::stderr(),
            "capacity model: {} states, {} steps, {} merges audited ({bounds:?})",
            self.states,
            self.transitions,
            self.audits
        )
        .unwrap();
        assert!(self.audits > 0, "no merge audited");
    }
}

fn check_redeem(
    bounds: Bounds,
    world: &World,
    lines: &[WaitLine],
    ticket: usize,
    reading: &Reading,
    story: impl FnOnce() -> String,
) -> bool {
    let journal = replay(lines);
    let token = world.tickets[ticket].offered.unwrap();
    let live = journal
        .records
        .get(bounds.tickets[ticket])
        .filter(|record| {
            record.state == State::Granted
                && record.granted.is_some_and(|(at, _)| {
                    world.now() < at.checked_add(SignedDuration::from_mins(10)).unwrap()
                })
        });
    let matches_live = live.is_some_and(|r| r.grant_id == Some(token.id) && r.job == token.job);
    let refused = reading.admission.as_ref().and_then(|a| a.action_refusal);
    assert!(
        refused.is_some() || matches_live,
        "redeemed without the live grant ID and job\n{}",
        story()
    );
    live.is_some() && !matches_live && refused == Some(Refusal::NoRedemption)
}

/// Breadth first: the first counterexample has the fewest steps.
fn search(bounds: Bounds) {
    let initial = bounds.start();
    let mut seen = HashMap::from([(key(bounds, &initial, &[]), 0)]);
    let mut worlds = vec![initial];
    let mut parents = vec![None];
    let mut queue = VecDeque::from([0_usize]);
    let mut reached = BTreeSet::new();
    let mut counts = Search::default();
    let mut misreport = None;
    let mut merges = 0_usize;
    while let Some(i) = queue.pop_front() {
        assert!(
            worlds.len() <= 200_000,
            "search hit its state limit: incomplete"
        );
        let world = worlds[i].clone();
        let lines = world.lines();
        let sight = sight(bounds, &world);
        for step in steps(bounds, &world) {
            counts.transitions = counts.transitions.saturating_add(1);
            let (next, reading) = take(bounds, &world, &lines, &sight, step);
            let after = next.lines();
            let holders = held(bounds, &next, &after);
            let story = || trace(bounds, &parents, i, step);
            assert!(
                holders.len() <= bounds.total,
                "{} slots held with a total of {}: {holders:?}\n{}",
                holders.len(),
                bounds.total,
                story()
            );
            if let Some(Ok(r)) = &reading {
                if let Step::Read(Command::Redeem(ticket, _)) = step
                    && check_redeem(bounds, &world, &lines, ticket, r, story)
                {
                    reached.insert(Reached::ReplacedRedeemRefused);
                }
                let expected = bounds.total.saturating_sub(holders.len());
                if r.free != expected && misreport.is_none() {
                    misreport = Some(format!(
                        "free is {}, expected {expected} for {holders:?}\n{}",
                        r.free,
                        story()
                    ));
                }
                assert!(
                    r.ungranted.is_empty(),
                    "a redeemed turn was marked ungranted: {:?}\n{}",
                    r.ungranted,
                    story()
                );
            }
            if matches!(step, Step::Agent(_, Status::Idle)) {
                reached.insert(Reached::BareThenIdle);
            }
            milestones(bounds, &world, &lines, step, reading.as_ref(), &mut reached);
            let key = key(bounds, &next, &after);
            if let Some(&existing) = seen.get(&key) {
                merges = merges.saturating_add(1);
                if merges.is_multiple_of(25) {
                    counts.audits = counts.audits.saturating_add(1);
                    assert!(
                        audit(bounds, &next, &worlds[existing]).is_none(),
                        "projection merges histories that act differently\n{}",
                        story()
                    );
                }
            } else {
                seen.insert(key, worlds.len());
                queue.push_back(worlds.len());
                worlds.push(next);
                parents.push(Some((i, step)));
            }
        }
    }
    // Prefer the shortest actual overflow to an earlier undercount of the same slot.
    assert_eq!(misreport, None, "a read misreports its slots");
    counts.states = worlds.len();
    counts.report(bounds);
    for required in bounds.required {
        assert!(
            reached.contains(required),
            "never reached {required:?}: the search is vacuous"
        );
    }
}

const TWO: Bounds = Bounds {
    total: 1,
    tickets: &["docket-1", "skills-1"],
    projects: &["docket", "skills"],
    ticks: 0,
    enable: &[Enable::Idle],
    required: &[Reached::IdleContinued, Reached::SecondProjectAfterFinish],
};

fn exhaustive() -> bool {
    std::env::var("DOCKET_CAPACITY_EXHAUSTIVE").is_ok_and(|value| value == "1")
}

#[test]
fn two_readers_one_slot() {
    if exhaustive() {
        search(TWO);
    }
}

#[test]
fn lapsed_grants_and_failed_launches() {
    if exhaustive() {
        search(Bounds {
            ticks: 3,
            enable: &[Enable::Idle, Enable::Holds, Enable::LaunchFailure],
            required: &[
                Reached::LapsedRedeemRefused,
                Reached::ReplacedRedeemRefused,
                Reached::CanceledLaunch,
            ],
            ..TWO
        });
    }
}

#[test]
fn three_tickets_two_slots() {
    if exhaustive() {
        search(Bounds {
            total: 2,
            tickets: &["docket-1", "docket-2", "skills-1"],
            enable: &[Enable::Bare],
            required: &[Reached::TwoGrants, Reached::BareThenIdle],
            ..TWO
        });
    }
}

#[test]
fn finishing_rounds_and_self_builds() {
    if exhaustive() {
        search(Bounds {
            enable: &[Enable::Idle, Enable::Finishing],
            required: &[
                Reached::FixRoundSent,
                Reached::SelfRoundInReview,
                Reached::WaitingAskWithdrawn,
                Reached::GrantedAskWithdrawn,
                Reached::ActiveWithdrawalRefused,
            ],
            ..TWO
        });
    }
}

#[test]
fn bare_then_idle_keeps_a_redeemed_slot() {
    if exhaustive() {
        search(Bounds {
            enable: &[Enable::Idle, Enable::Bare],
            required: &[
                Reached::BareThenIdle,
                Reached::IdleContinued,
                Reached::SecondProjectAfterFinish,
            ],
            ..TWO
        });
    }
}
