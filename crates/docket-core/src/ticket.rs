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

    pub fn transition(&mut self, event: crate::status::Event, date: &str) {
        use crate::status::{Effect, step};
        let next = match step(self.status(), event) {
            Ok(next) => next,
            Err(never) => match never {},
        };
        self.status = next.to;
        for effect in next.effects {
            match effect {
                Effect::ClearClosure => {
                    self.closed = None;
                    self.close_reason = None;
                }
                Effect::StampIfMissing => {
                    self.closed.get_or_insert_with(|| date.to_owned());
                }
            }
        }
    }

    #[must_use]
    pub const fn is_backlogged(&self) -> bool {
        matches!(self.status, Status::Deferred)
    }

    #[must_use]
    pub const fn status(&self) -> Status {
        self.status
    }

    pub fn add_note(&mut self, actor: &str, text: &str) {
        let line = format!("- {} {actor}: {text}\n", crate::status::today());
        let mut section = false;
        let mut before = String::new();
        let mut lines = self.body.split_inclusive('\n');
        while let Some(part) = lines.next() {
            if section && part.starts_with("## ") {
                self.body = format!(
                    "{}\n{line}\n{part}{}",
                    before.trim_end_matches('\n'),
                    lines.collect::<String>()
                );
                return;
            }
            section |= part.trim_end_matches([' ', '\t', '\r', '\n']) == "## Notes";
            before.push_str(part);
        }
        let body = before.trim_end_matches('\n');
        self.body = if section {
            format!("{body}\n{line}")
        } else if body.is_empty() {
            format!("## Notes\n{line}")
        } else {
            format!("{body}\n\n## Notes\n{line}")
        };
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
    pub(crate) status: Status,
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
