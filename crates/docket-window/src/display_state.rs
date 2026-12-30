//! Saved card display and supplemental local observations.
mod review;
use crate::{
    Shell,
    theme::{Icon, Theme},
};
use docket_core::{
    Decision, Repository, Status, Ticket,
    column::Column,
    doc::LoopRecord,
    graph::{State as Lane, dashboard::Unreadable as BadRecord},
    pickup::HoldKind,
    question::{Kind, State as Q},
    slots::{collision::CollisionVerdict, history::LapseSummary},
    ticket_state::{
        self, Answer, Build, Cause, Deck, Facts, Herdr, Pull, Slot, Stage, State, TicketRecord,
        Turn, Unreadable, Wait,
    },
};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};
use jiff::Timestamp;
use std::{collections::BTreeMap, path::Path};

pub(crate) const ORDER: [State; 7] = [
    State::Building,
    State::FinishingUp,
    State::OnDeck,
    State::Blocked,
    State::Stuck,
    State::Done,
    State::NeedsApproval,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct StatusLabel(pub(crate) Option<State>);

impl StatusLabel {
    pub(crate) const fn from_column(column: Column) -> Self {
        Self(match column {
            Column::Backlog => None,
            Column::Ready => Some(State::OnDeck),
            Column::InProgress => Some(State::Building),
            Column::Review => Some(State::FinishingUp),
            Column::Blocked => Some(State::Blocked),
            Column::Done => Some(State::Done),
        })
    }

    pub(crate) fn label(self) -> &'static str {
        self.0.map_or("Backlog", State::label)
    }

    pub(crate) const fn lane(self) -> Lane {
        match self.0 {
            Some(State::Building) => Lane::Building,
            Some(State::Done) => Lane::Closed,
            Some(State::Stuck) => Lane::Stalled,
            Some(State::Blocked | State::NeedsApproval) => Lane::Blocked,
            Some(State::FinishingUp | State::OnDeck) | None => Lane::Ready,
        }
    }

    pub(crate) fn color(self, t: Theme) -> u32 {
        match self.0 {
            Some(State::FinishingUp) => t.accent,
            Some(State::NeedsApproval) => t.needs_you,
            Some(_) => t.color(self.lane()),
            None => t.muted,
        }
    }

    pub(crate) fn emphasis(self, t: Theme) -> u32 {
        match self.0 {
            Some(State::Blocked | State::Stuck | State::NeedsApproval) => self.color(t),
            _ => t.muted,
        }
    }

    pub(crate) fn mark(self, t: Theme, size: f32) -> Div {
        let color = self.color(t);
        let icon = match self.0 {
            Some(State::FinishingUp) => Icon::Clock,
            Some(State::NeedsApproval) => Icon::Question,
            None => Icon::Layers,
            Some(_) => return Theme::state_mark_colored(self.lane(), color, size),
        };
        div().flex_none().child(icon.draw(size, color))
    }

    pub(crate) fn text(self, t: Theme) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(18.))
            .gap(px(4.))
            .text_xs()
            .text_color(rgb(self.emphasis(t)))
            .font_weight(FontWeight::MEDIUM)
            .child(self.mark(t, 11.))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Display {
    pub(crate) status: StatusLabel,
    pub(crate) column: Option<Column>,
    pub(crate) reason: Option<String>,
    #[cfg(test)]
    pub(crate) raw_reason: Option<String>,
}

#[cfg(test)]
pub(crate) type ParityStatus = (Option<State>, Option<String>);

