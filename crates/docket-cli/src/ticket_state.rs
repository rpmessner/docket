mod blocked;
mod pulls;
pub(super) mod remote_home;
mod triage;
pub(super) use triage::remote_triage;

use crate::{CliError, output, slots::preview};
use docket_core::{
    Decision, Repository, Status, Ticket,
    capacity::Limits,
    column::{Column, Move},
    coordinator::Config,
    doc::{LoopRecord, read_loop_in},
    herdr::{self, Snapshot},
    pickup::{Hold, HoldKind},
    question::{Kind, Question, QuestionDisplay, Questions},
    slots::{
        collision::CollisionVerdict,
        history::{Event, History, WaitLine},
        reading::{Reading, collision_waits},
    },
    steps::{OwnerStep, Steps},
    ticket_state::{
        self as state, Answer, Build, Cause, Facts, Herdr, Slot, Stage, State, TicketRecord, Turn,
        Unreadable, Wait, slot_line,
    },
};
use jiff::Timestamp;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct Row<'a> {
    id: &'a str,
    title: &'a str,
    backlog: bool,
    column: Column,
    #[serde(flatten)]
    answer: Answer<'a>,
    age_seconds: Option<i64>,
}

#[derive(Serialize)]
struct Project<'a> {
    root: &'a Path,
    #[serde(skip)]
    repo: Option<&'a Repository>,
    tickets: Vec<Row<'a>>,
    github: Observation,
    warnings: &'a [String],
    error: Option<&'a str>,
}

#[derive(Serialize)]
struct Observation {
    status: &'static str,
    last_observed_at: Option<Timestamp>,
    age_seconds: Option<i64>,
}

#[derive(Serialize)]
struct Report<'a> {
    observed_at: Timestamp,
    herdr: Observation,
    slot_history_error: Option<String>,
    slot_order: &'static str,
    projects: Vec<Project<'a>>,
    blocked: blocked::Lane<'a>,
    #[serde(skip)]
    triage: Option<docket_core::remote::TriagePage>,
}

struct Records {
    repo: Repository,
    main: PathBuf,
    holds: BTreeMap<String, Hold>,
    questions: Vec<Question>,
    unreadable_questions: BTreeSet<String>,
    all_questions_unreadable: bool,
    steps: Vec<OwnerStep>,
    loops: BTreeMap<String, LoopRecord>,
    warnings: Vec<String>,
}

fn is_work_question(q: &Question) -> bool {
    q.header.pull.is_none()
        && (q.header.kind != Kind::Confirm
            || !q
                .evidence
                .iter()
                .any(|item| docket_core::forge::contains_pull_url(item)))
}

impl Records {
    fn read(root: &Path, roots: &[PathBuf]) -> Result<Self, CliError> {
        let repo = Repository::load_with(root, Some(roots))?;
        let main = Repository::main_checkout(root)?;
        let holds = repo.observed_holds(roots);
        let mut warnings = Vec::new();
        let (questions, unreadable_questions, all_questions_unreadable, steps) =
            if main.join("docket.toml").try_exists()? {
                let (questions, unreadable, failed) =
                    match Questions::open(&main).and_then(|store| store.read_for_display()) {
                        Ok(QuestionDisplay {
                            questions,
                            unreadable,
                        }) => {
                            warnings.extend(
                                unreadable
                                    .iter()
                                    .map(|row| format!("Cannot read question {}", row.id)),
                            );
                            (
                                questions.into_iter().filter(is_work_question).collect(),
                                unreadable
                                    .into_iter()
                                    .filter_map(|row| row.ticket)
                                    .collect(),
                                false,
                            )
                        }
                        Err(error) => {
                            warnings.push(error.to_string());
                            (Vec::new(), BTreeSet::new(), true)
                        }
                    };
                let steps = match Steps::open(&main).and_then(|store| store.read_for_display()) {
                    Ok(display) => {
                        warnings.extend(
                            display
                                .unreadable
                                .iter()
                                .map(|id| format!("Cannot read step {id}")),
                        );
                        display.steps
                    }
                    Err(error) => {
                        warnings.push(error.to_string());
                        Vec::new()
                    }
                };
                (questions, unreadable, failed, steps)
            } else {
                (Vec::new(), BTreeSet::new(), false, Vec::new())
            };
        let loops = repo
            .list(None, None)
            .into_iter()
            .filter(|ticket| ticket.status() != Status::Closed && !ticket.is_backlogged())
            .filter_map(|ticket| {
                read_loop_in(&main, &ticket.id)
                    .into_iter()
                    .next()
                    .filter(|record| !record.abandoned())
                    .map(|record| (ticket.id.clone(), record))
            })
            .collect();
        Ok(Self {
            repo,
            main,
            holds,
            questions,
            unreadable_questions,
            all_questions_unreadable,
            steps,
            loops,
            warnings,
        })
    }

