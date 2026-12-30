//! The current state of a ticket, projected from evidence rather than persisted.
use jiff::Timestamp;
use serde::Serialize;

pub mod blocked;
pub use crate::board_evidence::{Build, Cause, Check, Herdr, MergeClock, Pull, Stage, Turn, Wait};
pub use crate::slots::line::{QueueOrder as Deck, Slot};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Done,
    Building,
    Blocked,
    Stuck,
    FinishingUp,
    NeedsApproval,
    OnDeck,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    Hold,
    Question,
}

/// State stored on the ticket, before interpreting its build and wait records.
#[derive(Clone, Copy, Debug, Default)]
pub enum TicketRecord<'a> {
    #[default]
    Open,
    Backlog,
    Claimed {
        at: Option<Timestamp>,
    },
    Closed {
        day: Option<&'a str>,
    },
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Facts<'a> {
    pub ticket: TicketRecord<'a>,
    pub unreadable: Option<Unreadable>,
    pub herdr: Herdr,
    pub wait: Option<Wait<'a>>,
    pub pull: Pull<'a>,
    /// Freeze the merge clock if this is the last answer before a forge outage.
    pub pull_as_of: Option<Timestamp>,
    pub slot: Slot,
    pub stage: Option<Stage>,
    pub stage_at: Option<Timestamp>,
    pub round: Option<u64>,
    pub last_activity_at: Option<Timestamp>,
    pub report_at: Option<Timestamp>,
    pub released_at: Option<Timestamp>,
    pub pending_gate_at: Option<Timestamp>,
    pub approved: bool,
    pub blocker: Option<Wait<'a>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Answer<'a> {
    pub state: Option<State>,
    pub reason: Option<&'a str>,
    pub cause: Option<Cause<'a>>,
    pub started_at: Option<Timestamp>,
    pub round: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conflict: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deck: Option<Deck>,
}

// A refresh can miss intermediate events. The ordered guards interpret the
// observed facts; the machine applies that event from any previous state.
pub mod observed {
    docket_fsm::machine! {
        states { Backlog, Done, Building, Blocked, Stuck, FinishingUp, NeedsApproval, OnDeck }
        events { Parked, Closed, Working, Waiting, Stalled, Handoff, Unapproved, Ready }
        effects {}
        refusals {}
        transitions {
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Parked => Backlog;
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Closed => Done;
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Working => Building;
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Waiting => Blocked;
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Stalled => Stuck;
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Handoff => FinishingUp;
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Unapproved => NeedsApproval;
            Backlog | Done | Building | Blocked | Stuck | FinishingUp | NeedsApproval | OnDeck + Ready => OnDeck;
        }
        refuse {}
    }
}

impl State {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Building => "Building",
            Self::Blocked => "Blocked",
            Self::Stuck => "Stuck",
            Self::FinishingUp => "Finishing up",
            Self::NeedsApproval => "Needs your approval",
            Self::OnDeck => "On deck",
        }
    }
}

use observed::{Event, State as Observed};

struct Match<'a> {
    event: Event,
    reason: Option<&'a str>,
    cause: Option<Cause<'a>>,
    since: Option<Timestamp>,
    round: Option<u64>,
    conflict: bool,
    deck: Option<Deck>,
}

impl<'a> Match<'a> {
    const fn new(event: Event, reason: Option<&'a str>, since: Option<Timestamp>) -> Self {
        Self {
            event,
            reason,
            cause: None,
            since,
            round: None,
            conflict: false,
            deck: None,
        }
    }

    const fn deck(reason: &'static str, since: Option<Timestamp>, deck: Deck) -> Self {
        Self {
            deck: Some(deck),
            ..Self::new(Event::Ready, Some(reason), since)
        }
    }

    const fn wait(wait: Wait<'a>) -> Self {
        Self {
            cause: Some(wait.cause),
            ..Self::new(Event::Waiting, Some(wait.explanation), wait.since)
        }
    }
}

struct Read<'a, 'f> {
    facts: &'f Facts<'a>,
    turn: Option<Turn>,
    build: Option<Build>,
    now: Timestamp,
    /// Stop live-dependent clocks at the last successful observation, or do
    /// not evaluate them at all if Herdr has never answered.
    as_of: Option<Timestamp>,
}

