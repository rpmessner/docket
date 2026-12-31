//! Build slots: which waiting job gets the next one (docs/specs/build-slots.md).
//!
//! No IO and no clock. The caller loads repositories, the live snapshot, the
//! settings and the wait history, and applies the grants and lifecycle effects.
pub mod admission;
mod capacity_journal;
pub mod collision;
pub mod history;
pub mod inputs;
pub mod lifecycle;
pub mod line;
pub mod notice;
pub mod pause;
mod rank;
pub mod reading;
pub mod report;
mod snapshot;
pub(crate) mod wait_reason;

pub use rank::{TIERS, rank};

use jiff::Timestamp;

/// What a job asks a slot for. Design rounds and `--self` builds rank as new starts.
#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    New,
    DesignRound,
    FixRound,
    Resume,
    StepUp,
    AfterPick,
    #[serde(rename = "self")]
    SelfBuild,
}

impl JobKind {
    /// A finishing job named as on the wire: `fix_round`, `resume`, `step_up` or `after_pick`.
    #[must_use]
    pub fn finishing_named(word: &str) -> Option<Self> {
        match word {
            "fix_round" => Some(Self::FixRound),
            "resume" => Some(Self::Resume),
            "step_up" => Some(Self::StepUp),
            "after_pick" => Some(Self::AfterPick),
            _ => None,
        }
    }

    /// Finishing work is a job on a ticket whose build already exists (decision 7).
    #[must_use]
    pub const fn finishing(self) -> bool {
        match self {
            Self::FixRound | Self::Resume | Self::StepUp | Self::AfterPick => true,
            Self::New | Self::DesignRound | Self::SelfBuild => false,
        }
    }
}

/// Jev's size bucket. A missing or low-confidence score counts as medium.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }
}

/// A waiting job, with every input the tiers read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Job {
    pub ticket: String,
    /// The repository's ticket prefix.
    pub project: String,
    pub kind: JobKind,
    pub priority: u8,
    pub size: Size,
    /// The Go clock of decision 14.
    pub go_at: Timestamp,
    /// Open Go tickets waiting on this one (decision 10).
    pub unblocks: u32,
    /// Place of the earliest owner choice this job serves, if any.
    pub first: Option<usize>,
}

/// A granted or running job. Both hold a slot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Occupied {
    pub ticket: String,
    pub project: String,
}

/// Whether an idle project's guaranteed slot goes to other work (decision 5).
/// `Off` is the nwi.7 prototype's rule, kept to replay it against the real one.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Lending {
    #[default]
    On,
    Off,
}

/// One configured project.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectSlots {
    /// The repository's ticket prefix.
    pub name: String,
    pub parked: bool,
    /// Optional per-project ceiling, applied after the guarantee (decision 12).
    pub cap: Option<usize>,
}

/// The machine's slot settings. Until the settings file lands this is a plain
/// value the caller builds.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SlotSettings {
    /// Total builds on this machine (decision 18).
    pub total: usize,
    /// Configured projects in project order, top first; unlisted ones already
    /// appended in `repos` order (decision 13).
    pub projects: Vec<ProjectSlots>,
    pub lending: Lending,
}

impl SlotSettings {
    /// Shared limit = total − unparked projects, never below 0.
    #[must_use]
    pub fn shared(&self) -> usize {
        self.total.saturating_sub(self.unparked().count())
    }

    fn guarantees_in_use(&self, has_slot: impl Fn(&str) -> bool) -> usize {
        self.unparked()
            .filter(|project| has_slot(&project.name))
            .count()
    }

    fn unparked(&self) -> impl Iterator<Item = &ProjectSlots> {
        self.projects.iter().filter(|project| !project.parked)
    }
}

/// Which slot a grant takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    /// Its project's own slot, outside the shared limit.
    Guaranteed,
    /// The shared limit.
    Shared,
    /// An idle project's guaranteed slot, lent until that project has work.
    Lent,
}

/// One ranking tier of decision 9, highest first in [`TIERS`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Finishing,
    First,
    Unblocker,
    UnblockCount,
    ProjectOrder,
    Priority,
    Size,
    TimeSinceGo,
    TicketId,
}

/// Why a job got its grant. On the wire one word: `guarantee`, `room` or the tier's name.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(from = "WhyWord", into = "WhyWord")]
pub enum Why {
    /// Its project had waiting work and nothing granted or running.
    Guarantee,
    /// The tier that put it ahead of the best job still waiting.
    Tier(Tier),
    /// No eligible job was left waiting for room.
    Room,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
enum WhyWord {
    Pass(Pass),
    Tier(Tier),
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Pass {
    Guarantee,
    Room,
}

impl From<WhyWord> for Why {
    fn from(word: WhyWord) -> Self {
        match word {
            WhyWord::Pass(Pass::Guarantee) => Self::Guarantee,
            WhyWord::Pass(Pass::Room) => Self::Room,
            WhyWord::Tier(tier) => Self::Tier(tier),
        }
    }
}

impl From<Why> for WhyWord {
    fn from(why: Why) -> Self {
        match why {
            Why::Guarantee => Self::Pass(Pass::Guarantee),
            Why::Room => Self::Pass(Pass::Room),
            Why::Tier(tier) => Self::Tier(tier),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grant {
    pub ticket: String,
    pub project: String,
    pub kind: JobKind,
    pub slot: Slot,
    pub why: Why,
}