    fn build(&self, id: &str) -> Option<(&str, &LoopRecord)> {
        if let Some((primary, record)) = self.loops.get_key_value(id) {
            return Some((primary.as_str(), record));
        }
        let mut groups = self
            .loops
            .iter()
            .filter(|(_, record)| record.tickets().iter().any(|member| member == id));
        let (primary, record) = groups.next()?;
        // Two saved loops both naming this member do not identify its current one.
        groups
            .next()
            .is_none()
            .then_some((primary.as_str(), record))
    }

    fn unreadable(&self, ticket: &Ticket) -> Option<Unreadable> {
        if self.repo.unreadable_hold(&ticket.id) {
            Some(Unreadable::Hold)
        } else if self.all_questions_unreadable || self.unreadable_questions.contains(&ticket.id) {
            Some(Unreadable::Question)
        } else {
            None
        }
    }

    fn pull_holds(&self) -> BTreeSet<&str> {
        self.holds
            .values()
            .filter(|hold| matches!(hold.kind(), Some(HoldKind::Pull)))
            .map(|hold| hold.waits_on.as_str())
            .collect()
    }

    fn recorded_wait<'a>(&'a self, ticket: &'a Ticket) -> Option<Wait<'a>> {
        self.hold_wait(ticket)
            .or_else(|| self.ask_waits(ticket).next())
    }