type Guard = for<'a> fn(&Read<'a, '_>) -> Option<Match<'a>>;
const RULES: &[Guard] = &[
    closed,
    backlog,
    unreadable,
    working,
    merged,
    recorded_wait,
    failed,
    merge_dependency,
    merge_ready,
    slotted,
    ended,
    finishing,
    unapproved,
    dependency,
    claim,
];

/// Decide one ticket from saved and live facts. The clock is a caller input;
/// `started_at` never substitutes the time at which this function was called.
#[must_use]
pub fn decide<'a>(facts: &Facts<'a>, now: Timestamp) -> Answer<'a> {
    let (build, as_of) = facts.herdr.evidence(now);
    let read = Read {
        facts,
        turn: build.map(|b| b.turn),
        build,
        now,
        as_of,
    };
    let found = RULES
        .iter()
        .find_map(|guard| guard(&read))
        .unwrap_or_else(|| Match::deck("Not in line yet", None, Deck::Unranked));
    let next = match observed::step(observed::State::Backlog, found.event) {
        Ok(next) => next.to,
        Err(never) => match never {},
    };
    let state = match next {
        Observed::Backlog => None,
        Observed::Done => Some(State::Done),
        Observed::Building => Some(State::Building),
        Observed::Blocked => Some(State::Blocked),
        Observed::Stuck => Some(State::Stuck),
        Observed::FinishingUp => Some(State::FinishingUp),
        Observed::NeedsApproval => Some(State::NeedsApproval),
        Observed::OnDeck => Some(State::OnDeck),
    };
    Answer {
        state,
        reason: found.reason,
        cause: found.cause,
        started_at: found.since,
        round: found.round,
        conflict: found.conflict,
        deck: found.deck,
    }
}

fn elapsed(now: Option<Timestamp>, since: Option<Timestamp>) -> Option<jiff::SignedDuration> {
    Some(now?.duration_since(since?))
}

fn age_seconds(now: Timestamp, since: Option<Timestamp>) -> Option<i64> {
    elapsed(Some(now), since).map(|age| age.as_secs().max(0))
}

impl Answer<'_> {
    #[must_use]
    pub fn age_seconds(&self, now: Timestamp) -> Option<i64> {
        age_seconds(now, self.started_at)
    }
}

pub const TESTS_RUNNING: &str = "Tests running";

/// The Building status line shared by Home and the ticket-state command.
#[must_use]
pub fn building_status(reason: &str, round: Option<u64>, age: Option<i64>) -> String {
    let label = round.map_or_else(|| reason.to_owned(), |n| format!("Fix round {n}"));
    timed_status(label, age)
}

/// A status line with the elapsed time since it started, if known.
#[must_use]
pub fn timed_status(label: impl Into<String>, age: Option<i64>) -> String {
    let mut label = label.into();
    if let Some(seconds) = age {
        let time = if seconds < 60 {
            format!("{seconds} s")
        } else if seconds < 3600 {
            format!("{} min", seconds / 60)
        } else {
            format!("{} h", seconds / 3600)
        };
        label.push_str(" · ");
        label.push_str(&time);
    }
    label
}

fn closed<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let TicketRecord::Closed { day } = r.facts.ticket else {
        return None;
    };
    Some(Match::new(Event::Closed, day, None))
}

fn backlog<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    matches!(r.facts.ticket, TicketRecord::Backlog).then(|| Match::new(Event::Parked, None, None))
}

fn unreadable<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let reason = match r.facts.unreadable? {
        Unreadable::Hold => "Its hold can't be read",
        Unreadable::Question => "Its question can't be read",
    };
    Some(Match::new(Event::Waiting, Some(reason), None))
}

fn working<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    if r.turn != Some(Turn::Working) || failed(r).is_some() {
        return None;
    }
    let reason = match r.facts.stage {
        None | Some(Stage::Build) => "Building",
        Some(Stage::Design) => "Designing",
        Some(Stage::Fix) => "Fixing",
        Some(_) => return None,
    };
    Some(Match {
        round: r
            .facts
            .round
            .filter(|round| reason == "Fixing" && *round > 1),
        ..Match::new(Event::Working, Some(reason), r.facts.stage_at)
    })
}

