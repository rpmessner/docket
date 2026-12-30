//! Collision grants and handoff, checked over every order of steps in a small
//! machine (docs/specs/collision.md decisions 4 and 6, ticket docket-p9m.19.3).
//!
//! Every read and every launcher action is a call to the real
//! [`read_with_collisions`] with collision enforcement on, and every job state
//! comes from the real [`replay`], so admission, claims, revalidation, the
//! lifecycle table and redemption are the code under test. The world around
//! them is the model: each ticket's Herdr terminal, worktree and pull request,
//! the forge, the target tip, the clock, launchers and which reader reads
//! when. `.agents/skills/verify-collisions/SKILL.md` states the bounds and how
//! to read a failure.
use super::{
    Action, CollisionProject, Reading, Refusal, Seen, collision_past, collision_waits, expiry,
    read_with_collisions, replay,
};
use crate::{
    capacity::Limits,
    herdr::{self, Snapshot, Terminal},
    slots::{
        Job, JobKind, Lending, Occupied, ProjectSlots, Size, SlotSettings,
        collision::{
            self, Claim, CollisionObservation, Footprint, GitSnapshot, PullPin, RetainedPull,
            RosterMark, Settlement, Target,
        },
        history::{Event as Line, WaitLine},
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

/// One clock step. A grant lasts two; a pull roster counts for one.
const TICK: SignedDuration = SignedDuration::from_mins(5);
const PROJECT: &str = "docket";
const REPO: &str = "example/docket";
const BRANCH: &str = "main";
/// The worktrees' fork point and the target before anything lands.
const BASE: &str = "1111111111111111111111111111111111111111";

fn target() -> Target {
    Target {
        repo: REPO.to_owned(),
        branch: BRANCH.to_owned(),
    }
}

/// The target tip after `landed` merges reached it.
fn tip(landed: u8) -> String {
    if landed == 0 {
        BASE.to_owned()
    } else {
        format!("{landed:0>40}")
    }
}

/// A ticket's build commit.
fn head(ticket: usize) -> String {
    format!("{:a>40}", ticket.saturating_add(1))
}

fn now(ticks: u32) -> Timestamp {
    let base: Timestamp = "2026-12-21T09:00:00Z".parse().unwrap();
    (0..ticks).fold(base, |at, _| at.checked_add(TICK).unwrap())
}

/// One ticket in the machine: what its `## Touches` declares and what its
/// build really edits.
#[derive(Clone, Copy, Debug)]
struct Ticket {
    id: &'static str,
    /// `Paths:` in Touches; `None` is prose only, an unknown footprint.
    declares: Option<&'static [&'static str]>,
    edits: &'static [&'static str],
}

fn collidable(path: &str) -> bool {
    !path.starts_with("tickets/") && !path.starts_with("builds/")
}

fn model_footprint(paths: &[&str]) -> Footprint {
    Footprint::known(
        paths
            .iter()
            .filter(|p| collidable(p))
            .map(|p| (*p).to_owned())
            .collect(),
    )
}

impl Ticket {
    fn declared(&self) -> Footprint {
        self.declares
            .map_or_else(Footprint::default, model_footprint)
    }

    fn edited(&self) -> Footprint {
        model_footprint(self.edits)
    }

    fn shared_paths<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = &'static str> + 'a {
        self.edits
            .iter()
            .copied()
            .filter(move |path| collidable(path) && other.edits.contains(path))
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.shared_paths(other).next().is_some()
    }

    fn number(index: usize) -> u64 {
        u64::try_from(index).unwrap().saturating_add(425)
    }

    fn branch(&self) -> String {
        format!("feat/{}-work", self.id)
    }
}

/// A build terminal, as Herdr reports it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Term {
    None,
    Working,
    Stopped,
}

/// The build's worktree, as `collision::snapshot` reads it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Tree {
    None,
    /// Uncommitted edits.
    Dirty,
    /// Clean, with the build's commit at HEAD.
    Committed,
    /// Removed by a retire without a pull request.
    Abandoned,
}

/// The ticket's pull request into the target.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Pr {
    None,
    Open,
    /// Merged; the target tip the readers see does not contain it yet.
    Merged,
    /// Merged and in the tip. The ticket closes.
    Landed,
    /// Closed without merging. The ticket closes.
    Closed,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Tk {
    term: Term,
    /// The terminal's `docket.launch` label: the launch it was started for.
    label: Option<usize>,
    opened: u8,
    tree: Tree,
    pr: Pr,
    /// The grant ID the ticket's launchers last read from `docket capacity`.
    known: Option<usize>,
}

/// What a slow reader read from Git and the forge before it took the lock.
#[derive(Clone, Debug)]
struct Evidence {
    tickets: Vec<(Tree, Pr)>,
    landed: u8,
    forge: bool,
    ticks: u32,
    /// The roster watermark and journal length from before the Git read.
    previous: Option<RosterMark>,
    history_len: usize,
}

impl Evidence {
    fn can_retire(&self, index: usize) -> bool {
        self.forge
            && self.tickets.get(index).is_some_and(|(tree, pr)| {
                // Abandoned records a retire; Landed and Closed close the ticket.
                matches!(tree, Tree::None | Tree::Abandoned)
                    && (*tree == Tree::Abandoned || matches!(pr, Pr::Landed | Pr::Closed))
            })
    }
}

#[derive(Clone, Debug)]
struct World {
    tickets: Vec<Tk>,
    landed: u8,
    /// The forge answers `gh pr list`.
    forge: bool,
    prepared: Option<Evidence>,
    /// The one slow read of a search has prepared its evidence.
    slow_used: bool,
}

/// The append-only history, shared between states.
#[derive(Debug)]
struct Appended {
    before: Option<Arc<Self>>,
    lines: Vec<WaitLine>,
}