    fn hold_wait(&self, ticket: &Ticket) -> Option<Wait<'_>> {
        let hold = self.holds.get(&ticket.id)?;
        let target = hold.waits_on.as_str();
        let cause = match hold.kind()? {
            HoldKind::Ticket => Cause::Ticket { id: target },
            HoldKind::Until(at) => Cause::Date { at },
            HoldKind::Machine(name) => Cause::Machine { name },
            HoldKind::Ask if target.contains("-q-") => Cause::Question { id: target },
            HoldKind::Ask => Cause::Step { id: target },
            HoldKind::Owner | HoldKind::Instruction => Cause::Owner,
            HoldKind::Pull => return None,
            HoldKind::Condition(_) | HoldKind::Rescope | HoldKind::ParkedRepo(_) => Cause::Other,
        };
        Some(Wait {
            explanation: hold.instruction(),
            cause,
            since: hold.at.parse().into_iter().next(),
        })
    }

    fn ask_waits<'a>(&'a self, ticket: &'a Ticket) -> impl Iterator<Item = Wait<'a>> {
        let steps = self.steps.iter().filter(|s| {
            s.state == docket_core::steps::State::Open && s.ticket.as_ref() == Some(&ticket.id)
        });
        let mut questions = self
            .questions
            .iter()
            .filter(|q| {
                q.header.status == docket_core::question::State::Open
                    && q.header.ticket.as_ref() == Some(&ticket.id)
            })
            .peekable();
        let set_aside = if questions.peek().is_none() {
            self.questions.iter().find(|q| {
                q.header.kind == Kind::Design
                    && q.header.ticket.as_ref() == Some(&ticket.id)
                    && q.header.status == docket_core::question::State::SetAside
                    && !self
                        .questions
                        .iter()
                        .any(|row| row.header.supersedes.as_ref() == Some(&q.header.id))
            })
        } else {
            None
        };
        steps
            .map(|step| Wait {
                explanation: &step.instruction,
                cause: Cause::Step { id: &step.id },
                since: step.created.parse().into_iter().next(),
            })
            .chain(questions.chain(set_aside).map(question_wait))
    }

    fn blockers<'a>(
        &'a self,
        ticket: &'a Ticket,
        slot: &'a Slots<'a>,
        live: Option<&BTreeMap<String, Build>>,
    ) -> impl Iterator<Item = Wait<'a>> {
        let dependencies = ticket
            .blocked_by
            .iter()
            .filter(|id| !self.repo.blocker_closed(ticket, id));
        let collisions = slot.collisions.get(ticket.id.as_str()).and_then(|verdict| {
            if let CollisionVerdict::ExactOverlap { blockers, .. } = verdict {
                Some(blockers)
            } else {
                None
            }
        });
        dependencies
            .map(|id| Wait {
                explanation: "Waiting for another ticket",
                cause: Cause::Ticket { id },
                since: None,
            })
            .chain(
                collisions
                    .into_iter()
                    .flatten()
                    .filter(move |blocker| {
                        live.and_then(|live| live.get(&blocker.source))
                            .is_some_and(|build| build.turn == Turn::Working)
                    })
                    .map(|blocker| Wait {
                        explanation: "Same files as a running build",
                        cause: Cause::Ticket {
                            id: &blocker.source,
                        },
                        since: None,
                    }),
            )
    }

    fn rows<'a>(
        &'a self,
        slots: &'a Slots<'a>,
        live: &'a BTreeMap<String, Build>,
        herdr: &Observation,
        github: &pulls::Current<'a>,
        now: Timestamp,
    ) -> Vec<Row<'a>> {
        if self.repo.board_active() {
            return self
                .repo
                .list(None, None)
                .into_iter()
                .filter(|ticket| ticket.on_board())
                .map(|ticket| {
                    let moved = ticket.column_move();
                    let column = ticket.column();
                    let deck =
                        (column == Column::Ready).then(|| match slots.line.get(&ticket.id) {
                            Some(Slot::Granted { .. }) => state::Deck::Starting,
                            Some(Slot::Queued { place, .. }) => {
                                state::Deck::Queued { place: *place }
                            }
                            _ => state::Deck::Unranked,
                        });
                    let answer = Answer {
                        state: None,
                        reason: moved.and_then(Move::public_reason),
                        cause: moved.and_then(Move::pull).map(|url| Cause::Pull { url }),
                        started_at: moved.map(Move::at),
                        round: None,
                        conflict: false,
                        deck,
                    };
                    Row {
                        id: &ticket.id,
                        title: &ticket.title,
                        backlog: column == Column::Backlog,
                        column,
                        age_seconds: answer.age_seconds(now),
                        answer,
                    }
                })
                .collect();
        }
        let mut rows: Vec<_> = self
            .repo
            .list(None, None)
            .into_iter()
            .filter(|t| t.status() != Status::Closed)
            .map(|ticket| {
                let build = self.build(&ticket.id);
                let record = build.map(|(_, record)| record);
                let primary = build.map_or(ticket.id.as_str(), |(primary, _)| primary);
                let released_at = self
                    .repo
                    .prefix()
                    .and_then(|prefix| slots.released_at(prefix, primary));
                let stage = record
                    .and_then(LoopRecord::current_stage)
                    .map(|(name, _)| Stage::recorded(name));
                let stage_at = record.and_then(|record| {
                    record
                        .stage_in_round_at()
                        .or_else(|| record.round_brief_at(&self.main))
                });
                let pull_hold = self
                    .holds
                    .get(&ticket.id)
                    .filter(|hold| matches!(hold.kind(), Some(HoldKind::Pull)))
                    .map(|hold| hold.waits_on.as_str());
                let (pull, pull_as_of) = github.facts(&ticket.id, pull_hold);
                let facts = Facts {
                    ticket: match ticket.status() {
                        Status::Deferred => TicketRecord::Backlog,
                        Status::InProgress => TicketRecord::Claimed {
                            at: record.and_then(LoopRecord::claimed_at),
                        },
                        Status::Open => TicketRecord::Open,
                        Status::Closed => TicketRecord::Closed {
                            day: ticket.closed.as_deref(),
                        },
                    },
                    unreadable: self.unreadable(ticket),
                    herdr: match (herdr.status, herdr.last_observed_at) {
                        ("fresh", _) => Herdr::Fresh(live.get(&ticket.id).copied()),
                        ("last", Some(observed_at)) => Herdr::Last {
                            build: live.get(&ticket.id).copied(),
                            observed_at,
                        },
                        _ => Herdr::Unavailable,
                    },
                    wait: self.recorded_wait(ticket),
                    stage,
                    stage_at,
                    round: record.and_then(LoopRecord::round),
                    last_activity_at: record.and_then(LoopRecord::last_activity_at),
                    report_at: record.and_then(|r| r.report_at(&self.main)),
                    // A later build stage supersedes the preceding round's release.
                    released_at: released_at
                        .filter(|at| stage_at.is_none_or(|stage_at| *at >= stage_at)),
                    approved: matches!(ticket.decision(), Decision::Go(_)),
                    blocker: self
                        .blockers(ticket, slots, (herdr.status == "fresh").then_some(live))
                        .next(),
                    pending_gate_at: record.and_then(LoopRecord::pending_gate_at),
                    pull,
                    pull_as_of,
                    slot: slots.line.get(&ticket.id).copied().unwrap_or_default(),
                };
                let answer = state::decide(&facts, now);
                Row {
                    id: &ticket.id,
                    title: &ticket.title,
                    backlog: ticket.is_backlogged(),
                    column: ticket.column(),
                    age_seconds: answer.age_seconds(now),
                    answer,
                }
            })
            .collect();
        rows.sort_by_key(|row| (row.answer.deck, row.answer.deck.and(row.answer.started_at)));
        rows
    }
}

