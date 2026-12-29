//! Path collision evidence and the pure verdict shared by rank and redemption.
mod git;
#[cfg(test)]
pub(crate) use git::LaunchCheckout;
pub use git::{GitSnapshot, snapshot};

use super::JobKind;
use crate::pull::records::is_record;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The source repository, not the ticket checkout or worktree, and the PR base.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
pub struct Target {
    pub repo: String,
    pub branch: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
pub struct Footprint {
    /// Known paths remain evidence even when another source was incomplete.
    pub paths: BTreeSet<String>,
    pub complete: bool,
}

impl Footprint {
    #[must_use]
    pub fn known(paths: BTreeSet<String>) -> Self {
        Self {
            paths,
            complete: true,
        }
    }

    pub fn add(&mut self, other: &Self) {
        self.complete &= other.complete;
        self.paths.extend(other.paths.iter().cloned());
    }

    pub(super) fn without_records(mut self) -> Self {
        self.paths.retain(|path| !is_record(path));
        self
    }

    fn non_records(&self) -> impl Iterator<Item = &String> {
        self.paths.iter().filter(|path| !is_record(path))
    }

    fn known_record_only_or_empty(&self) -> bool {
        self.complete && self.non_records().next().is_none()
    }

    pub(super) fn same_scope(&self, other: &Self) -> bool {
        self.complete == other.complete && self.non_records().eq(other.non_records())
    }

    /// `gh pr list` returns at most 100 files and omits the old name of a rename.
    /// Only an explicit, complete list with both sides accounted for is evidence.
    #[must_use]
    pub fn from_forge<'a>(
        count: Option<u64>,
        files: impl ExactSizeIterator<Item = (&'a str, &'a str)>,
    ) -> Option<Self> {
        let Ok(length) = u64::try_from(files.len()) else {
            return None;
        };
        if length != count? {
            return None;
        }
        let mut paths = BTreeSet::new();
        for (path, change) in files {
            if !matches!(change, "ADDED" | "MODIFIED" | "DELETED")
                || !git_path(path)
                || !paths.insert(path.to_owned())
            {
                return None;
            }
        }
        Some(Self::known(paths))
    }
}

// Git relative names are case-sensitive, and backslash is a literal Git byte.
fn git_path(path: &str) -> bool {
    !path.contains('\0') && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
}

/// A standalone Paths marker and one contiguous literal bullet list in Touches.
/// An empty or malformed list is unknown, never a promise of no edits.
#[must_use]
pub fn intent(body: &str) -> Footprint {
    let mut section = body
        .lines()
        .skip_while(|line| line.trim_end() != "## Touches")
        .skip(1)
        .take_while(|line| !line.starts_with("## "));
    if !section.any(|line| line.trim_end() == "Paths:") {
        return Footprint::default();
    }
    let mut paths = BTreeSet::new();
    let mut complete = true;
    for line in section.by_ref().take_while(|line| !line.trim().is_empty()) {
        let Some(path) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) else {
            complete = false;
            break;
        };
        let path = match path.strip_prefix('`') {
            Some(code) => code.strip_suffix('`').filter(|s| !s.contains('`')),
            None if !path.contains(char::is_whitespace)
                && !path.contains(['`', '[', ']', '*', '?']) =>
            {
                Some(path)
            }
            None => None,
        };
        match path.filter(|p| git_path(p)) {
            Some(path) => {
                paths.insert(path.to_owned());
            }
            None => complete = false,
        }
    }
    if section.any(|line| line.trim_end() == "Paths:") {
        complete = false;
    }
    Footprint {
        complete: complete && !paths.is_empty(),
        paths,
    }
    .without_records()
}

/// One row of a complete open-PR listing. An unreadable pin is not an empty diff.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullPin {
    pub url: String,
    pub number: u64,
    pub head_ref_name: String,
    #[serde(default)]
    pub head_ref_oid: String,
    #[serde(default)]
    pub base_ref_name: String,
    #[serde(default)]
    pub base_ref_oid: String,
    #[serde(default, rename = "isCrossRepository")]
    pub cross_repo: bool,
}

#[derive(Clone, Debug)]
pub struct PullRoster {
    pub repo: String,
    pub at: Timestamp,
    pub open: Vec<PullPin>,
    /// Complete file lists keyed by pull number, from the same read as `open`.
    pub files: BTreeMap<u64, Footprint>,
}

/// Confirmation obtained for a pull absent from a newer open listing.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Settlement {
    Closed,
    Merged { commit: String, pin: PullPin },
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct RetainedPull {
    pub pin: PullPin,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement: Option<Settlement>,
}

/// A roster watermark. Unchanged rows aren't copied into the next line.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct RosterMark {
    pub target: Target,
    pub at: Timestamp,
    pub pulls: Option<Vec<RetainedPull>>,
}

