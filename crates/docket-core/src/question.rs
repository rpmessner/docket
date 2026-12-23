//! Question lifecycle. Only a successful publication can yield a notification.
use serde::{Deserialize, Serialize};
pub mod delivery;
pub(crate) mod design;
pub use design::{DesignOptions, DesignVerdict, design_wait};
mod record;
pub mod review;
pub(crate) use record::local_evidence;
mod store;
pub use record::{Asker, Draft, Entry, Header, Question, pull_identity};
pub use store::{Change, QuestionDisplay, Questions, UnreadableQuestion, abandonment};

#[cfg(test)]
mod tests;

docket_fsm::machine! {
    states { Absent, Open, SetAside, NeedsEvidence, Answered, Withdrawn }
    events { Create, Answer, AgentAnswer, SetAside, RequestEvidence, AddEvidence, Reopen, Withdraw }
    effects { RecordAnswer, ClearAnswer, Publish, Notify }
    refusals { OwnerOnly, InvalidTransition }
    transitions {
        Absent + Create => Open / [Publish];
        Open | SetAside + Answer => Answered / [RecordAnswer, Publish, Notify];
        Open + SetAside => SetAside / [Publish];
        Open | SetAside + RequestEvidence => NeedsEvidence / [Publish, Notify];
        NeedsEvidence + AddEvidence => Open / [Publish];
        Answered + Reopen => Open / [ClearAnswer, Publish, Notify];
        Open | SetAside | NeedsEvidence + Withdraw => Withdrawn / [Publish];
    }
    refuse {
        Open | SetAside | NeedsEvidence | Answered | Withdrawn + Create => InvalidTransition;
        Absent | NeedsEvidence | Answered | Withdrawn + Answer => InvalidTransition;
        Absent | Open | SetAside | NeedsEvidence | Answered | Withdrawn + AgentAnswer => OwnerOnly;
        Absent | SetAside | NeedsEvidence | Answered | Withdrawn + SetAside => InvalidTransition;
        Absent | NeedsEvidence | Answered | Withdrawn + RequestEvidence => InvalidTransition;
        Absent | Open | SetAside | Answered | Withdrawn + AddEvidence => InvalidTransition;
        Absent | Open | SetAside | NeedsEvidence | Withdrawn + Reopen => InvalidTransition;
        Absent | Answered | Withdrawn + Withdraw => InvalidTransition;
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Confirm,
    Choice,
    Design,
    Multi,
    Text,
    /// Owner review of a research ticket's results (docket-u0h).
    Review,
}

impl Kind {
    #[must_use]
    pub const fn allows_standing_answer(self) -> bool {
        matches!(self, Self::Text | Self::Choice)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Accept,
    Write(String),
    Pick(Vec<String>),
    SetAside,
    RequestEvidence,
    AddEvidence(Vec<String>),
    Reopen,
    Withdraw,
    /// The owner's finished review of research results.
    Review(review::Verdict),
}

impl State {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::Open => "open",
            Self::SetAside => "set aside",
            Self::NeedsEvidence => "needs evidence",
            Self::Answered => "answered",
            Self::Withdrawn => "withdrawn",
        }
    }
    #[must_use]
    pub fn accepted(self, kind: Kind, answer: Option<&Action>) -> bool {
        self == Self::Answered && kind == Kind::Confirm && matches!(answer, Some(Action::Accept))
    }
}
