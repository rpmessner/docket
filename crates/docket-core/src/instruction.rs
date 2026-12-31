//! Ordinary and stop instructions, read back from the `[instruction <id> ...]` ticket notes
//! that `instruct.py` has always written. Those notes are the record: this module reads
//! them unchanged and appends the same forms, so old and new writers agree.
//!
//! A note is `- DATE ACTOR: [instruction ID] TEXT` (created), `[instruction ID stop round N
//! terminal tX] TEXT` (created as a stop) or `[instruction ID STATUS] EVIDENCE`
//! (an outcome). Finding the instruction's terminal with Herdr stays with the caller.

use crate::{
    Repository, RepositoryError, Ticket,
    column::{Actor, Change, Column, Event as ColumnEvent, Run},
    repository::invalid,
};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path};

docket_fsm::machine! {
    states { Recorded, Seen, Acting, Paused, Done }
    events { OutcomeSeen, OutcomeActing, OutcomePaused, OutcomeDone, LookupSeen, LookupDone }
    effects { Complete }
    refusals { Illegal, NeedsLookup }
    transitions {
        Recorded + OutcomeSeen => Seen;
        Recorded | Seen + OutcomeActing => Acting;
        Acting + OutcomePaused => Paused;
        Acting + OutcomeDone => Done;
        Done + OutcomeDone => Done / [Complete];
        Paused + LookupSeen => Seen;
        Paused + LookupDone => Done;
    }
    refuse {
        Seen | Acting | Done + OutcomeSeen => Illegal;
        Acting | Done + OutcomeActing => Illegal;
        Recorded | Seen | Done + OutcomePaused => Illegal;
        Recorded | Seen + OutcomeDone => Illegal;
        Paused + OutcomeSeen => NeedsLookup;
        Paused + OutcomeActing => NeedsLookup;
        Paused + OutcomePaused => NeedsLookup;
        Paused + OutcomeDone => NeedsLookup;
        Recorded | Seen | Acting | Done + LookupSeen => Illegal;
        Recorded | Seen | Acting | Done + LookupDone => Illegal;
    }
}

/// A paused instruction is reconciled only with evidence that starts with this word.
const LOOKUP: &str = "lookup ";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Recorded,
    Seen,
    Acting,
    Paused,
    Done,
}

impl Status {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Recorded => "recorded",
            Self::Seen => "seen",
            Self::Acting => "acting",
            Self::Paused => "paused",
            Self::Done => "done",
        }
    }

    /// The word an outcome note carries. `recorded` is never written.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "seen" => Some(Self::Seen),
            "acting" => Some(Self::Acting),
            "paused" => Some(Self::Paused),
            "done" => Some(Self::Done),
            _ => None,
        }
    }

    fn state(self) -> State {
        match self {
            Self::Recorded => State::Recorded,
            Self::Seen => State::Seen,
            Self::Acting => State::Acting,
            Self::Paused => State::Paused,
            Self::Done => State::Done,
        }
    }

    fn event(self) -> Event {
        match self {
            Self::Recorded | Self::Seen => Event::OutcomeSeen,
            Self::Acting => Event::OutcomeActing,
            Self::Paused => Event::OutcomePaused,
            Self::Done => Event::OutcomeDone,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Ordinary,
    Resume,
    Stop,
}

impl Kind {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Ordinary => "ordinary",
            Self::Resume => "resume",
            Self::Stop => "stop",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Item {
    pub ticket: String,
    pub id: String,
    pub round: Option<String>,
    pub terminal: Option<String>,
    pub text: String,
    pub created_order: usize,
    pub status: Status,
    pub evidence: String,
    pub order: usize,
}

impl Item {
    #[must_use]
    pub fn kind(&self) -> Kind {
        if self.terminal.is_some() {
            Kind::Stop
        } else if self.text == resume_text(&self.ticket) {
            Kind::Resume
        } else {
            Kind::Ordinary
        }
    }
}

/// One row of the status read, in the order the notes were recorded.
#[derive(Debug, Serialize)]
pub struct StatusRow {
    pub id: String,
    pub kind: Kind,
    pub status: Status,
    pub round: Option<String>,
    pub terminal: Option<String>,
    pub order: usize,
    pub created_order: usize,
    pub binding: Option<bool>,
}

/// One open instruction, as the go state reads it.
#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Pending {
    pub id: String,
    pub ticket: String,
    pub kind: Kind,
}

#[must_use]
pub fn resume_text(ticket: &str) -> String {
    format!("resume {ticket}")
}

fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The parsed shape of one instruction note line, or None for any other line.
struct Line<'a> {
    id: &'a str,
    stop: Option<(&'a str, &'a str)>,
    status: Option<Status>,
    text: &'a str,
}