#[derive(Clone, Debug)]
struct Sys {
    world: World,
    ticks: u32,
    history: Option<Arc<Appended>>,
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
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reader {
    /// The window's slot poll.
    Window,
    /// The coordinator's `docket capacity`.
    Coordinator,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Tick,
    Read(Reader),
    /// A slow `docket capacity`: Git and the forge are read now, the lock later.
    Prepare,
    ReadPrepared,
    /// A launcher reads the ticket's live grant ID.
    Learn(usize),
    /// `docket slot redeem <id> new <grant>`.
    Redeem(usize),
    /// `docket slot launch-failed <id> <grant>`: the launcher proved no start.
    LaunchFailed(usize),
    /// The launcher opens a working terminal labelled with its launch.
    Open(usize),
    Edit(usize),
    Commit(usize),
    TurnEnds(usize),
    Close(usize),
    Publish(usize),
    Merge(usize),
    /// A fetch moves the target tip past the merge.
    Land(usize),
    CloseUnmerged(usize),
    /// Dispatch retires the worktree after its pull request.
    Retire(usize),
    /// Dispatch retires the worktree without a pull request.
    Discard(usize),
    Forge(bool),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Allow {
    Clock,
    /// The forge can stop answering and come back.
    Outage,
    /// A coordinator's Git and forge evidence can be older than the lock.
    Slow,
    /// Pull requests can close unmerged; worktrees can be discarded.
    Discard,
    /// A launcher that never opened its terminal reports `launch-failed`.
    Failures,
    /// A launcher reports `launch-failed` after its terminal ran and closed
    /// with no read in between: it cannot still start, but it did start.
    LateFailures,
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    total: usize,
    tickets: &'static [Ticket],
    allows: &'static [Allow],
    /// Tickets from this index on build without editing files or opening a
    /// pull request: they only take slots.
    rich: usize,
    /// Check the projection on every nth merge of two histories.
    audit_every: usize,
    limit: usize,
}

impl Bounds {
    fn allows(&self, step: Allow) -> bool {
        self.allows.contains(&step)
    }

    fn start(&self) -> Sys {
        Sys {
            world: World {
                tickets: vec![
                    Tk {
                        term: Term::None,
                        label: None,
                        opened: 0,
                        tree: Tree::None,
                        pr: Pr::None,
                        known: None,
                    };
                    self.tickets.len()
                ],
                landed: 0,
                forge: true,
                prepared: None,
                slow_used: false,
            },
            ticks: 0,
            history: None,
        }
    }
}

fn job(id: &str) -> Job {
    Job {
        ticket: id.to_owned(),
        project: PROJECT.to_owned(),
        kind: JobKind::New,
        priority: 2,
        size: Size::Medium,
        go_at: "2026-12-21T08:00:00Z".parse().unwrap(),
        unblocks: 0,
        first: None,
    }
}

/// Herdr's snapshot of the terminals, built from `hc get` replies.
fn herdr_snapshot(bounds: &Bounds, world: &World) -> Snapshot {
    let mut snapshot = Snapshot::default();
    for (index, tk) in world.tickets.iter().enumerate() {
        let id = bounds.tickets[index].id;
        let (state, turn) = match tk.term {
            Term::None => continue,
            Term::Working => ("working", 0),
            Term::Stopped => ("done", 1),
        };
        let launch = tk.label.map_or_else(String::new, |label| {
            format!(r#","docket.launch":"{label}""#)
        });
        let reply = format!(
            r#"{{"address":"t{index}","state":"live","labels":{{"ticket":"{id}"{launch}}},"status":{{"state":"{state}"}},"created_ms":{},"turn":{turn}}}"#,
            tk.opened
        );
        let terminal: Terminal = serde_json::from_str(&reply).unwrap();
        if tk.term == Term::Working {
            snapshot.builds.push(id.to_owned());
        }
        snapshot.terminals.insert(format!("t{index}"), terminal);
    }
    snapshot
}

/// The open listing and confirmed settlements, as `reconcile` keeps them.
fn pulls(bounds: &Bounds, prs: &[(Tree, Pr)], landed: u8) -> (Vec<RetainedPull>, Vec<Claim>) {
    let mut retained = Vec::new();
    let mut claims = Vec::new();
    for (index, (_, pr)) in prs.iter().enumerate() {
        let ticket = &bounds.tickets[index];
        let mut pin = PullPin {
            url: crate::forge::test_pull_url(REPO, Ticket::number(index)),
            number: Ticket::number(index),
            head_ref_name: ticket.branch(),
            head_ref_oid: head(index),
            base_ref_name: BRANCH.to_owned(),
            base_ref_oid: BASE.to_owned(),
            cross_repo: false,
        };
        let settlement = match pr {
            Pr::None | Pr::Landed | Pr::Closed => continue,
            Pr::Open => None,
            Pr::Merged => {
                // A merged row is pinned to the tip that does not contain it.
                pin.base_ref_oid = tip(landed);
                Some(Settlement::Merged {
                    commit: format!("{:b>40}", index.saturating_add(1)),
                    pin: pin.clone(),
                })
            }
        };
        claims.push(Claim {
            source: pin.url.to_ascii_lowercase(),
            owners: BTreeSet::from([ticket.id.to_owned()]),
            target: target(),
            active: false,
            footprint: ticket.edited(),
            head: Some(head(index)),
        });
        retained.push(RetainedPull { pin, settlement });
    }
    (retained, claims)
}

/// What `collision::snapshot` reads for the project from `evidence`.
fn git(bounds: &Bounds, evidence: &Evidence) -> GitSnapshot {
    let mut git = GitSnapshot {
        target: Some(target()),
        tip: Some(tip(evidence.landed)),
        previous_roster: evidence.previous.clone(),
        builds_read: true,
        ..GitSnapshot::default()
    };
    if evidence.forge {
        let (retained, claims) = pulls(bounds, &evidence.tickets, evidence.landed);
        git.roster = Some(RosterMark {
            target: target(),
            at: now(evidence.ticks),
            pulls: Some(retained),
        });
        git.pulls = claims;
    }
    for (index, (tree, pr)) in evidence.tickets.iter().enumerate() {
        let ticket = &bounds.tickets[index];
        let build = match tree {
            Tree::None | Tree::Abandoned => {
                if evidence.can_retire(index) {
                    git.retirements.insert(ticket.id.to_owned());
                }
                continue;
            }
            Tree::Dirty | Tree::Committed => git.builds.entry(ticket.id.to_owned()).or_default(),
        };
        build.footprint = ticket.edited();
        build.clean = *tree == Tree::Committed;
        build.head = Some(if build.clean {
            head(index)
        } else {
            BASE.to_owned()
        });
        build.launch_checkouts.push(collision::LaunchCheckout {
            root: ticket.id.into(),
            clean_head: build.head.clone().filter(|_| build.clean),
            base: Some(BASE.to_owned()),
        });
        // Published: the open listing pins this head. Landed: the tip has it.
        build.handed_off =
            build.clean && ((evidence.forge && *pr == Pr::Open) || *pr == Pr::Landed);
    }
    git.pin_retirements(Some(evidence.history_len));
    git
}

/// The evidence a reader reads now.
fn evidence(world: &World, ticks: u32, lines: &[WaitLine]) -> Evidence {
    Evidence {
        tickets: world.tickets.iter().map(|tk| (tk.tree, tk.pr)).collect(),
        landed: world.landed,
        forge: world.forge,
        ticks,
        previous: collision::rosters(lines).remove(&target()),
        history_len: lines.len(),
    }
}

/// The ticket lists as `docket-cli`'s `rank` sorts them, from the terminals
/// seen under the lock and the pull requests in the reader's evidence.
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

fn sight(bounds: &Bounds, world: &World, evidence: &Evidence) -> Sight {
    let snapshot = herdr_snapshot(bounds, world);
    let running = Limits::default()
        .capacity(None, None, Some(&snapshot.builds))
        .ids
        .unwrap_or_default()
        .into_iter()
        .map(|ticket| Occupied {
            ticket,
            project: PROJECT.to_owned(),
        })
        .collect();
    let (mut startable, mut staying, mut review) = (Vec::new(), Vec::new(), Vec::new());
    let (mut done, mut built) = (BTreeSet::new(), BTreeSet::new());
    for (index, tk) in world.tickets.iter().enumerate() {
        let id = bounds.tickets[index].id;
        let (_, pr) = evidence.tickets[index];
        if tk.term != Term::None {
            built.insert(id.to_owned());
        }
        let in_review = matches!(pr, Pr::Open | Pr::Merged);
        let closed = matches!(pr, Pr::Landed | Pr::Closed);
        if closed || (in_review && tk.term != Term::Working) {
            done.insert(id.to_owned());
        }
        if closed || tk.term == Term::Working {
            continue;
        }
        if in_review {
            review.push(job(id));
        } else if tk.term == Term::Stopped || tk.opened > 0 {
            staying.push(job(id));
        } else {
            startable.push(job(id));
        }
    }
    Sight {
        settings: SlotSettings {
            total: bounds.total,
            projects: vec![ProjectSlots {
                name: PROJECT.to_owned(),
                parked: false,
                cap: None,
            }],
            lending: Lending::default(),
        },
        working: herdr::building_ids(&snapshot.builds),
        live_builds: snapshot.live_build_turns(),
        running,
        startable,
        staying,
        review,
        done,
        reports: bounds
            .tickets
            .iter()
            .map(|t| (t.id.to_owned(), 0))
            .collect(),
        built,
    }
}

/// One locked read with an optional launcher action, as `Machine::read_with`
/// runs it. A refused action appends nothing.
fn locked_read(
    bounds: &Bounds,
    sys: &Sys,
    lines: &[WaitLine],
    evidence: &Evidence,
    coordinator: bool,
    action: Option<Action<'_>>,
) -> Result<Reading, Refusal> {
    let sight = sight(bounds, &sys.world, evidence);
    let seen = Seen {
        scheduling: None,
        now: now(sys.ticks),
        settings: &sight.settings,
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
        coordinator: coordinator.then_some(PROJECT),
    };
    let projects = BTreeMap::from([(
        PROJECT.to_owned(),
        CollisionProject {
            git: git(bounds, evidence),
            intents: bounds
                .tickets
                .iter()
                .map(|t| (t.id.to_owned(), t.declared()))
                .collect(),
            enforce: true,
        },
    )]);
    read_with_collisions(lines, &seen, action, &projects)
}

/// Each ticket's job as the history leaves it: state and live reservation.
fn jobs(lines: &[WaitLine]) -> BTreeMap<String, (State, Option<usize>, bool)> {
    replay(lines)
        .records
        .into_iter()
        .map(|(id, record)| {
            let pin = record.reservation.as_ref().map(|pin| pin.id);
            (id, (record.state, pin, record.ungranted))
        })
        .collect()
}

fn steps(
    bounds: &Bounds,
    sys: &Sys,
    jobs: &BTreeMap<String, (State, Option<usize>, bool)>,
) -> Vec<Step> {
    let world = &sys.world;
    let mut steps = Vec::new();
    if bounds.allows(Allow::Clock) {
        steps.push(Step::Tick);
        steps.push(Step::Read(Reader::Window));
    }
    steps.push(Step::Read(Reader::Coordinator));
    if bounds.allows(Allow::Outage) {
        steps.push(Step::Forge(!world.forge));
    }
    if bounds.allows(Allow::Slow) {
        if world.prepared.is_some() {
            steps.push(Step::ReadPrepared);
        } else if !world.slow_used {
            steps.push(Step::Prepare);
        }
    }
    let discard = bounds.allows(Allow::Discard);
    for (index, tk) in world.tickets.iter().enumerate() {
        let (state, pin, _) = jobs.get(bounds.tickets[index].id).copied().unwrap_or((
            State::NotStartable,
            None,
            false,
        ));
        if state == State::Granted && pin.is_some() && tk.known != pin {
            steps.push(Step::Learn(index));
        }
        if tk.known.is_some() {
            steps.push(Step::Redeem(index));
            if tk.term == Term::None
                && ((tk.opened == 0 && bounds.allows(Allow::Failures))
                    || bounds.allows(Allow::LateFailures))
            {
                steps.push(Step::LaunchFailed(index));
            }
        }
        match tk.term {
            Term::None => {
                if tk.opened == 0 && state == State::Launching && pin.is_some() && pin == tk.known {
                    steps.push(Step::Open(index));
                }
            }
            Term::Working => {
                steps.push(Step::TurnEnds(index));
                if index < bounds.rich {
                    match tk.tree {
                        Tree::None => steps.push(Step::Edit(index)),
                        Tree::Dirty => steps.push(Step::Commit(index)),
                        Tree::Committed | Tree::Abandoned => {}
                    }
                }
            }
            Term::Stopped => steps.push(Step::Close(index)),
        }
        match tk.pr {
            Pr::None => {
                if tk.tree == Tree::Committed && tk.term != Term::Working {
                    steps.push(Step::Publish(index));
                }
            }
            Pr::Open => {
                steps.push(Step::Merge(index));
                if discard {
                    steps.push(Step::CloseUnmerged(index));
                }
            }
            Pr::Merged => steps.push(Step::Land(index)),
            Pr::Landed | Pr::Closed => {}
        }
        if tk.term == Term::None && matches!(tk.tree, Tree::Dirty | Tree::Committed) {
            match tk.pr {
                Pr::Open | Pr::Merged | Pr::Landed => {
                    if tk.tree == Tree::Committed {
                        steps.push(Step::Retire(index));
                    }
                }
                Pr::None | Pr::Closed => {
                    if discard {
                        steps.push(Step::Discard(index));
                    }
                }
            }
        }
    }
    steps
}

/// Move the world for a step that reads nothing: terminals, worktrees, pull
/// requests and the forge.
fn change(world: &mut World, step: Step) {
    match step {
        Step::Forge(up) => world.forge = up,
        Step::Open(index) => {
            let tk = &mut world.tickets[index];
            tk.term = Term::Working;
            tk.opened = tk.opened.saturating_add(1);
            tk.label = tk.known;
        }
        Step::Edit(index) => world.tickets[index].tree = Tree::Dirty,
        Step::Commit(index) => world.tickets[index].tree = Tree::Committed,
        Step::TurnEnds(index) => world.tickets[index].term = Term::Stopped,
        Step::Close(index) => world.tickets[index].term = Term::None,
        Step::Publish(index) => world.tickets[index].pr = Pr::Open,
        Step::Merge(index) => world.tickets[index].pr = Pr::Merged,
        Step::Land(index) => {
            world.tickets[index].pr = Pr::Landed;
            world.landed = world.landed.saturating_add(1);
        }
        Step::CloseUnmerged(index) => world.tickets[index].pr = Pr::Closed,
        Step::Retire(index) => world.tickets[index].tree = Tree::None,
        Step::Discard(index) => world.tickets[index].tree = Tree::Abandoned,
        Step::Tick
        | Step::Read(_)
        | Step::Prepare
        | Step::ReadPrepared
        | Step::Learn(_)
        | Step::Redeem(_)
        | Step::LaunchFailed(_) => {}
    }
}

/// Take one step. Returns the next state and, for a read, what it logged.
fn take(bounds: &Bounds, sys: &Sys, lines: &[WaitLine], step: Step) -> (Sys, Taken) {
    let mut next = sys.clone();
    let world = &mut next.world;
    let ticket = |index: usize| bounds.tickets[index].id;
    let action = match step {
        Step::Tick => {
            next.ticks = next.ticks.saturating_add(1);
            None
        }
        Step::Prepare => {
            world.prepared = Some(evidence(world, sys.ticks, lines));
            world.slow_used = true;
            None
        }
        Step::Read(_) | Step::ReadPrepared => Some(None),
        Step::Learn(index) => {
            world.tickets[index].known =
                jobs(lines).get(ticket(index)).and_then(|(_, pin, _)| *pin);
            None
        }
        Step::Redeem(index) => Some(Some(Action::Redeem {
            ticket: ticket(index),
            job: JobKind::New,
            id: world.tickets[index].known.unwrap(),
            as_self: false,
        })),
        Step::LaunchFailed(index) => Some(Some(Action::LaunchFailed {
            ticket: ticket(index),
            id: world.tickets[index].known.unwrap(),
            reason: None,
        })),
        Step::Forge(_)
        | Step::Open(_)
        | Step::Edit(_)
        | Step::Commit(_)
        | Step::TurnEnds(_)
        | Step::Close(_)
        | Step::Publish(_)
        | Step::Merge(_)
        | Step::Land(_)
        | Step::CloseUnmerged(_)
        | Step::Retire(_)
        | Step::Discard(_) => {
            change(world, step);
            None
        }
    };
    let Some(action) = action else {
        return (next, Taken::default());
    };
    let (evidence, coordinator) = match step {
        Step::ReadPrepared => (next.world.prepared.take().unwrap(), true),
        Step::Read(Reader::Window) => (evidence(&sys.world, sys.ticks, lines), false),
        Step::Tick
        | Step::Read(Reader::Coordinator)
        | Step::Prepare
        | Step::Learn(_)
        | Step::Redeem(_)
        | Step::LaunchFailed(_)
        | Step::Open(_)
        | Step::Edit(_)
        | Step::Commit(_)
        | Step::TurnEnds(_)
        | Step::Close(_)
        | Step::Publish(_)
        | Step::Merge(_)
        | Step::Land(_)
        | Step::CloseUnmerged(_)
        | Step::Retire(_)
        | Step::Discard(_)
        | Step::Forge(_) => (evidence(&sys.world, sys.ticks, lines), true),
    };
    match locked_read(bounds, sys, lines, &evidence, coordinator, action) {
        Err(refusal) => (
            next,
            Taken {
                refusal: Some(refusal),
                ..Taken::default()
            },
        ),
        Ok(reading) => {
            let refusal = reading.admission.as_ref().and_then(|a| a.action_refusal);
            if !reading.lines.is_empty() {
                next.history = Some(Arc::new(Appended {
                    before: sys.history.as_ref().map(Arc::clone),
                    lines: reading.lines.clone(),
                }));
            }
            (
                next,
                Taken {
                    lines: reading.lines,
                    refusal,
                },
            )
        }
    }
}

#[derive(Debug, Default)]
struct Taken {
    lines: Vec<WaitLine>,
    refusal: Option<Refusal>,
}

/// Grant and launch IDs in a state, in order, so the projection can rename
/// them: only their equality and order matter to a later read.
fn ids(world: &World, jobs: &BTreeMap<String, (State, Option<usize>, bool)>) -> Vec<usize> {
    let mut ids: BTreeSet<usize> = jobs.values().filter_map(|(_, pin, _)| *pin).collect();
    for tk in &world.tickets {
        ids.extend(tk.known);
        ids.extend(tk.label);
    }
    ids.into_iter().collect()
}

fn renamed(ids: &[usize], id: usize) -> String {
    ids.iter()
        .position(|known| *known == id)
        .map_or_else(|| "new".to_owned(), |at| at.to_string())
}

/// How many clock steps ago, up to 3.
fn age(now: Timestamp, at: Timestamp) -> u8 {
    let mut age = 0_u8;
    let mut when = at;
    while when < now && age < 3 {
        when = when.checked_add(TICK).unwrap();
        age = age.saturating_add(1);
    }
    age
}

fn observation_key(o: &CollisionObservation) -> String {
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}",
        o.target, o.footprint, o.handed_off_head, o.confirmed_overlaps, o.verdict
    )
}

/// The world's part of the projection.
fn world_key(world: &World, at: Timestamp, ids: &[usize]) -> String {
    let id = |id: usize| renamed(ids, id);
    let mut key = String::new();
    for tk in &world.tickets {
        write!(
            key,
            "{:?}{:?}{}{:?}{:?}{:?};",
            tk.term,
            tk.label.map(id),
            tk.opened,
            tk.tree,
            tk.pr,
            tk.known.map(id)
        )
        .unwrap();
    }
    write!(
        key,
        "{}{}{}",
        world.landed,
        u8::from(world.forge),
        u8::from(world.slow_used)
    )
    .unwrap();
    if let Some(prepared) = &world.prepared {
        write!(
            key,
            "|prepared {:?} {} {} {} {:?}",
            prepared.tickets,
            prepared.landed,
            prepared.forge,
            age(at, now(prepared.ticks)),
            prepared
                .previous
                .as_ref()
                .map(|mark| (age(at, mark.at), &mark.pulls)),
        )
        .unwrap();
    }
    key
}

/// The projection: what of a state can change a later step. Left out:
/// absolute times (ages are kept up to where they stop mattering), lines a
/// later line replaced, and grant IDs, renamed by order.
fn key(bounds: &Bounds, sys: &Sys, lines: &[WaitLine]) -> String {
    let at = now(sys.ticks);
    let replayed = replay(lines);
    let jobs = jobs(lines);
    let ids = ids(&sys.world, &jobs);
    let id = |id: usize| renamed(&ids, id);
    let mut key = world_key(&sys.world, at, &ids);
    for (ticket, record) in &replayed.records {
        write!(
            key,
            "|{ticket}:{:?},{:?},{},{:?},{:?},{:?},{},{:?},{}",
            record.state,
            record.job,
            record.go_at.is_some(),
            record.granted.map(|(granted, slot)| {
                let age = if at >= expiry(granted) {
                    2
                } else {
                    u8::from(at > granted)
                };
                (age, slot)
            }),
            record
                .reservation
                .as_ref()
                .map(|pin| (id(pin.id), &pin.tip, &pin.footprint)),
            record.started_claims,
            record.lapsed.is_some(),
            record.terminal_turn,
            record.ungranted,
        )
        .unwrap();
    }
    write!(
        key,
        "|starts {:?} pauses {:?} built {:?}",
        replayed.starts.keys().collect::<Vec<_>>(),
        replayed
            .pauses
            .iter()
            .map(|(p, pause)| (p, pause.state, &pause.ticket))
            .collect::<Vec<_>>(),
        replayed.built
    )
    .unwrap();
    for (ticket, past) in collision_past(lines, &[], &BTreeMap::new()) {
        let newer_start = sys.world.prepared.as_ref().is_some_and(|prepared| {
            past.last_start_index
                .is_some_and(|index| index >= prepared.history_len)
                && bounds
                    .tickets
                    .iter()
                    .position(|tk| tk.id == ticket)
                    .is_some_and(|index| prepared.can_retire(index))
        });
        write!(
            key,
            "|past {ticket}:{:?},{:?},{:?},{},{},{:?}",
            past.latest.map(observation_key),
            past.before_round.map(observation_key),
            past.finishing_job,
            past.last_start_index.is_some(),
            newer_start,
            past.handoff.map(|o| &o.handed_off_head),
        )
        .unwrap();
    }
    write!(key, "|held {:?}", collision_waits(lines)).unwrap();
    for (target, mark) in collision::rosters(lines) {
        write!(
            key,
            "|roster {target:?} {} {:?}",
            age(at, mark.at),
            mark.pulls
        )
        .unwrap();
    }
    key
}

/// What one step logged, without times, with IDs renamed as in `key`.
fn outcome(ids: &[usize], taken: &Taken) -> String {
    let lines: Vec<_> = taken
        .lines
        .iter()
        .map(|line| {
            (
                line.event,
                line.ticket.as_str(),
                line.job,
                line.ungranted,
                line.continued,
                line.admission
                    .as_ref()
                    .map(|pin| (renamed(ids, pin.id), &pin.tip, &pin.footprint)),
                line.collision.as_deref().map(observation_key),
                line.collision_hold.as_ref(),
                line.collision_roster.as_ref().map(|mark| &mark.pulls),
            )
        })
        .collect();
    format!("{lines:?} refused {:?}", taken.refusal)
}

/// Why `index` has work in flight on its paths now, if it has: a grant, a
/// launch or a build, unpublished edits, or a pull request the target tip does
/// not contain yet. This is the world's truth, not docket's view of it.
fn in_flight(
    sys: &Sys,
    jobs: &BTreeMap<String, (State, Option<usize>, bool)>,
    bounds: &Bounds,
    index: usize,
) -> Option<&'static str> {
    let tk = &sys.world.tickets[index];
    let state = jobs
        .get(bounds.tickets[index].id)
        .map(|(state, _, _)| *state);
    match state {
        Some(State::Granted) => return Some("holds a grant"),
        Some(State::Launching) => return Some("holds a redeemed launch"),
        Some(State::Starting | State::Running) => return Some("is building"),
        Some(
            State::NotStartable | State::Waiting | State::Stopped | State::Paused | State::Done,
        )
        | None => {}
    }
    match (tk.tree, tk.pr) {
        (Tree::Dirty, _) => Some("has uncommitted edits"),
        (_, Pr::Open) => Some("has an open pull request"),
        (_, Pr::Merged) => Some("has a merged pull request the target tip does not contain"),
        (Tree::Committed, Pr::None) => Some("has unpublished commits"),
        // Decision 4: confirmed closure without merge releases the claim when no
        // build has unpublished edits. A clean worktree at the closed pull
        // request's head has none; the ticket is closed with it.
        (Tree::Committed, Pr::Closed | Pr::Landed)
        | (Tree::None | Tree::Abandoned, Pr::None | Pr::Landed | Pr::Closed) => None,
    }
}

