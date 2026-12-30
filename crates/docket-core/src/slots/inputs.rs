//! The rank's inputs, built from loaded repositories. No IO and no clock.
use super::{Job, JobKind, Size};
use crate::{Approval, Decision, Repository, Status};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use std::collections::{BTreeMap, BTreeSet};

/// Waiters count transitively to this depth (decision 10).
pub const UNBLOCK_DEPTH: usize = 3;

/// Ticket → the tickets that wait on it.
pub type Waiters = BTreeMap<String, BTreeSet<String>>;

/// Edges through `blocked_by` and through a kept hold whose wait target is a
/// ticket, across all `repos`. Parent and child links are not edges.
#[must_use]
fn waiters(repos: &[&Repository]) -> Waiters {
    let mut edges = Waiters::new();
    for repo in repos {
        for ticket in repo.list(None, None) {
            for blocker in &ticket.blocked_by {
                edges
                    .entry(blocker.clone())
                    .or_default()
                    .insert(ticket.id.clone());
            }
        }
        for (holder, target) in repo.ticket_holds() {
            edges
                .entry(target.to_owned())
                .or_default()
                .insert(holder.to_owned());
        }
    }
    edges
}

/// Tickets that count as waiters: open, with Go.
#[must_use]
fn open_go(repos: &[&Repository]) -> BTreeSet<String> {
    repos
        .iter()
        .flat_map(|repo| {
            repo.list(None, None).into_iter().filter(|ticket| {
                ticket.status() != Status::Closed && repo.go_source(&ticket.id).is_some()
            })
        })
        .map(|ticket| ticket.id.clone())
        .collect()
}

/// Tickets reachable from `ticket` through waiters within [`UNBLOCK_DEPTH`]
/// steps, counting only those `counts` accepts. Every reached ticket is
/// followed, counted or not.
#[must_use]
pub fn unblock_count(waiters: &Waiters, counts: impl Fn(&str) -> bool, ticket: &str) -> u32 {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut frontier = vec![ticket];
    for _ in 0..UNBLOCK_DEPTH {
        let mut next = Vec::new();
        for id in frontier {
            for waiter in waiters.get(id).into_iter().flatten() {
                if waiter != ticket && seen.insert(waiter) {
                    next.push(waiter.as_str());
                }
            }
        }
        frontier = next;
    }
    let counted = seen.into_iter().filter(|id| counts(id)).count();
    u32::try_from(counted).unwrap_or(u32::MAX)
}

/// Every ticket's unblock count across all configured projects, omitting zeros.
#[must_use]
pub fn unblock_counts(repos: &[&Repository]) -> BTreeMap<String, u32> {
    let edges = waiters(repos);
    let eligible = open_go(repos);
    edges
        .keys()
        .map(|id| {
            let count = unblock_count(&edges, |waiter| eligible.contains(waiter), id);
            (id.clone(), count)
        })
        .filter(|(_, count)| *count > 0)
        .collect()
}

fn find<'a>(repos: &[&'a Repository], id: &str) -> Option<(&'a Repository, &'a crate::Ticket)> {
    repos
        .iter()
        .find_map(|repo| repo.get(id).map(|ticket| (*repo, ticket)))
}

fn at(text: &str) -> Option<Timestamp> {
    text.parse().into_iter().next()
}

/// Decision 14: a ticket's own Go, or for an inherited Go the later of the
/// epic's Go and the start of the child's filing day in `zone`.
#[must_use]
pub fn go_clock(repos: &[&Repository], id: &str, zone: &TimeZone) -> Option<Timestamp> {
    let (repo, ticket) = find(repos, id)?;
    match ticket.decision() {
        Decision::Go(Approval::Own { go }) => at(&go.at),
        Decision::Go(Approval::Inherited { go_from }) => {
            let epic = at(&repo.get(go_from)?.own_go()?.at)?;
            let day: Date = ticket.created.parse().into_iter().next()?;
            let filed = day.to_zoned(zone.clone()).into_iter().next()?.timestamp();
            Some(epic.max(filed))
        }
        // Started by settings: no Go to wait for, so the clock starts at the filing day.
        Decision::Go(Approval::Settings { .. }) => {
            let day: Date = ticket.created.parse().into_iter().next()?;
            Some(day.to_zoned(zone.clone()).into_iter().next()?.timestamp())
        }
        Decision::Undecided | Decision::Backlog { .. } => None,
    }
}

/// A waiting job's rank inputs. `None` when the ticket is unknown, its
/// repository has no prefix, or it has no Go.
#[must_use]
pub fn job(
    repos: &[&Repository],
    id: &str,
    kind: JobKind,
    size: Option<Size>,
    unblocks: &BTreeMap<String, u32>,
    zone: &TimeZone,
) -> Option<Job> {
    let (repo, ticket) = find(repos, id)?;
    if repo.board_active() {
        let created: Date = ticket.created.parse().into_iter().next()?;
        let filed = created
            .to_zoned(zone.clone())
            .into_iter()
            .next()?
            .timestamp();
        return job_at(repos, id, kind, None, &BTreeMap::new(), filed);
    }
    job_at(repos, id, kind, size, unblocks, go_clock(repos, id, zone)?)
}

/// The job as if its ticket were approved at `go_at`, for a forecast. The
/// ticket need not have Go; `None` when it is unknown or its repository has no prefix.
#[must_use]
pub fn job_at(
    repos: &[&Repository],
    id: &str,
    kind: JobKind,
    size: Option<Size>,
    unblocks: &BTreeMap<String, u32>,
    go_at: Timestamp,
) -> Option<Job> {
    let (repo, ticket) = find(repos, id)?;
    Some(Job {
        ticket: ticket.id.clone(),
        project: repo.prefix()?.to_owned(),
        kind,
        priority: ticket.priority,
        size: size.unwrap_or_default(),
        go_at,
        unblocks: unblocks.get(id).copied().unwrap_or(0),
        first: None,
    })
}