fn question_wait(q: &Question) -> Wait<'_> {
    Wait {
        explanation: &q.header.title,
        cause: Cause::Question { id: &q.header.id },
        since: q.header.created.parse().into_iter().next(),
    }
}

struct Slots<'a> {
    runs: BTreeMap<(&'a str, &'a str), Run>,
    collisions: BTreeMap<&'a str, &'a CollisionVerdict>,
    line: BTreeMap<String, Slot>,
}

#[derive(Clone, Copy)]
enum Run {
    Started,
    Released(Timestamp),
}

impl<'a> Slots<'a> {
    fn read(history: &'a [WaitLine], ranked: Option<&'a Reading>) -> Self {
        let mut runs = BTreeMap::new();
        for line in history {
            let key = (line.project.as_str(), line.ticket.as_str());
            if line.event == Event::Started {
                runs.insert(key, Run::Started);
            } else if line.event == Event::Freed
                && !line.withdrawn
                && matches!(runs.get(&key), Some(Run::Started))
            {
                runs.insert(key, Run::Released(line.at));
            }
        }
        let collisions = ranked.map_or_else(
            || collision_waits(history),
            |r| {
                r.admission
                    .iter()
                    .flat_map(|a| &a.waits)
                    .map(|wait| (wait.ticket.as_str(), &wait.held_by))
                    .collect()
            },
        );
        Self {
            runs,
            collisions,
            line: ranked.map_or_else(BTreeMap::new, |r| slot_line::project(r, history)),
        }
    }

    fn released_at(&self, project: &str, id: &str) -> Option<Timestamp> {
        match self.runs.get(&(project, id))? {
            Run::Released(at) => Some(*at),
            Run::Started => None,
        }
    }
}

fn observe(
    records: &[Result<Records, CliError>],
) -> io::Result<(Snapshot, BTreeMap<String, Build>)> {
    let mut seen = herdr::snapshot()?;
    for r in records.iter().flatten() {
        seen.observe_repo(&r.repo);
    }
    seen.inspect_live_usage_limits(
        records
            .iter()
            .flatten()
            .flat_map(|r| r.repo.list(None, None))
            .filter(|t| t.status() != Status::Closed)
            .map(|t| t.id.as_str()),
    );
    let stopped = recorded_stops(&seen, records);
    let mut builds: BTreeMap<_, _> = seen
        .ticket_terminals()
        .into_iter()
        .map(|(id, build)| (id, Build::from(&build)))
        .collect();
    for (id, turn) in stopped {
        builds.entry(id).or_insert_with(|| Build::from(turn));
    }
    Ok((seen, builds))
}

