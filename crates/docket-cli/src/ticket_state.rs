mod blocked;

use crate::{CliError, output};
use docket_core::{
    Decision, Repository, Status, Ticket,
    coordinator::Config,
    doc::{LoopRecord, read_loop_in},
    herdr::{self, Snapshot},
    pickup::{Hold, HoldKind},
    question::{Kind, Question, QuestionDisplay, Questions},
    slots::{
        collision::CollisionVerdict,
        history::{Event, History, WaitLine},
        reading::collision_waits,
    },
    stalled::GateStallKind,
    steps::{OwnerStep, Steps},
    ticket_state::{
        self as state, Answer, Build, Cause, Check, Facts, Herdr, Stage, TicketRecord, Turn,
        Unreadable, Wait,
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
    #[serde(flatten)]
    answer: Answer<'a>,
    age_seconds: Option<i64>,
}

#[derive(Serialize)]
struct Project<'a> {
    root: &'a Path,
    tickets: Vec<Row<'a>>,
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
    projects: Vec<Project<'a>>,
    blocked: blocked::Lane<'a>,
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
        live: &'a BTreeMap<String, Build>,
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
            .chain(collisions.into_iter().flatten().filter_map(|blocker| {
                live.get(&blocker.source)
                    .is_some_and(|build| build.turn == Turn::Working)
                    .then_some(Wait {
                        explanation: "Same files as a running build",
                        cause: Cause::Ticket {
                            id: &blocker.source,
                        },
                        since: None,
                    })
            }))
    }

    fn rows<'a>(
        &'a self,
        slots: &'a Slots<'a>,
        live: &'a BTreeMap<String, Build>,
        observed: bool,
        now: Timestamp,
    ) -> Vec<Row<'a>> {
        self.repo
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
                let stage_at = record.and_then(LoopRecord::stage_at);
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
                    herdr: if observed {
                        Herdr::Fresh(live.get(&ticket.id).copied())
                    } else {
                        Herdr::Unavailable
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
                    planning: docket_core::pickup::map_work(ticket)
                        && !ticket
                            .labels
                            .iter()
                            .any(|label| label == "wayfinder:research"),
                    blocker: self.blockers(ticket, slots, live).next(),
                    test_running: false,
                };
                let answer = state::decide(&facts, now);
                Row {
                    id: &ticket.id,
                    title: &ticket.title,
                    backlog: ticket.is_backlogged(),
                    age_seconds: answer.age_seconds(now),
                    answer,
                }
            })
            .collect()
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
}

#[derive(Clone, Copy)]
enum Run {
    Started,
    Released(Timestamp),
}

impl<'a> Slots<'a> {
    fn read(history: &'a [WaitLine]) -> Self {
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
        Self {
            runs,
            collisions: collision_waits(history),
        }
    }

    fn released_at(&self, project: &str, id: &str) -> Option<Timestamp> {
        match self.runs.get(&(project, id))? {
            Run::Released(at) => Some(*at),
            Run::Started => None,
        }
    }
}

fn observe(records: &[Result<Records, CliError>]) -> io::Result<BTreeMap<String, Build>> {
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
        .map(|(id, build)| {
            let turn = if build.usage_limit.is_some() {
                Turn::UsageLimit
            } else {
                match build.turn {
                    herdr::Turn::Building => Turn::Working,
                    herdr::Turn::Ended => Turn::Ended,
                    herdr::Turn::Blocked => Turn::Prompt,
                    herdr::Turn::Error => Turn::Failed,
                    herdr::Turn::Dead => Turn::Died,
                }
            };
            let check = build.gate.and_then(|check| {
                let at = Timestamp::from_second(check.started_at_secs)
                    .into_iter()
                    .next()?;
                Some(match check.kind {
                    GateStallKind::BlockedOnLock => Check::Waiting(at),
                    GateStallKind::RunningGate => Check::Running(at),
                })
            });
            (id, Build { turn, check })
        })
        .collect();
    for (id, turn) in stopped {
        builds.entry(id).or_insert(Build { turn, check: None });
    }
    Ok(builds)
}