fn merged<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let Pull::Merged { at } = r.facts.pull else {
        return None;
    };
    Some(Match::new(
        Event::Handoff,
        Some("Merged, not closed"),
        Some(at),
    ))
}

fn recorded_wait<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    r.facts.wait.map(Match::wait).or_else(|| {
        let Pull::Waiting { url } = r.facts.pull else {
            return None;
        };
        Some(Match::wait(Wait {
            explanation: "Review the pull request",
            cause: Cause::Pull { url },
            since: None,
        }))
    })
}

fn failed<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let failure = crate::board_evidence::failure(r.build, r.as_of, r.facts.pending_gate_at, r.now)?;
    Some(Match::new(
        Event::Stalled,
        Some(failure.reason),
        failure.since,
    ))
}

fn merge_dependency<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let Pull::Blocked { ticket } = r.facts.pull else {
        return None;
    };
    Some(Match::wait(Wait {
        explanation: "Waiting for another ticket to merge",
        cause: Cause::Ticket { id: ticket },
        since: None,
    }))
}

fn merge_ready<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let Pull::Ready { clock, conflict } = r.facts.pull else {
        return None;
    };
    let (reason, since) = match clock {
        MergeClock::Owner(at) => ("Approved", Some(at)),
        MergeClock::Exempt(at) => ("Ready to merge", at),
    };
    let as_of = r.facts.pull_as_of.map_or(r.now, |at| at.min(r.now));
    let stale =
        elapsed(Some(as_of), since).is_some_and(|age| age >= jiff::SignedDuration::from_hours(2));
    let event = if stale {
        Event::Stalled
    } else {
        Event::Handoff
    };
    Some(Match {
        conflict,
        ..Match::new(event, Some(reason), since)
    })
}

fn slotted<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    Some(match r.facts.slot {
        Slot::None => return None,
        Slot::Granted { at } => Match::deck("Starting", at, Deck::Starting),
        Slot::Lapsed { at } => Match::new(
            Event::Stalled,
            Some("Got a slot but didn't start"),
            Some(at),
        ),
        Slot::Queued { place, continues } => Match::deck(
            if continues {
                "Continues a build"
            } else {
                "Waiting for a slot"
            },
            None,
            Deck::Queued { place },
        ),
    })
}

fn ended<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let f = r.facts;
    if f.stage.and_then(Stage::finishing_reason).is_some() || r.turn == Some(Turn::Working) {
        return None;
    }
    let since = f.released_at.into_iter().chain(f.report_at).min();
    if since.is_none() && r.turn != Some(Turn::Ended) {
        return None;
    }
    let stale =
        elapsed(r.as_of, since).is_some_and(|age| age >= jiff::SignedDuration::from_mins(30));
    Some(Match::new(
        if stale {
            Event::Stalled
        } else {
            Event::Handoff
        },
        Some("Finished, waiting for review"),
        since,
    ))
}

fn finishing<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let f = r.facts;
    let reason = f.stage?.finishing_reason()?;
    if let Some(start) = f.pending_gate_at {
        return Some(Match::new(Event::Handoff, Some(TESTS_RUNNING), Some(start)));
    }
    let since = f.last_activity_at.or(f.stage_at);
    let stale = r.turn != Some(Turn::Working)
        && elapsed(r.as_of, since).is_some_and(|age| age >= jiff::SignedDuration::from_hours(2));
    Some(Match::new(
        if stale {
            Event::Stalled
        } else {
            Event::Handoff
        },
        Some(reason),
        since,
    ))
}

fn unapproved<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    (!r.facts.approved).then(|| Match {
        cause: Some(Cause::Owner),
        ..Match::new(Event::Unapproved, None, None)
    })
}

fn dependency<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    r.facts.blocker.map(Match::wait)
}

fn claim<'a>(r: &Read<'a, '_>) -> Option<Match<'a>> {
    let TicketRecord::Claimed { at } = r.facts.ticket else {
        return None;
    };
    if r.turn == Some(Turn::Working) {
        return None;
    }
    let stale = elapsed(r.as_of, at).is_some_and(|age| age >= jiff::SignedDuration::from_mins(30));
    Some(if stale {
        Match::new(Event::Stalled, Some("Claimed, nothing running"), at)
    } else {
        Match::deck("Starting", at, Deck::Starting)
    })
}
