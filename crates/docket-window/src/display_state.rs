//! Local Board, List and footer projection. Not a stored ticket or build state.
use crate::Shell;
use docket_core::{
    Repository, Status, Ticket, TicketType,
    graph::{self, State, dashboard::Unreadable},
    herdr::Turn,
    pickup::Pickup,
    slots::history::{LapseSummary, lapse_label},
};
use std::{borrow::Cow, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Handoff {
    Review,
    Publish,
}

impl Handoff {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Review => "Waiting for review",
            Self::Publish => "Waiting to publish",
        }
    }
}

/// Existing coordinator records read on the stage watcher, not on the UI thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum QueueEvidence {
    Report(String),
    Stage(Handoff),
}

impl QueueEvidence {
    pub(super) fn read(main: &Path, id: &str, stage: Option<&str>) -> Option<Self> {
        match stage {
            Some("review") => Some(Self::Stage(Handoff::Review)),
            Some("publish") => Some(Self::Stage(Handoff::Publish)),
            Some("build" | "correct") | None => match docket_core::doc::current_report(main, id) {
                Ok(Some(report)) => Some(Self::Report(report.terminal)),
                // No readable current report: do not infer a handoff.
                Ok(None) | Err(_) => None,
            },
            Some(_) => None,
        }
    }