/// Whether docket granted `index` a slot it is now using or about to use.
fn holds_grant(jobs: &BTreeMap<String, (State, Option<usize>, bool)>, id: &str) -> bool {
    jobs.get(id)
        .is_some_and(|(state, _, ungranted)| match state {
            State::Granted | State::Launching => true,
            State::Starting | State::Running => !ungranted,
            State::NotStartable | State::Waiting | State::Stopped | State::Paused | State::Done => {
                false
            }
        })
}

/// The exclusion property: no ticket holds a grant while another ticket
/// whose edits share a path has work in flight on the same target.
fn shared_path(
    bounds: &Bounds,
    sys: &Sys,
    jobs: &BTreeMap<String, (State, Option<usize>, bool)>,
) -> Option<String> {
    for (a, ticket) in bounds.tickets.iter().enumerate() {
        if !holds_grant(jobs, ticket.id) {
            continue;
        }
        for (b, other) in bounds.tickets.iter().enumerate() {
            if a == b || !ticket.overlaps(other) {
                continue;
            }
            if let Some(why) = in_flight(sys, jobs, bounds, b) {
                return Some(format!(
                    "{} holds a grant while {} {why}, and both edit {:?}",
                    ticket.id,
                    other.id,
                    ticket.shared_paths(other).collect::<Vec<_>>()
                ));
            }
        }
    }
    None
}

