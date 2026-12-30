//! The two passes of "Ranking, run on every read". Pure: the same inputs give
//! the same grants.
use super::{Grant, Job, Lending, Occupied, Slot, SlotSettings, Tier, Why};
use jiff::Timestamp;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

/// Highest first. The P0 check sits between First and Unblocker.
pub const TIERS: [Tier; 9] = [
    Tier::Finishing,
    Tier::First,
    Tier::Unblocker,
    Tier::UnblockCount,
    Tier::ProjectOrder,
    Tier::Priority,
    Tier::Size,
    Tier::TimeSinceGo,
    Tier::TicketId,
];

struct Candidate<'a> {
    job: &'a Job,
    /// Index in project order.
    place: usize,
}

fn by(tier: Tier, a: &Candidate<'_>, b: &Candidate<'_>) -> Ordering {
    let (x, y) = (a.job, b.job);
    match tier {
        Tier::Finishing => y.kind.finishing().cmp(&x.kind.finishing()),
        Tier::First if x.kind.finishing() && y.kind.finishing() => Ordering::Equal,
        Tier::First => match (x.first, y.first) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        },
        Tier::Unblocker => (y.unblocks > 0).cmp(&(x.unblocks > 0)),
        Tier::UnblockCount => y.unblocks.cmp(&x.unblocks),
        Tier::ProjectOrder => a.place.cmp(&b.place),
        Tier::Priority => x.priority.cmp(&y.priority),
        Tier::Size => x.size.cmp(&y.size),
        Tier::TimeSinceGo => x.go_at.cmp(&y.go_at),
        Tier::TicketId => crate::natural_cmp(&x.ticket, &y.ticket),
    }
}

fn deciding(a: &Candidate<'_>, b: &Candidate<'_>) -> Option<Tier> {
    for tier in TIERS {
        if tier == Tier::Unblocker && (a.job.priority == 0) != (b.job.priority == 0) {
            return Some(Tier::Priority);
        }
        if by(tier, a, b).is_ne() {
            return Some(tier);
        }
    }
    None
}

fn order(a: &Candidate<'_>, b: &Candidate<'_>) -> Ordering {
    deciding(a, b).map_or(Ordering::Equal, |tier| by(tier, a, b))
}

/// Whether a project with this cap gets its guaranteed slot. Caps apply
/// after the guarantee (decision 12), except that a cap of 0 pauses the
/// project's builds (owner, docket-q-77502238506bfe38).
const fn guaranteed_under(cap: Option<usize>) -> bool {
    !matches!(cap, Some(0))
}

/// Grants to record now, in the order made.
///
/// `occupied` is every granted or running job on this machine, any project.
/// `jobs` are waiting jobs; a ticket already in `occupied` is never granted
/// again. Pass 1 serves each unparked, unpaused project with a waiting job and
/// nothing granted or running, longest since its last build start first
/// (never started counts as longest). Pass 2 fills the remaining free slots
/// under each project's cap. Both passes use [`TIERS`] when comparing jobs;
/// First cannot change which projects get their guarantees.
/// With lending on the shared pass may use every free slot; with lending off
/// it stops at the shared limit.
#[must_use]
pub fn rank(
    jobs: &[Job],
    occupied: &[Occupied],
    settings: &SlotSettings,
    paused: &BTreeSet<String>,
    last_start: &BTreeMap<String, Timestamp>,
) -> Vec<Grant> {
    rank_admitted(jobs, occupied, settings, paused, last_start, |_| true)
}