/// Reconstruct the last complete pins per target, plus their newest watermark.
#[must_use]
pub fn rosters(lines: &[super::history::WaitLine]) -> BTreeMap<Target, RosterMark> {
    let mut latest = BTreeMap::<Target, RosterMark>::new();
    for mark in lines
        .iter()
        .filter_map(|line| line.collision_roster.as_ref())
    {
        let entry = latest
            .entry(mark.target.clone())
            .or_insert_with(|| RosterMark::clone(mark));
        if mark.at >= entry.at {
            entry.at = mark.at;
            if let Some(pulls) = &mark.pulls {
                entry.pulls = Some(pulls.clone());
            }
        }
    }
    latest
}

/// Maximum age of pull evidence in a slot read.
pub const ROSTER_FOR: SignedDuration = SignedDuration::from_mins(5);

impl PullRoster {
    #[must_use]
    pub fn current(&self, target: &Target, now: Timestamp) -> bool {
        self.repo == target.repo
            && now.duration_since(self.at) <= ROSTER_FOR
            && self.open.len() < crate::forge::MAX_ROWS
            && self.open.iter().all(|p| {
                !p.base_ref_name.is_empty()
                    && crate::forge::pull_identity(&p.url).is_some_and(|(slug, number)| {
                        number == p.number && slug.eq_ignore_ascii_case(&self.repo)
                    })
            })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Claim {
    /// A build ticket or canonical PR URL.
    pub source: String,
    pub owners: BTreeSet<String>,
    pub target: Target,
    pub active: bool,
    pub footprint: Footprint,
    pub head: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct Blocker {
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub paths: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Missing {
    Target,
    TargetTip,
    PullRoster,
    BuildRoster,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CollisionVerdict {
    Clear,
    ExactOverlap {
        blockers: Vec<Blocker>,
        unknown: Vec<Blocker>,
    },
    UnknownFootprint {
        candidate: bool,
        blockers: Vec<Blocker>,
    },
    UnavailableRoster {
        missing: BTreeSet<Missing>,
    },
}

impl CollisionVerdict {
    /// Whether a history line for `other` already says what this verdict
    /// says: the same kind, start permission, missing evidence and set of
    /// blocking sources. Heads and paths move with every sibling push and
    /// don't count.
    #[must_use]
    pub fn same_logged(&self, other: &Self) -> bool {
        let sources = |blockers: &[Blocker]| -> BTreeSet<String> {
            blockers.iter().map(|b| b.source.clone()).collect()
        };
        match (self, other) {
            (Self::Clear, Self::Clear) => true,
            (
                Self::ExactOverlap { blockers, unknown },
                Self::ExactOverlap {
                    blockers: other_blockers,
                    unknown: other_unknown,
                },
            ) => {
                sources(blockers) == sources(other_blockers)
                    && sources(unknown) == sources(other_unknown)
            }
            (
                Self::UnknownFootprint {
                    candidate,
                    blockers,
                },
                Self::UnknownFootprint {
                    candidate: other_candidate,
                    blockers: other_blockers,
                },
            ) => candidate == other_candidate && sources(blockers) == sources(other_blockers),
            (Self::UnavailableRoster { missing }, Self::UnavailableRoster { missing: other }) => {
                missing == other
            }
            _ => false,
        }
    }

    /// Only the pull roster is missing, which a forge hiccup or a reader that
    /// hasn't refreshed it yet causes. A spell of this is not a change until
    /// it lasts.
    #[must_use]
    pub fn roster_only_missing(&self) -> bool {
        matches!(self, Self::UnavailableRoster { missing } if *missing == BTreeSet::from([Missing::PullRoster]))
    }

    /// Blockers as sources only, so a history line stays small. Start
    /// permission and the kind are unchanged.
    #[must_use]
    pub fn compacted(self) -> Self {
        let sources = |blockers: Vec<Blocker>| -> Vec<Blocker> {
            blockers
                .into_iter()
                .map(|blocker| Blocker {
                    source: blocker.source,
                    head: None,
                    paths: BTreeSet::new(),
                })
                .collect()
        };
        match self {
            Self::ExactOverlap { blockers, unknown } => Self::ExactOverlap {
                blockers: sources(blockers),
                unknown: sources(unknown),
            },
            Self::UnknownFootprint {
                candidate,
                blockers,
            } => Self::UnknownFootprint {
                candidate,
                blockers: sources(blockers),
            },
            other @ (Self::Clear | Self::UnavailableRoster { .. }) => other,
        }
    }

    pub(super) fn permits_start(&self) -> bool {
        match self {
            Self::Clear => true,
            Self::UnknownFootprint {
                candidate,
                blockers,
            } => *candidate && blockers.is_empty(),
            Self::ExactOverlap { .. } | Self::UnavailableRoster { .. } => false,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct CollisionObservation {
    pub target: Option<Target>,
    pub tip: Option<String>,
    pub roster_at: Option<Timestamp>,
    pub footprint: Footprint,
    /// Checkout head proved published or landed while the checkout was clean.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handed_off_head: Option<String>,
    /// Fully known intersections before applying the finishing exception.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub confirmed_overlaps: BTreeMap<String, BTreeSet<String>>,
    pub verdict: CollisionVerdict,
}

impl CollisionObservation {
    /// Whether the fields a replay reads are the same. A replay reads only
    /// the target, footprint, overlaps and handed-off head of an observation,
    /// never its verdict. Time and target-tip changes alone aren't a change.
    #[must_use]
    pub fn same_outcome(&self, other: &Self) -> bool {
        self.target == other.target
            && self.footprint == other.footprint
            && self.handed_off_head == other.handed_off_head
            && self.confirmed_overlaps == other.confirmed_overlaps
    }

    /// The observation as a history line keeps it: the verdict's blockers as
    /// sources only. Everything a replay reads is kept as is.
    #[must_use]
    pub fn compacted(mut self) -> Self {
        self.verdict = self.verdict.compacted();
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CollisionInput<'a> {
    pub ticket: &'a str,
    pub job: JobKind,
    pub target: Option<&'a Target>,
    pub tip: Option<&'a str>,
    pub roster_at: Option<Timestamp>,
    pub footprint: &'a Footprint,
    pub missing: &'a BTreeSet<Missing>,
    pub claims: &'a [Claim],
    /// Previously confirmed exact paths, keyed by inactive sibling identity.
    pub before_round: &'a BTreeMap<String, BTreeSet<String>>,
}

impl CollisionInput<'_> {
    #[must_use]
    pub fn observe(&self) -> CollisionObservation {
        let mut confirmed_overlaps = BTreeMap::new();
        let verdict = self.evaluate(&mut confirmed_overlaps);
        CollisionObservation {
            target: self.target.cloned(),
            tip: self.tip.map(str::to_owned),
            roster_at: self.roster_at,
            footprint: self.footprint.clone().without_records(),
            handed_off_head: None,
            confirmed_overlaps,
            verdict,
        }
    }

    /// Decision order: unresolved roster, exact matches, incomplete footprints,
    /// clear. A known no-file job needs no comparable footprint, but still needs
    /// a roster. An unknown job alone has no blocker but still records unknown intent.
    #[must_use]
    pub fn verdict(&self) -> CollisionVerdict {
        self.evaluate(&mut BTreeMap::new())
    }

    fn evaluate(&self, confirmed: &mut BTreeMap<String, BTreeSet<String>>) -> CollisionVerdict {
        let Some(target) = self.target else {
            let mut missing = self.missing.clone();
            missing.insert(Missing::Target);
            return CollisionVerdict::UnavailableRoster { missing };
        };
        if !self.missing.is_empty() {
            return CollisionVerdict::UnavailableRoster {
                missing: self.missing.clone(),
            };
        }
        if self.footprint.known_record_only_or_empty() {
            return CollisionVerdict::Clear;
        }
        let mut exact = Vec::new();
        let mut unknown = Vec::new();
        for claim in self
            .claims
            .iter()
            .filter(|claim| &claim.target == target && !claim.owners.contains(self.ticket))
        {
            if claim.footprint.known_record_only_or_empty() {
                continue;
            }
            let block = |paths| Blocker {
                source: claim.source.clone(),
                head: claim.head.clone(),
                paths,
            };
            let exempt = |path: &String| {
                self.job.finishing()
                    && !claim.active
                    && self.footprint.complete
                    && claim.footprint.complete
                    && self
                        .before_round
                        .get(&claim.source)
                        .is_some_and(|before| before.contains(path))
            };
            let shared = self
                .footprint
                .paths
                .intersection(&claim.footprint.paths)
                .filter(|path| !is_record(path));
            if self.footprint.complete && claim.footprint.complete {
                let known: BTreeSet<_> = shared.clone().cloned().collect();
                if !known.is_empty() {
                    confirmed.insert(claim.source.clone(), known);
                }
            }
            let paths: BTreeSet<_> = shared.filter(|path| !exempt(path)).cloned().collect();
            if !paths.is_empty() {
                exact.push(block(paths));
            }
            if !claim.footprint.complete || !self.footprint.complete {
                unknown.push(block(BTreeSet::new()));
            }
        }
        if !exact.is_empty() {
            CollisionVerdict::ExactOverlap {
                blockers: exact,
                unknown,
            }
        } else if !self.footprint.complete || !unknown.is_empty() {
            CollisionVerdict::UnknownFootprint {
                candidate: !self.footprint.complete,
                blockers: unknown,
            }
        } else {
            CollisionVerdict::Clear
        }
    }
}