/// The redemption property: each redeemed line names the live reservation of
/// a job that was granted before the step, and no grant ID is issued twice.
fn bad_redemption(
    before: &BTreeMap<String, (State, Option<usize>, bool)>,
    history: &[WaitLine],
    asked: Option<usize>,
    taken: &Taken,
) -> Option<String> {
    let mut redeemed = BTreeSet::new();
    for line in &taken.lines {
        let id = line.admission.as_ref().map(|pin| pin.id);
        match line.event {
            Line::Redeemed => {
                let live = before
                    .get(&line.ticket)
                    .is_some_and(|(state, pin, _)| *state == State::Granted && *pin == id);
                if !live || !redeemed.insert(id) {
                    return Some(format!(
                        "{} redeemed grant {id:?} that was not its one live grant",
                        line.ticket
                    ));
                }
                // The launcher's own grant, not whichever grant is live now.
                if asked.is_some() && asked != id {
                    return Some(format!(
                        "a launcher holding grant {asked:?} for {} redeemed grant {id:?}",
                        line.ticket
                    ));
                }
            }
            Line::Granted => {
                if id.is_some_and(|id| {
                    history
                        .iter()
                        .any(|old| old.admission.as_ref().is_some_and(|pin| pin.id == id))
                }) {
                    return Some(format!("{} was granted a reused ID {id:?}", line.ticket));
                }
            }
            Line::Startable
            | Line::Waiting
            | Line::Started
            | Line::Freed
            | Line::Lapsed
            | Line::Left
            | Line::Seen
            | Line::Collision
            | Line::Revoked
            | Line::LaunchFailed
            | Line::OwnerPaused => {}
        }
    }
    None
}