fn recorded_stops(
    seen: &Snapshot,
    records: &[Result<Records, CliError>],
) -> BTreeMap<String, herdr::RecordedStop> {
    let candidates = records
        .iter()
        .flatten()
        .flat_map(|r| {
            r.repo
                .list(None, None)
                .into_iter()
                .map(move |ticket| (r, ticket))
        })
        .filter(|(_, ticket)| ticket.status() != Status::Closed && !ticket.is_backlogged())
        .filter_map(|(r, ticket)| {
            let (_, record) = r.build(&ticket.id)?;
            (!record.retired()).then_some(())?;
            Some((ticket.id.as_str(), record.current_build_terminal()?))
        });
    seen.recorded_stops(candidates)
}

fn roots(config: &Config) -> Vec<PathBuf> {
    config
        .repos
        .iter()
        .cloned()
        .map(docket_platform::expand_home)
        .collect()
}

pub(super) fn run(all: bool, json: bool) -> Result<(), CliError> {
    let config = Config::read()?;
    let selected = if all {
        roots(&config)
    } else {
        vec![Repository::main_checkout(&env::current_dir()?)?]
    };
    Readers::default().report(&config, &selected, json, |report, _| {
        if json {
            output::json(report)
        } else {
            human(report, io::stdout().lock())
        }
        .map_err(CliError::Stdout)
    })
}

pub(super) fn stalled(
    repo: &Repository,
    config: &Config,
    scope: Option<&str>,
) -> Result<(), CliError> {
    if config.is_parked(&repo.root) {
        return writeln!(io::stdout().lock(), "0 stuck").map_err(CliError::Stdout);
    }
    let main = Repository::main_checkout(&repo.root)?;
    Readers::default().report(config, &[main], false, |report, snapshot| {
        let owns = output::queue_filter(repo, scope, snapshot)?;
        human_stalled(
            report,
            &|id| owns(id) && repo.pause_for(id).is_none(),
            io::stdout().lock(),
        )
        .map_err(CliError::Stdout)
    })
}

fn start_order(
    input: Option<preview::Input<'_>>,
    records: &[Result<Records, CliError>],
    indexes: &BTreeMap<PathBuf, pulls::Index>,
) -> Option<Reading> {
    let input = input?;
    if indexes
        .values()
        .any(|index| matches!(index, pulls::Index::Unavailable))
    {
        return None;
    }
    let anchor = &records
        .iter()
        .flatten()
        .find(|r| r.repo.prefix().is_some())?
        .repo;
    let machine = crate::slots::Machine::load(anchor, input.config)
        .into_iter()
        .next()?;
    preview::read(&machine, anchor, input, &|root| {
        indexes
            .get(root)
            .map_or_else(Default::default, pulls::Index::slot_pulls)
    })
    .into_iter()
    .next()
}

fn read_records(
    config: &Config,
    selected: &[PathBuf],
    with_blocked: bool,
) -> (Vec<PathBuf>, Vec<Result<Records, CliError>>) {
    let mut roots = roots(config);
    if with_blocked {
        for root in selected {
            if !roots.contains(root) {
                roots.push(root.clone());
            }
        }
    }
    let paths: Vec<_> = selected
        .iter()
        .chain(
            roots
                .iter()
                .filter(|path| with_blocked && !selected.contains(path)),
        )
        .cloned()
        .collect();
    let records = paths
        .iter()
        .map(|path| Records::read(path, &roots))
        .collect();
    (paths, records)
}

#[derive(Default)]
struct Readers {
    triage: bool,
    github: BTreeMap<PathBuf, pulls::Reader>,
    herdr: Option<(Timestamp, BTreeMap<String, Build>)>,
}

fn observe_pulls<'a>(
    config: &Config,
    records: &[Result<Records, CliError>],
    indexes: &BTreeMap<PathBuf, pulls::Index>,
    readers: &'a mut [pulls::Reader],
) -> Vec<pulls::Current<'a>> {
    records
        .iter()
        .zip(readers)
        .map(|(records, reader)| {
            reader.refresh(Timestamp::now(), || {
                let r = records.as_ref().map_err(|_project_unreadable| ())?;
                indexes
                    .get(&r.main)
                    .ok_or(())?
                    .observations(config, &r.main, &r.pull_holds())
            })
        })
        .collect()
}

