//! Pickup is a projection, never a second ticket status.
pub mod kind;
pub mod retention;
pub(crate) mod slot_wait;

use crate::question::{Question, State};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::OnceLock};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionKind {
    Auth,
    Quota,
    Harness,
}

impl ConditionKind {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auth" => Some(Self::Auth),
            "quota" => Some(Self::Quota),
            "harness" => Some(Self::Harness),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auth => "auth",
            Self::Quota => "quota",
            Self::Harness => "harness",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldOwner {
    Owner,
    Coordinator,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HoldKind<'a> {
    Owner,
    Instruction,
    Rescope,
    Ticket,
    Ask,
    Pull,
    Condition(ConditionKind),
    Until(jiff::Timestamp),
    Machine(&'a str),
    ParkedRepo(&'a Path),
}

fn utc_deadline(text: &str) -> Option<jiff::Timestamp> {
    // Jiff also accepts ISO 8601 forms that aren't RFC 3339, such as omitted seconds.
    static SHAPE: OnceLock<Result<regex::Regex, regex::Error>> = OnceLock::new();
    let Ok(shape) = SHAPE.get_or_init(|| {
        regex::Regex::new(r"\A[0-9]{4}-[0-9]{2}-[0-9]{2}[Tt][0-9]{2}:[0-9]{2}:[0-9]{2}(?:\.[0-9]{1,9})?(?:[Zz]|\+00:00)\z")
    }) else {
        return None;
    };
    if !shape.is_match(text) {
        return None;
    }
    let Ok(at) = text.parse() else {
        return None;
    };
    Some(at)
}

impl<'a> HoldKind<'a> {
    #[must_use]
    pub fn parse(text: &'a str) -> Option<Self> {
        if let Some(path) = text.strip_prefix("parked-repo:") {
            let checkout = Path::new(path);
            return (checkout.is_absolute() && !path.contains(char::is_control))
                .then_some(Self::ParkedRepo(checkout));
        }
        if let Some(id) = text.strip_prefix("instruction:") {
            return (id.len() == 12 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
                .then_some(Self::Instruction);
        }
        if let Some(name) = text.strip_prefix("condition:") {
            return ConditionKind::parse(name).map(Self::Condition);
        }
        if let Some(date) = text.strip_prefix("until:") {
            return utc_deadline(date).map(Self::Until);
        }
        if let Some(name) = text.strip_prefix("machine:") {
            return crate::herdr::valid_machine_name(name).then_some(Self::Machine(name));
        }
        match text {
            "owner" => Some(Self::Owner),
            "rescope" => Some(Self::Rescope),
            id if crate::valid_id(id) => Some(Self::Ticket),
            id if ask_id(id) => Some(Self::Ask),
            url if crate::forge::pull_identity(url).is_some() => Some(Self::Pull),
            _ => None,
        }
    }

    #[must_use]
    pub const fn event(self) -> kind::Event {
        match self {
            Self::Owner => kind::Event::Owner,
            Self::Ask => kind::Event::Ask,
            Self::Rescope | Self::Machine(_) => kind::Event::Rescope,
            Self::Instruction => kind::Event::Instruction,
            Self::Ticket => kind::Event::Ticket,
            Self::Pull => kind::Event::Pull,
            Self::Condition(_) => kind::Event::Condition,
            Self::Until(_) => kind::Event::Until,
            Self::ParkedRepo(_) => kind::Event::ParkedRepo,
        }
    }

    fn effects(self) -> &'static [kind::Effect] {
        match kind::step(kind::State::Unheld, self.event()) {
            Ok(next) => next.effects,
            Err(_) => &[],
        }
    }

    #[must_use]
    pub fn owner(self) -> HoldOwner {
        if self.effects().contains(&kind::Effect::OwnerWait) {
            HoldOwner::Owner
        } else {
            HoldOwner::Coordinator
        }
    }

    #[must_use]
    pub fn preserves_claim_fallback(self) -> bool {
        self.effects().contains(&kind::Effect::PreservesClaim)
    }

    #[must_use]
    pub fn requires_recheck(self) -> bool {
        self.effects().contains(&kind::Effect::RequireRecheck)
    }

    #[must_use]
    pub const fn condition(self) -> Option<ConditionKind> {
        match self {
            Self::Condition(kind) => Some(kind),
            Self::Owner
            | Self::Instruction
            | Self::Rescope
            | Self::Ticket
            | Self::Ask
            | Self::Pull
            | Self::Until(_)
            | Self::Machine(_)
            | Self::ParkedRepo(_) => None,
        }
    }

    #[must_use]
    pub fn pickup(self) -> Pickup {
        match self.owner() {
            HoldOwner::Owner => Pickup::WaitingOnYou,
            HoldOwner::Coordinator => Pickup::Held,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recheck {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<String>,
}

impl Recheck {
    #[must_use]
    pub fn valid(&self) -> bool {
        if self.command.is_none() && self.reset_at.is_none() {
            return false;
        }
        let command_ok = self
            .command
            .as_deref()
            .is_none_or(|cmd| !cmd.trim().is_empty() && !cmd.contains(char::is_control));
        let reset_ok = self
            .reset_at
            .as_deref()
            .is_none_or(|s| s.ends_with('Z') && s.parse::<jiff::Timestamp>().is_ok());
        command_ok && reset_ok
    }

    #[must_use]
    pub fn reset_passed(&self, now: jiff::Timestamp) -> bool {
        self.reset_at
            .as_deref()
            .is_some_and(|s| s.parse::<jiff::Timestamp>().is_ok_and(|at| at <= now))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    pub reason: String,
    pub waits_on: String,
    pub by: String,
    pub at: String,
    pub approved_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recheck: Option<Recheck>,
    /// Joined on read; never saved in the hold file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_text: Option<String>,
    /// Joined on read; never saved in the hold file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<HoldOwner>,
    /// Joined on read for timed and condition holds; never saved in the hold file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearable: Option<bool>,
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
    pub fn kind(&self) -> Option<HoldKind<'_>> {
        HoldKind::parse(&self.waits_on)
    }

    #[must_use]
    pub fn condition(&self) -> Option<ConditionKind> {
        self.kind().and_then(HoldKind::condition)
    }

    #[must_use]
    pub fn is_clearable_at(&self, now: jiff::Timestamp) -> bool {
        let Some(hold_kind) = self.kind() else {
            return false;
        };
        let Ok(entered) = kind::step(kind::State::Unheld, hold_kind.event()) else {
            return false;
        };
        let event = if self.recheck.as_ref().is_some_and(|r| r.reset_passed(now)) {
            kind::Event::ResetPassed
        } else {
            kind::Event::ResetPending
        };
        kind::step(entered.to, event)
            .is_ok_and(|next| next.effects.contains(&kind::Effect::ReportClearable))
    }

    pub fn populate_derived(&mut self, now: jiff::Timestamp) {
        self.owner = self.kind().map(HoldKind::owner);
        self.clearable = self
            .kind()
            .filter(|k| k.requires_recheck())
            .map(|_| self.is_clearable_at(now));
    }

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

// Keep the exhaustive list for the wire drift test tied to the enum declaration.
macro_rules! pickups {
    ($( $(#[$meta:meta])* $variant:ident, )+) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Pickup {
            $($(#[$meta])* $variant,)+
        }

        #[cfg(test)]
        impl Pickup {
            const ALL: &'static [Self] = &[$(Self::$variant,)+];
        }
    };
}

pickups! {
    Building,
    TurnEnded,
    BuildBlocked,
    BuildError,
    Held,
    Paused,
    NeedsDesign,
    InReview,
    WaitingOnYou,
    WaitingForSlot,
    /// Holds a live slot grant and has not started.
    Granted,
    WaitingForUndo,
    /// Wayfinder work for the owner's map session. Never a build, slot or wake.
    Map,
    Unclaimed,
}

impl From<crate::herdr::Turn> for Pickup {
    fn from(turn: crate::herdr::Turn) -> Self {
        use crate::herdr::Turn;
        match turn {
            Turn::Building => Self::Building,
            Turn::Ended => Self::TurnEnded,
            Turn::Blocked => Self::BuildBlocked,
            // A dead agent stops like an errored one; the stalled list gives the reason.
            Turn::Error | Turn::Dead => Self::BuildError,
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
        if self != Self::Unclaimed {
            self
        } else if ticket
            .owner_request()
            .is_some_and(|r| r.phase(now) == crate::owner_request::State::Waiting)
        {
            Self::WaitingForUndo
        } else if map_work(ticket) {
            Self::Map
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
            Self::Granted => "granted",
            Self::WaitingForUndo => "waiting_for_undo",
            Self::Building | Self::Held | Self::Paused | Self::Unclaimed | Self::Map => {
                self.label()
            }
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
            Self::Paused => "paused",
            Self::NeedsDesign => "Needs design approval",
            Self::InReview => "in review",
            Self::WaitingOnYou => "waiting on you",
            Self::WaitingForSlot => "waiting for a slot",
            Self::Granted => "slot granted",
            Self::WaitingForUndo => "waiting for Undo",
            Self::Unclaimed => "unclaimed",
            Self::Map => "map",
        }
    }
}

/// Labels of the wayfinder ticket types that the owner's map session works, not a build.
const MAP_LABELS: [&str; 5] = [
    "wayfinder:map",
    "wayfinder:research",
    "wayfinder:prototype",
    "wayfinder:grilling",
    "wayfinder:task",
];

/// Map work is claimed by the owner's map session, so it never waits for a build slot.
#[must_use]
pub fn map_work(ticket: &crate::Ticket) -> bool {
    ticket
        .labels
        .iter()
        .any(|label| MAP_LABELS.contains(&label.as_str()))
}

/// The nearest map, including the ticket itself when it is labelled `wayfinder:map`.
#[must_use]
pub fn map_epic<'a>(repo: &'a crate::Repository, ticket: &'a crate::Ticket) -> Option<&'a str> {
    if ticket.labels.iter().any(|label| label == "wayfinder:map") {
        return Some(&ticket.id);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut parent = ticket.parent.as_deref();
    while let Some(id) = parent {
        if !seen.insert(id) {
            return None;
        }
        let ancestor = repo.get(id)?;
        if ancestor.labels.iter().any(|label| label == "wayfinder:map") {
            return Some(&ancestor.id);
        }
        parent = ancestor.parent.as_deref();
    }
    None
}

/// The stage a ticket sits at once its pull request is published and waits to merge.
const PULL_OPEN_STAGE: &str = "merge-approval";

/// Local evidence of an open pull request, for when the forge cannot be read.
/// A failed read is unknown, never empty, so this stands in for the listing.
#[must_use]
pub fn pull_by_stage(ticket: &crate::Ticket) -> bool {
    ticket.stage.as_deref() == Some(PULL_OPEN_STAGE)
}

pub const HOLD_UNREADABLE: &str = "Hold unreadable";

/// Owner handoff and machine-condition holds end a claim's building fallback, not a live build.
#[must_use]
pub fn building(ticket: &crate::Ticket, hold: Option<&Hold>, live: bool) -> bool {
    live || (hold.is_some_and(|h| h.kind().is_none_or(HoldKind::preserves_claim_fallback))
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
    let hold_pickup = hold.map(|target| HoldKind::parse(target).map_or(Held, HoldKind::pickup));
    let rules = [
        (building, Building),
        (hold_pickup == Some(Held), Held),
        (hold_pickup == Some(WaitingOnYou), WaitingOnYou),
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

#[cfg(test)]
mod contract_tests {
    use super::Pickup;
    use crate::consumer_contract::{Contract, JSON};

    #[test]
    fn serialized_pickups_match_the_versioned_declaration() {
        let mut actual: Vec<String> = Pickup::ALL
            .iter()
            .map(|pickup| serde_json::from_str(&serde_json::to_string(pickup).unwrap()).unwrap())
            .collect();
        actual.sort_unstable();
        let declared: Contract = serde_json::from_str(JSON).unwrap();
        assert_eq!(
            actual, declared.pickup_values,
            "raise the consumer contract version for a changed pickup"
        );
    }
}