fn words(bounds: &Bounds, step: Step) -> String {
    let id = |index: usize| bounds.tickets[index].id;
    match step {
        Step::Tick => "5 minutes pass".to_owned(),
        Step::Read(Reader::Window) => "the window's slot poll takes the lock and ranks".to_owned(),
        Step::Read(Reader::Coordinator) => {
            "the coordinator runs docket capacity (Git and forge read, then the lock)".to_owned()
        }
        Step::Prepare => {
            "a slow docket capacity reads Git and the forge, not yet the lock".to_owned()
        }
        Step::ReadPrepared => {
            "the slow docket capacity takes the lock and ranks on its older evidence".to_owned()
        }
        Step::Learn(t) => format!("a launcher for {} reads its live grant ID", id(t)),
        Step::Redeem(t) => format!("a launcher runs docket slot redeem {} new <that ID>", id(t)),
        Step::LaunchFailed(t) => {
            format!(
                "the launcher proves no start and runs docket slot launch-failed {}",
                id(t)
            )
        }
        Step::Open(t) => format!(
            "the launcher opens {}'s terminal, labelled with its launch, working",
            id(t)
        ),
        Step::Edit(t) => format!("{}'s build edits its files", id(t)),
        Step::Commit(t) => format!("{}'s build commits", id(t)),
        Step::TurnEnds(t) => format!("{}'s working turn ends", id(t)),
        Step::Close(t) => format!("{}'s terminal closes", id(t)),
        Step::Publish(t) => format!("{}'s pull request opens at its commit", id(t)),
        Step::Merge(t) => format!("{}'s pull request merges", id(t)),
        Step::Land(t) => format!(
            "a fetch moves the target tip past {}'s merge; the ticket closes",
            id(t)
        ),
        Step::CloseUnmerged(t) => format!(
            "{}'s pull request closes unmerged; the ticket closes",
            id(t)
        ),
        Step::Retire(t) => format!(
            "dispatch retires {}'s worktree after its pull request",
            id(t)
        ),
        Step::Discard(t) => format!(
            "dispatch retires {}'s worktree without a pull request",
            id(t)
        ),
        Step::Forge(true) => "the forge answers again".to_owned(),
        Step::Forge(false) => "the forge stops answering gh pr list".to_owned(),
    }
}

/// The steps to a state, in the code's words, with what each read logged.
fn story(bounds: &Bounds, path: &[Step]) -> String {
    let mut sys = bounds.start();
    let mut story = String::new();
    for (number, step) in path.iter().enumerate() {
        let lines = sys.lines();
        let (next, taken) = take(bounds, &sys, &lines, *step);
        writeln!(
            story,
            "{}. {}",
            number.saturating_add(1),
            words(bounds, *step)
        )
        .unwrap();
        let logged: Vec<String> = taken
            .lines
            .iter()
            .filter(|line| line.event != Line::Collision || line.collision.is_some())
            .map(|line| {
                let verdict = line
                    .collision
                    .as_ref()
                    .map_or_else(String::new, |c| format!(" ({})", verdict_words(&c.verdict)));
                let grant = line
                    .admission
                    .as_ref()
                    .map_or_else(String::new, |pin| format!(" #{}", pin.id));
                format!("{:?} {}{grant}{verdict}", line.event, line.ticket)
            })
            .collect();
        if !logged.is_empty() {
            writeln!(story, "   logs: {}", logged.join(", ")).unwrap();
        }
        if let Some(refusal) = taken.refusal {
            writeln!(story, "   refused: {refusal:?}").unwrap();
        }
        sys = next;
    }
    story
}