impl Readers {
    fn observe_herdr(
        &mut self,
        records: &[Result<Records, CliError>],
    ) -> (Option<Snapshot>, Observation) {
        let snapshot = match observe(records) {
            Ok((snapshot, live)) => {
                self.herdr = Some((Timestamp::now(), live));
                Some(snapshot)
            }
            Err(_offline) => None,
        };
        let last_observed_at = self.herdr.as_ref().map(|(at, _)| *at);
        let status = match (snapshot.is_some(), last_observed_at) {
            (true, _) => "fresh",
            (false, Some(_)) => "last",
            (false, None) => "unavailable",
        };
        (
            snapshot,
            Observation {
                status,
                last_observed_at,
                age_seconds: last_observed_at
                    .map(|at| Timestamp::now().duration_since(at).as_secs().max(0)),
            },
        )
    }

    fn report(
        &mut self,
        config: &Config,
        selected: &[PathBuf],
        with_blocked: bool,
        render: impl FnOnce(&Report<'_>, Option<&Snapshot>) -> Result<(), CliError>,
    ) -> Result<(), CliError> {
        let (paths, records) = read_records(config, selected, with_blocked);
        let limits = Limits::read(&docket_platform::window_config()?)?;
        let mut fetch: BTreeSet<_> = records.iter().flatten().map(|r| r.main.clone()).collect();
        if limits.global.is_some() {
            fetch.extend(roots(config));
        }
        let indexes = pulls::indexes(&fetch);
        let mut readers = std::mem::take(&mut self.github);
        let mut readers_for_paths: Vec<_> = paths
            .iter()
            .map(|root| readers.remove(root).unwrap_or_default())
            .collect();
        let github = observe_pulls(config, &records, &indexes, &mut readers_for_paths);
        let (history, slot_history_error) =
            match History::new(&docket_platform::data_dir()?).read_replay_passive() {
                Ok(history) => (history, None),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
        let (snapshot, herdr) = self.observe_herdr(&records);
        let now = Timestamp::now();
        let no_builds = BTreeMap::new();
        let live = self.herdr.as_ref().map_or(&no_builds, |(_, builds)| builds);
        let input = snapshot
            .as_ref()
            .filter(|_| limits.global.is_some() && slot_history_error.is_none())
            .map(|snapshot| preview::Input {
                config,
                limits: &limits,
                snapshot,
                history: &history,
                now,
            });
        let ranked = start_order(input, &records, &indexes);
        let slot_order = if limits.global.is_none() {
            "not_configured"
        } else if ranked.is_some() {
            "fresh"
        } else {
            "unavailable"
        };
        let slots = Slots::read(&history, ranked.as_ref());
        let errors: Vec<_> = records
            .iter()
            .map(|r| r.as_ref().err().map(ToString::to_string))
            .collect();
        let mut projects: Vec<_> = paths
            .iter()
            .zip(&records)
            .zip(&errors)
            .zip(&github)
            .map(|(((root, records), error), github)| {
                let records = records.iter().next();
                Project {
                    root,
                    repo: records.map(|r| &r.repo),
                    tickets: records
                        .map_or_else(Vec::new, |r| r.rows(&slots, live, &herdr, github, now)),
                    github: github.observation(now),
                    warnings: records.map_or(&[], |r| r.warnings.as_slice()),
                    error: error.as_deref(),
                }
            })
            .collect();
        let blocked = if with_blocked {
            // Historical terminals aren't evidence of a current path collision.
            blocked::read(
                &projects,
                &records,
                selected,
                &slots,
                if snapshot.is_some() { live } else { &no_builds },
                now,
            )
        } else {
            blocked::Lane::default()
        };
        projects.truncate(selected.len());
        let report = Report {
            observed_at: now,
            herdr,
            slot_history_error,
            slot_order,
            triage: self.triage.then(|| {
                triage::page(
                    &projects,
                    &records,
                    &slots,
                    if snapshot.is_some() { live } else { &no_builds },
                    now,
                )
            }),
            projects,
            blocked,
        };
        let result = render(&report, snapshot.as_ref());
        readers.extend(paths.into_iter().zip(readers_for_paths));
        self.github = readers;
        result
    }
}

fn human(report: &Report<'_>, mut out: impl Write) -> io::Result<()> {
    if report.herdr.last_observed_at.is_none() {
        writeln!(out, "Herdr unavailable; no last answer.")?;
    }
    if let Some(error) = &report.slot_history_error {
        writeln!(out, "Cannot read slot history: {error}")?;
    }
    if report.slot_order == "unavailable" {
        writeln!(out, "Working out the order…")?;
    }
    for project in &report.projects {
        writeln!(out, "{}", project.root.display())?;
        write_github(&mut out, &project.github)?;
        if let Some(error) = project.error {
            writeln!(out, "  Cannot read project: {error}")?;
        }
        for warning in project.warnings {
            writeln!(out, "  {warning}")?;
        }
        for row in &project.tickets {
            if row.answer.state == Some(State::Building) {
                let status = state::building_status(
                    row.answer.reason.unwrap_or("Building"),
                    row.answer.round,
                    row.age_seconds,
                );
                let conflict = if row.answer.conflict {
                    " · conflict"
                } else {
                    ""
                };
                writeln!(out, "  {} {} — {status}{conflict}", row.id, row.title)?;
                continue;
            }
            let label = if project.repo.is_some_and(Repository::board_active) {
                row.column.label()
            } else {
                row.answer.state.map_or("Backlog", State::label)
            };
            write!(out, "  {} {} — {label}", row.id, row.title)?;
            if row.answer.reason.is_some_and(|reason| reason != label) {
                write!(out, ": ")?;
                if row.answer.reason == Some(state::TESTS_RUNNING) {
                    write!(
                        out,
                        "{}",
                        state::timed_status(state::TESTS_RUNNING, row.age_seconds)
                    )?;
                } else {
                    write_reason(&mut out, &row.answer, report.observed_at)?;
                }
            }
            if let Some(Cause::Ticket { id }) = row.answer.cause {
                write!(out, " ({id})")?;
            }
            if let Some(state::Deck::Queued { place }) = row.answer.deck {
                write!(out, " — place {place}")?;
            }
            if let Some(age) = row
                .age_seconds
                .filter(|_| !matches!(row.answer.reason, Some("Approved" | state::TESTS_RUNNING)))
            {
                write!(out, " — ")?;
                write_age(&mut out, age)?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}

fn write_age(mut out: impl Write, age: i64) -> io::Result<()> {
    if age < 60 {
        write!(out, "just now")
    } else if age < 3600 {
        write!(out, "{} min", age.div_euclid(60))
    } else {
        write!(out, "{} h", age.div_euclid(3600))
    }
}

fn write_reason(mut out: impl Write, answer: &Answer<'_>, now: Timestamp) -> io::Result<()> {
    write!(out, "{}", answer.reason.unwrap_or_default())?;
    if answer.reason == Some("Approved")
        && let Some(age) = answer.age_seconds(now)
    {
        write!(out, " ")?;
        write_age(&mut out, age)?;
        if age >= 60 {
            write!(out, " ago")?;
        }
    }
    if answer.conflict {
        write!(out, " (conflict)")?;
    }
    Ok(())
}

fn write_github(mut out: impl Write, github: &Observation) -> io::Result<()> {
    match github.status {
        "unavailable" => writeln!(out, "Can't read pull requests. No last answer."),
        "last" => {
            write!(out, "Can't read pull requests. Last read ")?;
            let age = github.age_seconds.unwrap_or_default();
            write_age(&mut out, age)?;
            writeln!(out, "{}.", if age >= 60 { " ago" } else { "" })
        }
        _ => Ok(()),
    }
}

fn human_stalled(
    report: &Report<'_>,
    owns: &dyn Fn(&str) -> bool,
    mut out: impl Write,
) -> io::Result<()> {
    if report.herdr.last_observed_at.is_none() {
        writeln!(out, "Herdr unavailable; no last answer.")?;
    }
    let mut count = 0_usize;
    for project in &report.projects {
        write_github(&mut out, &project.github)?;
        if let Some(error) = project.error {
            writeln!(out, "Cannot read project: {error}")?;
        }
        let mut stuck: Vec<_> = project
            .tickets
            .iter()
            .filter(|r| r.answer.state == Some(State::Stuck) && owns(r.id))
            .collect();
        stuck.sort_by_key(|row| row.answer.started_at);
        count = count.saturating_add(stuck.len());
        for row in stuck {
            write!(out, "{} {} — ", row.id, row.title)?;
            write_reason(&mut out, &row.answer, report.observed_at)?;
            writeln!(out)?;
        }
    }
    writeln!(out, "{count} stuck")
}
