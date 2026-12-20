//! Per-read capacity evidence. Neither the snapshot nor the alternate grants
//! enter lifecycle replay. Keep this wire format independent of wait events.
use super::{
    Grant, Job, JobKind, Lending, Occupied, Size, Slot, SlotSettings, Why,
    collision::{Claim, CollisionInput, CollisionObservation, CollisionVerdict, Target},
    history::{Event, WaitLine},
    rank,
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
    counterfactual: Counterfactual,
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

fn summarize(verdict: &CollisionVerdict) -> (Score, bool) {
    match verdict {
        CollisionVerdict::Clear => (Score::Clear, false),
        CollisionVerdict::ExactOverlap { .. } => (Score::ExactOverlap, true),
        CollisionVerdict::UnknownFootprint { blockers, .. } => {
            (Score::UnknownFootprint, !blockers.is_empty())
        }
        CollisionVerdict::UnavailableRoster { .. } => (Score::UnavailableRoster, true),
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
    pub scores: BTreeMap<&'a str, &'a CollisionObservation>,
}

impl Inputs<'_> {
    pub(super) fn capture(&self) -> Snapshot {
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
                        .scores
                        .get(job.ticket.as_str())
                        .map(|value| summarize(&value.verdict));
                    Candidate {
                        ticket: job.ticket.clone(),
                        project: job.project.clone(),
                        job: job.kind,
                        priority: job.priority,
                        size: job.size,
                        go_at: job.go_at,
                        unblocks: job.unblocks,
                        score: score.map(|(kind, _)| kind),
                        collision_blocked: score.is_none_or(|(_, blocked)| blocked),
                        exclusion: None,
                    }
                })
                .collect(),
            grants: Vec::new(),
            counterfactual: self.counterfactual(),
        }
    }

    /// A one-read simulation, not a second timeline. Existing occupants stay
    /// fixed; each hypothetical grant can block subsequent picks in this read.
    fn counterfactual(&self) -> Counterfactual {
        let mut jobs: Vec<Job> = self
            .jobs
            .iter()
            .filter(|job| {
                self.scores
                    .get(job.ticket.as_str())
                    .is_some_and(|value| !summarize(&value.verdict).1)
            })
            .cloned()
            .collect();
        let mut occupied = self.occupants.to_vec();
        let mut grants = Vec::new();
        while let Some(grant) = rank(&jobs, &occupied, self.settings, self.paused, self.starts)
            .into_iter()
            .next()
        {
            let claim = self.scores.get(grant.ticket.as_str()).and_then(|winner| {
                Some(Claim {
                    source: grant.ticket.clone(),
                    owners: BTreeSet::from([grant.ticket.clone()]),
                    target: winner.target.clone()?,
                    active: true,
                    footprint: winner.footprint.clone(),
                    head: None,
                })
            });
            jobs.retain(|job| {
                job.ticket != grant.ticket
                    && claim.as_ref().is_none_or(|claim| {
                        self.scores
                            .get(job.ticket.as_str())
                            .is_some_and(|score| !blocks_new_claim(job, score, claim))
                    })
            });
            occupied.push(Occupied {
                ticket: grant.ticket.clone(),
                project: grant.project.clone(),
            });
            grants.push(Granted::from(grant));
        }
        Counterfactual {
            free_after: self.settings.total.saturating_sub(occupied.len()),
            grants,
        }
    }
}

fn blocks_new_claim(job: &Job, score: &CollisionObservation, claim: &Claim) -> bool {
    if score.target.as_ref() != Some(&claim.target) {
        return false;
    }
    let verdict = CollisionInput {
        ticket: &job.ticket,
        job: job.kind,
        target: score.target.as_ref(),
        tip: score.tip.as_deref(),
        roster_at: score.roster_at,
        footprint: &score.footprint,
        missing: &BTreeSet::new(),
        claims: std::slice::from_ref(claim),
        // A new grant is active, so no pre-round exemption applies to it.
        before_round: &BTreeMap::new(),
    }
    .verdict();
    summarize(&verdict).1
}

impl Snapshot {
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
            if granted.contains(candidate.ticket.as_str()) {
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