fn verdict_words(verdict: &collision::CollisionVerdict) -> String {
    match verdict {
        collision::CollisionVerdict::Clear => "clear".to_owned(),
        collision::CollisionVerdict::ExactOverlap { blockers, .. } => format!(
            "overlaps {}",
            blockers
                .iter()
                .map(|b| b.source.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        collision::CollisionVerdict::UnknownFootprint { candidate, .. } => {
            format!("unknown footprint, candidate unknown: {candidate}")
        }
        collision::CollisionVerdict::UnavailableRoster { missing } => {
            format!("roster unavailable: {missing:?}")
        }
    }
}

/// Milestones a search must reach, so a pass is not vacuous.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Reached {
    /// Two tickets that share no path hold grants at once.
    DisjointTogether,
    /// The second of two overlapping tickets is granted after the first's
    /// pull request reached the target tip.
    GrantAfterLanding,
    /// The same after the first's work was discarded.
    GrantAfterDiscard,
    /// A second redeem of one grant was refused.
    SecondRedeemRefused,
    /// A launcher proved no start and the claim went back to waiting.
    LaunchFailedAccepted,
    /// A launcher reported failure after the build left edits and was refused.
    LateLaunchFailedRefused,
    /// A ticket with an unknown footprint holds a grant.
    UnknownGranted,
}

#[derive(Debug, Default)]
struct Found {
    states: usize,
    steps: usize,
    audited: usize,
    cut_short: bool,
    shared_path: Option<String>,
    redemption: Option<String>,
    projection: Option<String>,
    reached: BTreeMap<Reached, String>,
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

fn reached(
    bounds: &Bounds,
    sys: &Sys,
    jobs: &BTreeMap<String, (State, Option<usize>, bool)>,
    step: Step,
    taken: &Taken,
) -> Vec<Reached> {
    let mut found = Vec::new();
    let granted: Vec<&Ticket> = bounds
        .tickets
        .iter()
        .filter(|t| holds_grant(jobs, t.id))
        .collect();
    if granted
        .iter()
        .any(|a| granted.iter().any(|b| a.id != b.id && !a.overlaps(b)))
    {
        found.push(Reached::DisjointTogether);
    }
    for line in taken.lines.iter().filter(|l| l.event == Line::Granted) {
        let Some(index) = bounds.tickets.iter().position(|t| t.id == line.ticket) else {
            continue;
        };
        let ticket = &bounds.tickets[index];
        if ticket.declares.is_none() {
            found.push(Reached::UnknownGranted);
        }
        for (other, tk) in sys.world.tickets.iter().enumerate() {
            if other == index || !ticket.overlaps(&bounds.tickets[other]) || tk.opened == 0 {
                continue;
            }
            if tk.pr == Pr::Landed {
                found.push(Reached::GrantAfterLanding);
            }
            if tk.tree == Tree::Abandoned {
                found.push(Reached::GrantAfterDiscard);
            }
        }
    }
    match step {
        Step::Redeem(_) if taken.refusal == Some(Refusal::NoRedemption) => {
            found.push(Reached::SecondRedeemRefused);
        }
        Step::LaunchFailed(_) if taken.lines.iter().any(|l| l.event == Line::LaunchFailed) => {
            found.push(Reached::LaunchFailedAccepted);
        }
        Step::LaunchFailed(_) if taken.refusal == Some(Refusal::LaunchWorktreeUnresolved) => {
            found.push(Reached::LateLaunchFailedRefused);
        }
        Step::Tick
        | Step::Read(_)
        | Step::Prepare
        | Step::ReadPrepared
        | Step::Learn(_)
        | Step::Redeem(_)
        | Step::LaunchFailed(_)
        | Step::Open(_)
        | Step::Edit(_)
        | Step::Commit(_)
        | Step::TurnEnds(_)
        | Step::Close(_)
        | Step::Publish(_)
        | Step::Merge(_)
        | Step::Land(_)
        | Step::CloseUnmerged(_)
        | Step::Retire(_)
        | Step::Discard(_)
        | Step::Forge(_) => {}
    }
    found
}

/// Two histories with one key must act alike: every step logs the same
/// lines and lands on the same key.
fn audit(bounds: &Bounds, merged: &Sys, kept: &Sys) -> Option<String> {
    let (merged_lines, kept_lines) = (merged.lines(), kept.lines());
    let (merged_jobs, kept_jobs) = (jobs(&merged_lines), jobs(&kept_lines));
    let (merged_ids, kept_ids) = (
        ids(&merged.world, &merged_jobs),
        ids(&kept.world, &kept_jobs),
    );
    steps(bounds, merged, &merged_jobs)
        .into_iter()
        .find_map(|step| {
            let (a, taken_a) = take(bounds, merged, &merged_lines, step);
            let (b, taken_b) = take(bounds, kept, &kept_lines, step);
            let (out_a, out_b) = (outcome(&merged_ids, &taken_a), outcome(&kept_ids, &taken_b));
            (out_a != out_b || key(bounds, &a, &a.lines()) != key(bounds, &b, &b.lines()))
                .then(|| format!("after \"{}\": {out_a} | {out_b}", words(bounds, step)))
        })
}

/// The grant ID a redeem step's launcher holds.
fn asked(sys: &Sys, step: Step) -> Option<usize> {
    match step {
        Step::Redeem(index) => sys.world.tickets[index].known,
        Step::Tick
        | Step::Read(_)
        | Step::Prepare
        | Step::ReadPrepared
        | Step::Learn(_)
        | Step::LaunchFailed(_)
        | Step::Open(_)
        | Step::Edit(_)
        | Step::Commit(_)
        | Step::TurnEnds(_)
        | Step::Close(_)
        | Step::Publish(_)
        | Step::Merge(_)
        | Step::Land(_)
        | Step::CloseUnmerged(_)
        | Step::Retire(_)
        | Step::Discard(_)
        | Step::Forge(_) => None,
    }
}

/// Breadth first over every order of steps, so each path reported is a
/// shortest one.
fn search(bounds: &Bounds) -> Found {
    let mut found = Found::default();
    let start = bounds.start();
    let mut seen: HashMap<String, usize> = HashMap::from([(key(bounds, &start, &[]), 0)]);
    let mut kept = vec![start];
    let mut from: Vec<Option<(usize, Step)>> = vec![None];
    let mut queue = VecDeque::from([0_usize]);
    let mut merges = 0_usize;
    while let Some(index) = queue.pop_front() {
        if kept.len() > bounds.limit {
            found.cut_short = true;
            break;
        }
        // The first violation is the shortest; the rest of the search adds nothing.
        if found.shared_path.is_some() || found.redemption.is_some() {
            break;
        }
        let sys = kept[index].clone();
        let lines = sys.lines();
        let before = jobs(&lines);
        if index > 0 && index.is_multiple_of(20_000) {
            writeln!(
                std::io::stderr(),
                "collision model: {index} of {} states expanded, {} lines deep",
                kept.len(),
                lines.len()
            )
            .unwrap();
        }
        for step in steps(bounds, &sys, &before) {
            found.steps = found.steps.saturating_add(1);
            let (next, taken) = take(bounds, &sys, &lines, step);
            let told =
                |what: String| format!("{what}\n{}", story(bounds, &path(&from, index, step)));
            if found.redemption.is_none()
                && let Some(bad) = bad_redemption(&before, &lines, asked(&sys, step), &taken)
            {
                found.redemption = Some(told(bad));
            }
            let next_lines = next.lines();
            let after = jobs(&next_lines);
            for milestone in reached(bounds, &next, &after, step, &taken) {
                found
                    .reached
                    .entry(milestone)
                    .or_insert_with(|| told(format!("{milestone:?}")));
            }
            let next_key = key(bounds, &next, &next_lines);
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
            if found.shared_path.is_none()
                && let Some(both) = shared_path(bounds, &next, &after)
            {
                found.shared_path = Some(told(both));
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
        "collision model: {} states, {} steps, {} merges audited, reached {:?}",
        found.states,
        found.steps,
        found.audited,
        found.reached.keys().collect::<Vec<_>>()
    )
    .unwrap();
    found
}

const RECORD: &str = "tickets/docket-1.md";
const SHARED: &[&str] = &["shared.rs", RECORD];
const A: Ticket = Ticket {
    id: "docket-1",
    declares: Some(SHARED),
    edits: SHARED,
};
const B: Ticket = Ticket {
    id: "docket-2",
    declares: Some(SHARED),
    edits: SHARED,
};
const C: Ticket = Ticket {
    id: "docket-3",
    declares: Some(&["other.rs", RECORD]),
    edits: &["other.rs", RECORD],
};
/// Prose-only Touches; the build really edits the shared file.
const U: Ticket = Ticket {
    id: "docket-3",
    declares: None,
    edits: SHARED,
};

/// Two tickets declaring one shared file, two free slots.
const PAIR: Bounds = Bounds {
    total: 2,
    tickets: &[A, B],
    allows: &[Allow::Discard, Allow::Failures],
    rich: 3,
    audit_every: 25,
    limit: 800_000,
};

/// Search `bounds` to the end and require both properties and every
/// milestone in `must`. Pinned counts catch a change in what is reached.
fn checked(bounds: &Bounds, must: &[Reached], states: usize, steps: usize) -> Found {
    let found = search(bounds);
    if let Some(both) = &found.shared_path {
        panic!("a grant shares a path with work in flight:\n{both}");
    }
    if let Some(bad) = &found.redemption {
        panic!("a grant was redeemed twice or out of turn:\n{bad}");
    }
    assert!(!found.cut_short, "the search stopped at its state limit");
    assert_eq!(
        found.projection, None,
        "the projection merges histories that act differently: fix key"
    );
    assert!(found.audited > 0, "no merge was audited");
    for milestone in must {
        assert!(
            found.reached.contains_key(milestone),
            "never reached {milestone:?}: the check is vacuous"
        );
    }
    assert_eq!(
        (found.states, found.steps),
        (states, steps),
        "the search reached a different set of states"
    );
    found
}

fn exhaustive_enabled() -> bool {
    std::env::var("DOCKET_COLLISION_EXHAUSTIVE").is_ok_and(|value| value == "1")
}

/// The gate's copy: no discards, no clock.
#[test]
fn two_tickets_one_shared_path_without_discards() {
    let bounds = Bounds {
        allows: &[Allow::Failures],
        audit_every: 5,
        ..PAIR
    };
    checked(
        &bounds,
        &[
            Reached::GrantAfterLanding,
            Reached::SecondRedeemRefused,
            Reached::LaunchFailedAccepted,
        ],
        2_642,
        12_547,
    );
}

#[test]
fn two_tickets_one_shared_path() {
    if !exhaustive_enabled() {
        return;
    }
    checked(
        &PAIR,
        &[
            Reached::GrantAfterLanding,
            Reached::GrantAfterDiscard,
            Reached::SecondRedeemRefused,
            Reached::LaunchFailedAccepted,
        ],
        7_063,
        32_515,
    );
}

/// A third ticket on another path may take the remaining slot. It only
/// builds; its own files and pull request are not modelled.
#[test]
fn a_disjoint_third_ticket_shares_the_machine() {
    if !exhaustive_enabled() {
        return;
    }
    let bounds = Bounds {
        tickets: &[A, B, C],
        allows: &[Allow::Discard, Allow::Failures],
        rich: 2,
        ..PAIR
    };
    checked(
        &bounds,
        &[Reached::DisjointTogether, Reached::GrantAfterLanding],
        410_204,
        2_718_835,
    );
}

/// A prose-only Touches whose build edits the shared file.
#[test]
fn an_unknown_footprint_serializes() {
    const UNKNOWN_FIRST: Ticket = Ticket { id: A.id, ..U };
    if !exhaustive_enabled() {
        return;
    }
    let bounds = Bounds {
        tickets: &[UNKNOWN_FIRST, B],
        ..PAIR
    };
    checked(
        &bounds,
        &[
            Reached::UnknownGranted,
            Reached::GrantAfterLanding,
            Reached::GrantAfterDiscard,
        ],
        8_691,
        39_861,
    );
}

#[test]
fn an_unknown_footprint_can_start_alone() {
    let bounds = Bounds {
        tickets: &[U],
        ..PAIR
    };
    let sys = bounds.start();
    let snapshot = evidence(&sys.world, sys.ticks, &[]);
    let reading = locked_read(&bounds, &sys, &[], &snapshot, true, None).unwrap();
    let [grant] = reading.granted.as_slice() else {
        panic!("expected one grant, got {:?}", reading.granted);
    };
    assert_eq!(grant.ticket, U.id);
    let pin = grant.admission.as_ref().unwrap();
    assert!(!pin.footprint.complete);

    let redeemed = locked_read(
        &bounds,
        &sys,
        &reading.lines,
        &snapshot,
        true,
        Some(Action::Redeem {
            ticket: U.id,
            job: JobKind::New,
            id: pin.id,
            as_self: false,
        }),
    )
    .unwrap();
    let admission = redeemed.admission.unwrap();
    assert_eq!(admission.action_refusal, None);
    assert_eq!(admission.launching[0].admission.as_ref(), Some(pin));
}

#[test]
fn a_records_pull_leaves_an_unknown_footprint_eligible() {
    const RECORDS: Ticket = Ticket {
        declares: Some(&[RECORD]),
        edits: &[RECORD],
        ..A
    };
    let bounds = Bounds {
        tickets: &[RECORDS, U],
        ..PAIR
    };
    let mut sys = bounds.start();
    sys.world.tickets[0].pr = Pr::Open;
    sys.world.tickets[0].tree = Tree::Committed;
    let snapshot = evidence(&sys.world, sys.ticks, &[]);
    let reading = locked_read(&bounds, &sys, &[], &snapshot, true, None).unwrap();
    let grant = reading
        .granted
        .iter()
        .find(|grant| grant.ticket == U.id)
        .unwrap();
    assert!(!grant.admission.as_ref().unwrap().footprint.complete);
}

#[test]
fn an_unknown_footprint_waits_behind_disjoint_work() {
    const KNOWN: Ticket = Ticket {
        id: "docket-1",
        ..C
    };
    let bounds = Bounds {
        tickets: &[KNOWN, U],
        ..PAIR
    };
    let mut sys = bounds.start();
    change(&mut sys.world, Step::Edit(0));
    let snapshot = evidence(&sys.world, sys.ticks, &[]);
    let reading = locked_read(&bounds, &sys, &[], &snapshot, true, None).unwrap();
    assert!(!reading.granted.iter().any(|grant| grant.ticket == U.id));
    let admission = reading.admission.unwrap();
    assert_eq!(admission.waits[0].ticket, U.id);
    assert!(matches!(
        &admission.waits[0].held_by,
        collision::CollisionVerdict::UnknownFootprint {
            candidate: true,
            blockers,
        } if blockers.iter().any(|blocker| blocker.source == KNOWN.id)
    ));
}

#[test]
fn an_unblocked_unknown_footprint_queues_when_there_is_no_capacity() {
    let bounds = Bounds {
        total: 0,
        tickets: &[U],
        ..PAIR
    };
    let sys = bounds.start();
    let snapshot = evidence(&sys.world, sys.ticks, &[]);
    let reading = locked_read(&bounds, &sys, &[], &snapshot, true, None).unwrap();
    assert_eq!(reading.granted.as_slice(), &[]);
    assert!(
        reading
            .admission
            .is_none_or(|admission| admission.waits.is_empty())
    );
    assert_eq!(reading.waiting[0].ticket, U.id);
}

#[test]
fn an_unknown_grant_blocks_a_disjoint_candidate_in_the_same_read() {
    const KNOWN: Ticket = Ticket {
        id: "docket-4",
        ..C
    };
    let bounds = Bounds {
        tickets: &[U, KNOWN],
        ..PAIR
    };
    let sys = bounds.start();
    let snapshot = evidence(&sys.world, sys.ticks, &[]);
    let reading = locked_read(&bounds, &sys, &[], &snapshot, true, None).unwrap();
    let [grant] = reading.granted.as_slice() else {
        panic!("expected one grant, got {:?}", reading.granted);
    };
    assert_eq!(grant.ticket, U.id);
    let admission = reading.admission.unwrap();
    assert_eq!(admission.waits[0].ticket, KNOWN.id);
    assert!(matches!(
        &admission.waits[0].held_by,
        collision::CollisionVerdict::UnknownFootprint {
            candidate: false,
            blockers,
        } if blockers.iter().any(|blocker| blocker.source == U.id)
    ));
}

/// `gh pr list` fails and recovers at any point.
#[test]
fn a_forge_outage_releases_nothing() {
    if !exhaustive_enabled() {
        return;
    }
    let bounds = Bounds {
        allows: &[Allow::Discard, Allow::Failures, Allow::Outage],
        ..PAIR
    };
    checked(&bounds, &[Reached::GrantAfterLanding], 23_926, 133_788);
}

/// One coordinator read Git and the forge, then waited for the lock while
/// everything else moved on.
#[test]
fn a_reader_with_older_evidence() {
    if !exhaustive_enabled() {
        return;
    }
    let bounds = Bounds {
        allows: &[Allow::Slow, Allow::Discard, Allow::Failures],
        ..PAIR
    };
    checked(&bounds, &[Reached::GrantAfterLanding], 160_283, 842_202);
}

/// A reader sees an old retire, but a later round starts, edits, and loses its terminal
/// before that reader ranks. The old absence must not release the new started claim.
#[test]
fn an_old_retire_cannot_release_a_newer_start() {
    let mut sys = PAIR.start();
    sys.world.tickets[0].tree = Tree::Abandoned;
    (sys, _) = take(&PAIR, &sys, &[], Step::Read(Reader::Coordinator));
    let old = evidence(&sys.world, sys.ticks, &sys.lines());
    sys.world.tickets[0].tree = Tree::None;
    for step in [
        Step::Learn(0),
        Step::Redeem(0),
        Step::Open(0),
        Step::Edit(0),
        Step::Read(Reader::Coordinator),
        Step::TurnEnds(0),
        Step::Close(0),
    ] {
        (sys, _) = take(&PAIR, &sys, &sys.lines(), step);
    }
    let lines = sys.lines();
    assert!(
        lines
            .iter()
            .any(|line| line.ticket == A.id && line.event == Line::Started)
    );
    let reading = locked_read(&PAIR, &sys, &lines, &old, true, None).unwrap();
    assert!(!reading.granted.iter().any(|grant| grant.ticket == B.id));
    let admission = reading.admission.unwrap();
    assert_eq!(admission.waits[0].ticket, B.id);
    assert!(matches!(
        &admission.waits[0].held_by,
        collision::CollisionVerdict::ExactOverlap { blockers, .. } if blockers.iter().any(|blocker| blocker.source == A.id)
    ));
}

#[test]
fn withdrawing_a_finishing_grant_releases_only_its_reservation() {
    let mut sys = PAIR.start();
    for step in [
        Step::Read(Reader::Coordinator),
        Step::Learn(0),
        Step::Redeem(0),
        Step::Open(0),
        Step::Read(Reader::Coordinator),
        Step::TurnEnds(0),
    ] {
        (sys, _) = take(&PAIR, &sys, &sys.lines(), step);
    }
    let mut history = sys.lines();
    let snapshot = evidence(&sys.world, sys.ticks, &history);
    let ticket = A.id;
    let job = JobKind::FixRound;
    let asked = locked_read(
        &PAIR,
        &sys,
        &history,
        &snapshot,
        true,
        Some(Action::Ask { ticket, job }),
    )
    .unwrap();
    let [grant] = asked.granted.as_slice() else {
        panic!("expected only the finishing grant: {:?}", asked.granted);
    };
    assert_eq!(grant.ticket, ticket);
    assert!(grant.admission.is_some());
    history.extend(asked.lines);
    let started = replay(&history)
        .records
        .remove(ticket)
        .unwrap()
        .started_claims;
    assert!(!started.is_empty());

    // The prior build may already have edited, but Git has not seen it yet.
    change(&mut sys.world, Step::Edit(0));
    let withdrawn = locked_read(
        &PAIR,
        &sys,
        &history,
        &snapshot,
        true,
        Some(Action::Withdraw { ticket, job }),
    )
    .unwrap();
    assert!(
        withdrawn
            .lines
            .iter()
            .any(|line| line.ticket == ticket && line.withdrawn)
    );
    assert_eq!(withdrawn.granted.as_slice(), &[]);
    assert_eq!(withdrawn.free, PAIR.total);
    history.extend(withdrawn.lines);

    let replayed = replay(&history).records.remove(ticket).unwrap();
    assert!(replayed.reservation.is_none());
    assert_eq!(replayed.started_claims, started);
    let next = locked_read(&PAIR, &sys, &history, &snapshot, true, None).unwrap();
    assert_eq!(next.granted.as_slice(), &[]);
}

/// Grants lapse and rosters age.
#[test]
fn grants_lapse_and_rosters_age() {
    if !exhaustive_enabled() {
        return;
    }
    let bounds = Bounds {
        allows: &[Allow::Clock, Allow::Discard, Allow::Failures],
        ..PAIR
    };
    checked(&bounds, &[Reached::GrantAfterLanding], 88_575, 584_707);
}

/// A launcher reports `launch-failed` after its terminal ran, edited and
/// closed with no read in between. Refusal keeps the claim visible even to
/// a reader whose Git evidence predates the edits.
#[test]
fn a_late_launch_failure_needs_fresh_evidence() {
    if !exhaustive_enabled() {
        return;
    }
    let fresh = Bounds {
        allows: &[Allow::LateFailures],
        ..PAIR
    };
    let reached = [
        Reached::LaunchFailedAccepted,
        Reached::LateLaunchFailedRefused,
    ];
    checked(&fresh, &reached, 4_737, 27_719);
    let slow = Bounds {
        allows: &[Allow::Slow, Allow::LateFailures],
        ..PAIR
    };
    checked(&slow, &reached, 108_397, 719_981);
}