fn parse_line(line: &str) -> Option<Line<'_>> {
    let rest = line.strip_prefix("- ")?;
    let (date, rest) = rest.split_once(' ')?;
    if !is_date(date) {
        return None;
    }
    let (actor, rest) = rest.split_once(':')?;
    if actor.is_empty() {
        return None;
    }
    let rest = rest.strip_prefix(" [instruction ")?;
    let end = rest
        .find(|c: char| !(word_char(c) || c == '-'))
        .unwrap_or(rest.len());
    let (id, rest) = rest.split_at(end);
    if id.is_empty() {
        return None;
    }
    let (stop, status, rest) = if let Some(rest) = rest.strip_prefix("] ") {
        (None, None, rest)
    } else if let Some(tail) = rest.strip_prefix(" stop round ") {
        let digits = tail
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(tail.len());
        let (round, tail) = tail.split_at(digits);
        let tail = tail.strip_prefix(" terminal t")?;
        let name = tail
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(tail.len());
        if round.is_empty() || name == 0 {
            return None;
        }
        let (terminal, rest) = tail.split_at(name);
        let rest = rest.strip_prefix("] ")?;
        (Some((round, terminal)), None, rest)
    } else {
        let tail = rest.strip_prefix(' ')?;
        let (word, rest) = tail.split_once("] ")?;
        (None, Some(Status::parse(word)?), rest)
    };
    if rest.is_empty() {
        return None;
    }
    Some(Line {
        id,
        stop,
        status,
        text: rest,
    })
}

/// Read every instruction on one ticket in note order.
/// # Errors
/// Refuses a duplicate creation note or an outcome for an unknown instruction.
pub fn read(ticket: &str, body: &str) -> Result<Vec<Item>, String> {
    let mut items: Vec<Item> = Vec::new();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    let lines = body.lines().filter_map(parse_line).enumerate();
    for (order, line) in lines {
        match (line.status, index.get(line.id)) {
            (Some(status), Some(&at)) => {
                if let Some(item) = items.get_mut(at) {
                    item.status = status;
                    item.evidence = line.text.into();
                    item.order = order;
                }
            }
            (Some(_), None) => return Err(format!("outcome for unknown instruction {}", line.id)),
            (None, Some(_)) => return Err("duplicate instruction id".into()),
            (None, None) => {
                index.insert(line.id.into(), items.len());
                items.push(Item {
                    ticket: ticket.into(),
                    id: line.id.into(),
                    round: line.stop.map(|(round, _)| round.into()),
                    terminal: line.stop.map(|(_, terminal)| format!("t{terminal}")),
                    text: line.text.into(),
                    created_order: order,
                    status: Status::Recorded,
                    evidence: String::new(),
                    order,
                });
            }
        }
    }
    Ok(items)
}

/// Per dispatch, only an explicit resume may complete after a stop: a stop stays
/// binding unless it is done and a later ordinary instruction is also done.
#[must_use]
pub fn binding_stops(items: &[Item]) -> Vec<&Item> {
    items
        .iter()
        .filter(|stop| stop.terminal.is_some())
        .filter(|stop| {
            !(stop.status == Status::Done
                && items.iter().any(|later| {
                    later.terminal.is_none()
                        && later.status == Status::Done
                        && later.order > stop.order
                }))
        })
        .collect()
}

/// Whether a card's wait target names a stop still binding on that ticket.
/// # Errors
/// Reports unreadable instruction notes rather than treating them as a stop.
pub fn binding_stop_target(ticket: &Ticket, target: &str) -> Result<bool, String> {
    let Some(id) = target.strip_prefix("instruction:") else {
        return Ok(false);
    };
    Ok(binding_stops(&read_ticket(ticket)?)
        .iter()
        .any(|item| item.id == id))
}

/// The status read for one ticket.
#[must_use]
pub fn rows(items: &[Item]) -> Vec<StatusRow> {
    let binding: Vec<&str> = binding_stops(items).iter().map(|i| i.id.as_str()).collect();
    items
        .iter()
        .map(|item| StatusRow {
            id: item.id.clone(),
            kind: item.kind(),
            status: item.status,
            round: item.round.clone(),
            terminal: item.terminal.clone(),
            order: item.order,
            created_order: item.created_order,
            binding: item
                .terminal
                .is_some()
                .then(|| binding.contains(&item.id.as_str())),
        })
        .collect()
}