impl Display {
    fn new(answer: Answer<'_>, now: Timestamp) -> Self {
        let status = StatusLabel(answer.state);
        let reason = if let Some(Deck::Queued { place }) = answer.deck {
            let suffix = match (place.rem_euclid(100), place.rem_euclid(10)) {
                (11..=13, _) => "th",
                (_, 1) => "st",
                (_, 2) => "nd",
                (_, 3) => "rd",
                _ => "th",
            };
            let place = format!("{place}{suffix} in line");
            Some(if answer.reason == Some("Continues a build") {
                format!("{place} · Continues a build")
            } else {
                place
            })
        } else {
            answer
                .reason
                .filter(|r| *r != status.label())
                .map(|reason| {
                    let reason = match answer.cause {
                        Some(Cause::Ticket { id }) if reason == "Waiting for another ticket" => {
                            format!("Waiting for {id}")
                        }
                        Some(Cause::Ticket { id }) => format!("{reason} · {id}"),
                        _ => reason.to_owned(),
                    };
                    let age = answer.age_seconds(now).map(caption_age);
                    match (reason.as_str(), answer.round, age) {
                        ("Fixing", Some(round), Some(age)) => format!("Fix round {round} · {age}"),
                        ("Fixing", Some(round), None) => format!("Fix round {round}"),
                        ("Approved", _, Some(age)) if age == "just now" => {
                            format!("Approved {age}")
                        }
                        ("Approved", _, Some(age)) => format!("Approved {age} ago"),
                        _ => reason,
                    }
                })
                .map(|reason| {
                    if answer.conflict {
                        format!("{reason} (conflict)")
                    } else {
                        reason
                    }
                })
        };
        Self {
            status,
            column: None,
            reason,
            #[cfg(test)]
            raw_reason: answer.reason.map(str::to_owned),
        }
    }