/// `admit` checks and reserves a candidate only when rank can offer it a slot.
/// A refusal consumes neither a guarantee nor shared capacity.
pub(super) fn rank_admitted(
    jobs: &[Job],
    occupied: &[Occupied],
    settings: &SlotSettings,
    paused: &BTreeSet<String>,
    last_start: &BTreeMap<String, Timestamp>,
    mut admit: impl FnMut(&Job) -> bool,
) -> Vec<Grant> {
    let mut held: BTreeMap<&str, usize> = BTreeMap::new();
    for slot in occupied {
        let count = held.entry(slot.project.as_str()).or_default();
        *count = count.saturating_add(1);
    }
    let in_guaranteed = settings.guarantees_in_use(|project| held.contains_key(project));
    let mut shared_used = occupied.len().saturating_sub(in_guaranteed);
    let shared_limit = settings.shared();
    let mut free = settings.total.saturating_sub(occupied.len());

    let candidates = candidates(jobs, occupied, settings, paused);
    let mut grants = Vec::new();
    let mut taken = BTreeSet::new();
    let grant = |candidate: &Candidate<'_>, slot, why| Grant {
        ticket: candidate.job.ticket.clone(),
        project: candidate.job.project.clone(),
        kind: candidate.job.kind,
        slot,
        why,
    };

    // Pass 1: the guarantee.
    let mut hungry: Vec<&Candidate<'_>> = Vec::new();
    for candidate in &candidates {
        let project = candidate.job.project.as_str();
        if !held.contains_key(project)
            && !hungry.iter().any(|best| best.job.project == project)
            && guaranteed_under(settings.projects.get(candidate.place).and_then(|p| p.cap))
        {
            hungry.push(candidate);
        }
    }
    hungry.sort_by_key(|best| (last_start.get(&best.job.project), best.place));
    for best in hungry {
        if free == 0 {
            break;
        }
        let Some(winner) = candidates
            .iter()
            .filter(|candidate| candidate.place == best.place)
            .find(|candidate| admit(candidate.job))
        else {
            continue;
        };
        grants.push(grant(winner, Slot::Guaranteed, Why::Guarantee));
        taken.insert(winner.job.ticket.as_str());
        held.insert(winner.job.project.as_str(), 1);
        free = free.saturating_sub(1);
    }

    // Pass 2: the shared pass, by tiers.
    let capped = |held: &BTreeMap<&str, usize>, candidate: &Candidate<'_>| {
        settings
            .projects
            .get(candidate.place)
            .and_then(|project| project.cap)
            .is_some_and(|cap| {
                held.get(candidate.job.project.as_str())
                    .copied()
                    .unwrap_or(0)
                    >= cap
            })
    };
    let mut shared = Vec::new();
    for candidate in &candidates {
        if free == 0 {
            break;
        }
        if taken.contains(candidate.job.ticket.as_str()) || capped(&held, candidate) {
            continue;
        }
        let slot = if shared_used < shared_limit {
            Slot::Shared
        } else if settings.lending == Lending::On {
            Slot::Lent
        } else {
            break;
        };
        if !admit(candidate.job) {
            continue;
        }
        shared.push((candidate, slot));
        taken.insert(candidate.job.ticket.as_str());
        let count = held.entry(candidate.job.project.as_str()).or_default();
        *count = count.saturating_add(1);
        shared_used = shared_used.saturating_add(1);
        free = free.saturating_sub(1);
    }
    let runner_up = candidates.iter().find(|candidate| {
        !taken.contains(candidate.job.ticket.as_str()) && !capped(&held, candidate)
    });
    for (candidate, slot) in shared {
        let why = runner_up
            .and_then(|next| deciding(candidate, next))
            .map_or(Why::Room, Why::Tier);
        grants.push(grant(candidate, slot, why));
    }
    grants
}

fn candidates<'a>(
    jobs: &'a [Job],
    occupied: &[Occupied],
    settings: &SlotSettings,
    paused: &BTreeSet<String>,
) -> Vec<Candidate<'a>> {
    let busy: BTreeSet<&str> = occupied.iter().map(|slot| slot.ticket.as_str()).collect();
    let mut candidates: Vec<_> = jobs
        .iter()
        .filter(|job| !busy.contains(job.ticket.as_str()) && !paused.contains(&job.project))
        .filter_map(|job| {
            let place = settings
                .projects
                .iter()
                .position(|project| project.name == job.project && !project.parked)?;
            Some(Candidate { job, place })
        })
        .collect();
    candidates.sort_by(order);
    let mut seen = BTreeSet::new();
    candidates.retain(|candidate| seen.insert(candidate.job.ticket.as_str()));
    candidates
}
