use std::cmp::Ordering;

use serde::Serialize;

pub use crate::status::State as Status;

impl Serialize for Status {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl Status {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Deferred => "Backlog",
            Self::Open | Self::InProgress | Self::Closed => self.as_str(),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::InProgress => "in_progress",
            Self::Closed => "closed",
            Self::Deferred => "deferred",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketType {
    Epic,
    Feature,
    Task,
    Bug,
    Decision,
    Chore,
}

impl TicketType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Epic => "epic",
            Self::Feature => "feature",
            Self::Task => "task",
            Self::Bug => "bug",
            Self::Decision => "decision",
            Self::Chore => "chore",
        }
    }
}

/// A role asserted by the caller, not an authenticated identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Source {
    Owner,
    OwnerRequest,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoMark {
    pub(crate) by: Source,
    #[serde(skip)]
    pub(crate) request: Option<crate::owner_request::Request>,
    pub at: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Approval {
    Own {
        go: GoMark,
    },
    Inherited {
        go_from: String,
    },
    /// The project's settings let this ticket start alone. Never the owner's Go.
    Settings {
        started_by: StartedBy,
    },
}

/// Who started a ticket that no Go covers.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StartedBy {
    Settings,
}

/// Only the direct grant serializes as `go`. Inheritance is not a second grant.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Decision {
    Undecided,
    Go(Approval),
    Backlog {
        #[serde(skip)]
        since: Option<String>,
        #[serde(skip)]
        reason: Option<String>,
    },
}

/// Keep the wire status and its decision together. Only the status machine can
/// change the former; readers never see the stored mark of a deferred ticket.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Record {
    status: Status,
    #[serde(flatten)]
    decision: Decision,
}

impl Record {
    pub(crate) fn new(status: Status, body: &str) -> Self {
        let decision = if status == Status::Deferred {
            Decision::parked(body)
        } else {
            Decision::Undecided
        };
        Self { status, decision }
    }
}

impl Ticket {
    /// Epics and planning maps group work; other planning tickets are ordinary cards.
    #[must_use]
    pub fn on_board(&self) -> bool {
        self.ticket_type != TicketType::Epic
            && !self.labels.iter().any(|label| label == "wayfinder:map")
    }

    /// Decision cards track decisions, not work that can be scheduled for a build.
    #[must_use]
    pub const fn schedulable(&self) -> bool {
        !matches!(self.ticket_type, TicketType::Decision)
    }

    /// The board column, independent of Go and all legacy or live projections.
    #[must_use]
    pub const fn column(&self) -> crate::column::Column {
        use crate::column::Column;
        match &self.column_move {
            Some(saved) if self.schedulable() || !matches!(saved.column(), Column::Ready) => {
                saved.column()
            }
            Some(_) | None => Column::Backlog,
        }
    }

    #[must_use]
    pub const fn column_move(&self) -> Option<&crate::column::Move> {
        self.column_move.as_ref()
    }

    /// Historical context from the board cutover, not an active wait.
    #[must_use]
    pub const fn previous_wait(&self) -> Option<&crate::column::PreviousWait> {
        self.previous_wait.as_ref()
    }

    pub(crate) fn load_mark(&mut self, go: GoMark) {
        if !self.is_backlogged() && self.status() != Status::Closed {
            self.record.decision = Decision::Go(Approval::Own { go });
        }
    }

    pub(crate) fn inherit(&mut self, epic: Option<String>) {
        if !self.is_backlogged() && self.status() != Status::Closed && self.own_go().is_none() {
            self.record.decision = epic.map_or(Decision::Undecided, |go_from| {
                Decision::Go(Approval::Inherited { go_from })
            });
        }
    }

    /// Start this ticket by the project's settings. Never replaces the owner's own Go.
    pub(crate) fn start_alone(&mut self) {
        if !self.is_backlogged() && self.status() != Status::Closed && self.own_go().is_none() {
            self.record.decision = Decision::Go(Approval::Settings {
                started_by: StartedBy::Settings,
            });
        }
    }

    pub(crate) fn clear_unowned(&mut self) {
        if matches!(
            self.decision(),
            Decision::Go(Approval::Inherited { .. } | Approval::Settings { .. })
        ) {
            self.record.decision = Decision::Undecided;
        }
    }

    pub fn transition(&mut self, event: crate::status::Event, date: &str) {
        use crate::status::{Effect, step};
        let next = match step(self.status(), event) {
            Ok(next) => next,
            Err(never) => match never {},
        };
        self.record.status = next.to;
        for effect in next.effects {
            match effect {
                Effect::ClearClosure => {
                    self.closed = None;
                    self.close_reason = None;
                }
                Effect::ClearGo => self.record.decision = Decision::Undecided,
                Effect::Park => self.record.decision = Decision::parked(&self.body),
                Effect::StampIfMissing => {
                    self.closed.get_or_insert_with(|| date.to_owned());
                }
            }
        }
    }

