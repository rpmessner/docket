//! Passive report of saved cards and slot rank. The forge and Herdr reads are
//! evidence annotations; they never choose a card's column or persist a grant.
mod pulls;

use crate::{CliError, output, slots::preview};
use docket_core::{
    Repository,
    board_evidence::Cause,
    capacity::Limits,
    column::{Column, Move},
    coordinator::Config,
    herdr,
    slots::{
        history::History,
        line::{self, QueueOrder, Slot},
    },
};
use jiff::Timestamp;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    io::{self, Write as _},
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct Row<'a> {
    id: &'a str,
    title: &'a str,
    backlog: bool,
    column: Column,
    // Retained in the read format for clients which predate saved columns.
    state: Option<()>,
    reason: Option<&'a str>,
    cause: Option<Cause<'a>>,
    started_at: Option<Timestamp>,
    round: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    deck: Option<QueueOrder>,
    age_seconds: Option<i64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    conflict: bool,
}

#[derive(Serialize)]
struct Project<'a> {
    root: &'a Path,
    tickets: Vec<Row<'a>>,
    github: Observation,
    error: Option<String>,
    warnings: Vec<String>,
}

#[derive(Serialize)]
struct Observation {
    status: &'static str,
    last_observed_at: Option<Timestamp>,
    age_seconds: Option<i64>,
}

#[derive(Default, Serialize)]
struct Blocked {
    count: usize,
    causes: [(); 0],
}

#[derive(Serialize)]
struct Report<'a> {
    observed_at: Timestamp,
    herdr: Observation,
    slot_history_error: Option<String>,
    slot_order: &'static str,
    projects: Vec<Project<'a>>,
    blocked: Blocked,
}

fn cards<'a>(
    repo: &'a Repository,
    line: &BTreeMap<String, Slot>,
    now: Timestamp,
    github: &pulls::Current<'_>,
) -> Vec<Row<'a>> {
    repo.list(None, None)
        .into_iter()
        .filter(|ticket| ticket.on_board())
        .map(|ticket| {
            let column = ticket.column();
            let moved = ticket.column_move();
            let started_at = moved.map(Move::at);
            let deck = (column == Column::Ready).then(|| match line.get(&ticket.id) {
                Some(Slot::Granted { .. }) => QueueOrder::Starting,
                Some(Slot::Queued { place, .. }) => QueueOrder::Queued { place: *place },
                _ => QueueOrder::Unranked,
            });
            Row {
                id: &ticket.id,
                title: &ticket.title,
                backlog: column == Column::Backlog,
                column,
                state: None,
                reason: moved.and_then(Move::public_reason),
                cause: moved.and_then(Move::pull).map(|url| Cause::Pull { url }),
                started_at,
                round: None,
                deck,
                age_seconds: started_at.map(|at| now.duration_since(at).as_secs().max(0)),
                conflict: matches!(
                    github.facts(&ticket.id, moved.and_then(Move::pull)).0,
                    docket_core::board_evidence::Pull::Ready { conflict: true, .. }
                ),
            }
        })
        .collect()
}

fn roots(config: &Config) -> Vec<PathBuf> {
    config
        .repos
        .iter()
        .cloned()
        .map(docket_platform::expand_home)
        .collect()
}

fn warnings(root: &Path) -> Vec<String> {
    use docket_core::{question::Questions, steps::Steps};
    if !root.join("docket.toml").is_file() {
        return Vec::new();
    }
    let mut warnings = match Questions::open(root).and_then(|store| store.read_for_display()) {
        Ok(read) => read
            .unreadable
            .iter()
            .map(|row| format!("Cannot read question {}", row.id))
            .collect(),
        Err(error) => vec![error.to_string()],
    };
    match Steps::open(root).and_then(|store| store.read_for_display()) {
        Ok(read) => warnings.extend(
            read.unreadable
                .iter()
                .map(|id| format!("Cannot read step {id}")),
        ),
        Err(error) => warnings.push(error.to_string()),
    }
    warnings
}

