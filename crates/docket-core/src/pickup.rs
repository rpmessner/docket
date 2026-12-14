//! Pickup is a projection, never a second ticket status.
pub mod retention;

use crate::question::{Question, State};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    pub reason: String,
    pub waits_on: String,
    pub by: String,
    pub at: String,
    pub approved_at: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pickup {
    Building,
    Held,
    WaitingOnYou,
    WaitingForSlot,
    Unclaimed,
}

impl Pickup {
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::WaitingOnYou => "waiting_on_you",
            Self::WaitingForSlot => "waiting_for_slot",
            Self::Building | Self::Held | Self::Unclaimed => self.label(),
        }
    }
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Building => "building",
            Self::Held => "held",
            Self::WaitingOnYou => "waiting on you",
            Self::WaitingForSlot => "waiting for a slot",
            Self::Unclaimed => "unclaimed",
        }
    }
}

/// Owner handoff ends a claim's building fallback, not a live build.
#[must_use]
pub fn building(ticket: &crate::Ticket, hold: Option<&Hold>, live: bool) -> bool {
    live || (hold.is_some_and(|h| h.waits_on != "owner")
        && ticket.status() == crate::Status::InProgress)
}

#[must_use]
pub fn classify(building: bool, hold: Option<&str>, question: bool, pull: bool) -> Pickup {
    use Pickup::{Building, Held, Unclaimed, WaitingOnYou};
    let rules = [
        (building, Building),
        (hold.is_some_and(|target| target != "owner"), Held),
        (hold == Some("owner") || question || pull, WaitingOnYou),
    ];
    rules
        .into_iter()
        .find_map(|(matches, state)| matches.then_some(state))
        .unwrap_or(Unclaimed)
}

#[must_use]
pub fn open_question<'a>(questions: &'a [Question], id: &str) -> Option<&'a Question> {
    questions
        .iter()
        .find(|q| q.header.status == State::Open && q.header.ticket.as_deref() == Some(id))
}