fn recorded_stops(
    seen: &Snapshot,
    records: &[Result<Records, CliError>],
) -> BTreeMap<String, Turn> {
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
        .into_iter()
        .map(|(id, stop)| {
            let turn = match stop {
                herdr::RecordedStop::Ended => Turn::Ended,
                herdr::RecordedStop::Failed => Turn::Failed,
                herdr::RecordedStop::Died => Turn::Died,
                herdr::RecordedStop::UsageLimit => Turn::UsageLimit,
            };
            (id, turn)
        })
        .collect()
}

pub(super) fn run(all: bool, json: bool) -> Result<(), CliError> {
    let config = Config::read()?;
    let mut roots: Vec<_> = config
        .repos
        .into_iter()
        .map(docket_platform::expand_home)
        .collect();
    let selected = if all {
        roots.clone()
    } else {
        vec![Repository::main_checkout(&env::current_dir()?)?]
    };
    if json {
        for root in &selected {
            if !roots.contains(root) {
                roots.push(root.clone());
            }
        }
    }
    let paths: Vec<_> = selected
        .iter()
        .chain(roots.iter().filter(|path| json && !selected.contains(path)))
        .collect();
    let records: Vec<_> = paths
        .iter()
        .map(|path| Records::read(path, &roots))
        .collect();
    let (live, last_observed_at) = match observe(&records) {
        Ok(live) => (live, Some(Timestamp::now())),
        Err(_offline) => (BTreeMap::new(), None),
    };
    let (history, slot_history_error) =
        match History::new(&docket_platform::data_dir()?).read_replay_passive() {
            Ok(history) => (history, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        };
    let slots = Slots::read(&history);
    let now = Timestamp::now();
    let errors: Vec<_> = records
        .iter()
        .map(|r| r.as_ref().err().map(ToString::to_string))
        .collect();
    let mut projects: Vec<_> = paths
        .into_iter()
        .zip(&records)
        .zip(&errors)
        .map(|((root, records), error)| {
            let records = records.iter().next();
            Project {
                root,
                tickets: records.map_or_else(Vec::new, |r| {
                    r.rows(&slots, &live, last_observed_at.is_some(), now)
                }),
                warnings: records.map_or(&[], |r| r.warnings.as_slice()),
                error: error.as_deref(),
            }
        })
        .collect();
    let blocked = if json {
        blocked::read(&projects, &records, &selected, &slots, &live, now)
    } else {
        blocked::Lane::default()
    };
    projects.truncate(selected.len());
    let report = Report {
        observed_at: now,
        herdr: Observation {
            status: if last_observed_at.is_some() {
                "fresh"
            } else {
                "unavailable"
            },
            last_observed_at,
            age_seconds: last_observed_at.map(|at| now.duration_since(at).as_secs().max(0)),
        },
        slot_history_error,
        projects,
        blocked,
    };
    if json {
        output::json(&report)
    } else {
        human(&report, io::stdout().lock())
    }
    .map_err(CliError::Stdout)
}

fn human(report: &Report<'_>, mut out: impl Write) -> io::Result<()> {
    if report.herdr.last_observed_at.is_none() {
        writeln!(out, "Herdr unavailable; no last answer.")?;
    }
    if let Some(error) = &report.slot_history_error {
        writeln!(out, "Cannot read slot history: {error}")?;
    }
    for project in &report.projects {
        writeln!(out, "{}", project.root.display())?;
        if let Some(error) = project.error {
            writeln!(out, "  Cannot read project: {error}")?;
        }
        for warning in project.warnings {
            writeln!(out, "  {warning}")?;
        }
        for row in &project.tickets {
            let label = row.answer.state.map_or("Backlog", state::State::label);
            write!(out, "  {} {} — {label}", row.id, row.title)?;
            if let Some(reason) = row.answer.reason.filter(|reason| *reason != label) {
                write!(out, ": {reason}")?;
            }
            if let Some(Cause::Ticket { id }) = row.answer.cause {
                write!(out, " ({id})")?;
            }
            if let Some(age) = row.age_seconds {
                if age < 60 {
                    write!(out, " — just now")?;
                } else if age < 3600 {
                    write!(out, " — {} min", age.div_euclid(60))?;
                } else {
                    write!(out, " — {} h", age.div_euclid(3600))?;
                }
            }
            if let Some(round) = row.answer.round {
                write!(out, " — round {round}")?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}
