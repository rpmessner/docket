//! Codec for historical wait records used during the board migration.
pub mod kind;
pub mod retention;
pub(crate) mod slot_wait;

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
    /// Old clients joined this on read; the on-disk codec requires it to be absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<HoldOwner>,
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
            self.ask_text.as_deref().unwrap_or(&self.waits_on)
        } else {
            &self.reason
        }
    }
}
