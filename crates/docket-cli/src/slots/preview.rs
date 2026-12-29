//! Project the coordinator's rank without taking a lock, saving lines or notifying.
use super::{HoldRead, Machine, Pulls, RankInput, report_rounds, whole_second};
use docket_core::{
    Repository,
    capacity::{BuildSettings, Limits},
    coordinator::Config,
    herdr::Snapshot,
    slots::{
        collision,
        history::WaitLine,
        reading::{self, Reading},
    },
};
use jiff::Timestamp;
use std::{collections::BTreeSet, io, path::Path};

#[derive(Clone, Copy)]
pub(crate) struct Input<'a> {
    pub config: &'a Config,
    pub limits: &'a Limits,
    pub snapshot: &'a Snapshot,
    pub history: &'a [WaitLine],
    pub now: Timestamp,
}

pub(crate) fn read(
    machine: &Machine,
    reader: &Repository,
    input: Input<'_>,
    pulls: &(impl Fn(&Path) -> Pulls + Sync),
) -> io::Result<Reading> {
    let Input {
        config,
        limits,
        snapshot,
        history,
        now,
    } = input;
    let settings = machine.rank_settings(
        reader,
        &BuildSettings::new(limits, config, machine.caps(reader)),
    )?;
    let previous = collision::rosters(history);
    let mut projects = machine.projects(reader, config, pulls, &previous, HoldRead::Passive)?;
    let evidence = projects
        .iter_mut()
        .filter_map(|p| {
            p.facts.observe(p.repo, snapshot);
            let prefix = p.repo.prefix()?.to_owned();
            let mut evidence = std::mem::take(&mut p.collision);
            evidence.git.pin_retirements(Some(history.len()));
            Some((prefix, evidence))
        })
        .collect();
    let mut rank = RankInput::new(&projects, snapshot, &settings, &BTreeSet::new(), evidence);
    let ledger = crate::connect::Ledger::read()?;
    rank.observe_foreman(&ledger);
    let reports = report_rounds(
        reading::report_tickets(history, None),
        &projects,
        &rank.startable,
    );
    reading::read_with_managed_runs(
        history,
        &rank.seen(&reports, None, whole_second(now)),
        None,
        &rank.collision,
        reading::ManagedRuns {
            consumed: Some(&rank.managed),
            ..reading::ManagedRuns::default()
        },
    )
    .map_err(|reason| io::Error::other(reason.message("")))
}
