//! What approving an unapproved ticket now would do, read from the same
//! ranker that places approved tickets. A forecast is data: it appends no
//! history line and reserves nothing.
use super::{
    BuildAttempts, CollisionProject, Job, Seen, WaitLine, build_attempts, read_prepared,
    replay_attempts,
};
use std::collections::BTreeMap;

/// The outcome of approving one ticket against the current snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum Forecast {
    /// A slot is free for it: the real rank would grant it at once.
    Starts,
    /// It would join the line at this place, 1 first.
    Place(usize),
    /// It cannot enter now: a dependency or a collision holds it.
    Blocked,
}

/// Forecast each of `approvals` as if its ticket were approved at `seen.now`,
/// alone, with every real grant and wait left as they are. A hypothesis the
/// ranker refuses has no forecast. Tickets already startable are skipped.
#[must_use]
pub fn forecast(
    history: &[WaitLine],
    seen: &Seen<'_>,
    projects: &BTreeMap<String, CollisionProject>,
    approvals: &[Job],
) -> BTreeMap<String, Forecast> {
    forecast_with_managed_runs(history, seen, projects, approvals, &BTreeMap::new())
}

/// Forecast with the same foreman consumption receipts as the real rank.
#[must_use]
pub fn forecast_with_managed_runs(
    history: &[WaitLine],
    seen: &Seen<'_>,
    projects: &BTreeMap<String, CollisionProject>,
    approvals: &[Job],
    managed: &BTreeMap<String, usize>,
) -> BTreeMap<String, Forecast> {
    let attempts: BuildAttempts<'_> = build_attempts(history, seen, projects);
    let replayed = replay_attempts(history, &attempts);
    approvals
        .iter()
        .filter(|job| seen.startable.iter().all(|real| real.ticket != job.ticket))
        .filter_map(|job| {
            let mut startable = seen.startable.to_vec();
            startable.push(Job {
                go_at: seen.now,
                ..job.clone()
            });
            let hypothetical = Seen {
                startable: &startable,
                ..*seen
            };
            // A refused hypothesis has no forecast: never guess a place.
            let Ok(reading) = read_prepared(
                history,
                &hypothetical,
                None,
                projects,
                &attempts,
                replayed.clone(),
                super::ManagedRuns {
                    consumed: Some(managed),
                    ..super::ManagedRuns::default()
                },
            ) else {
                return None;
            };
            let ticket = job.ticket.as_str();
            let outcome = if reading.granted.iter().any(|live| live.ticket == ticket) {
                Forecast::Starts
            } else if let Some(queued) = reading.waiting.iter().find(|row| row.ticket == ticket) {
                Forecast::Place(queued.place)
            } else {
                Forecast::Blocked
            };
            Some((job.ticket.clone(), outcome))
        })
        .collect()
}