/// Every instruction not yet done on every open ticket, in ticket order.
/// # Errors
/// Refuses the whole read when any open ticket has unreadable instruction notes.
pub fn pending<'a>(tickets: impl IntoIterator<Item = &'a Ticket>) -> Result<Vec<Pending>, String> {
    let mut out = Vec::new();
    for ticket in tickets {
        if ticket.status() == crate::Status::Closed {
            continue;
        }
        for item in read(&ticket.id, &ticket.body)? {
            if item.status != Status::Done {
                out.push(Pending {
                    id: item.id.clone(),
                    ticket: item.ticket.clone(),
                    kind: item.kind(),
                });
            }
        }
    }
    Ok(out)
}

/// Refuses a submission while a stop is still binding.
/// # Errors
/// Names the binding stop.
pub fn check_submission(ticket: &str, body: &str) -> Result<(), String> {
    let items = read(ticket, body)?;
    match binding_stops(&items).first() {
        Some(stop) => Err(format!(
            "{ticket}: stop {} blocks submission until done and resumed",
            stop.id
        )),
        None => Ok(()),
    }
}

fn one_line(text: &str) -> Result<String, String> {
    let value = text
        .split('\n')
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join(" ");
    let value = value.trim();
    if value.is_empty() {
        return Err("empty text or evidence".into());
    }
    Ok(value.into())
}

/// What an outcome call decided, before anything is written.
#[derive(Debug, Eq, PartialEq)]
pub enum Decision {
    /// Write a note with this status.
    Record(Status),
    /// Already done: write nothing.
    Unchanged,
}

/// Decide an outcome the way `instruct.py outcome` (and, for a stop, `stop`) does.
/// `as_stop` is the stop lifecycle: it is how a stop is moved, and `outcome`
/// refuses to move one.
/// # Errors
/// Gives the refusal text `instruct.py` gives.
pub fn decide(
    item: &Item,
    status: Status,
    evidence: &str,
    as_stop: bool,
) -> Result<Decision, String> {
    let is_stop = item.terminal.is_some();
    if as_stop && !is_stop {
        return Err("not a stop".into());
    }
    if !as_stop && is_stop && status != Status::Seen && item.status != Status::Paused {
        return Err("use stop for a stop instruction".into());
    }
    let state = item.status.state();
    let lookup = evidence.to_lowercase().starts_with(LOOKUP);
    let event = match (state, status) {
        (State::Paused, Status::Seen) if lookup => Event::LookupSeen,
        (State::Paused, Status::Done) if lookup => Event::LookupDone,
        (State::Paused, _) => {
            return Err("reconcile with lookup evidence before retry or completion".into());
        }
        _ => status.event(),
    };
    match step(state, event) {
        Ok(next) if next.effects.contains(&Effect::Complete) => Ok(Decision::Unchanged),
        Ok(next) => Ok(Decision::Record(match next.to {
            State::Recorded => Status::Recorded,
            State::Seen => Status::Seen,
            State::Acting => Status::Acting,
            State::Paused => Status::Paused,
            State::Done => Status::Done,
        })),
        Err(Refused::NeedsLookup) => {
            Err("reconcile with lookup evidence before retry or completion".into())
        }
        Err(Refused::Illegal) => Err(format!(
            "illegal transition {} -> {}",
            item.status.word(),
            status.word()
        )),
    }
}

fn note_line(id: &str, status: Option<Status>, stop: Option<(&str, &str)>, text: &str) -> String {
    match (status, stop) {
        (Some(status), _) => format!("[instruction {id} {}] {text}", status.word()),
        (None, Some((round, terminal))) => {
            format!("[instruction {id} stop round {round} terminal {terminal}] {text}")
        }
        (None, None) => format!("[instruction {id}] {text}"),
    }
}

/// Where an instruction goes and with whom it is recorded.
#[derive(Debug)]
pub struct Entry<'a> {
    pub ticket: &'a str,
    pub actor: &'a str,
}

fn read_ticket(ticket: &Ticket) -> Result<Vec<Item>, String> {
    read(&ticket.id, &ticket.body)
}

fn failed(root: &Path, message: impl Into<String>) -> RepositoryError {
    invalid(root, message)
}

