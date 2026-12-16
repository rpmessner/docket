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
    /// Joined on read; never saved in the hold file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_text: Option<String>,
}

#[must_use]
pub fn ask_id(id: &str) -> bool {
    let Some((prefix, tail)) = id.split_once('-') else {
        return false;
    };
    let Some((kind, suffix)) = tail.split_once('-') else {
        return false;
    };
    crate::valid_id(&format!("{prefix}-1"))
        && match kind {
            "q" => suffix.len() == 16 && suffix.bytes().all(|b| b.is_ascii_hexdigit()),
            "s" => {
                !suffix.is_empty()
                    && suffix
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
            }
            _ => false,
        }
}

impl Hold {
    #[must_use]
    pub fn instruction(&self) -> &str {
        if ask_id(&self.waits_on) {
            // Never turn a coordinator note into an instruction if the target goes offline.
            self.ask_text.as_deref().unwrap_or(&self.waits_on)
        } else {
            &self.reason
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pickup {
    Building,
    TurnEnded,
    BuildBlocked,
    BuildError,
    Held,
    NeedsDesign,
    InReview,
    WaitingOnYou,
    WaitingForSlot,
    WaitingForUndo,
    Unclaimed,
}

impl From<crate::herdr::Turn> for Pickup {
    fn from(turn: crate::herdr::Turn) -> Self {
        use crate::herdr::Turn;
        match turn {
            Turn::Building => Self::Building,
            Turn::Ended => Self::TurnEnded,
            Turn::Blocked => Self::BuildBlocked,
            Turn::Error => Self::BuildError,
        }
    }
}

impl Pickup {
    #[must_use]
    pub fn for_ticket(self, ticket: &crate::Ticket) -> Self {
        self.at(ticket, jiff::Timestamp::now())
    }

    #[must_use]
    pub fn at(self, ticket: &crate::Ticket, now: jiff::Timestamp) -> Self {
        if self == Self::Unclaimed
            && ticket.owner_request().is_some_and(|r| {
                r.state(now, crate::Status::Open, Some(false))
                    == crate::owner_request::State::Waiting
            })
        {
            Self::WaitingForUndo
        } else {
            self
        }
    }

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::TurnEnded => "turn_ended",
            Self::BuildBlocked => "build_blocked",
            Self::BuildError => "build_error",
            Self::NeedsDesign => "needs_design",
            Self::InReview => "in_review",
            Self::WaitingOnYou => "waiting_on_you",
            Self::WaitingForSlot => "waiting_for_slot",
            Self::WaitingForUndo => "waiting_for_undo",
            Self::Building | Self::Held | Self::Unclaimed => self.label(),
        }
    }
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Building => "building",
            Self::TurnEnded => "turn ended",
            Self::BuildBlocked => "build blocked",
            Self::BuildError => "build error",
            Self::Held => "held",
            Self::NeedsDesign => "Needs design approval",
            Self::InReview => "in review",
            Self::WaitingOnYou => "waiting on you",
            Self::WaitingForSlot => "waiting for a slot",
            Self::WaitingForUndo => "waiting for Undo",
            Self::Unclaimed => "unclaimed",
        }
    }
}

/// Owner handoff ends a claim's building fallback, not a live build.
#[must_use]
pub fn building(ticket: &crate::Ticket, hold: Option<&Hold>, live: bool) -> bool {
    live || (hold.is_some_and(|h| h.waits_on != "owner" && !ask_id(&h.waits_on))
        && ticket.status() == crate::Status::InProgress)
}

#[must_use]
pub fn classify(building: bool, hold: Option<&str>, question: bool, pull: bool) -> Pickup {
    classify_turn(None, building, hold, question, pull)
}

/// A real terminal supersedes the claim fallback. Only a running build outranks a wait.
#[must_use]
pub fn classify_turn(
    turn: Option<crate::herdr::Turn>,
    fallback: bool,
    hold: Option<&str>,
    question: bool,
    pull: bool,
) -> Pickup {
    dispatch(turn, fallback, hold, None, question, pull)
}

/// A design wait precedes generic asks, but never a build or explicit hold.
/// An open pull alone is review, after every owner wait.
#[must_use]
pub fn dispatch(
    turn: Option<crate::herdr::Turn>,
    fallback: bool,
    hold: Option<&str>,
    design: Option<&str>,
    ask: bool,
    pull: bool,
) -> Pickup {
    use Pickup::{Building, Held, InReview, NeedsDesign, Unclaimed, WaitingOnYou};
    let building = turn.map_or(fallback, |t| t == crate::herdr::Turn::Building);
    let owner = hold.is_some_and(|target| target == "owner" || ask_id(target));
    let rules = [
        (building, Building),
        (hold.is_some() && !owner, Held),
        (owner, WaitingOnYou),
        (design.is_some(), NeedsDesign),
        (ask, WaitingOnYou),
        (pull, InReview),
    ];
    rules
        .into_iter()
        .find_map(|(matches, state)| matches.then_some(state))
        .unwrap_or_else(|| turn.map_or(Unclaimed, Pickup::from))
}

#[must_use]
pub fn open_question<'a>(questions: &'a [Question], id: &str) -> Option<&'a Question> {
    questions
        .iter()
        .find(|q| q.header.status == State::Open && q.header.ticket.as_deref() == Some(id))
}
