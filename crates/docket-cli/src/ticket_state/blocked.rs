use super::{Build, Cause, CliError, HoldKind, Project, Records, Row, Slots, Timestamp, Wait};
use docket_core::{
    Ticket, pickup,
    ticket_state::{
        State,
        blocked::{self, Group, Target, TicketRef},
    },
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Default, Serialize)]
pub(super) struct Lane<'a> {
    pub(super) count: usize,
    pub(super) causes: Vec<Group<'a>>,
}

pub(super) fn read<'a>(
    projects: &[Project<'a>],
    records: &'a [Result<Records, CliError>],
    selected: &[PathBuf],
    slots: &'a Slots<'a>,
    live: &'a BTreeMap<String, Build>,
    now: Timestamp,
) -> Lane<'a> {
    let lookup = Lookup::read(records);
    let mut nodes = Vec::new();
    for (project, record) in projects.iter().zip(records) {
        if let Ok(record) = record {
            nodes.extend(project.tickets.iter().filter_map(|row| {
                let ticket = record.repo.get(row.id)?;
                let key = TicketRef {
                    project: Some(project.root),
                    id: row.id,
                };
                Some(blocked::Ticket {
                    key,
                    title: row.title,
                    answer: row.answer,
                    blockers: lookup.targets(record, ticket, row, slots, live, key),
                })
            }));
        }
    }
    let in_scope = |key: TicketRef<'_>| {
        key.project
            .is_some_and(|root| selected.iter().any(|path| path == root))
    };
    let mut causes = blocked::resolve(&nodes, in_scope, now);
    for group in &mut causes {
        if let Target::Question { ask } | Target::Step { ask } = group.target
            && let Some(label) = lookup.asks.get(&ask)
        {
            group.label = (*label).to_owned();
        }
    }
    let count = nodes
        .iter()
        .filter(|row| row.answer.state == Some(State::Blocked) && in_scope(row.key))
        .count();
    Lane { count, causes }
}

#[derive(Default)]
pub(super) struct Lookup<'a> {
    prefixes: BTreeMap<&'a str, Option<&'a Path>>,
    pub(super) asks: BTreeMap<TicketRef<'a>, &'a str>,
}

impl<'a> Lookup<'a> {
    pub(super) fn read(records: &'a [Result<Records, CliError>]) -> Self {
        let mut lookup = Self::default();
        for record in records.iter().flatten() {
            let project = Some(record.repo.root.as_path());
            if let Some(prefix) = record.repo.prefix() {
                lookup
                    .prefixes
                    .entry(prefix)
                    .and_modify(|root| *root = None)
                    .or_insert(project);
            }
            lookup.asks.extend(record.questions.iter().map(|q| {
                (
                    TicketRef {
                        project,
                        id: &q.header.id,
                    },
                    q.header.title.as_str(),
                )
            }));
            lookup.asks.extend(
                record
                    .steps
                    .iter()
                    .map(|s| (TicketRef { project, id: &s.id }, s.instruction.as_str())),
            );
        }
        lookup
    }

    fn project(&self, id: &str) -> Option<&'a Path> {
        let (prefix, _) = id.split_once('-')?;
        self.prefixes.get(prefix).copied().flatten()
    }

    pub(super) fn targets(
        &self,
        record: &'a Records,
        ticket: &'a Ticket,
        row: &Row<'a>,
        slots: &'a Slots<'a>,
        live: &'a BTreeMap<String, Build>,
        key: TicketRef<'a>,
    ) -> Vec<Target<'a>> {
        let Some(cause) = row
            .answer
            .cause
            .filter(|_| row.answer.state == Some(State::Blocked))
        else {
            return Vec::new();
        };
        let primary = Wait {
            cause,
            explanation: row.answer.reason.unwrap_or("No recorded reason"),
            since: row.answer.started_at,
        };
        record
            .hold_wait(ticket)
            .into_iter()
            .chain(record.ask_waits(ticket))
            .chain(record.blockers(ticket, slots, Some(live)))
            .chain([primary])
            .map(|wait| self.target(record, ticket, key, wait))
            .collect()
    }

    fn target(
        &self,
        record: &'a Records,
        ticket: &'a Ticket,
        key: TicketRef<'a>,
        wait: Wait<'a>,
    ) -> Target<'a> {
        let project = key.project;
        let reason = wait.explanation;
        match wait.cause {
            Cause::Ticket { id } => {
                let project = if record.repo.get(id).is_some() {
                    project
                } else if let Some(edge) = ticket.foreign_blockers.get(id) {
                    edge.repo.as_deref()
                } else {
                    self.project(id)
                };
                Target::Ticket {
                    ticket: TicketRef { project, id },
                }
            }
            Cause::Date { at } => Target::Date { project, at },
            Cause::Machine { name } => Target::Machine { name },
            Cause::Other => Target::Other { project, reason },
            Cause::Pull { url } => Target::Pull { project, url },
            Cause::Question { id } => Target::Question {
                ask: TicketRef {
                    project: self.project(id),
                    id,
                },
            },
            Cause::Step { id } => Target::Step {
                ask: TicketRef {
                    project: self.project(id),
                    id,
                },
            },
            Cause::Owner => match record.holds.get(&ticket.id).and_then(pickup::Hold::kind) {
                Some(HoldKind::Owner) => Target::Owner {
                    ticket: key,
                    reason,
                },
                Some(HoldKind::Instruction) => Target::Other { project, reason },
                _ => pickup::map_epic(&record.repo, ticket).map_or(
                    Target::Owner {
                        ticket: key,
                        reason,
                    },
                    |id| Target::Planning {
                        map: TicketRef { project, id },
                    },
                ),
            },
        }
    }
}