    pub(crate) fn label(&self) -> &'static str {
        self.column
            .map_or_else(|| self.status.label(), Column::label)
    }

    #[cfg(test)]
    pub(crate) fn parity(self) -> ParityStatus {
        (self.status.0, self.raw_reason)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct BuildRecord {
    pub primary: String,
    pub terminal: Option<String>,
    pub stage: Option<Stage>,
    stage_at: Option<Timestamp>,
    logged_stage_at: Option<Timestamp>,
    round_brief_at: Option<Timestamp>,
    saved_at: Option<Timestamp>,
    observed_round_at: Option<Timestamp>,
    pub round: Option<u64>,
    pub claimed_at: Option<Timestamp>,
    pub last_activity_at: Option<Timestamp>,
    pub report_at: Option<Timestamp>,
    pub pending_gate_at: Option<Timestamp>,
}

impl BuildRecord {
    pub(super) fn read(record: &LoopRecord, main: &Path, primary: &str) -> Self {
        Self {
            primary: primary.to_owned(),
            terminal: (!record.retired())
                .then(|| record.current_build_terminal())
                .flatten()
                .map(str::to_owned),
            stage: record
                .current_stage()
                .map(|(name, _)| Stage::recorded(name)),
            stage_at: record.stage_in_round_at(),
            logged_stage_at: record.stage_at(),
            round_brief_at: record.round_brief_at(main),
            saved_at: record.saved_at(),
            observed_round_at: None,
            round: record.round(),
            claimed_at: record.claimed_at(),
            last_activity_at: record.last_activity_at(),
            report_at: record.report_at(main),
            pending_gate_at: record.pending_gate_at(),
        }
    }

    pub(super) fn observe_after(&mut self, previous: &Self) {
        if self.primary != previous.primary
            || self.round.is_none_or(|round| round <= 1)
            || self.stage != previous.stage
            || self.logged_stage_at != previous.logged_stage_at
            || self.round_brief_at != previous.round_brief_at
        {
            return;
        }
        self.observed_round_at = if self.round == previous.round {
            previous.observed_round_at
        } else {
            self.saved_at
        };
    }

    fn started_at(&self) -> Option<Timestamp> {
        self.observed_round_at
            .or(self.stage_at)
            .or(self.round_brief_at)
    }
}

impl Shell {
    pub(super) fn unreadable_record(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> Option<BadRecord> {
        let question = self.model.as_ref().is_some_and(|model| {
            model.unreadable_questions.contains(&repo.root)
                || model
                    .partial_questions(&repo.root)
                    .iter()
                    .any(|row| row.ticket.as_ref() == Some(&ticket.id))
        });
        BadRecord::for_ticket(repo, ticket, question)
    }

    pub(crate) fn ticket_clock(&self) -> Timestamp {
        self.home.clock.unwrap_or_else(Timestamp::now)
    }

    pub(crate) fn ticket_display(&self, repo: &Repository, ticket: &Ticket) -> Display {
        let now = self.ticket_clock();
        Display::new(
            ticket_state::decide(&self.ticket_facts(repo, ticket), now),
            now,
        )
    }

    pub(crate) fn saved_ticket_display(&self, repo: &Repository, ticket: &Ticket) -> Display {
        let col = ticket.column();
        if col == Column::Review {
            return self.review_display(repo, ticket);
        }
        let mut display = self.ticket_display(repo, ticket);
        let saved = StatusLabel::from_column(col);
        if display.status != saved {
            display.reason = None;
            #[cfg(test)]
            {
                display.raw_reason = None;
            }
        }
        if col == Column::Blocked
            && let Some(reason) = ticket
                .column_move()
                .and_then(docket_core::column::Move::public_reason)
        {
            display.reason = Some(reason.to_owned());
        }
        display.status = saved;
        display.column = Some(col);
        display
    }

    pub(super) fn build_record(&self, repo: &Repository, ticket: &Ticket) -> Option<&BuildRecord> {
        self.model
            .as_ref()?
            .status_records
            .get(&repo.root)?
            .get(&ticket.id)
    }

    pub(super) fn ticket_facts<'a>(
        &'a self,
        repo: &'a Repository,
        ticket: &'a Ticket,
    ) -> Facts<'a> {
        let model = self.model.as_ref();
        let record = self.build_record(repo, ticket);
        let unreadable = self.unreadable_record(repo, ticket).map(|bad| match bad {
            BadRecord::Hold => Unreadable::Hold,
            BadRecord::Question => Unreadable::Question,
        });
        let hold = model.and_then(|m| m.status_holds.get(&repo.root)?.get(&ticket.id));
        let pull_hold = hold
            .filter(|hold| hold.kind() == Some(HoldKind::Pull))
            .map(|hold| hold.waits_on.as_str());
        let (pull, pull_as_of) = self.observed_pull(repo, ticket, pull_hold);
        let mut facts = Facts {
            ticket: match ticket.status() {
                Status::Closed => TicketRecord::Closed {
                    day: ticket.closed.as_deref(),
                },
                Status::Deferred => TicketRecord::Backlog,
                Status::InProgress => TicketRecord::Claimed {
                    at: record.and_then(|r| r.claimed_at),
                },
                Status::Open => TicketRecord::Open,
            },
            unreadable,
            herdr: self.status_herdr(&ticket.id),
            wait: hold
                .and_then(hold_wait)
                .or_else(|| self.status_asks(repo, ticket).next()),
            pull,
            pull_as_of,
            approved: matches!(ticket.decision(), Decision::Go(_)),
            blocker: self.status_blockers(repo, ticket).next(),
            slot: self.status_slot(repo, &ticket.id),
            ..Facts::default()
        };
        if let Some(record) = record {
            facts.stage = record.stage;
            facts.stage_at = record.started_at();
            facts.round = record.round;
            facts.last_activity_at = record.last_activity_at;
            facts.report_at = record.report_at;
            facts.pending_gate_at = record.pending_gate_at;
        }
        facts.released_at = self.latest_release(repo, ticket, record, facts.stage_at);
        facts
    }

    fn latest_release(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        record: Option<&BuildRecord>,
        stage_at: Option<Timestamp>,
    ) -> Option<Timestamp> {
        let prefix = repo.prefix()?;
        let id = record.map_or(ticket.id.as_str(), |r| r.primary.as_str());
        self.status_slots
            .releases
            .get(prefix)?
            .get(id)
            .copied()
            .filter(|at| stage_at.is_none_or(|stage| *at >= stage))
    }

    fn observed_pull<'a>(
        &'a self,
        repo: &Repository,
        ticket: &Ticket,
        url: Option<&str>,
    ) -> (Pull<'a>, Option<Timestamp>) {
        let (mut pull, as_of) = self.pulls.ticket_status_pull(repo, &ticket.id, url);
        if matches!(pull, Pull::None)
            && let Some(at) = self.home_merged_at(&repo.root, &ticket.id)
            && self.pulls.branch_pull(&repo.root, &ticket.id).is_none()
        {
            pull = Pull::Merged { at };
        }
        (pull, as_of)
    }

    pub(super) fn status_herdr(&self, id: &str) -> Herdr {
        let build = self
            .terminals
            .get(id)
            .map(Build::from)
            .or_else(|| self.recorded_status_stops.get(id).copied());
        if self.open_build.remote(id)
            || self.live.as_ref().is_some_and(|ids| ids.contains(id)) && build.is_none()
        {
            Herdr::Fresh(Some(Build {
                turn: Turn::Working,
                check: None,
            }))
        } else if self.live.is_some() {
            Herdr::Fresh(build)
        } else if let Some((at, builds)) = &self.last_status_builds {
            Herdr::Last {
                build: builds.get(id).copied(),
                observed_at: *at,
            }
        } else {
            Herdr::Unavailable
        }
    }

    pub(super) fn remember_status_builds(&mut self) {
        if self.live.is_some() {
            self.last_status_builds = Some((
                Timestamp::now(),
                self.terminals
                    .keys()
                    .chain(self.recorded_status_stops.keys())
                    .chain(self.live.iter().flatten())
                    .filter_map(|id| {
                        let Herdr::Fresh(Some(build)) = self.status_herdr(id) else {
                            return None;
                        };
                        Some((id.clone(), build))
                    })
                    .collect(),
            ));
        }
    }

    pub(super) fn status_asks<'a>(
        &'a self,
        repo: &Repository,
        ticket: &'a Ticket,
    ) -> impl Iterator<Item = Wait<'a>> {
        let steps = self
            .model
            .as_ref()
            .and_then(|m| m.steps.get(&repo.root))
            .into_iter()
            .flatten()
            .filter(move |step| {
                step.state == docket_core::steps::State::Open
                    && step.ticket.as_ref() == Some(&ticket.id)
            });
        let questions = self.checkout_questions(&repo.root);
        let work = move |q: &&docket_core::question::Question| {
            q.header.ticket.as_ref() == Some(&ticket.id)
                && q.header.pull.is_none()
                && (q.header.kind != Kind::Confirm
                    || !q
                        .evidence
                        .iter()
                        .any(|item| docket_core::forge::contains_pull_url(item)))
        };
        let mut open = questions
            .iter()
            .filter(work)
            .filter(|q| q.header.status == Q::Open)
            .peekable();
        let set_aside = if open.peek().is_none() {
            questions.iter().filter(work).find(|q| {
                q.header.kind == Kind::Design
                    && q.header.status == Q::SetAside
                    && !questions
                        .iter()
                        .any(|other| other.header.supersedes.as_ref() == Some(&q.header.id))
            })
        } else {
            None
        };
        steps
            .map(|step| Wait {
                explanation: &step.instruction,
                cause: Cause::Step { id: &step.id },
                since: step.created.parse().into_iter().next(),
            })
            .chain(open.chain(set_aside).map(|ask| Wait {
                explanation: &ask.header.title,
                cause: Cause::Question { id: &ask.header.id },
                since: ask.header.created.parse().into_iter().next(),
            }))
    }

    pub(super) fn status_blockers<'a>(
        &'a self,
        repo: &'a Repository,
        ticket: &'a Ticket,
    ) -> impl Iterator<Item = Wait<'a>> {
        let dependencies = ticket
            .blocked_by
            .iter()
            .filter(move |id| !repo.blocker_closed(ticket, id));
        let collisions = self.ranked_slots().and_then(|reading| {
            let crate::SlotReading::Ranked(reading) = reading else {
                return None;
            };
            let wait = reading
                .admission
                .as_ref()?
                .waits
                .iter()
                .find(|wait| wait.ticket == ticket.id)?;
            let CollisionVerdict::ExactOverlap { blockers, .. } = &wait.held_by else {
                return None;
            };
            Some(blockers)
        });
        dependencies
            .map(|id| Wait {
                explanation: "Waiting for another ticket",
                cause: Cause::Ticket { id },
                since: None,
            })
            .chain(
                collisions
                    .into_iter()
                    .flatten()
                    .filter(|blocker| {
                        self.live
                            .as_ref()
                            .is_some_and(|live| live.contains(&blocker.source))
                    })
                    .map(|blocker| Wait {
                        explanation: "Same files as a running build",
                        cause: Cause::Ticket {
                            id: &blocker.source,
                        },
                        since: None,
                    }),
            )
    }

    pub(crate) fn status_slot(&self, repo: &Repository, id: &str) -> Slot {
        if self.parked(&repo.root) {
            return Slot::None;
        }
        if let Some(line) = &self.status_slots.line {
            return line.get(id).copied().unwrap_or_default();
        }
        let Some(crate::SlotReading::Ranked(reading)) = self.ranked_slots() else {
            return Slot::None;
        };
        // Before the first history sample, the rank still identifies live grants and waiters.
        docket_core::slots::line::project(reading, &[])
            .remove(id)
            .unwrap_or_default()
    }

    pub(super) fn project_grant_lapses(&self, repo: &Repository) -> Option<&LapseSummary> {
        let crate::SlotReading::Ranked(reading) = self.ranked_slots()? else {
            return None;
        };
        if self.parked(&repo.root) {
            return None;
        }
        reading.grant_lapses.as_deref()?.project(repo.prefix()?)
    }

    pub(super) fn ticket_scope_stuck_count(&self) -> usize {
        self.home_status_repos()
            .filter(|repo| self.all_projects() || self.checkout_root() == Some(repo.root.as_path()))
            .map(|repo| {
                repo.list(None, None)
                    .into_iter()
                    .filter(|ticket| {
                        ticket_state::decide(&self.ticket_facts(repo, ticket), self.ticket_clock())
                            .state
                            == Some(State::Stuck)
                    })
                    .count()
            })
            .sum()
    }
}

