//! Per-read capacity evidence. Neither the snapshot nor the alternate grants
//! enter lifecycle replay. Keep this wire format independent of wait events.
use super::{
    Grant, Job, JobKind, Lending, Occupied, Size, Slot, SlotSettings, Why,
    collision::{CollisionObservation, CollisionVerdict, Target},
    history::{Event, WaitLine},
    reading::CollisionProject,
};
use jiff::Timestamp;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Snapshot {
    version: u8,
    #[serde(skip)]
    pub(super) at: Timestamp,
    total: usize,
    lending: bool,
    free_before: usize,
    free_after: usize,
    projects: Vec<Project>,
    occupants: Vec<Occupant>,
    candidates: Vec<Candidate>,
    grants: Vec<Granted>,
    counterfactual: Option<Counterfactual>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct Project {
    #[serde(rename = "project")]
    name: String,
    target: Option<Target>,
    cap: Option<usize>,
    parked: bool,
    paused: bool,
    last_start: Option<Timestamp>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct Occupant {
    ticket: String,
    project: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct Candidate {
    ticket: String,
    project: String,
    job: JobKind,
    priority: u8,
    size: Size,
    go_at: Timestamp,
    unblocks: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    first: Option<usize>,
    score: Option<Score>,
    collision_blocked: bool,
    exclusion: Option<Exclusion>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Score {
    Clear,
    ExactOverlap,
    UnknownFootprint,
    UnavailableRoster,
}

fn summarize(verdict: &CollisionVerdict) -> Score {
    match verdict {
        CollisionVerdict::Clear => Score::Clear,
        CollisionVerdict::ExactOverlap { .. } => Score::ExactOverlap,
        CollisionVerdict::UnknownFootprint { .. } => Score::UnknownFootprint,
        CollisionVerdict::UnavailableRoster { .. } => Score::UnavailableRoster,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Exclusion {
    Occupied,
    ProjectUnavailable,
    ProjectPaused,
    NoFreeSlot,
    ProjectCap,
    LendingOff,
    CollisionBlocked,
    Interrupted,
    NotRanked,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct Granted {
    ticket: String,
    project: String,
    job: JobKind,
    slot: Slot,
    why: Why,
}

impl From<Grant> for Granted {
    fn from(grant: Grant) -> Self {
        Self {
            ticket: grant.ticket,
            project: grant.project,
            job: grant.kind,
            slot: grant.slot,
            why: grant.why,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct Counterfactual {
    free_after: usize,
    grants: Vec<Granted>,
}

/// The inputs actually handed to rank, plus the scores on that same cut.
pub(super) struct Inputs<'a> {
    pub at: Timestamp,
    pub jobs: &'a [Job],
    pub occupants: &'a [Occupied],
    pub settings: &'a SlotSettings,
    pub paused: &'a BTreeSet<String>,
    pub starts: &'a BTreeMap<String, Timestamp>,
    pub projects: &'a BTreeMap<String, CollisionProject>,
    pub scores: &'a BTreeMap<String, (JobKind, CollisionObservation)>,
    pub overrides: &'a BTreeMap<String, CollisionObservation>,
    pub skipped: &'a BTreeSet<&'a str>,
    pub blocked: &'a BTreeMap<String, CollisionVerdict>,
}

impl Inputs<'_> {
    pub(super) fn capture(&self, alternate: Option<Vec<Grant>>) -> Snapshot {
        let free = self.settings.total.saturating_sub(self.occupants.len());
        Snapshot {
            version: 2,
            at: self.at,
            total: self.settings.total,
            lending: self.settings.lending == Lending::On,
            free_before: free,
            free_after: free,
            projects: self
                .settings
                .projects
                .iter()
                .map(|p| Project {
                    name: p.name.clone(),
                    target: self
                        .projects
                        .get(&p.name)
                        .and_then(|p| p.git.target.clone()),
                    cap: p.cap,
                    parked: p.parked,
                    paused: self.paused.contains(&p.name),
                    last_start: self.starts.get(&p.name).copied(),
                })
                .collect(),
            occupants: self
                .occupants
                .iter()
                .map(|o| Occupant {
                    ticket: o.ticket.clone(),
                    project: o.project.clone(),
                })
                .collect(),
            candidates: self
                .jobs
                .iter()
                .map(|job| {
                    let score = self
                        .overrides
                        .get(&job.ticket)
                        .or_else(|| {
                            self.scores
                                .get(&job.ticket)
                                .filter(|(kind, _)| *kind == job.kind)
                                .map(|(_, score)| score)
                        })
                        .map(|score| summarize(&score.verdict));
                    let exclusion = if self.skipped.contains(job.ticket.as_str()) {
                        Some(Exclusion::Interrupted)
                    } else if self.blocked.contains_key(&job.ticket) {
                        Some(Exclusion::CollisionBlocked)
                    } else {
                        None
                    };
                    Candidate {
                        ticket: job.ticket.clone(),
                        project: job.project.clone(),
                        job: job.kind,
                        priority: job.priority,
                        size: job.size,
                        go_at: job.go_at,
                        unblocks: job.unblocks,
                        first: job.first,
                        score,
                        collision_blocked: score != Some(Score::Clear),
                        exclusion,
                    }
                })
                .collect(),
            grants: Vec::new(),
            counterfactual: alternate.map(|grants| Counterfactual {
                free_after: free.saturating_sub(grants.len()),
                grants: grants.into_iter().map(Granted::from).collect(),
            }),
        }
    }
}

impl Snapshot {
    /// Record the time of a poll that reused this unchanged capacity evidence.
    pub fn set_observed_at(&mut self, at: Timestamp) {
        self.at = at;
    }

    /// Use the grants that actually transitioned, not speculative rank output.
    pub(super) fn finish(&mut self, occupied: &[Occupied], lines: &[WaitLine]) {
        self.free_after = self.total.saturating_sub(occupied.len());
        self.grants = lines
            .iter()
            .filter_map(|line| {
                (line.event == Event::Granted).then_some(Granted {
                    ticket: line.ticket.clone(),
                    project: line.project.clone(),
                    job: line.job,
                    slot: line.slot?,
                    why: line.why?,
                })
            })
            .collect();
        let granted: BTreeSet<_> = self
            .grants
            .iter()
            .map(|grant| grant.ticket.as_str())
            .collect();
        let busy: BTreeSet<_> = self.occupants.iter().map(|o| o.ticket.as_str()).collect();
        let mut held = BTreeMap::<&str, usize>::new();
        for o in occupied {
            let count = held.entry(&o.project).or_default();
            *count = count.saturating_add(1);
        }
        for candidate in &mut self.candidates {
            if candidate.exclusion.is_some() || granted.contains(candidate.ticket.as_str()) {
                continue;
            }
            let project = self.projects.iter().find(|p| p.name == candidate.project);
            candidate.exclusion = Some(match project {
                _ if busy.contains(candidate.ticket.as_str()) => Exclusion::Occupied,
                Some(p) if p.paused || p.cap == Some(0) => Exclusion::ProjectPaused,
                Some(p) if !p.parked => {
                    if self.free_after == 0 {
                        Exclusion::NoFreeSlot
                    } else if p
                        .cap
                        .is_some_and(|cap| held.get(p.name.as_str()).copied().unwrap_or(0) >= cap)
                    {
                        Exclusion::ProjectCap
                    } else if !self.lending {
                        Exclusion::LendingOff
                    } else {
                        Exclusion::NotRanked
                    }
                }
                _ => Exclusion::ProjectUnavailable,
            });
        }
    }
}