/// Record a new instruction. A stop carries the build round and terminal it was filed against.
/// Returns the new id.
/// # Errors
/// Refuses a missing ticket, blank text or a stop with a malformed round or terminal.
pub fn record(
    root: &Path,
    entry: &Entry<'_>,
    text: &str,
    stop: Option<(&str, &str)>,
) -> Result<String, RepositoryError> {
    let text = one_line(text).map_err(|m| failed(root, m))?;
    if let Some((round, terminal)) = stop {
        let named = terminal.strip_prefix('t').is_some_and(|rest| {
            !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric())
        });
        if round.is_empty() || !round.chars().all(|c| c.is_ascii_digit()) || !named {
            return Err(failed(
                root,
                "a stop needs a numeric --round and a --terminal like t12",
            ));
        }
    }
    let mut raw = [0u8; 8];
    getrandom::fill(&mut raw).map_err(|e| failed(root, e.to_string()))?;
    let id = format!("{:012x}", u64::from_be_bytes(raw) >> 16);
    let line = note_line(&id, None, stop, &text);
    let ticket = Repository::note_checked(root, entry.ticket, entry.actor, |current| {
        read_ticket(current)?;
        Ok(Some(line))
    })?;
    let saved = read_ticket(&ticket).map_err(|m| failed(root, m))?;
    let ok = saved.iter().any(|i| {
        i.id == id
            && i.text == text
            && i.round.as_deref() == stop.map(|s| s.0)
            && i.terminal.as_deref() == stop.map(|s| s.1)
    });
    if !ok {
        return Err(failed(root, "note readback mismatch"));
    }
    Ok(id)
}

/// The result of an outcome call.
#[derive(Debug, Eq, PartialEq)]
pub struct Moved {
    pub status: Status,
    /// False when the instruction was already done and nothing was written.
    pub written: bool,
    /// The card's binding Stop wait was cleared because a resume completed.
    pub released: bool,
}

/// Record an outcome for one instruction, applying the lifecycle and its refusals.
/// A completed resume clears the wait the Stop placed on the card.
/// # Errors
/// Refuses what `instruct.py` refuses, with the same words.
pub fn outcome(
    root: &Path,
    entry: &Entry<'_>,
    id: &str,
    status: Status,
    evidence: &str,
    as_stop: bool,
) -> Result<Moved, RepositoryError> {
    let evidence = one_line(evidence).map_err(|m| failed(root, m))?;
    let mut next = None;
    let ticket = Repository::note_checked(root, entry.ticket, entry.actor, |current| {
        let items = read_ticket(current)?;
        let item = items
            .iter()
            .find(|i| i.id == id)
            .ok_or_else(|| format!("no instruction {id} on {}", entry.ticket))?;
        Ok(match decide(item, status, &evidence, as_stop)? {
            Decision::Unchanged => None,
            Decision::Record(to) => {
                next = Some(to);
                Some(note_line(id, Some(to), None, &evidence))
            }
        })
    })?;
    let items = read_ticket(&ticket).map_err(|m| failed(root, m))?;
    let saved = items
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| failed(root, "outcome note readback mismatch"))?;
    if next.is_some_and(|to| saved.status != to || saved.evidence != evidence) {
        return Err(failed(root, "outcome note readback mismatch"));
    }
    let released = saved.status == Status::Done
        && saved.terminal.is_none()
        && release_resumed(root, &items, saved)?;
    Ok(Moved {
        status: saved.status,
        written: next.is_some(),
        released,
    })
}

/// A completed instruction ends the stop only when no stop was binding after it,
/// some stop was binding just before it, and the card still waits on that Stop.
fn release_resumed(root: &Path, items: &[Item], saved: &Item) -> Result<bool, RepositoryError> {
    let at_completion: Vec<Item> = items
        .iter()
        .filter(|i| i.order <= saved.order)
        .cloned()
        .collect();
    let before: Vec<Item> = at_completion
        .iter()
        .filter(|i| i.id != saved.id)
        .cloned()
        .collect();
    let stops = binding_stops(&before);
    if stops.is_empty()
        || !binding_stops(&at_completion).is_empty()
        || !binding_stops(items).is_empty()
    {
        return Ok(false);
    }
    let main = Repository::main_checkout(root)?;
    let repo = Repository::load(&main)?;
    let Some(ticket) = repo.get(&saved.ticket) else {
        return Ok(false);
    };
    let Some(card) = ticket.column_move().filter(|card| {
        card.column() == Column::Blocked
            && card.wait_target().is_some_and(|target| {
                stops
                    .iter()
                    .any(|stop| target.strip_prefix("instruction:") == Some(&stop.id))
            })
    }) else {
        return Ok(false);
    };
    if ticket
        .blocked_by
        .iter()
        .any(|id| !repo.blocker_closed(ticket, id))
    {
        return Ok(false);
    }
    Repository::move_column(
        &main,
        &saved.ticket,
        Some(card),
        Change {
            cause: ColumnEvent::ClearWait,
            actor: Actor::Docket,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )?;
    Ok(true)
}
