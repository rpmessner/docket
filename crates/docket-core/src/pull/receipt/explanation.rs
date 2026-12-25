use super::{Allowed, Refused};
use crate::rules::{Evidence, Fact, Pull};

/// The type read from the owner registry, independently of factory policy availability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectType {
    Production,
    Personal,
    Prototyping,
    #[default]
    Unknown,
}

impl ProjectType {
    pub(super) fn from_kind(kind: &str) -> Self {
        match kind {
            "production" => Self::Production,
            "personal" => Self::Personal,
            "prototyping" => Self::Prototyping,
            _ => Self::Unknown,
        }
    }
}

/// An evidence requirement at the evaluated head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requirement {
    Satisfied,
    Unmet,
    Unreadable,
}

/// Eligibility of the pull's changes for the typed route alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeCheck {
    Clear,
    ProtectedPath,
    OneWay,
    Unreadable,
}

impl ChangeCheck {
    /// The facts about the changes this check read: `(one_way, named_folders)`.
    /// A change whose files cannot be read leaves the folders unreadable, which counts as a match.
    pub(crate) const fn facts(self) -> (Fact, Fact) {
        match self {
            Self::Clear => (Fact::Known(false), Fact::Known(false)),
            Self::OneWay => (Fact::Known(true), Fact::Known(false)),
            Self::ProtectedPath => (Fact::Known(false), Fact::Known(true)),
            Self::Unreadable => (Fact::Known(false), Fact::Unreadable),
        }
    }
}

impl Requirement {
    pub(crate) const fn evidence(self) -> Evidence {
        match self {
            Self::Satisfied => Evidence::Met,
            Self::Unmet => Evidence::Unmet,
            Self::Unreadable => Evidence::Unreadable,
        }
    }
}

/// How far the evaluator got with the typed route, regardless of the final verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedPolicy {
    NotApplicable,
    NotEvaluated,
    PolicyUnavailable,
    Evaluated {
        gate: Requirement,
        /// No review requirement for a gate-only policy.
        review: Option<Requirement>,
        changes: ChangeCheck,
    },
}

impl TypedPolicy {
    /// What the typed route read about this pull, as facts for `rules::answer`. Nothing was
    /// read (production, watch-only, unavailable policy): every fact is not there yet.
    #[must_use]
    pub fn facts(&self) -> Pull {
        let Self::Evaluated {
            gate,
            review,
            changes,
        } = *self
        else {
            return Pull::default();
        };
        let (one_way, named_folders) = changes.facts();
        Pull {
            one_way,
            named_folders,
            gate: gate.evidence(),
            review: review.map_or(Evidence::NotYet, Requirement::evidence),
            ..Pull::default()
        }
    }
}

/// An open pull's evaluation, bound to the URL and exact head supplied by the reader.
/// Only `verdict` says whether the head is allowed and by which route. In particular,
/// satisfied typed requirements do not imply that linked freshness or blockers passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeEvaluation<'a> {
    pub pull: &'a str,
    pub head: &'a str,
    pub project_type: ProjectType,
    pub typed: TypedPolicy,
    pub verdict: Result<Allowed, Refused>,
}