pub(super) fn run(all: bool, json: bool) -> Result<(), CliError> {
    let config = Config::read()?;
    let registered = roots(&config);
    let selected = if all {
        registered.clone()
    } else {
        vec![Repository::main_checkout(&env::current_dir()?)?]
    };
    let records: Vec<_> = selected
        .iter()
        .map(|root| Repository::load_with(root, Some(&registered)))
        .collect();
    let limits = Limits::read(&docket_platform::window_config()?)?;
    let mut fetch: BTreeSet<_> = selected.iter().cloned().collect();
    if limits.global.is_some() {
        fetch.extend(registered);
    }
    let indexes = pulls::indexes(&fetch);
    let (history, slot_history_error) =
        match History::new(&docket_platform::data_dir()?).read_replay_passive() {
            Ok(history) => (history, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        };
    let snapshot = herdr::snapshot().into_iter().next();
    let now = Timestamp::now();
    let ranked = snapshot
        .as_ref()
        .filter(|_| limits.global.is_some() && slot_history_error.is_none())
        .filter(|_| {
            !indexes
                .values()
                .any(|index| matches!(index, pulls::Index::Unavailable))
        })
        .and_then(|snapshot| {
            let repo = records
                .iter()
                .flatten()
                .find(|repo| repo.prefix().is_some())?;
            let machine = crate::slots::Machine::load(repo, &config)
                .into_iter()
                .next()?;
            let input = preview::Input {
                config: &config,
                limits: &limits,
                snapshot,
                history: &history,
                now,
            };
            preview::read(&machine, repo, input, &|root| {
                indexes
                    .get(root)
                    .map_or_else(Default::default, pulls::Index::slot_pulls)
            })
            .into_iter()
            .next()
        });
    let line = ranked
        .as_ref()
        .map_or_else(BTreeMap::new, |reading| line::project(reading, &history));
    let projects = selected
        .iter()
        .zip(&records)
        .map(|(root, result)| project(root, result, &config, indexes.get(root), &line, now))
        .collect();
    let report = Report {
        observed_at: now,
        herdr: Observation {
            status: if snapshot.is_some() {
                "fresh"
            } else {
                "unavailable"
            },
            last_observed_at: snapshot.as_ref().map(|_| now),
            age_seconds: snapshot.as_ref().map(|_| 0),
        },
        slot_history_error,
        slot_order: if limits.global.is_none() {
            "not_configured"
        } else if ranked.is_some() {
            "fresh"
        } else {
            "unavailable"
        },
        projects,
        blocked: Blocked::default(),
    };
    if json {
        output::json(&report)
    } else {
        human(&report)
    }
    .map_err(CliError::Stdout)
}

fn project<'a>(
    root: &'a Path,
    result: &'a Result<Repository, docket_core::RepositoryError>,
    config: &Config,
    index: Option<&pulls::Index>,
    line: &BTreeMap<String, Slot>,
    now: Timestamp,
) -> Project<'a> {
    let saved_pulls: BTreeSet<_> = result
        .iter()
        .flat_map(|r| r.list(None, None))
        .filter_map(|t| t.column_move()?.pull())
        .collect();
    let mut reader = pulls::Reader::default();
    let read = reader.refresh(Timestamp::now(), || {
        index.ok_or(())?.observations(config, root, &saved_pulls)
    });
    Project {
        root,
        tickets: result
            .as_ref()
            .map_or_else(|_| Vec::new(), |repo| cards(repo, line, now, &read)),
        github: read.observation(now),
        error: result.as_ref().err().map(ToString::to_string),
        warnings: result
            .as_ref()
            .map_or_else(|_| Vec::new(), |_| warnings(root)),
    }
}

fn human(report: &Report<'_>) -> io::Result<()> {
    let mut out = io::stdout().lock();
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
        if project.github.status == "unavailable" {
            writeln!(out, "Can't read pull requests. No last answer.")?;
        }
        if let Some(error) = &project.error {
            writeln!(out, "  Cannot read project: {error}")?;
        }
        for warning in &project.warnings {
            writeln!(out, "  {warning}")?;
        }
        for row in &project.tickets {
            let label = row.column.label();
            write!(out, "  {} {} — {label}", row.id, row.title)?;
            if let Some(reason) = row.reason.filter(|reason| *reason != label) {
                write!(out, ": {reason}")?;
            }
            if let Some(QueueOrder::Queued { place }) = row.deck {
                write!(out, " — place {place}")?;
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
            writeln!(out)?;
        }
    }
    Ok(())
}