    #[must_use]
    pub const fn decision(&self) -> &Decision {
        &self.record.decision
    }

    pub(crate) fn unmarked(&self) -> bool {
        self.status() != Status::Closed && matches!(self.decision(), Decision::Undecided)
    }

    #[must_use]
    pub const fn is_backlogged(&self) -> bool {
        matches!(self.decision(), Decision::Backlog { .. })
    }

    #[must_use]
    pub const fn own_go(&self) -> Option<&GoMark> {
        match self.decision() {
            Decision::Go(Approval::Own { go }) => Some(go),
            Decision::Go(Approval::Inherited { .. } | Approval::Settings { .. })
            | Decision::Undecided
            | Decision::Backlog { .. } => None,
        }
    }

    #[must_use]
    pub const fn status(&self) -> Status {
        self.record.status
    }

    /// Like question answers, the owner role is asserted by the caller.
    /// # Errors
    /// Refuses agent edits and approval of closed tickets.
    pub fn set_go(&mut self, enabled: bool, role: Option<Role>) -> std::io::Result<()> {
        if role != Some(Role::Owner) {
            return Err(std::io::Error::other(
                "only the owner may change go marks (requires --owner)",
            ));
        }
        if enabled && self.status() == Status::Closed {
            return Err(std::io::Error::other("cannot mark a closed ticket go"));
        }
        if enabled && self.is_backlogged() {
            return Err(std::io::Error::other("Bring it back first"));
        }
        if enabled && self.own_go().is_none() {
            crate::work_approval::require(self)?;
            self.load_mark(GoMark {
                by: Source::Owner,
                request: None,
                at: jiff::Timestamp::now().to_string(),
            });
        } else if !enabled && self.own_go().is_some() {
            self.record.decision = Decision::Undecided;
        }
        Ok(())
    }
}

/// A parsed ticket. Optional outer fields preserve absent versus explicit null.
/// Lists are sorted bytewise by the codec, independently of natural ticket order.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Ticket {
    pub blocked_by: Vec<String>,
    /// Derived from configured checkouts, never printed into frontmatter.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub foreign_blockers: std::collections::BTreeMap<String, crate::ForeignBlocker>,
    pub body: String,
    pub close_reason: Option<String>,
    #[serde(skip)]
    pub(crate) column_move: Option<crate::column::Move>,
    pub(crate) previous_wait: Option<crate::column::PreviousWait>,
    pub closed: Option<String>,
    pub created: String,
    pub discovered_from: Option<String>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Option<String>>,
    pub labels: Vec<String>,
    pub parent: Option<String>,
    pub priority: u8,
    /// Who raised it and from what; absent on tickets filed without a record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<crate::Provenance>,
    pub related: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(flatten)]
    pub(crate) record: Record,
    pub supersedes: Vec<String>,
    pub title: String,
    #[serde(rename = "type")]
    pub ticket_type: TicketType,
}

/// Validate the existing prefix-code[.child] id syntax without assuming hierarchy.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    let Some((prefix, tail)) = id.split_once('-') else {
        return false;
    };
    let mut prefix_chars = prefix.chars();
    if !prefix_chars.next().is_some_and(|c| c.is_ascii_lowercase())
        || !prefix_chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    {
        return false;
    }
    let mut parts = tail.split('.');
    let Some(code) = parts.next() else {
        return false;
    };
    !code.is_empty()
        && code
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && parts.all(|part| {
            !part.is_empty() && !part.starts_with('0') && part.chars().all(|c| c.is_ascii_digit())
        })
}

/// Natural comparison without numeric conversion (arbitrarily large id components).
#[must_use]
pub fn natural_cmp(left: &str, right: &str) -> Ordering {
    let mut left = left.chars().peekable();
    let mut right = right.chars().peekable();
    loop {
        match (left.peek(), right.peek()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(a), Some(b)) if a.is_ascii_digit() && b.is_ascii_digit() => {
                let a = digit_run(&mut left);
                let b = digit_run(&mut right);
                let order = a
                    .trim_start_matches('0')
                    .len()
                    .cmp(&b.trim_start_matches('0').len())
                    .then_with(|| a.trim_start_matches('0').cmp(b.trim_start_matches('0')))
                    .then_with(|| a.cmp(&b));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(a), Some(b)) => {
                let order = a.cmp(b);
                if order != Ordering::Equal {
                    return order;
                }
                left.next();
                right.next();
            }
        }
    }
}

fn digit_run(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut digits = String::new();
    while chars.peek().is_some_and(char::is_ascii_digit) {
        if let Some(c) = chars.next() {
            digits.push(c);
        }
    }
    digits
}
