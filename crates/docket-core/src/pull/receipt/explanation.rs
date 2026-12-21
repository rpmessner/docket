use super::{Allowed, Refused};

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