fn caption_age(secs: i64) -> String {
    if secs < 60 {
        "just now".into()
    } else if secs < 3600 {
        format!("{} min", secs.div_euclid(60))
    } else {
        format!("{} h", secs.div_euclid(3600))
    }
}

fn hold_wait(hold: &docket_core::pickup::Hold) -> Option<Wait<'_>> {
    let target = hold.waits_on.as_str();
    let cause = match hold.kind()? {
        HoldKind::Ticket => Cause::Ticket { id: target },
        HoldKind::Until(at) => Cause::Date { at },
        HoldKind::Machine(name) => Cause::Machine { name },
        HoldKind::Ask if target.contains("-q-") => Cause::Question { id: target },
        HoldKind::Ask => Cause::Step { id: target },
        HoldKind::Owner | HoldKind::Instruction => Cause::Owner,
        HoldKind::Pull => return None,
        HoldKind::Condition(_) | HoldKind::Rescope | HoldKind::ParkedRepo(_) => Cause::Other,
    };
    Some(Wait {
        explanation: hold.instruction(),
        cause,
        since: hold.at.parse().into_iter().next(),
    })
}

#[cfg(test)]
mod tests;

pub(super) type LastBuilds = (Timestamp, BTreeMap<String, Build>);

#[derive(Default, PartialEq, Eq)]
pub(super) struct Slots {
    line: Option<BTreeMap<String, Slot>>,
    releases: BTreeMap<String, BTreeMap<String, Timestamp>>,
}

impl Slots {
    pub(super) fn read(ranked: &crate::SlotReading) -> Self {
        use docket_core::slots::history::{Event, History};
        // An unavailable history is not evidence of a release or a lapse.
        let history = docket_platform::data_dir()
            .and_then(|path| History::new(&path).read_replay_passive())
            .into_iter()
            .next();
        let history = history.as_deref().unwrap_or_default();
        let line = match ranked {
            crate::SlotReading::Ranked(reading) => {
                Some(docket_core::slots::line::project(reading, history))
            }
            crate::SlotReading::Loading | crate::SlotReading::Paused(_) => None,
        };
        let mut started = std::collections::BTreeSet::new();
        let mut releases = BTreeMap::<_, BTreeMap<_, _>>::new();
        for event in history {
            let key = (&event.project, &event.ticket);
            let project = releases.entry(event.project.clone()).or_default();
            if event.event == Event::Started {
                started.insert(key);
                project.remove(&event.ticket);
            } else if event.event == Event::Freed && !event.withdrawn && started.remove(&key) {
                project.insert(event.ticket.clone(), event.at);
            }
        }
        Self { line, releases }
    }
}