    fn handoff(&self, terminal: Option<&str>) -> Option<Handoff> {
        match self {
            Self::Stage(handoff) => Some(*handoff),
            Self::Report(expected) if terminal.is_none_or(|address| address == expected) => {
                Some(Handoff::Review)
            }
            Self::Report(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Build {
    Unknown,
    Absent,
    Running,
    Ended,
    Attention,
    UsageLimit,
    GateStalled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stall {
    NoBuild,
    NoHandoff,
    Attention,
    UsageLimit,
    GateStalled,
    GrantLapsed(usize),
}

impl Stall {
    fn label(self) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::NoBuild => "No build running",
            Self::NoHandoff => "No coordinator handoff recorded",
            Self::Attention => "Attention in Herdr",
            Self::UsageLimit => "Usage limit reached",
            Self::GateStalled => "Gate not responding",
            Self::GrantLapsed(count) => return Cow::Owned(lapse_label(count)),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Display {
    Ticket(State),
    Unreadable(Unreadable),
    Stalled(Stall),
    Handoff(Handoff),
}

#[derive(Clone, Copy)]
struct Facts {
    fallback: State,
    unreadable: Option<Unreadable>,
    registered: Option<State>,
    build: Build,
    claimed: bool,
    handoff: Option<Handoff>,
    grant_lapses: usize,
}

fn project(facts: Facts) -> Display {
    if facts.fallback == State::Closed {
        return Display::Ticket(State::Closed);
    }
    if let Some(record) = facts.unreadable {
        return Display::Unreadable(record);
    }
    match (facts.build, facts.registered, facts.handoff) {
        (Build::GateStalled, _, _) => Display::Stalled(Stall::GateStalled),
        (Build::Ended | Build::Absent | Build::Unknown, None, None)
            if facts.grant_lapses > 0 && facts.fallback != State::Blocked =>
        {
            Display::Stalled(Stall::GrantLapsed(facts.grant_lapses))
        }
        (_, Some(state), _) => Display::Ticket(state),
        (Build::Running, _, _) => Display::Ticket(State::Building),
        (Build::Attention, _, _) => Display::Stalled(Stall::Attention),
        (Build::UsageLimit, _, _) => Display::Stalled(Stall::UsageLimit),
        (Build::Ended | Build::Absent, _, Some(handoff)) => Display::Handoff(handoff),
        (Build::Ended, _, _) => Display::Stalled(Stall::NoHandoff),
        (Build::Absent, _, _) if facts.claimed => Display::Stalled(Stall::NoBuild),
        (Build::Absent | Build::Unknown, _, _) => Display::Ticket(facts.fallback),
    }
}

impl Display {
    pub(crate) const fn state(self) -> State {
        match self {
            Self::Ticket(state) => state,
            Self::Unreadable(_) => State::Blocked,
            Self::Stalled(_) => State::Stalled,
            Self::Handoff(_) => State::Ready,
        }
    }

    pub(crate) fn reason(self) -> Option<Cow<'static, str>> {
        match self {
            Self::Ticket(_) => None,
            Self::Unreadable(record) => Some(Cow::Borrowed(record.label())),
            Self::Stalled(reason) => Some(reason.label()),
            Self::Handoff(reason) => Some(Cow::Borrowed(reason.label())),
        }
    }
}

impl Shell {
    pub(crate) fn ticket_display(&self, repo: &Repository, ticket: &Ticket) -> Display {
        let fallback = graph::state(repo, ticket, self.live.as_ref());
        if ticket.status() == Status::Closed
            || ticket.ticket_type == TicketType::Epic
            || ticket.is_backlogged()
        {
            return Display::Ticket(fallback);
        }
        let unreadable = self.unreadable_record(repo, ticket);
        let id = &ticket.id;
        let terminal = self.terminals.get(id);
        let build = match (self.build_reading(id), terminal) {
            (None, _) => Build::Unknown,
            (_, Some(_)) if self.gate_stalled.contains_key(id) => Build::GateStalled,
            (Some(true), _) => Build::Running,
            (_, Some(b)) if b.usage_limit.is_some() => Build::UsageLimit,
            (_, Some(b)) => match b.turn {
                Turn::Building => Build::Running,
                Turn::Ended => Build::Ended,
                Turn::Error | Turn::Blocked | Turn::Dead => Build::Attention,
            },
            (Some(false), None) => Build::Absent,
        };
        let claimed = ticket.status() == Status::InProgress;
        let grant_lapses = self.ticket_grant_lapses(repo, id);
        let handoff = self
            .model
            .as_ref()
            .and_then(|model| model.handoffs.get(&repo.root)?.get(id))
            .and_then(|evidence| evidence.handoff(terminal.map(|b| b.terminal.as_str())));
        let questions = self.checkout_questions(&repo.root);
        let registered = if crate::results::waiting_for_review(questions, ticket) {
            Some(State::Blocked)
        } else if unreadable.is_none()
            && (claimed || terminal.is_some() || grant_lapses > 0)
            && !matches!(build, Build::Unknown | Build::Running)
        {
            if self
                .model
                .as_ref()
                .is_some_and(|model| model.parked.contains(&repo.root))
            {
                Some(fallback)
            } else {
                self.registered_wait(repo, ticket, grant_lapses == 0)
                    .or((fallback == State::Blocked).then_some(State::Blocked))
            }
        } else {
            None
        };
        project(Facts {
            fallback,
            unreadable,
            registered,
            build,
            claimed,
            handoff,
            grant_lapses,
        })
    }

    fn lapse_history(
        &self,
        repo: &Repository,
    ) -> Option<&docket_core::slots::history::GrantLapses> {
        let crate::SlotReading::Ranked(reading) = self.ranked_slots()? else {
            return None;
        };
        if self.parked(&repo.root) || self.machines.selected.is_some() {
            return None;
        }
        reading.grant_lapses.as_deref()
    }

    fn ticket_grant_lapses(&self, repo: &Repository, id: &str) -> usize {
        self.lapse_history(repo)
            .and_then(|history| history.ticket(repo.prefix()?, id))
            .map_or(0, |lapse| lapse.count)
    }

    pub(super) fn project_grant_lapses(&self, repo: &Repository) -> Option<&LapseSummary> {
        self.lapse_history(repo)?.project(repo.prefix()?)
    }

    fn registered_wait(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        include_slot_wait: bool,
    ) -> Option<State> {
        let model = self.model.as_ref()?;
        if model
            .holds
            .get(&repo.root)
            .is_some_and(|holds| holds.contains_key(&ticket.id))
        {
            return Some(State::Blocked);
        }
        if include_slot_wait
            && let Some(crate::SlotReading::Ranked(reading)) = self.ranked_slots()
            && (reading.waiting.iter().any(|job| job.ticket == ticket.id)
                || reading.granted.iter().any(|job| job.ticket == ticket.id))
        {
            return Some(State::Ready);
        }
        let pickup = model.pickup(&self.pulls, &repo.root, ticket, false, None);
        match pickup.state {
            Pickup::Held | Pickup::Paused | Pickup::InReview | Pickup::WaitingOnYou => {
                Some(State::Blocked)
            }
            Pickup::NeedsDesign | Pickup::Map | Pickup::WaitingForUndo => Some(State::Ready),
            Pickup::Building
            | Pickup::TurnEnded
            | Pickup::BuildBlocked
            | Pickup::BuildError
            | Pickup::WaitingForSlot
            | Pickup::Granted
            | Pickup::Unclaimed => None,
        }
    }

    pub(crate) fn stalled_display_count(&self, repo: &Repository) -> usize {
        repo.list(None, None)
            .into_iter()
            .filter(|ticket| {
                repo.pause_for(&ticket.id).is_none()
                    && matches!(self.ticket_display(repo, ticket), Display::Stalled(_))
            })
            .count()
    }
}

#[cfg(test)]
mod tests;
