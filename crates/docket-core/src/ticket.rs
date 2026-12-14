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
#[serde(deny_unknown_fields)]
pub struct GoMark {
    pub(crate) by: Role,
    pub at: String,
}

impl Ticket {
    /// Like question answers, the owner role is asserted by the caller.
    /// # Errors
    /// Refuses agent edits and approval of closed tickets.
    pub fn set_go(&mut self, enabled: bool, role: Option<Role>) -> std::io::Result<()> {
        if role != Some(Role::Owner) {
            return Err(std::io::Error::other(
                "only the owner may change go marks (requires --owner)",
            ));
        }
        if enabled && self.status == Status::Closed {
            return Err(std::io::Error::other("cannot mark a closed ticket go"));
        }
        if enabled {
            self.go.get_or_insert_with(|| GoMark {
                by: Role::Owner,
                at: jiff::Timestamp::now().to_string(),
            });
        } else {
            self.go = None;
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
    pub closed: Option<String>,
    pub created: String,
    pub discovered_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub go: Option<GoMark>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Option<String>>,
    pub labels: Vec<String>,
    pub parent: Option<String>,
    pub priority: u8,
    pub related: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    pub status: Status,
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
