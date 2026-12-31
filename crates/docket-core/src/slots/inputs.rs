//! The rank inputs for a saved card. The caller classifies its current job.
use super::{Job, JobKind};
use crate::{Repository, Ticket};
use jiff::{civil::Date, tz::TimeZone};
use std::collections::{BTreeMap, BTreeSet};

/// Ticket → the tickets that wait on it.
pub type Waiters = BTreeMap<String, BTreeSet<String>>;

/// Tickets reachable in three steps, counting only those `counts` accepts.
#[must_use]
pub fn unblock_count(waiters: &Waiters, counts: impl Fn(&str) -> bool, ticket: &str) -> u32 {
    let mut seen = BTreeSet::new();
    let mut frontier = vec![ticket];
    for _ in 0..3 {
        let mut next = Vec::new();
        for id in frontier {
            for waiter in waiters.get(id).into_iter().flatten() {
                if waiter != ticket && seen.insert(waiter.as_str()) {
                    next.push(waiter.as_str());
                }
            }
        }
        frontier = next;
    }
    u32::try_from(seen.into_iter().filter(|id| counts(id)).count()).unwrap_or(u32::MAX)
}

/// Rank a card by priority and filing day within its job tier.
#[must_use]
pub fn card_job(repo: &Repository, ticket: &Ticket, kind: JobKind, zone: &TimeZone) -> Option<Job> {
    let created: Date = ticket.created.parse().into_iter().next()?;
    Some(Job {
        ticket: ticket.id.clone(),
        project: repo.prefix()?.to_owned(),
        kind,
        priority: ticket.priority,
        size: super::Size::default(),
        go_at: created
            .to_zoned(zone.clone())
            .into_iter()
            .next()?
            .timestamp(),
        unblocks: 0,
        first: None,
    })
}
